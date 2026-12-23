"""Read-only oracle for the packaged AppKit acceptance test. Only setup creates fixtures."""
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import secrets
import selectors
import sqlite3
import subprocess
import sys
import tempfile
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


LIFECYCLE_PHASES = {
    "lifecycle-before": 0, "orphan-recovered": 1, "orphan-retried": 2, "returned-retried": 3,
}
ORPHAN_REASON = "Rework the interrupted changes."
RETURNED_REASON = "Address the independent review."


def lifecycle_state(tasks, id_):
    db = (tasks / id_ / "v31.sqlite").resolve(strict=True)
    with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True, timeout=5)) as conn:
        conn.execute("PRAGMA query_only=ON")
        conn.execute("BEGIN")
        state = json.loads(conn.execute("SELECT state FROM v31_tasks WHERE task=?", (id_,)).fetchone()[0])
        state = {key: state[key] for key in ("attempt", "active", "stopped", "receipt")}
        state["events"] = [[attempt, json.loads(body)] for attempt, body in conn.execute(
            "SELECT attempt,body FROM v31_activity WHERE task=? ORDER BY seq", (id_,)
        )]
        return state


def check_lifecycle(tasks, cases, before, step):
    recovered = (1, "interrupted", "runner", "host", "runner", "Previous process no longer owns the task lease")
    redo_orphan = (2, "retry", "manual", "user", "manual", ORPHAN_REASON)
    redo_returned = (2, "retry", "manual", "user", "manual", RETURNED_REASON)
    for case, expected_state, expected_events in (
        ("orphan", (2 if step >= 2 else 1, None if step >= 1 else "build", step == 1),
         [event for threshold, event in ((1, recovered), (2, redo_orphan)) if step >= threshold]),
        ("returned", (2 if step >= 3 else 1, None, False), [redo_returned] if step >= 3 else []),
    ):
        state = lifecycle_state(tasks, cases[case])
        assert (state["attempt"], state["active"], state["stopped"]) == expected_state, (case, step, state)
        assert state["receipt"] is None, f"lifecycle unexpectedly accepted {case}"
        original = before[case]["events"]
        assert state["events"][:len(original)] == original, f"lifecycle rewrote {case} history"
        events = [(round_, event["kind"], event["source"], event["role_id"], event["agent"], event["payload"].get("reason"))
                  for round_, event in state["events"][len(original):]]
        assert events == expected_events, (case, step, events)


HISTORY_PHASE = "history-read"
HISTORY_CASES = {"stale": 30, "missing": 1}


