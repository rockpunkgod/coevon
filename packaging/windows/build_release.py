"""Compile the Rust programs from one lockfile, publish the native window, and package the offline ZIP."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--cbm-dir", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--release", required=True)
    parser.add_argument("--llvm-readobj", type=Path, default=shutil.which("llvm-readobj"))
    args = parser.parse_args()
    if not args.llvm_readobj or not Path(args.llvm_readobj).is_file():
        parser.error("Supply llvm-readobj from the build toolchain for the Windows PE import check")
    target = "x86_64-pc-windows-msvc"
    settings = os.environ.copy()
    settings["COEVON_RELEASE"] = args.release
    # Cargo separates host build tools/proc-macros when the explicit target is set.
    flags = settings.pop("CARGO_ENCODED_RUSTFLAGS", "").split("\x1f")
    if flags != [""]:
        flags.extend(["-C", "target-feature=+crt-static"])
        settings["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    else:
        key = "RUSTFLAGS" if "RUSTFLAGS" in settings else "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"
        settings[key] = (settings.get(key, "") + " -C target-feature=+crt-static").strip()
    root = args.source.resolve()
    target_dir = args.target_dir.resolve()
    command = ["cargo", "build", "--manifest-path", str(root/"Cargo.toml"), "--locked",
               "--offline", "--release", "--target", target, "--target-dir", str(target_dir)]
    for package in ("archmap-cli", "archmap-host", "archmap-install"):
        command.extend(["-p", package])
    subprocess.run(command, env=settings, cwd=root, check=True)
    release_dir = target_dir/target/"release"
    inputs = [release_dir/n for n in ("coevon.exe", "coevon-host.exe", "coevon-install.exe")]
    # The window needs no .NET on the user's computer. An empty source keeps the restore on packages already here.
    desktop_dir = target_dir/"native-window"/"publish"
    if desktop_dir.parent.exists():
        shutil.rmtree(desktop_dir.parent)
    empty = desktop_dir.parent/"empty"
    empty.mkdir(parents=True)
    work = str(desktop_dir.parent/"work") + os.sep
    subprocess.run(["dotnet", "publish", str(root/"win"/"ArchMap.csproj"), "-c", "Release", "-r", "win-x64",
                    "--self-contained", "true", f"-p:ArchMapBuildRoot={work}", f"-p:RestoreSources={empty}",
                    "-p:ContinuousIntegrationBuild=true", f"-p:Version={args.release}", "-o", str(desktop_dir)],
                   cwd=root, env={**settings, "DOTNET_CLI_TELEMETRY_OPTOUT": "1"}, check=True, stdout=sys.stderr)
    system_imports = {}
    for binary in [*inputs, desktop_dir/"coevon-desktop.exe", args.cbm_dir/"codebase-memory-mcp.exe"]:
        result = subprocess.check_output([args.llvm_readobj, "--coff-imports", binary], text=True)
        deps = sorted(set(re.findall(r"(?m)^\s*Name:\s*(\S+\.dll)\s*$", result, re.IGNORECASE)), key=str.lower)
        if not deps:
            raise ValueError(f"Cannot verify PE imports of {binary.name}")
        blockers = [name for name in deps if re.match(r"(?:python|coreclr|mscoree|hostfxr|hostpolicy|msvcp|vcruntime|concrt)", name, re.I)]
        if blockers:
            raise ValueError(f"{binary.name} requires an unbundled runtime: {blockers}")
        system_imports[binary.name] = deps
    package_script = Path(__file__).with_name("package.py")
    args.out.mkdir(parents=True, exist_ok=True)
    output = subprocess.check_output([sys.executable,package_script,"--source",root,
        "--cli",inputs[0],"--host",inputs[1],"--manager",inputs[2],"--desktop-dir",desktop_dir,"--cbm-dir",args.cbm_dir,
        "--out",args.out,"--release",args.release], cwd=root, env=settings, text=True)
    bundle = json.loads(output)
    evidence = {"bundle":bundle, "target":target, "rustc":subprocess.check_output(["rustc","-Vv"],text=True).strip(),
                "cargo":subprocess.check_output(["cargo","--version"],text=True).strip(),
                "cargo_lock_sha256":hashlib.sha256((root/"Cargo.lock").read_bytes()).hexdigest(),
                "dotnet_sdk":subprocess.check_output(["dotnet","--version"],text=True).strip(),
                "window_runtime":json.loads((desktop_dir/"coevon-desktop.runtimeconfig.json").read_text("utf8"))["runtimeOptions"]["includedFrameworks"],
                "static_crt":True,"pe_imports":system_imports}
    report = Path(bundle["archive"]).with_suffix(".build.json")
    report.write_text(json.dumps(evidence,indent=2)+"\n","utf8")
    print(output.strip())


if __name__ == "__main__":
    main()

