"""Stage an unpublished native Feature Map build from local CLI/host binaries."""
import argparse
from pathlib import Path
import os
import plistlib
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]


def install(bin_dir, output, platform):
    if output.exists() or output.is_symlink():
        raise ValueError("the preview destination already exists; use a new directory")
    if platform not in {"linux", "darwin"}:
        raise ValueError("build the native preview on Linux or macOS")
    for name in ("coevon", "coevon-host"):
        src = bin_dir / name
        if not src.is_file() or not os.access(src, os.X_OK):
            raise ValueError(f"missing executable {name}; build the locked CLI and host first")

    with tempfile.TemporaryDirectory(prefix=".coevon-beginner-", dir=output.parent) as temp:
        stage = Path(temp) / "preview"
        if platform == "darwin":
            contents = stage / "Coevon.app" / "Contents"
            support = contents / "MacOS"
            support.mkdir(parents=True)
            # This is a local build, not a signed or notarized distribution.
            version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))[
                "workspace"
            ]["package"]["version"].split("-", 1)[0]
            with (contents / "Info.plist").open("wb") as out:
                plistlib.dump({
                    "CFBundleDisplayName": "Coevon",
                    "CFBundleExecutable": "coevon-desktop",
                    "CFBundleIdentifier": "org.coevon.desktop",
                    "CFBundleInfoDictionaryVersion": "6.0",
                    "CFBundleName": "Coevon",
                    "CFBundlePackageType": "APPL",
                    "CFBundleShortVersionString": version,
                    "CFBundleVersion": "1",
                    "NSHighResolutionCapable": True,
                }, out)
            src = ROOT / "desktop" / "macos"
            subprocess.run([
                "/usr/bin/swiftc", "-swift-version", "5", "-O",
                str(src / "FeatureMap.swift"), str(src / "CoevonDesktop.swift"),
                "-o", str(support / "coevon-desktop"),
            ], check=True)
        else:
            support = stage / "libexec"
            support.mkdir(parents=True)
            src = ROOT / "desktop" / "beginner-linux"
            for name in ("coevon_desktop.py", "feature_map.py", "first_map.py"):
                shutil.copyfile(src / name, support / name)
            launcher = stage / "coevon-desktop"
            shutil.copyfile(Path(__file__).with_name("beginner_launch_linux.sh"), launcher)
            launcher.chmod(0o755)
        for name in ("coevon", "coevon-host"):
            shutil.copy2(bin_dir / name, support / name)
        for name in ("LICENSE", "NOTICE"):
            shutil.copyfile(ROOT / name, stage / name)
        shutil.copyfile(Path(__file__).with_name("BEGINNER.md"), stage / "PREVIEW.md")
        if output.exists() or output.is_symlink():
            raise ValueError("the preview destination was created while building")
        stage.rename(output)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bin-dir", type=Path, required=True, help="directory of the two native executables")
    p.add_argument("--out", type=Path, required=True, help="new directory in an existing parent")
    args = p.parse_args()
    try:
        install(args.bin_dir.resolve(), args.out.absolute(), sys.platform)
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        p.exit(1, f"Cannot stage Feature Map preview: {exc}\n")


if __name__ == "__main__":
    main()
