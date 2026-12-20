"""Workspace version for the local native preview; no model, host or network calls."""
from pathlib import Path
import re


def macos_short_version(version):
    # CFBundleShortVersionString accepts only three decimal components.
    match = re.fullmatch(r"([0-9]+\.[0-9]+\.[0-9]+)(?:-[0-9A-Za-z.-]+)?", version) if isinstance(version, str) else None
    if not match:
        raise ValueError("Invalid workspace version")
    return match.group(1)


def workspace_version(root):
    try:
        import tomllib
    except ModuleNotFoundError:
        # Some Xcode CLTs ship Python < 3.11. Use the same Cargo that builds the
        # matching host, without building it, resolving dependencies, or networking.
        import json
        import subprocess
        data = json.loads(subprocess.check_output([
            "cargo", "metadata", "--format-version=1", "--no-deps", "--offline", "--locked",
            "--manifest-path", str(root / "Cargo.toml"),
        ], cwd=root))
        host = root / "crates/archmap-host/Cargo.toml"
        version, = [p["version"] for p in data["packages"] if Path(p["manifest_path"]).resolve() == host]
    else:
        with (root / "Cargo.toml").open("rb") as manifest:
            version = tomllib.load(manifest)["workspace"]["package"]["version"]
    macos_short_version(version)  # Validate before the value enters a filename or plist.
    return version


if __name__ == "__main__":
    print(macos_short_version(workspace_version(Path(__file__).resolve().parents[2])))
