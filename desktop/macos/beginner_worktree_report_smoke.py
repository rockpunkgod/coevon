"""Drive the staged AppKit task report with its real, offline Rust sidecar."""
import argparse
import copy
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import secrets
import selectors
import shutil
import stat
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OLD = b"synthetic delivery: missing\n"
NEW = b"refreshed only in the disposable AppKit source fixture\n"
EXPECTED_CASES = {"passed", "stale", "missing", "out-of-scope", "not-applicable", "foreign"}
METHOD = "testReadsAndRefreshesBoundDiff"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def fingerprints(paths):
    require(all(p.is_file() and p.resolve(strict=True) == p for p in paths),
            "The staged bundle must have canonical executables and metadata")
    return {p: hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}


def ignored_output(raw, root, app):
    if isinstance(raw, bytes):
        raw = raw.decode("utf-8", errors="replace")
    raw = (raw or "")[-8000:].replace(str(root), "<fixture>").replace(str(app), "<app>")
    # Captured UI and Xcode text is evidence, never a CI command.
    return "\n".join("  | " + "".join(c for c in line if c.isprintable())
                     .replace("::", ": :").replace("##[", "# #[")
                     for line in raw.splitlines()[-35:])


CASE = ("Test Case '-[WorkflowUITests.WorktreeReportTests " + METHOD + "]' ").encode("ascii")
PASSED = re.compile(re.escape(CASE) + rb"passed \([0-9]+(?:\.[0-9]+)? seconds?\)\.")
# Accept XCTest's named activity and/or the corresponding direct stderr record,
# not an incidental substring (e.g. a command in a compiler diagnostic).
PHASE = re.compile(rb"(?:\s*t\s*=\s*[0-9.]+s\s+(?:Start Activity:?\s+)?)?"
                   rb"COEVON_WORKTREE_REPORT ([0-9a-f]{32}) ([a-z-]{1,48})\s*")


class WorktreeOracle:
    def __init__(self, nonce, edit):
        require(isinstance(nonce, str) and re.fullmatch(r"[0-9a-f]{32}", nonce),
                "Invalid worktree fixture nonce")
        self.nonce, self.edit = nonce.encode("ascii"), edit
        self.started = self.edited = self.stopped = self.passed = False

    def line(self, line, *, live=True):
        line = line.rstrip(b"\r\n")
        if line == CASE + b"started.":
            require(not self.started, "Unexpected duplicate XCTest start")
            self.started = True
            return
        if line.startswith((CASE + b"failed (", CASE + b"skipped (")):
            raise ValueError("The bound worktree XCTest failed or was skipped")
        if PASSED.fullmatch(line):
            require(self.started and self.edited and self.stopped and not self.passed,
                    "XCTest pass without the ordered worktree checkpoints")
            self.passed = True
            return
        event = PHASE.fullmatch(line)
        if event is None:
            return
        nonce, phase = event.groups()
        require(nonce == self.nonce and self.started,
                "Worktree checkpoint outside this fixture or XCTest method")
        # A delayed duplicate activity/stderr line is inert, even after passed.
        if phase == b"before-refresh":
            if not self.edited:
                require(live, "The owner may not edit for an already exited XCTest driver")
                self.edit()
                self.edited = True
        elif phase == b"ui-stopped":
            require(self.edited, "GUI stopped before the owner edited its fixture")
            self.stopped = True
        else:
            raise ValueError("Unknown worktree checkpoint")

    def verify(self, status):
        require(status == 0 and self.passed, "No completed worktree transport pass")


@contextmanager
def bind_fixture_source(root, task_id):
    # No path or bytes come from XCTest. Bind the original, singly linked
    # file in our own seeded temporary fixture before xcodebuild starts.
    require(root.name.startswith("coevon-appkit-worktree-report-")
            and root.is_dir() and root.resolve(strict=True) == root
            and isinstance(task_id, str) and re.fullmatch(r"run-[A-Za-z0-9_-]+", task_id),
            "Expected a canonical disposable worktree fixture")
    path = root / "ledger" / "tasks" / task_id / "work" / "missing.txt"
    require(path.resolve(strict=True) == path and stat.S_ISREG(path.lstat().st_mode),
            "Expected the original regular fixture source")
    with os.fdopen(os.open(path, os.O_RDWR | os.O_NOFOLLOW | os.O_NONBLOCK), "r+b", buffering=0) as source:
        def original():
            bound = os.fstat(source.fileno())
            require(path.resolve(strict=True) == path and os.path.samestat(bound, path.lstat())
                    and stat.S_ISREG(bound.st_mode) and bound.st_nlink == 1,
                    "The owner-bound fixture source moved or gained another link")
            source.seek(0)
            require(source.read(len(OLD) + 1) == OLD, "Unexpected pre-edit fixture bytes")

        original()
        used = False

        def edit():
            nonlocal used
            require(not used, "The fixture edit can only occur once")
            original()
            used = True
            source.seek(0)
            require(source.write(NEW) == len(NEW), "Incomplete write to the disposable source")
            source.truncate()
            source.flush()
        yield edit


