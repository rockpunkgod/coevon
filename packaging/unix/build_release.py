"""Compile coevon, its service and its window for one macOS or Linux target, check how it links, sign it on macOS, and package the tarball.

    python3 packaging/unix/build_release.py --release 1.2.0 --target x86_64-unknown-linux-musl --label linux-x86_64 \
        --cbm-dir "$RUNNER_TEMP/cbm" --out dist

Runs on the platform it builds for (CI uses one runner per label), so the result can be tried right away. Linux builds
are static musl binaries: no shared libraries, no dynamic loader. Only the window links the system's GTK 4 and
libadwaita; a computer without them runs everything else. macOS builds target macOS 11 (the window macOS 12), link only
system libraries and get an ad-hoc signature; the code reader is never re-signed, because Coevon checks its exact bytes.
Writes dist/Coevon-<release>-<label>.tar.gz (+ .sha256) and a build record, Coevon-<release>-<label>.build.json.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MACOS_MINIMUM = "11.0"
WINDOW_MACOS_MINIMUM = "12.0"
# label: (Rust target, machine as uname -m reports it on the build runner, machine as the binary tools name it)
LABELS = {
    "linux-x86_64": ("x86_64-unknown-linux-musl", "x86_64", "X86-64"),
    "linux-arm64": ("aarch64-unknown-linux-musl", "aarch64", "AArch64"),
    "macos-arm64": ("aarch64-apple-darwin", "arm64", "arm64"),
    "macos-x86_64": ("x86_64-apple-darwin", "x86_64", "x86_64"),
}


def fail(message):
    raise SystemExit(f"build_release: {message}")


def run(command, **options):
    print("+ " + " ".join(str(part) for part in command), file=sys.stderr, flush=True)
    subprocess.run([str(part) for part in command], check=True, **options)


def output(command):
    result = subprocess.run([str(part) for part in command], capture_output=True, text=True)
    if result.returncode:
        fail(f"{Path(str(command[0])).name} failed: {result.stderr.strip()}")
    return result.stdout


def sha(path):
    digest = hashlib.sha256()
    with open(path, "rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def elf_linkage(binary):
    dynamic = output(["readelf", "-dW", binary])
    programs = output(["readelf", "-lW", binary])
    header = output(["readelf", "-hW", binary])
    machine = re.search(r"Machine:\s+(.+)", header)
    return {
        "machine": machine.group(1).strip() if machine else None,
        "needed": re.findall(r"\(NEEDED\).*\[(.+?)\]", dynamic),
        "interpreter": "INTERP" in programs,
    }


def macho_linkage(binary):
    libraries = [line.strip().split(" (")[0] for line in output(["otool", "-L", binary]).splitlines()[1:] if line.strip()]
    load = output(["otool", "-l", binary])
    minimum = re.search(r"\bminos\s+(\S+)", load) or re.search(r"cmd LC_VERSION_MIN_MACOSX\s.*?\bversion\s+(\S+)", load, re.S)
    return {
        "architectures": output(["lipo", "-archs", binary]).split(),
        "libraries": libraries,
        "minimum_macos": minimum.group(1) if minimum else None,
    }


def check_coevon(binary, label, minimum=MACOS_MINIMUM, sign=True):
    _, _, machine = LABELS[label]
    if label.startswith("linux-"):
        found = elf_linkage(binary)
        if machine not in (found["machine"] or ""):
            fail(f"{binary.name} is built for {found['machine']}, not {machine}")
        if found["needed"] or found["interpreter"]:
            fail(f"{binary.name} is not static: needs {found['needed']}, interpreter {found['interpreter']}")
        return found
    found = macho_linkage(binary)
    if found["architectures"] != [machine]:
        fail(f"{binary.name} holds {found['architectures']}, not {machine}")
    foreign = [lib for lib in found["libraries"] if not lib.startswith(("/usr/lib/", "/System/Library/"))]
    if foreign:
        fail(f"{binary.name} links libraries outside the system: {foreign}")
    if found["minimum_macos"] != minimum:
        fail(f"{binary.name} needs macOS {found['minimum_macos']}, expected {minimum}")
    if not sign:
        return found
    # An ad-hoc signature is what Apple silicon needs to run it; Intel Macs accept it too.
    run(["codesign", "--force", "--sign", "-", binary])
    run(["codesign", "--verify", "--strict", "--verbose=2", binary])
    found["signature"] = "ad-hoc"
    return found


def check_linux_window(binary, label):
    found = elf_linkage(binary)
    if LABELS[label][2] not in (found["machine"] or ""):
        fail(f"the window is built for {found['machine']}")
    if not {"libgtk-4.so.1", "libadwaita-1.so.0"} <= set(found["needed"]):
        fail(f"the window links {found['needed']}")
    symbols = output(["readelf", "-VW", binary])
    found["glibc"] = max((tuple(map(int, v.split("."))) for v in re.findall(r"GLIBC_(\d+\.\d+)", symbols)), default=None)
    return found


def make_app(built, app, release, label, source):
    """Coevon.app around the compiled window and the words it says, signed ad hoc: Apple silicon needs a signature, and there is no Apple account."""
    contents = app / "Contents"
    (contents / "MacOS").mkdir(parents=True)
    (contents / "Resources").mkdir()
    binary = contents / "MacOS" / "coevon-desktop"
    shutil.copyfile(built, binary)
    binary.chmod(0o755)
    shutil.copyfile(HERE / "desktop/Coevon.icns", contents / "Resources" / "Coevon.icns")
    # The window reads its words and the sample as it runs.
    for folder, kind, name in (("assets/i18n", "*.ftl", "i18n"), ("desktop/core/sample", "*.json", "sample")):
        (contents / "Resources" / name).mkdir()
        for file in sorted((source / folder).glob(kind)):
            shutil.copyfile(file, contents / "Resources" / name / file.name)
    for language in ("ar", "en", "es", "fr", "ru", "zh-Hans"):
        (contents / "Resources" / f"{language}.lproj").mkdir()
        # The system's own panels follow the languages a program says it has.
        (contents / "Resources" / f"{language}.lproj" / "InfoPlist.strings").write_text("", "utf8")
    info = {
        "CFBundlePackageType": "APPL",
        "CFBundleIdentifier": "io.github.rockpunkgod.Coevon",
        "CFBundleName": "Coevon",
        "CFBundleDisplayName": "Coevon",
        "CFBundleExecutable": "coevon-desktop",
        "CFBundleIconFile": "Coevon",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleDevelopmentRegion": "en",
        # The Finder takes numbers only; the full version is in the window.
        "CFBundleShortVersionString": re.match(r"[0-9.]+", release).group(0),
        "CFBundleVersion": re.match(r"[0-9.]+", release).group(0),
        "LSMinimumSystemVersion": WINDOW_MACOS_MINIMUM,
        "LSApplicationCategoryType": "public.app-category.developer-tools",
        "NSHighResolutionCapable": True,
        "NSPrincipalClass": "NSApplication",
        "CFBundleDocumentTypes": [{
            "CFBundleTypeName": "Project folder or map",
            "CFBundleTypeRole": "Editor",
            "LSHandlerRank": "None",
            "LSItemContentTypes": ["public.folder", "public.json"],
        }],
    }
    with open(contents / "Info.plist", "wb") as stream:
        plistlib.dump(info, stream)
    found = check_coevon(binary, label, WINDOW_MACOS_MINIMUM, sign=False)
    run(["codesign", "--force", "--sign", "-", "--identifier", info["CFBundleIdentifier"], app])
    run(["codesign", "--verify", "--strict", "--deep", "--verbose=2", app])
    found["signature"] = "ad-hoc"
    return found


def describe_reader(binary, label):
    """Recorded, never changed: the reader ships exactly as its publisher built it."""
    record = {"sha256": sha(binary)}
    if label.startswith("linux-"):
        record["linkage"] = elf_linkage(binary)
    else:
        record["linkage"] = macho_linkage(binary)
        verify = subprocess.run(["codesign", "--verify", "--strict", str(binary)], capture_output=True, text=True)
        record["codesign_verify"] = {"exit": verify.returncode, "output": (verify.stdout + verify.stderr).strip()}
    return record


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--release", required=True)
    p.add_argument("--target", required=True)
    p.add_argument("--label", required=True, choices=sorted(LABELS))
    p.add_argument("--cbm-dir", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--source", type=Path, default=ROOT)
    p.add_argument("--target-dir", type=Path, help="cargo's target folder (default: the source's own)")
    args = p.parse_args()
    target, host_machine, _ = LABELS[args.label]
    if args.target != target:
        p.error(f"{args.label} is built with --target {target}")
    host_os = "macos" if sys.platform == "darwin" else "linux" if sys.platform.startswith("linux") else sys.platform
    machine = platform.machine().lower()
    if f"{host_os}-{machine}" != f"{args.label.split('-')[0]}-{host_machine}":
        p.error(f"build {args.label} on a {args.label.split('-')[0]} {host_machine} computer, not {host_os} {machine}")
    source = args.source.resolve()
    target_dir = (args.target_dir or source / "target").resolve()

    settings = os.environ.copy()
    settings["COEVON_RELEASE"] = args.release
    if "SOURCE_DATE_EPOCH" not in settings:
        settings["SOURCE_DATE_EPOCH"] = output(["git", "-C", source, "log", "-1", "--format=%ct"]).strip()
    if target.endswith("-linux-musl"):
        # C code in the dependencies (SQLite, tree-sitter) must be built against musl too.
        settings.setdefault("CC_" + target.replace("-", "_"), "musl-gcc")
    else:
        settings["MACOSX_DEPLOYMENT_TARGET"] = MACOS_MINIMUM
    manifest = source / "Cargo.toml"
    run(["cargo", "fetch", "--locked", "--manifest-path", manifest], env=settings, cwd=source)
    run(["cargo", "build", "--locked", "--offline", "--release", "--manifest-path", manifest, "--target", target,
         "--target-dir", target_dir, "-p", "archmap-cli", "-p", "archmap-host"], env=settings, cwd=source)
    built = target_dir / target / "release"
    mac = target.endswith("-apple-darwin")
    if mac:
        # Package.swift names the oldest macOS the window runs on.
        window_settings = {k: v for k, v in settings.items() if k != "MACOSX_DEPLOYMENT_TARGET"}
        swift = ["swift", "build", "--configuration", "release", "--product", "coevon-desktop", "--package-path", source / "desktop/mac",
                 "--scratch-path", target_dir / "window"]
        run(swift, env=window_settings, cwd=source)
        window_built = target_dir / "window" / "release" / "coevon-desktop"
    else:
        window_target = target.replace("-musl", "-gnu")
        window_manifest = source / "desktop/gnome/Cargo.toml"
        run(["cargo", "fetch", "--locked", "--manifest-path", window_manifest], env=settings, cwd=source)
        run(["cargo", "build", "--locked", "--offline", "--release", "--manifest-path", window_manifest, "--target", window_target,
             "--target-dir", target_dir / "window"], env=settings, cwd=source)
        window_built = target_dir / "window" / window_target / "release" / "coevon-desktop"

    args.out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".coevon-build-", dir=args.out) as tmp:
        binary = Path(tmp) / "coevon"
        host = Path(tmp) / "coevon-host"
        for name in (binary, host):
            shutil.copyfile(built / name.name, name)
            name.chmod(0o755)
        linkage = check_coevon(binary, args.label)
        host_linkage = check_coevon(host, args.label)
        if mac:
            window = Path(tmp) / "Coevon.app"
            window_linkage = make_app(window_built, window, args.release, args.label, source)
        else:
            window = window_built
            window_linkage = check_linux_window(window, args.label)
        version = output([binary, "--version"]).strip()
        if version != f"coevon {args.release}":
            fail(f"the built coevon reports {version!r}")
        packaged = subprocess.check_output(
            [sys.executable, HERE / "package.py", "--release", args.release, "--label", args.label, "--target", target,
             "--binary", binary, "--host", host, "--window", window, "--cbm-dir", args.cbm_dir, "--out", args.out, "--source", source],
            env=settings, cwd=source, text=True)
        bundle = json.loads(packaged)
        reader = json.loads((ROOT / "packaging/cbm-0.9.0.json").read_text("utf8"))
        reader_binary = next(e["binary"] for e in reader["platforms"].values() if e["coevon"] == args.label)
        record = {
            "package": bundle,
            "label": args.label,
            "target": target,
            "rustc": output(["rustc", "-Vv"]).strip(),
            "cargo": output(["cargo", "--version"]).strip(),
            "cargo_lock_sha256": sha(source / "Cargo.lock"),
            "source_date_epoch": int(settings["SOURCE_DATE_EPOCH"]),
            "coevon": {"sha256": sha(binary), "linkage": linkage},
            "service": {"sha256": sha(host), "linkage": host_linkage},
            "window": {"linkage": window_linkage},
            "code_reader": describe_reader(args.cbm_dir / reader_binary, args.label),
        }
        if target.endswith("-apple-darwin"):
            record["macos_deployment_target"] = MACOS_MINIMUM
            record["swift"] = output(["swift", "--version"]).strip()
    (args.out / f"Coevon-{args.release}-{args.label}.build.json").write_text(json.dumps(record, indent=2) + "\n", "utf8")
    print(packaged.strip())


if __name__ == "__main__":
    main()
