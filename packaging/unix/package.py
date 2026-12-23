"""Build the reproducible macOS or Linux tarball from a compiled coevon and the verified code reader.

    python3 packaging/unix/package.py --release 1.2.0 --label linux-x86_64 --target x86_64-unknown-linux-musl \
        --binary target/x86_64-unknown-linux-musl/release/coevon --host target/x86_64-unknown-linux-musl/release/coevon-host \
        --window desktop/gnome/target/release/coevon-desktop --cbm-dir "$RUNNER_TEMP/cbm" --out dist

The archive holds one folder, Coevon-<release>-<label>/, with coevon, coevon-host, the window (Coevon.app on macOS;
coevon-desktop with its menu entry and picture in desktop/ on Linux), tools/cbm-0.9.0/, the license texts of the Rust
dependencies they use on that target, LICENSE, NOTICE, UNIX.md, install.sh and SHA256SUMS. Entries are sorted, owned
by 0:0, dated SOURCE_DATE_EPOCH (else the last commit) and gzip-stamped 0, so the same inputs give the same bytes.
"""
import argparse
import gzip
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LABELS = ("linux-x86_64", "linux-arm64", "macos-arm64", "macos-x86_64")


def sha(path):
    digest = hashlib.sha256()
    with open(path, "rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def windows_package():
    """The Windows package script, for its license collection; the Windows ZIP keeps using it unchanged."""
    spec = importlib.util.spec_from_file_location("coevon_windows_package", ROOT / "packaging/windows/package.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def pin(label, target):
    table = json.loads((ROOT / "packaging/cbm-0.9.0.json").read_text("utf8"))
    for entry in table["platforms"].values():
        if entry["coevon"] == label:
            if target not in entry["rust_targets"]:
                raise SystemExit(f"package: {target} does not build the {label} package")
            return table, entry
    raise SystemExit(f"package: no pinned code reader for {label}")


def source_epoch(source):
    value = os.environ.get("SOURCE_DATE_EPOCH")
    if value is None:
        value = subprocess.check_output(["git", "-C", str(source), "log", "-1", "--format=%ct"], text=True).strip()
    if not re.fullmatch(r"\d{1,12}", value):
        raise SystemExit(f"package: SOURCE_DATE_EPOCH must be whole seconds, not {value!r}")
    return int(value)


def write_tar(stage, top, output, mtime, executables):
    files = sorted(p.relative_to(stage).as_posix() for p in stage.rglob("*") if p.is_file())
    folders = {top}
    for rel in files:
        parts = rel.split("/")[:-1]
        folders.update("/".join([top, *parts[:i]]) for i in range(1, len(parts) + 1))
    entries = sorted([(name, None) for name in folders] + [(f"{top}/{rel}", rel) for rel in files])
    with open(output, "wb") as raw:
        # No file name and a zero timestamp in the gzip header keep the bytes independent of where and when it ran.
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, compresslevel=9, mtime=0) as gz:
            with tarfile.open(fileobj=gz, mode="w|", format=tarfile.USTAR_FORMAT) as tar:
                for name, rel in entries:
                    info = tarfile.TarInfo(name)
                    info.mtime = mtime
                    info.uid = info.gid = 0
                    info.uname = info.gname = ""
                    if rel is None:
                        info.type = tarfile.DIRTYPE
                        info.mode = 0o755
                        tar.addfile(info)
                        continue
                    path = stage / rel
                    info.size = path.stat().st_size
                    info.mode = 0o755 if rel in executables else 0o644
                    with open(path, "rb") as stream:
                        tar.addfile(info, stream)
    return len(files)


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--release", required=True)
    p.add_argument("--label", required=True, choices=LABELS)
    p.add_argument("--target", required=True, help="Rust target triple the binary was built for")
    p.add_argument("--binary", type=Path, required=True)
    p.add_argument("--host", type=Path, required=True)
    p.add_argument("--window", type=Path, required=True, help="Coevon.app on macOS, coevon-desktop on Linux")
    p.add_argument("--cbm-dir", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--source", type=Path, default=ROOT)
    args = p.parse_args()
    if not re.fullmatch(r"[0-9A-Za-z][-0-9A-Za-z.]{0,78}[0-9A-Za-z]", args.release):
        p.error("Unsupported release label")
    table, reader = pin(args.label, args.target)
    source = args.source.resolve()
    mtime = source_epoch(source)
    args.out.mkdir(parents=True, exist_ok=True)
    top = f"Coevon-{args.release}-{args.label}"
    output = args.out / f"{top}.tar.gz"
    checksum_file = args.out / f"{top}.tar.gz.sha256"
    for existing in (output, checksum_file):
        if existing.exists():
            p.error(f"Refusing to overwrite {existing}")
    cbm = args.cbm_dir / reader["binary"]
    if sha(cbm) != reader["binary_sha256"]:
        p.error(f"Expected the verified CBM {table['version']} for {args.label} in {args.cbm_dir}")

    with tempfile.TemporaryDirectory(prefix="coevon-package-", dir=args.out) as tmp:
        stage = Path(tmp) / top
        tool = stage / table["folder"]
        tool.mkdir(parents=True)
        shutil.copyfile(args.binary, stage / "coevon")
        shutil.copyfile(args.host, stage / "coevon-host")
        executables = {"coevon", "coevon-host", f"{table['folder']}/{reader['binary']}"}
        if args.label.startswith("macos-"):
            shutil.copytree(args.window, stage / "Coevon.app")
            executables.add("Coevon.app/Contents/MacOS/coevon-desktop")
        else:
            shutil.copyfile(args.window, stage / "coevon-desktop")
            executables.add("coevon-desktop")
            (stage / "desktop").mkdir()
            for name in ("io.github.rockpunkgod.Coevon.desktop", "io.github.rockpunkgod.Coevon.png"):
                shutil.copyfile(source / "packaging/unix/desktop" / name, stage / "desktop" / name)
        for name in [reader["binary"], *table["notices"]]:
            shutil.copyfile(args.cbm_dir / name, tool / name)
        for name in ("LICENSE", "NOTICE"):
            shutil.copyfile(source / name, stage / name)
        shutil.copyfile(source / "packaging/unix/UNIX.md", stage / "UNIX.md")
        shutil.copyfile(source / "packaging/install/install.sh", stage / "install.sh")
        licenses = windows_package().licenses
        dependencies = licenses([(source / "Cargo.toml", "archmap-cli"), (source / "Cargo.toml", "archmap-host")],
                                stage / "third-party", platform=args.target)
        # The Mac's window is Swift and uses nothing but the system.
        if args.label.startswith("linux-"):
            dependencies += licenses([(source / "desktop/gnome/Cargo.toml", "coevon-gnome")], stage / "third-party/window",
                                     platform=args.target.replace("-musl", "-gnu"))
        files = sorted(f.relative_to(stage).as_posix() for f in stage.rglob("*") if f.is_file())
        sums = "".join(f"{sha(stage / rel)}  {rel}\n" for rel in files)
        (stage / "SHA256SUMS").write_text(sums, "ascii", newline="\n")
        staged = Path(tmp) / "release.tar.gz"
        count = write_tar(stage, top, staged, mtime, executables)
        staged.rename(output)
    checksum = sha(output)
    checksum_file.write_text(f"{checksum}  {output.name}\n", "ascii", newline="\n")
    print(json.dumps({"archive": str(output), "sha256": checksum, "files": count, "dependencies": dependencies,
                      "source_date_epoch": mtime}))


if __name__ == "__main__":
    main()
