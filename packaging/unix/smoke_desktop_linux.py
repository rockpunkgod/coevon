"""Check the unpacked Linux launcher's visible X11 window and bound fixture repository."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    args = parser.parse_args()
    launcher = args.package.resolve(strict=True) / "coevon-desktop"
    with tempfile.TemporaryDirectory(prefix="coevon-launcher-") as temp:
        base = Path(temp).resolve()
        repo = base / "Preview 项目"
        repo.mkdir()
        data = base / "state"
        home = base / "home"
        home.mkdir()
        env = os.environ.copy()
        for key in ("COEVON_HOME", "COEVON_CBM", "ARCHMAP_CBM", "CODEX_HOME", "CLAUDE_CONFIG_DIR"):
            env.pop(key, None)
        env.update(
            HOME=str(home), XDG_CONFIG_HOME=str(home / "config"), XDG_CACHE_HOME=str(home / "cache"),
            XDG_DATA_HOME=str(home / "data"), XDG_STATE_HOME=str(home / "state"),
            GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull, LC_ALL="C.UTF-8",
            ARCHMAP_DESKTOP_STATE=str(data / "workspace.json"),
            ARCHMAP_TASK_ROOT=str(data / "tasks"), ARCHMAP_DATA_DIR=str(data / "data"),
            ARCHMAP_ACTIVITY_ROOT=str(data / "activity"), ARCHMAP_LEGACY_DATA_DIR=str(data / "legacy"),
        )

        def git(*cmd):
            return subprocess.check_output(["git", "-C", repo, *cmd], env=env, text=True).strip()

        git("init", "-qb", "main")
        map_file = repo / "map.json"
        map_file.write_text(json.dumps({
            "schema": 2, "project": "Packaged Coevon",
            "stages": [{"id": "A", "name": "Entry", "nodes": [{
                "id": "A1", "title": "Main", "what": "Entry point", "code": ["main.c"],
            }]}],
        }), "utf8")
        (repo / "main.c").write_text("int main(void) { return 0; }\n", "utf8")
        git("add", "--", "main.c", "map.json")
        git("-c", "user.name=Preview", "-c", "user.email=preview@coevon.invalid", "commit", "-qm", "Fixture")
        before = git("rev-parse", "HEAD")
        expected = {"map": str(map_file), "repo": str(repo)}
        recent = data / "workspace.json.recent.json"
        log_path = base / "launch.log"
        with log_path.open("wb") as log:
            app = subprocess.Popen([launcher, "--map", map_file, "--repo", repo], cwd=base, env=env,
                                   stdin=subprocess.DEVNULL, stdout=log, stderr=log)
            try:
                deadline = time.monotonic() + 20
                while app.poll() is None and time.monotonic() < deadline:
                    if recent.is_file() and json.loads(recent.read_text("utf8")) == [expected]:
                        window = subprocess.run(["xwininfo", "-name", "Coevon"], env=env,
                                                capture_output=True, text=True, timeout=3, check=False)
                        if window.returncode == 0 and "Map State: IsViewable" in window.stdout:
                            break
                    time.sleep(0.2)
                else:
                    raise RuntimeError(f"Packaged Coevon did not show the fixture window:\n{log_path.read_text(errors='replace')}")
            finally:
                if app.poll() is None:
                    app.terminate()
                    try:
                        app.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        app.kill()
                        app.wait()
        if git("rev-parse", "HEAD") != before or git("status", "--porcelain", "--ignored"):
            raise RuntimeError("Opening the packaged desktop changed the fixture repository")
    print("Packaged Linux launcher: mapped native window, bound project with a non-ASCII path, unchanged Git state")


if __name__ == "__main__":
    main()