def seed_history(tasks, cases):
    """Populate only new disposable test ledgers before any boundary is recorded.

    Use an isolated Git index for the actual before/after patch. The product
    still independently authenticates the saved StageDiff, binds it to its
    selected receipt and reads its ordinary SQLite journal through the host.
    """
    for case, count in HISTORY_CASES.items():
        id_ = cases[case]
        folder = (tasks / id_).resolve(strict=True)
        assert folder.parent == tasks and folder.name == id_
        work = folder / "work"
        member = f"{case}.txt"
        delivered = f"synthetic delivery: {case}\n".encode("ascii")
        assert git(work, "show", f"HEAD:{member}") == b"synthetic Git baseline\n"
        expected_current = b"edited after the test and independent review\n" if case == "stale" else delivered
        assert (work / member).read_bytes() == expected_current
        before = git(work, "rev-parse", "HEAD^{tree}").decode("ascii").strip()
        with tempfile.TemporaryDirectory(prefix="appkit-history-index-", dir=folder) as fresh:
            # Only the fixture's local Git object database and this disposable
            # index can be written. Never touch either checkout's real index.
            env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
            env.update(GIT_OPTIONAL_LOCKS="0", GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull,
                       GIT_INDEX_FILE=str(Path(fresh) / "index"))
            def index_git(*args, data=None):
                return subprocess.check_output(["git", "-C", str(work), *args], input=data, env=env, timeout=15)
            index_git("read-tree", before)
            blob = index_git("hash-object", "-w", "--stdin", data=delivered).decode("ascii").strip()
            index_git("update-index", "--cacheinfo", f"100644,{blob},{member}")
            after = index_git("write-tree").decode("ascii").strip()
            changes = index_git("diff", "--no-ext-diff", "--no-textconv", before, after, "--", member)
        assert 0 < len(changes) < 48 * 1024 and (b"+" + delivered) in changes
        assert git(work, "show", f"{after}:{member}") == delivered
        patch = folder / "stage-appkit-history.patch"
        with patch.open("xb") as stream:
            stream.write(changes)
        db = folder / "v31.sqlite"
        assert db.is_file() and not db.is_symlink()
        with closing(sqlite3.connect(db, timeout=5)) as conn, conn:
            rev, raw = conn.execute("SELECT rev,state FROM v31_tasks WHERE task=?", (id_,)).fetchone()
            state = json.loads(raw)
            delivery = state["deliveries"]["build"]
            assert state["plan"]["task"] == id_ and state["attempt"] == 1
            assert delivery.get("diff") is None and delivery["files"] == [member] and 0 < rev <= 18
            delivery["diff"] = {"before": before, "after": after, "truncated": False,
                                "file": patch.name, "hash": "sha256:" + digest(changes)}
            rows = []
            for i in range(1, count + 1):
                event = {"stage_id": "build", "role_id": "fixture", "agent": "fixture", "steps": [],
                         "source": "manual", "kind": "fixture_history_observed",
                         "payload": {"reason": f"{case.capitalize()} history observation {i:02d}"}}
                rows.append((id_, rev+i, 1, json.dumps(event)))
            conn.executemany("INSERT INTO v31_activity(task,seq,attempt,body) VALUES(?,?,?,?)", rows)
            row = conn.execute("UPDATE v31_tasks SET rev=?,state=? WHERE task=? AND rev=?",
                               (rev+count, json.dumps(state), id_, rev))
            assert row.rowcount == 1


def history_baseline(tasks, cases):
    baseline = {}
    for case in HISTORY_CASES:
        id_ = cases[case]
        folder = tasks / id_
        db = (folder / "v31.sqlite").resolve(strict=True)
        with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True, timeout=5)) as conn:
            conn.execute("PRAGMA query_only=ON")
            conn.execute("BEGIN")
            revision, state = conn.execute("SELECT rev,state FROM v31_tasks WHERE task=?", (id_,)).fetchone()
            entries = [list(row) for row in conn.execute(
                "SELECT seq,attempt,at,body FROM v31_activity WHERE task=? ORDER BY seq", (id_,)
            )]
        baseline[case] = {"revision": revision, "state": state, "entries": entries,
                          "patch": digest((folder / "stage-appkit-history.patch").read_bytes())}
    return baseline


SAVED_STAGE_CASES = ("stage-proof-one", "stage-proof-two")


def saved_stage_baseline(tasks, cases):
    assert set(SAVED_STAGE_CASES) <= set(cases), "saved-stage oracle requires both independent worktrees"
    baseline = {}
    for case in SAVED_STAGE_CASES:
        id_ = cases[case]
        folder = tasks / id_
        db = (folder / "v31.sqlite").resolve(strict=True)
        with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True, timeout=5)) as conn:
            conn.execute("PRAGMA query_only=ON")
            conn.execute("BEGIN")
            revision, state = conn.execute("SELECT rev,state FROM v31_tasks WHERE task=?", (id_,)).fetchone()
            entries = [list(row) for row in conn.execute(
                "SELECT seq,attempt,at,body FROM v31_activity WHERE task=? ORDER BY seq", (id_,)
            )]
        loaded = json.loads(state)
        reports = folder / "test-results"
        report, = sorted(reports.glob("test-*.log"))
        assert report.is_file() and not report.is_symlink() and 0 < report.stat().st_size <= 64 * 1024
        report_digest = digest(report.read_bytes())
        events = [json.loads(row[-1]) for row in entries]
        tests = [event for event in events if event["kind"].startswith("test_")]
        assert loaded["attempt"] == 1 and loaded["receipt"] is None
        assert set(loaded["reviews"]) == {"build", "validate"}
        assert all(row["passed"] for row in loaded["reviews"].values())
        assert [row["kind"] for row in tests] == ["test_command", "test_started", "test_finished"]
        assert all(row["stage_id"] == "validate" for row in tests)
        assert tests[-1]["payload"]["exit_code"] == 0 and tests[-1]["payload"]["log_hash"] == "sha256:" + report_digest
        assert not any(row["kind"] in {"merge_requested", "accepted", "merged"} for row in events)
        baseline[case] = {"revision": revision, "state": state, "entries": entries,
                          "report": str(report), "report_digest": report_digest}
    assert len({row["report"] for row in baseline.values()}) == 2
    return baseline


