"""Read-only oracle for the packaged AppKit acceptance test. Only setup creates fixtures."""
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import plistlib
import sqlite3
import subprocess
import sys
import time


def git(path, *args):
    return subprocess.check_output(
        ["git", "-C", str(path), *args], timeout=15,
        env={**os.environ, "GIT_OPTIONAL_LOCKS": "0", "GIT_CONFIG_NOSYSTEM": "1",
             "GIT_CONFIG_GLOBAL": os.devnull},
    )


def digest(data):
    return hashlib.sha256(data).hexdigest()


def checkout(path):
    """Fingerprint the actual checked-out bytes, staged/unstaged changes and ref."""
    raw = git(path, "ls-files", "--cached", "--others", "--exclude-standard", "-z")
    files = {}
    for entry in raw.split(b"\0"):
        if entry:
            name = os.fsdecode(entry)
            p = path / name
            files[name] = digest(p.read_bytes()) if p.is_file() else None
    return {
        "head": git(path, "rev-parse", "HEAD").decode().strip(),
        "ref": git(path, "symbolic-ref", "HEAD").decode().strip(),
        "status": git(path, "status", "--porcelain=v1", "-z", "--untracked-files=all").hex(),
        "index": digest(git(path, "ls-files", "--stage", "-z")),
        "files": files,
    }


def history(tasks, id_):
    db = (Path(tasks) / id_ / "v31.sqlite").resolve(strict=True)
    with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True, timeout=5)) as conn:
        conn.execute("PRAGMA query_only=ON")
        return [json.loads(body) for body, in conn.execute(
            "SELECT body FROM v31_activity WHERE task=? ORDER BY seq", (id_,)
        )]


def setup(root, bundle, seed, destination):
    root, bundle = root.resolve(strict=True), bundle.resolve(strict=True)
    with (bundle / "Contents/Info.plist").open("rb") as f:
        info = plistlib.load(f)
    assert info["CFBundleIdentifier"] == "io.github.rockpunkgod.Coevon"
    assert info["CFBundleExecutable"] == "Coevon"
    spec = json.loads(subprocess.check_output(
        [str(seed.resolve(strict=True)), str(root / "验收 fixture")], timeout=90,
    ))
    repo = Path(spec["project"])
    tasks = Path(spec["tasks"])
    assert repo.is_relative_to(root) and tasks.is_relative_to(root)
    cases = {row["case"]: row["id"] for row in spec["fixtures"]}
    assert len(set(cases.values())) == len(cases) == 6
    env = {
        "HOME": str(root / "home"), "ARCHMAP_LANGUAGE": "en", "COEVON_HOME": str(root / "coevon"),
        "ARCHMAP_TASK_ROOT": str(tasks), "ARCHMAP_DESKTOP_STATE": str(root / "state/workspace.json"),
        "ARCHMAP_DATA_DIR": str(root / "data"), "ARCHMAP_ACTIVITY_ROOT": str(root / "activity"),
        "ARCHMAP_LEGACY_DATA_DIR": str(root / "legacy"), "ARCHMAP_EXTENSIONS": "strict",
        "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
    }
    Path(env["HOME"]).mkdir()
    baseline = {case: checkout(tasks / id_ / "work") for case, id_ in cases.items()}
    baseline["map_digest"] = digest(Path(spec["map"]).read_bytes())
    baseline["primary"] = checkout(repo)
    baseline["foreign-primary"] = checkout(repo.parent / "foreign")
    assert not baseline["primary"]["status"]
    assert baseline["missing"]["files"]["missing.txt"] != baseline["stale"]["files"]["missing.txt"]
    assert baseline["stale"]["files"]["stale.txt"] != baseline["missing"]["files"]["stale.txt"]
    assert not (tasks / cases["missing"] / "test-results").exists()
    manifest = {
        **spec, "cases": cases, "app": str(bundle), "environment": env, "root": str(root),
        "baseline": baseline,
    }
    destination.write_text(json.dumps(manifest, ensure_ascii=False), encoding="utf-8")


