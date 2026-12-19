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
        "baseline": baseline, "python": sys.executable,
        "oracle": str(Path(__file__).resolve(strict=True)),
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


if __name__ == "__main__":
    if sys.argv[1] == "setup" and len(sys.argv) == 6:
        setup(*map(Path, sys.argv[2:]))
    elif sys.argv[1] == "check" and len(sys.argv) == 4:
        check(Path(sys.argv[2]), sys.argv[3])
    else:
        raise SystemExit("usage: fixture.py setup ROOT APP LEDGER_SEED OUTPUT | check FIXTURE PHASE")