def setup(root, bundle, seed, destination):
    root, bundle = root.resolve(strict=True), bundle.resolve(strict=True)
    with (bundle / "Contents/Info.plist").open("rb") as f:
        info = plistlib.load(f)
    assert info["CFBundleIdentifier"] == "io.github.rockpunkgod.Coevon"
    assert info["CFBundleExecutable"] == "Coevon"
    spec = json.loads(subprocess.check_output(
        [str(seed.resolve(strict=True)), str(root / "验收 fixture"), "--lifecycle", "--stage-evidence"], timeout=90,
    ))
    repo = Path(spec["project"])
    tasks = Path(spec["tasks"])
    assert repo.is_relative_to(root) and tasks.is_relative_to(root)
    cases = {row["case"]: row["id"] for row in spec["fixtures"]}
    expected = {"passed", "stale", "missing", "out-of-scope", "not-applicable",
                "orphan", "returned", "foreign", *SAVED_STAGE_CASES}
    assert set(cases) == expected and len(set(cases.values())) == len(spec["fixtures"]) == len(expected)
    stage_baseline = saved_stage_baseline(tasks, cases)
    env = {
        "HOME": str(root / "home"), "ARCHMAP_LANGUAGE": "en", "COEVON_HOME": str(root / "coevon"),
        "ARCHMAP_TASK_ROOT": str(tasks), "ARCHMAP_DESKTOP_STATE": str(root / "state/workspace.json"),
        "ARCHMAP_DATA_DIR": str(root / "data"), "ARCHMAP_ACTIVITY_ROOT": str(root / "activity"),
        "ARCHMAP_LEGACY_DATA_DIR": str(root / "legacy"), "ARCHMAP_EXTENSIONS": "strict",
        "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
    }
    Path(env["HOME"]).mkdir()
    seed_history(tasks, cases)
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
        "baseline": baseline, "oracleNonce": secrets.token_hex(16),
        "historyBaseline": history_baseline(tasks, cases),
        "scopeBaseline": lifecycle_state(tasks, cases["out-of-scope"]),
        "lifecycleBaseline": {case: lifecycle_state(tasks, cases[case]) for case in ("orphan", "returned")},
        "savedStageBaseline": stage_baseline,
        "savedStageReports": {case: row["report"] for case, row in stage_baseline.items()},
    }
    destination.write_text(json.dumps(manifest, ensure_ascii=False), encoding="utf-8")


REVERT_PHASES = ("revert-preview", "revert-cancelled", "reverted")
REVERT_REASON = "Undo this integration without rewriting history."