def check(config, phase):
    if phase not in ("unchanged", "reviewed", "preview", "merged"):
        raise ValueError(f"Unknown fixture phase: {phase}")
    spec = json.loads(config.read_text(encoding="utf-8"))
    repo, tasks = Path(spec["project"]), Path(spec["tasks"])
    cases, before = spec["cases"], spec["baseline"]
    current = "not-applicable"
    assert digest(Path(spec["map"]).read_bytes()) == before["map_digest"], "project map changed"
    # Check true separate Git worktrees (not two UI rows pointing to one checkout).
    entries = git(repo, "worktree", "list", "--porcelain", "-z").split(b"\0")
    for case, id_ in cases.items():
        work = tasks / id_ / "work"
        count = entries.count(b"worktree " + os.fsencode(work))
        assert count == (0 if case == "foreign" else 1), (case, count)
        if case != current or phase != "merged":
            assert checkout(work) == before[case], f"unexpected change in {case} worktree"
    assert checkout(repo.parent / "foreign") == before["foreign-primary"], "foreign checkout changed"
    assert not (tasks / cases["missing"] / "test-results").exists(), "read action ran a missing test"
    stale = history(tasks, cases["stale"])
    assert any(e["kind"] == "reviewed" and e["payload"]["passed"] for e in stale), "bad stale fixture"
    assert not any(e["kind"] in ("accepted", "merged") for e in stale), "stale evidence accepted"
    events = history(tasks, cases[current])
    events = [e for e in events if e["kind"] in ("reviewed", "accepted", "merged")]
    expected = {"unchanged": [], "reviewed": ["reviewed"],
                "preview": ["reviewed", "accepted"], "merged": ["reviewed", "accepted", "merged"]}[phase]
    assert [e["kind"] for e in events] == expected, (phase, events)
    if events:
        review = events[0]
        assert (review["role_id"], review["agent"], review["payload"]["passed"]) == ("audit", "manual", True)
    result = checkout(repo)
    if phase != "merged":
        assert result == before["primary"], f"primary Git changed before explicit integration: {phase}"
    else:
        expected_files = dict(before["primary"]["files"])
        target = current + ".txt"
        expected_files[target] = before[current]["files"][target]
        assert result["files"] == expected_files
        assert result["ref"] == before["primary"]["ref"] and not result["status"]
        assert git(repo, "show", "-s", "--format=%P", "HEAD").decode().strip() == before["primary"]["head"]
        assert git(repo, "show", "-s", "--format=%s", "HEAD").decode().strip() == "Apply exact AppKit fixture"
        assert git(repo, "diff-tree", "--no-commit-id", "--name-only", "-r", "-z", "HEAD") == target.encode() + b"\0"
    print(f"Git and journal verified: {phase}")


# Match WorkflowTests.swift: no native acceptance or integration may proceed
# until the shell positively verifies the previous boundary against Git/SQLite.
ORACLE_PHASES = ("unchanged", "unchanged", "unchanged", "reviewed", "reviewed",
                 "preview", "preview", "preview", "merged")


class OracleHandshake:
    def __init__(self, directory):
        self.directory = directory
        self.names = tuple(f"phase-{i}-{phase}" for i, phase in enumerate(ORACLE_PHASES, 1))
        self.completed = 0

    @property
    def done(self):
        return self.completed == len(self.names)

    def poll(self, verify):
        requests = {p.name: p for p in self.directory.glob("*.request")}
        prior = {name + ".request" for name in self.names[:self.completed]}
        permitted = {name + ".request" for name in self.names[:self.completed + 1]}
        if not prior <= requests.keys() or not requests.keys() <= permitted:
            raise RuntimeError("AppKit oracle saw an out-of-order, missing, or unknown checkpoint")
        replies = {p.name for p in self.directory.glob("*.ok")}
        if replies != {name + ".ok" for name in self.names[:self.completed]}:
            raise RuntimeError("AppKit oracle saw a missing or unsolicited validation receipt")
        if any(path.is_symlink() or not path.is_dir() for path in requests.values()):
            raise RuntimeError("AppKit oracle expected an ordinary fixture directory marker")
        if self.done:
            return
        name = self.names[self.completed]
        if name + ".request" not in requests:
            return
        # The phase and target are established by the shell, not the marker.
        # No external input is read as program text or used as a Git argument.
        print(f"AppKit oracle checkpoint: {name}", flush=True)
        verify(ORACLE_PHASES[self.completed])
        (self.directory / (name + ".ok")).mkdir()
        self.completed += 1


def supervise_xcode(config, command, *, timeout=540):
    root = Path(json.loads(config.read_text(encoding="utf-8"))["root"]).resolve(strict=True)
    if not config.resolve(strict=True).is_relative_to(root):
        raise ValueError("The AppKit oracle must use this disposable fixture's manifest")
    directory = root / "oracle"
    directory.mkdir(mode=0o700)
    protocol = OracleHandshake(directory)
    env = {name: value for name, value in os.environ.items()
           if not name.startswith(("GIT_", "ARCHMAP_", "COEVON_"))}
    process = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL)
    deadline = time.monotonic() + timeout
    try:
        while time.monotonic() < deadline:
            status = process.poll()
            if status is not None and status != 0:
                return status
            protocol.poll(lambda phase: check(config, phase))
            if status == 0:
                if not protocol.done:
                    raise RuntimeError("XCTest exited without all independently verified checkpoints")
                return 0
            time.sleep(0.1)
        raise TimeoutError("XCTest exceeded the AppKit fixture deadline")
    except (AssertionError, OSError, RuntimeError, subprocess.SubprocessError) as error:
        print(f"Independent AppKit oracle failed: {error}", file=sys.stderr, flush=True)
        (directory / "failed").mkdir(exist_ok=True)
        # Let XCTest observe the failure and close its own app instance.
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            pass
        raise
    finally:
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)


if __name__ == "__main__":
    if sys.argv[1] == "setup" and len(sys.argv) == 6:
        setup(*map(Path, sys.argv[2:]))
    elif sys.argv[1] == "check" and len(sys.argv) == 4:
        check(Path(sys.argv[2]), sys.argv[3])
    elif sys.argv[1] == "xcode" and len(sys.argv) > 3:
        raise SystemExit(supervise_xcode(Path(sys.argv[2]), ["xcodebuild", *sys.argv[3:]]))
    else:
        raise SystemExit("usage: fixture.py setup ROOT APP LEDGER_SEED OUTPUT | check FIXTURE PHASE | xcode FIXTURE ARGS")