def run_xcode(launch, runner, env, oracle, root, app, timeout=270):
    # Same streaming console framing as workflow_ui/fixture.py, but this
    # harness exposes only a single fixed fixture edit and GUI-stop receipt.
    # No raw Xcode output is forwarded to CI; retain a bounded diagnostic tail.
    tail, pending, skip = b"", b"", False
    deadline = time.monotonic() + timeout
    proc = subprocess.Popen(launch, cwd=runner, env=env, stdin=subprocess.DEVNULL,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    try:
        with selectors.DefaultSelector() as events:
            events.register(proc.stdout, selectors.EVENT_READ)
            while events.get_map():
                left = deadline - time.monotonic()
                require(left > 0, "Native worktree XCTest timed out")
                for key, _ in events.select(min(left, 0.25)):
                    chunk = os.read(key.fd, 65536)
                    if not chunk:
                        # The protocol only accepts complete LF-terminated records.
                        events.unregister(key.fd)
                        break
                    tail = (tail + chunk)[-16000:]
                    *lines, rest = (pending + chunk).split(b"\n")
                    for line in lines:
                        if not skip and len(line) <= 4096:
                            oracle.line(line, live=proc.poll() is None)
                        skip = False
                    if len(rest) > 4096 or skip:
                        skip, pending = True, b""
                    else:
                        pending = rest
        oracle.verify(proc.wait(timeout=max(0, deadline - time.monotonic())))
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise ValueError(f"{error}; no transport pass recorded.\n" + ignored_output(tail, root, app)) from error
    finally:
        proc.stdout.close()
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)


def complete_task_inventory(task_root, manifest):
    require(task_root.is_dir() and task_root.resolve(strict=True) == task_root,
            "The original fixture task directory moved")
    all_cases = {}
    ids = set()
    fixtures = manifest.get("fixtures")
    require(isinstance(fixtures, list) and len(fixtures) == len(EXPECTED_CASES),
            "Expected the complete set of six default ledger fixtures")
    for row in fixtures:
        require(isinstance(row, dict) and set(row) == {"case", "id"}, "Unexpected ledger fixture record")
        case, task = row["case"], row["id"]
        require(isinstance(case, str) and case in EXPECTED_CASES and case not in all_cases,
                "Unexpected or duplicate fixture role")
        require(isinstance(task, str) and task.startswith("run-") and Path(task).name == task
                and task not in ids, "Unexpected or duplicate fixture task identity")
        folder = task_root / task
        worktree = folder / "work"
        journal = folder / "v31.sqlite"
        require(folder.is_dir() and folder.resolve(strict=True) == folder
                and worktree.is_dir() and worktree.resolve(strict=True) == worktree
                and journal.is_file() and journal.resolve(strict=True) == journal,
                "A ledger fixture path moved or escaped its task directory")
        all_cases[case] = (task, worktree)
        ids.add(task)
    require(all_cases.keys() == EXPECTED_CASES and {p.name for p in task_root.iterdir()} == ids,
            "Missing, extra or unaccounted task directories")
    return all_cases


def expected_checkout_delta(before):
    expected = copy.deepcopy(before)
    # Same state oracle as the GTK transport harness. Only the fixture owner's one source
    # edit is allowed; the original project, Git statuses/refs/index and all
    # logical task/activity journal rows must still equal the prior snapshot.
    checkout, _ledger = expected[-1]["missing"]
    source_files = checkout[-1]
    require(source_files.get(b"missing.txt") == hashlib.sha256(OLD).hexdigest(),
            "Missing fixture did not match its expected initial source bytes")
    source_files[b"missing.txt"] = hashlib.sha256(NEW).hexdigest()
    return expected