def check_revert(phase, spec, repo, tasks, cases, result, entries):
    current = "not-applicable"
    task = tasks / cases[current]
    original = spec["baseline"]["primary"]
    proof = Path(spec["root"]) / "oracle"
    merge_path, candidate_path = proof / "merged-revert-baseline.json", proof / "pending-revert.json"
    live_events = history(tasks, cases[current])
    source = checkout(task / "work")
    tracked = {Path(os.fsdecode(e.removeprefix(b"worktree "))) for e in entries if e.startswith(b"worktree ")}
    persistent = {repo, *(tasks / id_ / "work" for case, id_ in cases.items() if case != "foreign")}
    transient = tracked - persistent
    assert transient == set(task.glob("revert-*")), "unexpected registered or leftover revert checkout"
    if phase == "merged":
        assert not transient and not candidate_path.exists()
        assert not any(e["kind"] in ("revert_requested", "revert_refused", "merge_reverted") for e in live_events)
        merged = {"nonce": spec["oracleNonce"], "head": result, "source": source, "events": live_events}
        with merge_path.open("x", encoding="utf-8") as f:
            json.dump(merged, f)
        return

    merged = json.loads(merge_path.read_text(encoding="utf-8"))
    assert merged["nonce"] == spec["oracleNonce"]
    assert source == merged["source"], "revert changed the source worktree"
    head = merged["head"]["head"]
    file = (current + ".txt").encode()
    old_tree = git(repo, "rev-parse", original["head"] + "^{tree}")
    if phase != "reverted":
        assert result == merged["head"] and live_events == merged["events"], "preview changed target Git or journal"
        if phase == "revert-cancelled":
            assert not transient, "cancel did not unregister the detached revert checkout"
            candidate_path.unlink(missing_ok=True)
        else:
            assert len(transient) == 1, "preview must create one detached checkout"
            temp, = transient
            assert git(temp, "rev-parse", "HEAD^").decode().strip() == head
            assert git(temp, "rev-parse", "HEAD^{tree}") == old_tree, "candidate is not the exact inverse"
            assert git(temp, "diff-tree", "--no-commit-id", "--name-only", "-r", "-z", "HEAD") == file + b"\0"
            assert not git(temp, "status", "--porcelain=v1", "-z", "--untracked-files=all")
            candidate_path.write_text(json.dumps({
                "nonce": spec["oracleNonce"],
                "head": git(temp, "rev-parse", "HEAD").decode().strip(),
                "message": git(temp, "show", "-s", "--format=%B", "HEAD").decode(),
            }), encoding="utf-8")
        return

    candidate = json.loads(candidate_path.read_text(encoding="utf-8"))
    assert candidate["nonce"] == spec["oracleNonce"] and not transient
    assert result["ref"] == original["ref"] and not result["status"]
    assert result["files"] == original["files"] and result["index"] == original["index"]
    assert git(repo, "rev-parse", "HEAD^{tree}") == old_tree, "target bytes were not restored"
    assert git(repo, "show", "-s", "--format=%P", "HEAD").decode().strip() == head, "revert must append, not reset"
    assert git(repo, "diff-tree", "--no-commit-id", "--name-only", "-r", "-z", "HEAD") == file + b"\0"
    assert result["head"] == candidate["head"], "applied a different revert from the displayed preview"
    message = git(repo, "show", "-s", "--format=%B", "HEAD").decode()
    assert message == candidate["message"] and message.startswith("撤回") and REVERT_REASON not in message
    original_events = merged["events"]
    assert live_events[:len(original_events)] == original_events
    events = live_events[len(original_events):]
    assert [(e["kind"], e["source"], e["role_id"], e["agent"]) for e in events] == [
        ("revert_requested", "manual", "user", "manual"), ("merge_reverted", "git", "host", "git"),
    ]
    request, outcome = (e["payload"] for e in events)
    branch = original["ref"].removeprefix("refs/heads/")
    assert request == {"message": REVERT_REASON, "commit": head, "head": head,
                       "target": branch, "revert": result["head"]}
    assert outcome == {"commit": head, "revert": result["head"], "target": branch, "files": [file.decode()]}


