"""Package the native desktop preview on its own platform, independently of the CLI release."""
import argparse
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

from build_release import LABELS, elf_linkage, output, run
from package import ROOT, pin, sha, source_epoch, windows_package, write_tar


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

    if label.startswith("macos-"):
        app = stage / "Coevon.app"
        run(["sh", ROOT / "desktop/macos/build.sh", host, app])
        ui = app / "Contents/MacOS/Coevon"
        helper = app / "Contents/Helpers/coevon-host"
        check_binary(ui, label)
        executables = {ui, helper}
    else:
        helper = stage / "libexec/coevon-host"
        helper.parent.mkdir()
        shutil.copyfile(host, helper)
        helper.chmod(0o755)
        shutil.copyfile(ROOT / "desktop/linux/coevon_desktop.py", helper.with_name("coevon_desktop.py"))
        launcher = stage / "coevon-desktop"
        shutil.copyfile(ROOT / "packaging/unix/launch_desktop_linux.sh", launcher)
        executables = {launcher, helper}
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
    files = sorted(p.relative_to(stage).as_posix() for p in stage.rglob("*") if p.is_file())
    (stage / "SHA256SUMS").write_text("".join(f"{sha(stage / f)}  {f}\n" for f in files), "ascii", newline="\n")
    return {p.relative_to(stage).as_posix() for p in executables}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label", choices=sorted(LABELS), required=True)
    parser.add_argument("--host", type=Path, required=True)
    parser.add_argument("--cbm-dir", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    target, machine, _ = LABELS[args.label]
    system = "macos" if sys.platform == "darwin" else sys.platform
    if args.label.split("-")[0] != system or platform.machine().lower() != machine:
        parser.error(f"{args.label} must be packaged on {args.label.split('-')[0]} {machine}")
    if system == "linux":
        os.environ["LC_ALL"] = "C"  # readelf's field names
    host = args.host.resolve(strict=True)
    check_binary(host, args.label)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["workspace"]["package"]["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?", version):
        parser.error("Invalid workspace version")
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