def smoke(root, app, seed):
    offline = runpy.run_path(str(ROOT / "desktop" / "beginner-linux" / "worktree_report_smoke.py"))
    env = offline["fixture_environment"](root, {})
    env.pop("GDK_BACKEND", None)
    env["LC_ALL"] = "C"
    caller = dict(os.environ)
    build_env = {key: env[key] for key in ("PATH", "HOME", "TMPDIR", "LC_ALL")}
    if caller.get("DEVELOPER_DIR"):
        build_env["DEVELOPER_DIR"] = caller["DEVELOPER_DIR"]

    binaries = app / "Contents" / "MacOS"
    executables = [binaries / name for name in ("coevon-desktop", "coevon-host", "coevon")]
    require(all(os.access(p, os.X_OK) for p in executables), "Missing runnable staged sidecar")
    bundle = [*executables, app / "Contents" / "Info.plist"]
    package_before = fingerprints(bundle)
    ledger = root / "ledger"
    manifest = json.loads(offline["command"]([str(seed), str(ledger)], timeout=60, env=env))
    project, map_path, task_root, cases = offline["fixture_paths"](ledger, manifest)
    env["ARCHMAP_TASK_ROOT"] = str(task_root)
    all_cases = complete_task_inventory(task_root, manifest)
    require(all(all_cases[case] == entry for case, entry in cases.items()),
            "The UI controls do not refer to the two canonical fixture tasks")
    foreign = ledger / "foreign"
    foreign_map = foreign / "docs/arch-map.json"

    def check_foreign_paths():
        require(foreign.is_dir() and foreign.resolve(strict=True) == foreign
                and foreign_map.is_file() and foreign_map.resolve(strict=True) == foreign_map,
                "The separate fixture checkout moved or has no canonical map")

    runner = root / "runner"
    runner.mkdir(mode=0o700)
    template = HERE / "workflow_ui" / "WorkflowUITests.xcodeproj"
    project_file = runner / template.name
    shutil.copytree(template, project_file)
    shutil.copyfile(HERE / "beginner_worktree_report_ui" / "WorktreeReportTests.swift",
                    runner / "WorkflowTests.swift")
    nonce = secrets.token_hex(16)
    (runner / "fixture.json").write_text(json.dumps({
        "app": str(app), "root": str(root), "project": str(project), "map": str(map_path),
        "environment": env, "oracleNonce": nonce,
        "cases": {case: {"id": task, "worktree": str(path), "line": offline["CASES"][case][1]}
                  for case, (task, path) in cases.items()},
    }), encoding="utf-8")
    launch = ["/usr/bin/xcrun", "xcodebuild", "-project", str(project_file),
              "-scheme", "WorkflowUITests", "-configuration", "Debug",
              "-destination", "platform=macOS", "-parallel-testing-enabled", "NO",
              "-only-testing:WorkflowUITests/WorktreeReportTests/" + METHOD,
              "-derivedDataPath", str(root / "derived"), "-resultBundlePath",
              str(root / "AppKitWorktreeReport.xcresult"), "test"]

    os.environ.clear()
    os.environ.update(env)
    try:
        check_foreign_paths()
        expected = expected_checkout_delta(offline["checkpoint"](project, map_path, all_cases))
        untouched_foreign = offline["checkpoint"](foreign, foreign_map, {})
        require(not list(task_root.glob("*/changes-*.diff")), "Unexpected pre-existing fixture export")
        with bind_fixture_source(root, cases["missing"][0]) as edit:
            run_xcode(launch, runner, build_env, WorktreeOracle(nonce, edit), root, app)
        # The UI-stopped receipt does not prove the Rust process was reaped or
        # returned zero. Describe only the following post-XCTest observations.
        check_foreign_paths()
        require(complete_task_inventory(task_root, manifest) == all_cases,
                "The fixture task inventory changed")
        require(offline["checkpoint"](project, map_path, all_cases) == expected,
                "Observed a change beyond the one fixture edit in source, Git metadata or logical journal rows")
        require(offline["checkpoint"](foreign, foreign_map, {}) == untouched_foreign,
                "Observed an unexpected change in the separate fixture checkout")
        require(not list(task_root.glob("*/changes-*.diff")), "A read exported a diff unexpectedly")
        require(fingerprints(bundle) == package_before, "The staged application or a sidecar changed")
    finally:
        os.environ.clear()
        os.environ.update(caller)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--preview", type=Path, required=True)
    p.add_argument("--seed", type=Path, required=True)
    args = p.parse_args()
    try:
        require(sys.platform == "darwin" and os.geteuid() != 0, "Requires a non-root Mac GUI and Xcode")
        app = args.preview.resolve(strict=True) / "Coevon.app"
        seed = args.seed.resolve(strict=True)
        require(app.is_dir() and app.resolve(strict=True) == app, "Expected the original staged AppKit bundle")
        require(seed.is_file() and seed.name == "ledger_seed" and seed.is_relative_to(ROOT)
                and os.access(seed, os.X_OK), "Expected the checkout's built offline ledger seed")
        with tempfile.TemporaryDirectory(prefix="coevon-appkit-worktree-report-") as tmp:
            smoke(Path(tmp).resolve(strict=True), app, seed)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        p.exit(1, f"AppKit worktree report smoke failed: {error}\n")
    print("AppKit real Host: two bound worktrees and a same-round diff refresh observed. "
          "After XCTest stopped the GUI, both fixture checkouts and all six worktrees/task journals "
          "matched their snapshots except the one test-controlled source edit. "
          "Host exit and provider confinement were not independently verified.")


if __name__ == "__main__":
    main()