def check(config, phase):
    if phase not in LIFECYCLE_PHASES and phase not in ("unchanged", HISTORY_PHASE, "reviewed", "preview", "merged", *REVERT_PHASES):
        raise ValueError(f"Unknown fixture phase: {phase}")
    spec = json.loads(config.read_text(encoding="utf-8"))
    repo, tasks = Path(spec["project"]), Path(spec["tasks"])
    cases, before = spec["cases"], spec["baseline"]
    check_lifecycle(tasks, cases, spec["lifecycleBaseline"], LIFECYCLE_PHASES.get(phase, 3))
    integration_phase = "unchanged" if phase in LIFECYCLE_PHASES or phase == HISTORY_PHASE else phase
    assert history_baseline(tasks, cases) == spec["historyBaseline"], "read-only history changed journal or saved patch"
    assert lifecycle_state(tasks, cases["out-of-scope"]) == spec["scopeBaseline"], "scope read changed the task journal"
    assert saved_stage_baseline(tasks, cases) == spec["savedStageBaseline"], "saved test read changed its ledger or report files"
    if phase in REVERT_PHASES:
        integration_phase = "merged"
    current = "not-applicable"
    assert digest(Path(spec["map"]).read_bytes()) == before["map_digest"], "project map changed"
    # Check true separate Git worktrees (not two UI rows pointing to one checkout).
    entries = git(repo, "worktree", "list", "--porcelain", "-z").split(b"\0")
    for case, id_ in cases.items():
        work = tasks / id_ / "work"
        count = entries.count(b"worktree " + os.fsencode(work))
        assert count == (0 if case == "foreign" else 1), (case, count)
        if case != current or integration_phase != "merged":
            assert checkout(work) == before[case], f"unexpected change in {case} worktree"
    assert checkout(repo.parent / "foreign") == before["foreign-primary"], "foreign checkout changed"
    assert not (tasks / cases["missing"] / "test-results").exists(), "read action ran a missing test"
    stale = history(tasks, cases["stale"])
    assert any(e["kind"] == "reviewed" and e["payload"]["passed"] for e in stale), "bad stale fixture"
    assert not any(e["kind"] in ("accepted", "merged") for e in stale), "stale evidence accepted"
    events = history(tasks, cases[current])
    events = [e for e in events if e["kind"] in ("reviewed", "accepted", "merged")]
    expected = {"unchanged": [], "reviewed": ["reviewed"],
                "preview": ["reviewed", "accepted"], "merged": ["reviewed", "accepted", "merged"]}[integration_phase]
    assert [e["kind"] for e in events] == expected, (phase, events)
    if events:
        review = events[0]
        assert (review["role_id"], review["agent"], review["payload"]["passed"]) == ("audit", "manual", True)
    result = checkout(repo)
    if integration_phase != "merged":
        assert result == before["primary"], f"primary Git changed before explicit integration: {phase}"
    elif phase == "merged":
        expected_files = dict(before["primary"]["files"])
        target = current + ".txt"
        expected_files[target] = before[current]["files"][target]
        assert result["files"] == expected_files
        assert result["ref"] == before["primary"]["ref"] and not result["status"]
        assert git(repo, "show", "-s", "--format=%P", "HEAD").decode().strip() == before["primary"]["head"]
        assert git(repo, "show", "-s", "--format=%s", "HEAD").decode().strip() == "Apply exact AppKit fixture"
        assert git(repo, "diff-tree", "--no-commit-id", "--name-only", "-r", "-z", "HEAD") == target.encode() + b"\0"
    if integration_phase == "merged":
        check_revert(phase, spec, repo, tasks, cases, result, entries)
    print(f"Git and journal verified: {phase}")


# Match WorkflowTests.swift: no native acceptance or integration may proceed
# until the shell positively verifies the previous boundary against Git/SQLite.
ORACLE_PHASES = ("lifecycle-before", "orphan-recovered", "orphan-recovered", "orphan-retried",
                 "returned-retried", "unchanged", "unchanged", HISTORY_PHASE, HISTORY_PHASE, "unchanged",
                 "reviewed", "reviewed",
                 "preview", "preview", "preview", "merged", "revert-preview", "revert-cancelled",
                 "revert-preview", "revert-cancelled", "revert-preview", "reverted")


# XCTest can report the named activity and the corresponding stderr line.
# Neither includes a path, command, or any data used by the Git oracle.
ORACLE_EVENT = re.compile(
    rb"(?:\s*t\s*=\s*[0-9.]+s\s+(?:Start Activity:?\s+)?)?"
    rb"COEVON_APPKIT_ORACLE ([0-9a-f]{32}) ([a-z0-9-]{1,48})\s*"
)


