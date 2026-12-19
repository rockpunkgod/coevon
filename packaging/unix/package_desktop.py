"""Package the native desktop preview on its own platform, independently of the CLI release."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import plistlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from xml.parsers.expat import ExpatError

from build_release import LABELS, elf_linkage, output, run
from package import ROOT, pin, sha, source_epoch, windows_package, write_tar


MAX_ARCHIVE = 256 << 20
MAX_PAYLOAD = 512 << 20
MAX_MEMBERS = 4096
LICENSE_TEXT = re.compile(r"third-party/texts/([0-9a-f]{64})\.txt")
RELATIVE_NAME = re.compile(r"[A-Za-z0-9._-]+(?:/[A-Za-z0-9._-]+)*")


class PreviewError(ValueError):
    """A supplied archive does not match the generated preview format."""


def preview_version():
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["workspace"]["package"]["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?", version):
        raise PreviewError("Invalid workspace version")
    return version


def desktop_layout(label):
    if label.startswith("macos-"):
        return ("Coevon.app/Contents/MacOS/Coevon", "Coevon.app/Contents/Helpers/coevon-host",
                "Coevon.app/Contents/Info.plist")
    return ("coevon-desktop", "libexec/coevon-host", "libexec/coevon_desktop.py")


def manifest_bytes(digests):
    return "".join(f"{digest}  {rel}\n" for rel, digest in sorted(digests.items())).encode("ascii")


def check_header(header, label):
    if label.startswith("macos-"):
        cpu = 0x0100000C if label.endswith("arm64") else 0x01000007
        valid = len(header) >= 32 and header[:4] == b"\xcf\xfa\xed\xfe" and int.from_bytes(header[4:8], "little") == cpu
    else:
        cpu = 183 if label.endswith("arm64") else 62
        valid = len(header) >= 64 and header[:6] == b"\x7fELF\x02\x01" and int.from_bytes(header[18:20], "little") == cpu
    if not valid:
        raise PreviewError("A native entry point has the wrong platform or CPU header")


def verify_preview(archive, label):
    """Validate only bytes and layout, without extraction, signing, or launching anything."""
    version = preview_version()
    top = f"Coevon-DesktopPreview-{version}-{label}"
    if archive.name != f"{top}.tar.gz":
        raise PreviewError("Archive name does not match the workspace version and selected label")
    sidecar = archive.with_suffix(".gz.sha256")
    if any(path.is_symlink() or not path.is_file() for path in (archive, sidecar)):
        raise PreviewError("Expected a regular preview tarball with its matching .sha256 beside it")
    ui, host, metadata = desktop_layout(label)
    table, reader = pin(label, LABELS[label][0])
    reader_dir = PurePosixPath(host).parent / table["folder"]
    reader_path = (reader_dir / reader["binary"]).as_posix()
    executables = {ui, host, reader_path}
    native_headers = {ui, host} if label.startswith("macos-") else {host}
    required = {ui, host, metadata, reader_path, "LICENSE", "NOTICE", "DESKTOP-PREVIEW.md",
                "third-party/dependencies.json", *((reader_dir / n).as_posix() for n in table["notices"])}
    manifest = plist = None
    count = size = position = 0
    folders, files, seen = set(), {}, set()

    def exact(stream, length):
        chunk = stream.read(length)
        if len(chunk) != length:
            raise PreviewError("Incomplete preview tarball")
        return chunk

    with archive.open("rb") as source:
        if not 0 < os.fstat(source.fileno()).st_size <= MAX_ARCHIVE:
            raise PreviewError("Compressed preview exceeds the supported size")
        archive_digest = hashlib.file_digest(source, "sha256").hexdigest()
        expected = manifest_bytes({archive.name: archive_digest})
        with sidecar.open("rb") as checksum:
            if checksum.read(len(expected) + 1) != expected:
                raise PreviewError("Archive does not match its .sha256")
        source.seek(0)
        # The writer emits USTAR regular files/directories only; parse one bounded
        # header at a time instead of implicitly expanding links or extensions.
        with gzip.GzipFile(fileobj=source, mode="rb") as tar:
            while True:
                block = exact(tar, tarfile.BLOCKSIZE)
                position += len(block)
                if not any(block):
                    zeros = tarfile.BLOCKSIZE + (-(position + tarfile.BLOCKSIZE) % tarfile.RECORDSIZE)
                    if tar.read(zeros + 1) != bytes(zeros):
                        raise PreviewError("Invalid tar end padding or trailing payload")
                    break
                count += 1
                if count > MAX_MEMBERS or block[257:265] != tarfile.POSIX_MAGIC:
                    raise PreviewError("Expected a bounded USTAR desktop preview")
                member = tarfile.TarInfo.frombuf(block, "ascii", "strict")
                if member.name == top:
                    rel = ""
                elif member.name.startswith(top + "/"):
                    rel = member.name[len(top) + 1:]
                    if not RELATIVE_NAME.fullmatch(rel) or any(p in {".", ".."} for p in rel.split("/")):
                        raise PreviewError("Non-canonical preview archive member")
                else:
                    raise PreviewError("Expected one matching preview root")
                if rel.casefold() in seen:
                    raise PreviewError("Duplicate or case-colliding preview member")
                seen.add(rel.casefold())
                if member.type == tarfile.DIRTYPE and member.size == 0 and member.mode == 0o755:
                    folders.add(rel)
                    continue
                license_name = LICENSE_TEXT.fullmatch(rel)
                if member.type != tarfile.REGTYPE or not (rel in required or rel == "SHA256SUMS" or license_name):
                    raise PreviewError("Unexpected preview payload member or file type")
                if member.mode != (0o755 if rel in executables else 0o644) or member.size <= 0:
                    raise PreviewError("Wrong preview file permissions or empty payload member")
                size += member.size
                if size > MAX_PAYLOAD:
                    raise PreviewError("Uncompressed preview exceeds the supported size")
                if rel == "SHA256SUMS" or (rel == metadata and label.startswith("macos-")):
                    if member.size > 1 << 20:
                        raise PreviewError("Oversized preview metadata")
                    body = exact(tar, member.size)
                    if rel == "SHA256SUMS":
                        manifest = body
                    else:
                        plist = plistlib.loads(body)
                        files[rel] = hashlib.sha256(body).hexdigest()
                else:
                    digest = hashlib.sha256()
                    left = member.size
                    if rel in native_headers:
                        header = exact(tar, min(64, left))
                        check_header(header, label)
                        digest.update(header)
                        left -= len(header)
                    while left:
                        chunk = exact(tar, min(left, 1 << 20))
                        digest.update(chunk)
                        left -= len(chunk)
                    files[rel] = digest.hexdigest()
                    if license_name is not None and files[rel] != license_name[1]:
                        raise PreviewError("Bundled license text does not match its filename")
                padding = (-member.size) % tarfile.BLOCKSIZE
                if exact(tar, padding) != bytes(padding):
                    raise PreviewError("Invalid USTAR file padding")
                position += member.size + padding

    if not required <= files.keys() or not any(LICENSE_TEXT.fullmatch(rel) for rel in files):
        raise PreviewError("Missing required preview entry point, sidecar or notices")
    expected_folders = {"", *(parent.as_posix() for rel in files for parent in PurePosixPath(rel).parents
                              if parent != PurePosixPath("."))}
    if folders != expected_folders:
        raise PreviewError("Missing or unexpected preview directory entry")
    if manifest != manifest_bytes(files):
        raise PreviewError("SHA256SUMS does not match exactly the archived files")
    if files[reader_path] != reader["binary_sha256"]:
        raise PreviewError("Packaged code reader is not the selected label's pinned reader")
    if label.startswith("macos-"):
        if not isinstance(plist, dict) or any(plist.get(k) != v for k, v in {
            "CFBundlePackageType": "APPL", "CFBundleExecutable": "Coevon",
            "CFBundleIdentifier": "io.github.rockpunkgod.Coevon",
        }.items()):
            raise PreviewError("AppKit bundle metadata does not name the packaged app entry point")
    elif files[ui] != sha(ROOT / "packaging/unix/launch_desktop_linux.sh") or \
            files[metadata] != sha(ROOT / "desktop/linux/coevon_desktop.py"):
        raise PreviewError("GTK entry point or client differs from this checkout")
    return {"archive": archive.name, "sha256": archive_digest, "label": label, "files": len(files),
            "entry_point": ui, "host": host, "reader": reader_path, "archive_structure_verified": True,
            "gui_launched": False, "provider_execution_verified": False}


def check_binary(path, label):
    _, machine, elf_machine = LABELS[label]
    if not path.is_file() or not os.access(path, os.X_OK):
        raise SystemExit(f"Missing executable: {path}")
    if label.startswith("linux-"):
        elf = elf_linkage(path)
        if elf_machine not in (elf["machine"] or "") or elf["needed"] or elf["interpreter"]:
            raise SystemExit(f"Expected a static {elf_machine} host, found {elf}")
    elif output(["lipo", "-archs", path]).split() != [machine]:
        raise SystemExit(f"Expected a native {machine} binary: {path}")


def stage_desktop(stage, host, cbm_dir, label, target):
    table, reader = pin(label, target)
    cbm = cbm_dir / reader["binary"]
    if sha(cbm) != reader["binary_sha256"]:
        raise SystemExit(f"Expected the pinned CBM {table['version']} for {label}: {cbm}")

    ui_file, host_file, support = desktop_layout(label)
    ui, helper = stage / ui_file, stage / host_file
    if label.startswith("macos-"):
        app = ui.parents[2]
        run(["sh", ROOT / "desktop/macos/build.sh", host, app])
        check_binary(ui, label)
        executables = {ui, helper}
    else:
        helper.parent.mkdir()
        shutil.copyfile(host, helper)
        helper.chmod(0o755)
        shutil.copyfile(ROOT / "desktop/linux/coevon_desktop.py", stage / support)
        shutil.copyfile(ROOT / "packaging/unix/launch_desktop_linux.sh", ui)
        executables = {ui, helper}
    check_binary(helper, label)
    if sha(helper) != sha(host):
        raise SystemExit("The packaged host differs from the built host")
    tools = helper.parent / table["folder"]
    tools.mkdir(parents=True)
    for name in [reader["binary"], *table["notices"]]:
        shutil.copyfile(cbm_dir / name, tools / name)
    executables.add(tools / reader["binary"])

    for name in ("LICENSE", "NOTICE"):
        shutil.copyfile(ROOT / name, stage / name)
    shutil.copyfile(ROOT / "packaging/unix/DESKTOP-PREVIEW.md", stage / "DESKTOP-PREVIEW.md")
    windows_package().licenses([(ROOT / "Cargo.toml", "archmap-host")], stage / "third-party", platform=target)
    digests = {p.relative_to(stage).as_posix(): sha(p) for p in stage.rglob("*") if p.is_file()}
    (stage / "SHA256SUMS").write_bytes(manifest_bytes(digests))
    return {p.relative_to(stage).as_posix() for p in executables}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label", choices=sorted(LABELS), required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--host", type=Path)
    mode.add_argument("--verify", type=Path, metavar="ARCHIVE",
                      help="read an existing preview and its .sha256 without extracting or launching it")
    parser.add_argument("--cbm-dir", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if args.verify is not None:
        if args.cbm_dir is not None or args.out is not None:
            parser.error("--verify does not accept --cbm-dir or --out")
        try:
            print(json.dumps(verify_preview(args.verify, args.label), sort_keys=True))
        except PreviewError as exc:
            parser.error(str(exc))
        except (OSError, EOFError, UnicodeError, tarfile.TarError, plistlib.InvalidFileException, ExpatError):
            parser.error("Invalid or unreadable preview archive metadata")
        return
    if args.cbm_dir is None or args.out is None:
        parser.error("packaging with --host requires --cbm-dir and --out")
    target, machine, _ = LABELS[args.label]
    system = "macos" if sys.platform == "darwin" else sys.platform
    if args.label.split("-")[0] != system or platform.machine().lower() != machine:
        parser.error(f"{args.label} must be packaged on {args.label.split('-')[0]} {machine}")
    if system == "linux":
        os.environ["LC_ALL"] = "C"  # readelf's field names
    host = args.host.resolve(strict=True)
    check_binary(host, args.label)
    try:
        version = preview_version()
    except PreviewError as exc:
        parser.error(str(exc))
    top = f"Coevon-DesktopPreview-{version}-{args.label}"
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    archive = out / f"{top}.tar.gz"
    sidecar = archive.with_suffix(".gz.sha256")
    for existing in (archive, sidecar):
        if os.path.lexists(existing):
            parser.error(f"Refusing to overwrite {existing}")

    with tempfile.TemporaryDirectory(prefix=".coevon-desktop-", dir=out) as tmp:
        stage = Path(tmp) / top
        stage.mkdir()
        executables = stage_desktop(stage, host, args.cbm_dir.resolve(), args.label, target)
        staged = stage.parent / archive.name
        write_tar(stage, top, staged, source_epoch(ROOT), executables)
        checksum = sha(staged)
        staged_sum = stage.parent / sidecar.name
        staged_sum.write_text(f"{checksum}  {archive.name}\n", "ascii", newline="\n")
        # Same-filesystem links publish complete files and never overwrite concurrent output.
        os.link(staged, archive)
        try:
            os.link(staged_sum, sidecar)
        except OSError:
            if archive.samefile(staged):
                archive.unlink()
            raise
    print(archive)


if __name__ == "__main__":
    main()
