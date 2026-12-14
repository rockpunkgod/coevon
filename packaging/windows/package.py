"""Build a reproducible offline Windows distribution from frozen Rust release artifacts."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib
import zipfile


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def documents(entry, root):
    paths = set()
    license_file = entry.get("license_file")
    if license_file:
        paths.add(root / license_file)
    for f in root.iterdir():
        if f.is_file() and re.match(r"^(LICEN[SC]E|COPYING|NOTICE|COPYRIGHT)([-_.]|$)", f.name, re.I):
            paths.add(f)
        if f.is_dir() and f.name.lower() in {"license", "licenses"}:
            paths.update(p for p in f.rglob("*") if p.is_file() and p.stat().st_size < 2_000_000)
    if entry["name"] == "epaint_default_fonts":
        paths.update((root / "fonts").glob("*.txt"))
    return sorted(f for f in paths if f.is_file())


def licenses(workspaces, destination, platform="x86_64-pc-windows-msvc"):
    """Collect the license texts of every non-dev Rust dependency the products use on one target platform.

    packaging/unix/package.py calls this with its own target; the Windows ZIP keeps the default.
    """
    texts = destination / "texts"
    texts.mkdir(parents=True)
    supplements = Path(__file__).with_name("notices")
    sources = json.loads((supplements / "sources.json").read_text("utf8"))
    entries = {}
    for manifest, product in workspaces:
        command = ["cargo", "metadata", "--offline", "--locked", "--format-version", "1",
                   "--filter-platform", platform, "--manifest-path", str(manifest)]
        meta = json.loads(subprocess.check_output(command))
        nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
        packages = {p["id"]: p for p in meta["packages"]}
        lock = tomllib.loads((Path(meta["workspace_root"]) / "Cargo.lock").read_text("utf8"))
        checksums = {(p["name"],p["version"],p.get("source")): p.get("checksum") for p in lock["package"]}
        roots = [i for i in meta["workspace_members"] if packages[i]["name"] == product]
        if len(roots)!=1:
            raise ValueError(f"Missing package identity for {product} in {manifest}")
        visited = set()
        stack = roots[:]
        while stack:
            ident = stack.pop()
            if ident in visited:
                continue
            visited.add(ident)
            stack.extend(d["pkg"] for d in nodes[ident]["deps"]
                         if any(edge["kind"] != "dev" for edge in d["dep_kinds"]))
            item = packages[ident]
            if not item["source"]:
                continue
            key = (item["name"],item["version"],item["source"])
            if key not in entries:
                files = []
                root = Path(item["manifest_path"]).parent
                candidates = [(doc.relative_to(root).as_posix(), doc, None)
                              for doc in documents(item, root)]
                for notice in sources.get(f'{key[0]}@{key[1]}', []):
                    supplemental = supplements / notice["file"]
                    if sha(supplemental) + ".txt" != supplemental.name:
                        raise ValueError(f"Incorrect pinned license for {key[0]}")
                    candidates.append((notice["name"], supplemental, notice["url"]))
                if not candidates:
                    raise ValueError(f"Missing license text for {key[0]} {key[1]}")
                for name, document, url in candidates:
                    digest = sha(document)
                    target = texts / (digest + ".txt")
                    if not target.exists():
                        shutil.copyfile(document, target)
                    info = {"name": name, "file": "texts/" + target.name}
                    if url:
                        info["upstream"] = url
                    files.append(info)
                entries[key] = {"name":key[0],"version":key[1],"source":key[2],"license":item["license"],
                                "authors":item["authors"],"repository":item["repository"],
                                "checksum":checksums.get(key),"notices":files,"products":[]}
            entries[key]["products"].append(product)
    data=[entries[k] for k in sorted(entries)]
    (destination / "dependencies.json").write_text(json.dumps(data, indent=2, ensure_ascii=False)+"\n", "utf8")
    return len(data)


def native_parts(desktop, destination):
    """Record every .NET, Windows App SDK and Win2D part that ships beside the window, with its license text.

    A few Microsoft packages contain only a license address. They are listed with it and marked, never left out.
    """
    home = Path(os.environ.get("NUGET_PACKAGES") or Path.home() / ".nuget" / "packages")
    texts = destination / "texts"
    graph = json.loads((desktop / "coevon-desktop.deps.json").read_text("utf8"))
    rows = []
    for key, info in sorted(graph["libraries"].items()):
        if info["type"] not in ("package", "runtimepack"):
            continue
        name, version = key.split("/")
        package = name.removeprefix("runtimepack.")
        root = home / package.lower() / version.lower()
        if not root.is_dir():
            raise ValueError(f"Missing local package for {key}")
        spec = next(root.glob("*.nuspec")).read_text("utf-8-sig")
        address = re.search(r"<licenseUrl>([^<]+)</licenseUrl>", spec)
        notices = []
        for document in sorted(root.iterdir()):
            if document.is_file() and re.match(r"^(licen[sc]e|notice|third-?party-?notices)(\.|$)", document.name, re.I):
                digest = sha(document)
                target = texts / (digest + ".txt")
                if not target.exists():
                    shutil.copyfile(document, target)
                notices.append({"name": document.name, "file": "texts/" + target.name})
        if not notices and not address:
            raise ValueError(f"Missing license information for {key}")
        rows.append({"name": package, "version": version, "license_address": address and address.group(1),
                     "notices": notices, "license_text_bundled": bool(notices)})
    (destination / "native.json").write_text(json.dumps(rows, indent=2, ensure_ascii=False) + "\n", "utf8")
    return rows


def copy_desktop(source, payload):
    """Copy the published window. Windows ignores case, so a name may exist only once."""
    runtime = json.loads((source / "coevon-desktop.runtimeconfig.json").read_text("utf8"))["runtimeOptions"]
    if "framework" in runtime or "frameworks" in runtime or not runtime.get("includedFrameworks"):
        raise ValueError("The window must include its own .NET runtime")
    for needed in ("coevon-desktop.exe", "coevon-desktop.dll", "coevon-desktop.pri", "coreclr.dll", "hostfxr.dll",
                   "hostpolicy.dll", "Microsoft.ui.xaml.dll", "Microsoft.Graphics.Canvas.dll"):
        if not (source / needed).is_file():
            raise ValueError(f"The published window is missing {needed}")
    taken = {f.relative_to(payload).as_posix().lower() for f in payload.rglob("*") if f.is_file()}
    for f in sorted(source.rglob("*")):
        name = f.relative_to(source).as_posix()
        if not f.is_file() or f.suffix.lower() == ".pdb":
            continue
        if name.lower() in taken:
            raise ValueError(f"Two parts would be the same file on Windows: {name}")
        taken.add(name.lower())
        target = payload / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(f, target)


def main():
    p=argparse.ArgumentParser()
    p.add_argument("--release", required=True)
    p.add_argument("--source", type=Path, required=True)
    p.add_argument("--host-source", type=Path)
    p.add_argument("--manager-source", type=Path)
    p.add_argument("--cli", type=Path, required=True)
    p.add_argument("--host", type=Path, required=True)
    p.add_argument("--desktop-dir", type=Path, required=True, help="Published native window, with its own runtime")
    p.add_argument("--manager", type=Path, required=True)
    p.add_argument("--cbm-dir", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    args=p.parse_args()
    if not re.fullmatch(r"[0-9A-Za-z][-0-9A-Za-z.]{0,78}[0-9A-Za-z]",args.release):
        p.error("Unsupported release label")
    args.out.mkdir(parents=True,exist_ok=True)
    output=args.out/f"Coevon-{args.release}-windows-x86_64.zip"
    if output.exists(): p.error(f"Refusing to overwrite {output}")
    cbm=args.cbm_dir/"codebase-memory-mcp.exe"
    if sha(cbm)!="9a205fa5ae759fbc866bfe1554f0c05a303be9ae6e0a00f94d875dc0c25e0680":
        p.error("Expected verified Windows x86-64 CBM 0.9.0")
    roots=[(args.source.resolve()/"Cargo.toml","archmap-cli"),
           ((args.host_source or args.source).resolve()/"Cargo.toml","archmap-host"),
           ((args.manager_source or args.source).resolve()/"Cargo.toml","archmap-install")]
    with tempfile.TemporaryDirectory(prefix="coevon-package-",dir=args.out) as tmp:
        base=Path(tmp);pkg=base/"files";payload=pkg/"payload";tool=payload/"tools/cbm-0.9.0";tool.mkdir(parents=True)
        shutil.copyfile(args.manager,pkg/"coevon-install.exe")
        shutil.copyfile(args.cli,payload/"coevon.exe")
        shutil.copyfile(args.host,payload/"coevon-host.exe")
        copy_desktop(args.desktop_dir.resolve(),payload)
        # Existing format-1 launchers verify these exact names before starting a release.
        for program in ("", "-desktop"):
            shutil.copyfile(payload/f"coevon{program}.exe",payload/f"archmap{program}.exe")
        for n in [cbm.name,"LICENSE","THIRD_PARTY_NOTICES.md"]:
            shutil.copyfile(args.cbm_dir/n,tool/n)
        shutil.copyfile(Path(__file__).with_name("OFFLINE.md"),pkg/"OFFLINE.md")
        for name in ("LICENSE", "NOTICE"):
            shutil.copyfile(args.source/name, pkg/name)
        n=licenses(roots,payload/"third-party")
        native=native_parts(args.desktop_dir.resolve(),payload/"third-party")
        files={f.relative_to(payload).as_posix():sha(f) for f in sorted(payload.rglob("*")) if f.is_file()}
        manifest=payload/"manifest.json"
        manifest.write_text(json.dumps({"format":1,"release":args.release,"files":files},indent=2)+"\n","utf8")
        stage=base/"release.zip"
        with zipfile.ZipFile(stage,"w",compression=zipfile.ZIP_DEFLATED,compresslevel=6,allowZip64=True) as archive:
            for f in sorted(pkg.rglob("*")):
                if f.is_file():
                    info=zipfile.ZipInfo(f.relative_to(pkg).as_posix(),(1980,1,1,0,0,0))
                    info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=0o644<<16
                    with f.open("rb") as src,archive.open(info,"w",force_zip64=True) as dst:
                        shutil.copyfileobj(src,dst,1024*1024)
        stage.rename(output)
        checksum=sha(output)
        output.with_suffix(".zip.sha256").write_text(f"{checksum}  {output.name}\n","ascii",newline="\n")
        print(json.dumps({"archive":str(output),"zip_sha256":checksum,"manifest_sha256":sha(manifest),
                          "payload_files":len(files),"dependencies":n,"native_parts":len(native),
                          "license_address_only":[f'{r["name"]} {r["version"]}' for r in native if not r["license_text_bundled"]]}))


if __name__=="__main__":
    main()

