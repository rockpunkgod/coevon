"""Smoke-test the staged host and (on macOS) the staged AppKit window."""
import argparse
from contextlib import contextmanager
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def fixture_environment(root):
    env = {
        "PATH": "/usr/bin:/bin",
        "LC_ALL": "en_US.UTF-8" if sys.platform == "darwin" else "C.UTF-8",
        "GIT_ATTR_NOSYSTEM": "1",
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_OPTIONAL_LOCKS": "0",
        "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_TERMINAL_PROMPT": "0",
        "ARCHMAP_LANGUAGE": "en",
    }
    for key, name in (
        ("HOME", "home"), ("TMPDIR", "tmp"), ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"),
        ("ARCHMAP_DATA_DIR", "coevon-data"), ("ARCHMAP_LEGACY_DATA_DIR", "legacy"),
        ("ARCHMAP_ACTIVITY_ROOT", "activity"), ("ARCHMAP_TASK_ROOT", "tasks"),
    ):
        path = root / name
        path.mkdir()
        env[key] = str(path)
    env["ARCHMAP_DESKTOP_STATE"] = str(root / "workspace.json")
    return env


def run(program, args, work, env, timeout):
    result = subprocess.run([str(program), *args], cwd=work, env=env,
                            input="", capture_output=True, text=True,
                            encoding="utf-8", timeout=timeout)
    if result.returncode != 0:
        # This scratch-only fixture has no user data. Keep diagnostics bounded.
        raise ValueError(f"{program.name} exited {result.returncode}: {result.stderr[-1200:].strip()}")
    return result.stdout


@contextmanager
def unchanged_fixture(repo, map_path, env):
    # Use the same project, Git and file-byte receipt as the portable smoke.
    source = Path(__file__).resolve().parents[2] / "tests" / "feature_map_smoke.py"
    spec = importlib.util.spec_from_file_location("coevon_feature_map_fixture", source)
    if spec is None or spec.loader is None:
        raise ValueError("cannot load the fixture snapshot helper")
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    before = helper.snapshot(repo, map_path, env)
    try:
        yield
    finally:
        if helper.snapshot(repo, map_path, env) != before:
            raise ValueError("opening the packaged AppKit UI changed the fixture")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--preview", type=Path, required=True)
    p.add_argument("--appkit-fixture", type=Path, help="a fixture created by feature_map_smoke.py")
    args = p.parse_args()
    try:
        if sys.platform not in {"darwin", "linux"}:
            raise ValueError("this smoke is for Linux or macOS")
        preview = args.preview.resolve(strict=True)
        sidecars = (preview / "Coevon.app" / "Contents" / "MacOS"
                    if sys.platform == "darwin" else preview / "libexec")
        with tempfile.TemporaryDirectory(prefix="Coevon beginner smoke ") as tmp:
            work = Path(tmp).resolve()
            env = fixture_environment(work)
            if args.appkit_fixture is None:
                # Close stdin without sending any commands. The preflight verifies startup,
                # protocol version and exit, not a provider or a security boundary.
                output = run(sidecars / "coevon-host", [], work, env, 15)
                ready = json.loads(output.splitlines()[0]) if output else None
                if not isinstance(ready, dict) or ready.get("event") != "ready" or (
                    type(ready.get("protocol")) is not int or ready["protocol"] != 1
                ):
                    raise ValueError("the packaged host did not announce protocol 1")
                print("beginner-host: ready(protocol 1), no request")
            else:
                if sys.platform != "darwin":
                    raise ValueError("AppKit smoke requires macOS")
                fixture = args.appkit_fixture.resolve(strict=True)
                repo, map_path = fixture / "shop project", fixture / "shop map.json"
                desktop = sidecars / "coevon-desktop"
                with unchanged_fixture(repo, map_path, env):
                    run(desktop, ["--feature-map-self-test"], work, env, 15)
                    output = run(desktop, [
                        "--repo", str(repo), "--map", str(map_path), "--feature-map-smoke",
                    ], work, env, 55)
                lines = output.splitlines()
                if "feature-map-appkit-smoke: ok" not in lines:
                    raise ValueError("AppKit did not confirm the expected native interactions")
                review_projection = "feature-map-appkit-smoke: review presentation ok (synthetic)"
                if review_projection not in lines:
                    raise ValueError("AppKit did not confirm the synthetic review projection")
                print("feature-map-appkit-smoke: ok")
                print(review_projection)
    except (OSError, RuntimeError, ValueError, subprocess.TimeoutExpired) as exc:
        p.exit(1, f"Feature Map smoke failed: {exc}\n")


if __name__ == "__main__":
    main()