class OracleHandshake:
    def __init__(self, directory, nonce):
        if not isinstance(nonce, str) or re.fullmatch(r"[0-9a-f]{32}", nonce) is None:
            raise ValueError("Invalid AppKit oracle fixture nonce")
        self.directory = directory
        self.nonce = nonce.encode("ascii")
        self.names = tuple(f"phase-{i}-{phase}" for i, phase in enumerate(ORACLE_PHASES, 1))
        self.completed = 0
        self.done = False
        self.pending = b""
        self.skip_line = False

    def receive(self, line, verify):
        event = ORACLE_EVENT.fullmatch(line)
        if event is None:
            return
        nonce, label = event.groups()
        if nonce != self.nonce:
            raise RuntimeError("AppKit oracle received a checkpoint for a different fixture")
        name = label.decode("ascii")
        acknowledged = self.names[:self.completed]
        if {p.name for p in self.directory.glob("*.ok")} != {mark + ".ok" for mark in acknowledged}:
            raise RuntimeError("AppKit oracle saw a missing or unsolicited validation receipt")
        # A duplicate activity/stderr event cannot advance the phase twice.
        if name in acknowledged or (self.done and name == "finished"):
            return
        if self.completed == len(self.names) and name == "finished":
            self.done = True
            return
        if self.completed == len(self.names) or name != self.names[self.completed]:
            raise RuntimeError("AppKit oracle saw an out-of-order, missing, or unknown checkpoint")
        print(f"AppKit oracle checkpoint: {name}", flush=True)
        verify(ORACLE_PHASES[self.completed])
        (self.directory / (name + ".ok")).mkdir()
        self.completed += 1

    def consume(self, chunk, verify):
        # Xcode can print long unrelated command lines. Forward them, but
        # bound the partial line stored for parsing our fixed protocol.
        *lines, tail = (self.pending + chunk).split(b"\n")
        for line in lines:
            if not self.skip_line and len(line) <= 4096:
                self.receive(line, verify)
            self.skip_line = False
        if len(tail) > 4096:
            tail = b""
            self.skip_line = True
        self.pending = tail


def supervise_xcode(config, command, *, timeout=540):
    manifest = json.loads(config.read_text(encoding="utf-8"))
    root = Path(manifest["root"]).resolve(strict=True)
    if not config.resolve(strict=True).is_relative_to(root):
        raise ValueError("The AppKit oracle must use this disposable fixture's manifest")
    directory = root / "oracle"
    directory.mkdir(mode=0o700)
    protocol = OracleHandshake(directory, manifest["oracleNonce"])
    env = {name: value for name, value in os.environ.items()
           if not name.startswith(("GIT_", "ARCHMAP_", "COEVON_"))}
    process = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    deadline = time.monotonic() + timeout
    verify = lambda phase: check(config, phase)
    assert process.stdout is not None
    try:
        with selectors.DefaultSelector() as events:
            events.register(process.stdout, selectors.EVENT_READ)
            while time.monotonic() < deadline:
                if events.get_map():
                    for key, _ in events.select(timeout=0.1):
                        chunk = os.read(key.fd, 65536)
                        if not chunk:
                            events.unregister(key.fd)
                            continue
                        sys.stdout.buffer.write(chunk)
                        sys.stdout.flush()
                        protocol.consume(chunk, verify)
                else:
                    status = process.poll()
                    if status is not None:
                        if status != 0:
                            return status
                        if not protocol.done:
                            raise RuntimeError("XCTest exited without all independently verified checkpoints and completion")
                        return 0
                    time.sleep(0.1)
        raise TimeoutError("XCTest exceeded the AppKit fixture deadline while awaiting console events")
    except (AssertionError, OSError, RuntimeError, subprocess.SubprocessError) as error:
        print(f"Independent AppKit oracle failed: {error}", file=sys.stderr, flush=True)
        (directory / "failed").mkdir(exist_ok=True)
        # Let XCTest observe the failure and close the app from its own runner.
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            pass
        raise
    finally:
        process.stdout.close()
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
