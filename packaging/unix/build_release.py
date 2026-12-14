"""Compile coevon for one macOS or Linux target, check how it links, sign it on macOS, and package the tarball.

    python3 packaging/unix/build_release.py --release 1.2.0 --target x86_64-unknown-linux-musl --label linux-x86_64 \
        --cbm-dir "$RUNNER_TEMP/cbm" --out dist

Runs on the platform it builds for (CI uses one runner per label), so the result can be tried right away. Linux builds
are static musl binaries: no shared libraries, no dynamic loader. macOS builds target macOS 11, link only system
libraries and get an ad-hoc signature; the code reader is never re-signed, because Coevon checks its exact bytes.
Writes dist/Coevon-<release>-<label>.tar.gz (+ .sha256) and a build record, Coevon-<release>-<label>.build.json.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MACOS_MINIMUM = "11.0"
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


def check_coevon(binary, label):
    _, _, machine = LABELS[label]
    if label.startswith("linux-"):
        found = elf_linkage(binary)
        if machine not in (found["machine"] or ""):
            fail(f"coevon is built for {found['machine']}, not {machine}")
        if found["needed"] or found["interpreter"]:
            fail(f"coevon is not static: needs {found['needed']}, interpreter {found['interpreter']}")
        return found
    found = macho_linkage(binary)
    if found["architectures"] != [machine]:
        fail(f"coevon holds {found['architectures']}, not {machine}")
    foreign = [lib for lib in found["libraries"] if not lib.startswith(("/usr/lib/", "/System/Library/"))]
    if foreign:
        fail(f"coevon links libraries outside the system: {foreign}")
    if found["minimum_macos"] != MACOS_MINIMUM:
        fail(f"coevon needs macOS {found['minimum_macos']}, expected {MACOS_MINIMUM}")
    # An ad-hoc signature is what Apple silicon needs to run it; Intel Macs accept it too.
    run(["codesign", "--force", "--sign", "-", binary])
    run(["codesign", "--verify", "--strict", "--verbose=2", binary])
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
         "--target-dir", target_dir, "-p", "archmap-cli"], env=settings, cwd=source)
    built = target_dir / target / "release" / "coevon"

    args.out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".coevon-build-", dir=args.out) as tmp:
        binary = Path(tmp) / "coevon"
        shutil.copyfile(built, binary)
        binary.chmod(0o755)
        linkage = check_coevon(binary, args.label)
        version = output([binary, "--version"]).strip()
        if version != f"coevon {args.release}":
            fail(f"the built coevon reports {version!r}")
        packaged = subprocess.check_output(
            [sys.executable, HERE / "package.py", "--release", args.release, "--label", args.label, "--target", target,
             "--binary", binary, "--cbm-dir", args.cbm_dir, "--out", args.out, "--source", source],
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
            "code_reader": describe_reader(args.cbm_dir / reader_binary, args.label),
        }
        if target.endswith("-apple-darwin"):
            record["macos_deployment_target"] = MACOS_MINIMUM
    (args.out / f"Coevon-{args.release}-{args.label}.build.json").write_text(json.dumps(record, indent=2) + "\n", "utf8")
    print(packaged.strip())


if __name__ == "__main__":
    main()
