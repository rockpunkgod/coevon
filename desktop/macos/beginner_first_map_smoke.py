"""Drive the staged beginner AppKit first-map flow with a separate XCTest runner.

No test flags, direct host RPC, provider, user project, or signing identity
are needed. Run on a macOS host with Xcode and an interactive GUI session:

    python3 -I -B desktop/macos/beginner_first_map_smoke.py --preview "$PREVIEW"
"""
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
CANCEL = "First Map Cancel Control"
ESCAPE = "First Map Escape Control"
KERNEL = "First Map Kernel Fixture"
XCTEST_TIMEOUT = 300
ANSI = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
PHASE = re.compile(r"\bCOEVON_FIRST_MAP_PHASE ([a-z][a-z-]{0,47})\b")
SHEET_PROBE_FLAG = "COEVON_MAC_FIRST_MAP_SHEET_PROBE"
SHEET_PROBE_FILE = "coevon-first-map-sheet-probe.jsonl"
SHEET_PROBE_LIMIT = 4096
KEY_WINDOW = ("sheet", "parent", "other", "none")
RESPONDER = ("cancel", "create", "window", "text", "other", "none")
SHEET_STATE_FIELDS = {
    "key_window": KEY_WINDOW,
    "sheet_first_responder": RESPONDER,
    "key_first_responder": RESPONDER,
    "default_button": ("cancel", "create", "other", "none"),
    "cancel_key": ("return", "escape", "other", "none"),
    "create_key": ("return", "escape", "other", "none"),
    "cancel_plain": bool, "create_plain": bool, "app_active": bool,
}
SHEET_PHASE_FIELDS = {
    "armed": {"monitor_armed": bool, "tmpdir_relation": (
        "same-canonical", "same-noncanonical", "different", "missing", "unresolved",
    )},
    "presented": {**SHEET_STATE_FIELDS, "monitor_armed": bool},
    "return-observed": {**SHEET_STATE_FIELDS, "event_window": KEY_WINDOW},
    "completion": {"outcome": ("cancel", "create", "other"), "presented": bool, "return_observed": bool},
}
# Same shape as the no-reader overview contract in archmap-host/tests/protocol.rs.
SOURCES = {
    "Kbuild": "obj-y += init/\n",
    "Makefile": "VERSION = 6\nPATCHLEVEL = 12\n",
    "init/main.c": "void start_kernel(void) {}\n",
    "include/linux/kernel.h": "void start_kernel(void);\n",
    "kernel/work.c": "void work(void) {}\n",
    "drivers/io.c": "void io(void) {}\n",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def environment(root):
    # Do not inherit authentication, user preferences, Git hooks, or a reader.
    env = {
        "PATH": "/usr/bin:/bin:/usr/sbin:/sbin",
        "LC_ALL": "en_US.UTF-8" if sys.platform == "darwin" else "C.UTF-8",
        "GIT_ATTR_NOSYSTEM": "1",
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_OPTIONAL_LOCKS": "0",
        "GIT_TERMINAL_PROMPT": "0",
        "ARCHMAP_LANGUAGE": "en",
        "COEVON_CBM": str(root / "intentionally-absent-reader"),
    }
    for key, folder in (
        ("HOME", "home"), ("TMPDIR", "tmp"), ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"),
        ("XDG_STATE_HOME", "xdg-state"), ("COEVON_HOME", "coevon"),
        ("ARCHMAP_DATA_DIR", "app-data"), ("ARCHMAP_LEGACY_DATA_DIR", "legacy"),
        ("ARCHMAP_ACTIVITY_ROOT", "activity"), ("ARCHMAP_TASK_ROOT", "tasks"),
    ):
        path = root / folder
        path.mkdir()
        env[key] = str(path)
    configured = root / "state"
    configured.mkdir()
    env["ARCHMAP_DESKTOP_STATE"] = str(configured / "workspace.json")
    return env


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def files(root, excluding=()):
    require(root.is_dir() and root.resolve(strict=True) == root, "Fixture snapshot directory is not canonical")

    def read_error(error):
        raise error

    result = {}
    for parent, directories, names in os.walk(root, followlinks=False, onerror=read_error):
        directories[:] = sorted(d for d in directories if d not in excluding)
        for name in directories + sorted(names):
            path = Path(parent) / name
            mode = path.lstat().st_mode
            regular = stat.S_ISREG(mode)
            require(regular or stat.S_ISDIR(mode), f"Unexpected file type in fixture: {path}")
            result[str(path.relative_to(root))] = (stat.S_IMODE(mode), sha256(path) if regular else None)
    return result


def git(repo, env, *args):
    result = subprocess.run(
        ["/usr/bin/git", "-c", "core.hooksPath=/dev/null", "-C", str(repo), *args],
        env=env, stdin=subprocess.DEVNULL, capture_output=True, timeout=10, check=True,
    )
    return result.stdout


def make_repo(repo, env):
    repo.mkdir()
    for relative, content in SOURCES.items():
        path = repo / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
    git(repo, env, "init", "--quiet", "--initial-branch=main")
    git(repo, env, "add", "--all")
    git(repo, env, "-c", "user.name=Coevon Fixture", "-c", "user.email=fixture@example.invalid",
        "commit", "--quiet", "-m", "Known no-reader kernel-tree overview inputs")


def snapshot(repo, env):
    return (
        git(repo, env, "rev-parse", "HEAD"),
        git(repo, env, "symbolic-ref", "HEAD"),
        git(repo, env, "for-each-ref", "--format=%(refname) %(objectname)"),
        git(repo, env, "worktree", "list", "--porcelain", "-z"),
        git(repo, env, "status", "--porcelain=v1", "-z", "--untracked-files=all"),
        git(repo, env, "ls-files", "--stage", "-z"),
        sha256(repo / ".git/index"),
        files(repo, excluding=(".git",)),
    )


def drafts(env):
    return sorted((Path(env["ARCHMAP_DESKTOP_STATE"]).parent / "maps").glob("*/arch-map.json"))


def check_draft(env, repo):
    matches = drafts(env)
    require(len(matches) == 1, f"Expected only the confirmed draft, found {len(matches)}")
    map_path = matches[0]
    require(map_path.resolve(strict=True) == map_path and not map_path.is_relative_to(repo),
            "Draft was not an external regular file in the isolated state directory")
    body = json.loads(map_path.read_text(encoding="utf-8"))
    require(isinstance(body, dict) and body.get("schema") == 2 and body.get("repo") == str(repo)
            and body.get("project") == repo.name and body.get("root", ".") == ".",
            "The persisted draft was not bound to the selected source")
    overview, draft = body.get("overview"), body.get("draft")
    require(isinstance(overview, dict) and overview.get("kind") == "source_tree",
            "Missing offline kernel-tree overview; an empty draft is not a pass for this fixture")
    require(isinstance(draft, dict) and draft.get("by") == "code" and draft.get("unreviewed")
            and body.get("history") == [],
            "The stored local draft was not explicitly unreviewed")
    tree = overview.get("tree")
    require(isinstance(tree, dict) and "main.c" in tree.get("init", []),
            "The overview is missing its independent, known fixture source")
    return map_path


def xcode_evidence(captured, root, app, *, tail_chars=5000, tail_lines=30):
    """Report only bounded evidence already collected for this failed fixture."""
    if isinstance(captured, bytes):
        captured = captured[-262144:].decode("utf-8", errors="replace")
    elif isinstance(captured, str):
        captured = captured[-262144:]
    else:
        captured = ""
    captured = ANSI.sub("", captured)
    stages = []
    for phase in PHASE.findall(captured):
        # XCTest logs the activity and our literal console marker together.
        if not stages or stages[-1] != phase:
            stages.append(phase)
    if stages:
        where = "Last XCTest checkpoints: " + ", ".join(stages[-12:])
    elif "Test Case '-[WorkflowUITests.FirstMapTests" in captured:
        where = "XCTest's case started; no native checkpoint was captured."
    else:
        where = "No XCTest case or native checkpoint was observed in the captured output."

    predicates = []
    for label, marker in (
        ("Return attempted", "pressing-default-cancel"),
        ("Return dispatch returned", "default-cancel-sheet-return-dispatched"),
        ("Return sheet dismissed", "default-cancel-sheet-dismissed"),
        ("Return unmapped view", "default-cancel-observed"),
        ("Escape attempted", "pressing-escape-cancel"),
        ("Escape dispatch returned", "escape-cancel-sheet-escape-dispatched"),
        ("Escape sheet dismissed", "escape-cancel-sheet-dismissed"),
        ("Escape unmapped view", "escape-cancel-observed"),
        ("explicit Create checkpoint", "confirming-offline-draft"),
    ):
        predicates.append(f"{label}={'observed' if marker in stages else 'not captured'}")

    # Only this disposable fixture's output is involved. Redact its local
    # paths and indent lines so they cannot become GitHub Actions commands.
    for path, label in ((str(root), "<fixture-root>"), (str(app), "<staged-app>")):
        captured = captured.replace(path, label)
        if path.startswith("/private/var/"):
            captured = captured.replace(path.removeprefix("/private"), label)
    lines = captured[-tail_chars:].splitlines()
    def inert(line):
        printable = "".join(c for c in line if c.isprintable())
        # Neutralize legacy markers even in the middle of a captured line.
        return printable.replace("##[", "# #[").replace("::", ": :")

    tail = "\n".join("  | " + inert(line) for line in lines[-tail_lines:] if line.strip())
    return (where + "\nLast predicate checkpoints: " + "; ".join(predicates) + ".\n"
            + ("Captured output tail:\n" + tail if tail else "No partial Xcode output was captured."))


def timeout_evidence(error, root, app):
    return (f"Xcode did not finish within {error.timeout} seconds; no native pass was recorded.\n"
            + xcode_evidence(error.stdout, root, app))


def run_xcode(launch, runner, build_env, root, app):
    try:
        return subprocess.run(launch, cwd=runner, env=build_env, stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=XCTEST_TIMEOUT,
                              encoding="utf-8", errors="replace")
    except subprocess.TimeoutExpired as error:
        raise ValueError(timeout_evidence(error, root, app)) from error


def bundle_hashes(paths):
    require(all(path.is_file() and path.resolve(strict=True) == path for path in paths),
            "A staged executable or Info.plist is no longer a canonical file")
    return {path: sha256(path) for path in paths}


def failed_draft_inventory(env, fixtures):
    # Observe only bounded, canonical files in the disposable state directory.
    # Absence here is not evidence that a request was never attempted.
    counts = dict.fromkeys(fixtures, 0)
    counts["other-or-unreadable"] = 0
    state = Path(env["ARCHMAP_DESKTOP_STATE"]).parent
    require(state.is_dir() and state.resolve(strict=True) == state, "Fixture state directory is not canonical")
    maps = state / "maps"
    try:
        present = stat.S_ISDIR(maps.lstat().st_mode)
    except FileNotFoundError:
        return counts
    require(present, "Fixture maps directory is not a directory")
    bindings = {str(repo): role for role, repo in fixtures.items()}
    for i, slot in enumerate(maps.iterdir()):
        require(i < 32, "Fixture draft inventory exceeds the diagnostic bound")
        if not stat.S_ISDIR(slot.lstat().st_mode):
            counts["other-or-unreadable"] += 1
            continue
        path = slot / "arch-map.json"
        try:
            info = path.lstat()
        except FileNotFoundError:
            continue
        try:
            require(stat.S_ISREG(info.st_mode) and path.resolve(strict=True) == path,
                    "Fixture draft is not a canonical file")
            with path.open("rb") as source:
                raw = source.read(1_048_577)
            require(len(raw) <= 1_048_576, "Fixture draft exceeds the diagnostic bound")
            body = json.loads(raw)
            repo = body.get("repo") if isinstance(body, dict) else None
            kind = bindings.get(repo, "other-or-unreadable") if isinstance(repo, str) else "other-or-unreadable"
        except (OSError, ValueError, RecursionError):
            kind = "other-or-unreadable"
        counts[kind] += 1
    return counts


def red_path_evidence(checks, env, fixtures):
    # Each read is independent: a corrupted snapshot must not hide the others
    # or cause the original XCTest failure to be replaced.
    states = []
    for label, read, before in checks:
        try:
            state = "unchanged" if read() == before else "CHANGED"
        except (OSError, ValueError, subprocess.SubprocessError):
            state = "unavailable"
        states.append(f"{label}={state}")
    try:
        drafts_seen = failed_draft_inventory(env, fixtures)
        draft_text = ", ".join(f"{key}={count}" for key, count in drafts_seen.items())
    except (OSError, ValueError):
        draft_text = "unavailable"
    return ("Red-path fixture snapshots (at observation time): " + "; ".join(states) + ".\n"
            + "Persisted fixture drafts: " + draft_text
            + " (not evidence of whether a request was attempted; no acceptance inferred).")


def device_inode(info):
    return info.st_dev, info.st_ino


def probe_file_info(info):
    require(stat.S_ISREG(info.st_mode) and info.st_uid == os.geteuid() and info.st_nlink == 1
            and stat.S_IMODE(info.st_mode) == 0o600, "Unsafe fixture observation file")
    return device_inode(info), info.st_size, info.st_mtime_ns, info.st_ctime_ns


@contextmanager
def own_sheet_probe(root, env, enabled):
    """Create a fresh fixture-only sink and hold a read-only descriptor to the original inode."""
    if not enabled:
        yield None
        return
    directory, fd = None, None
    try:
        tmp = root / "tmp"
        root_info = root.lstat()
        tmp_info = tmp.lstat()
        require(root.name.startswith("coevon-first-map-") and root.resolve(strict=True) == root
                and stat.S_ISDIR(root_info.st_mode) and root_info.st_uid == os.geteuid()
                and root_info.st_mode & 0o077 == 0, "Not a private disposable first-map root")
        require(tmp.resolve(strict=True) == tmp and env["TMPDIR"] == str(tmp)
                and stat.S_ISDIR(tmp_info.st_mode) and tmp_info.st_uid == os.geteuid(),
                "Not the fixture's original temporary directory")
        readonly = os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC
        directory = os.open(tmp, readonly | os.O_DIRECTORY)
        require(device_inode(os.fstat(directory)) == device_inode(tmp_info), "Fixture directory moved")
        fd = os.open(SHEET_PROBE_FILE, readonly | os.O_CREAT | os.O_EXCL, 0o600, dir_fd=directory)
        require(probe_file_info(os.fstat(fd))[1] == 0, "The new fixture observation file was not empty")
    except (OSError, ValueError):
        if fd is not None:
            os.close(fd)
        fd = None
    finally:
        if directory is not None:
            os.close(directory)
    if fd is None:
        yield None
        return
    try:
        # This literal is delivered only to the fixture app. It cannot pick a
        # path or influence the original UI/Host acceptance conditions.
        env[SHEET_PROBE_FLAG] = "1"
        yield fd, tmp / SHEET_PROBE_FILE
    finally:
        os.close(fd)


def parse_sheet_records(raw):
    require(len(raw) <= SHEET_PROBE_LIMIT, "Oversize fixture observation")
    if not raw:
        return {}
    require(raw.endswith(b"\n"), "Incomplete fixture observation")
    lines = raw.decode("utf-8").splitlines()
    require(1 <= len(lines) <= len(SHEET_PHASE_FIELDS), "Unexpected number of fixture observations")

    def unique_fields(pairs):
        values = {}
        for key, value in pairs:
            require(key not in values, "Duplicate fixture observation field")
            values[key] = value
        return values

    records = {}
    ordering = tuple(SHEET_PHASE_FIELDS)
    previous = -1
    for line in lines:
        record = json.loads(line, object_pairs_hook=unique_fields)
        require(isinstance(record, dict), "Not a fixture observation object")
        phase = record.get("phase")
        require(isinstance(phase, str) and phase in SHEET_PHASE_FIELDS, "Unknown fixture observation phase")
        index = ordering.index(phase)
        fields = SHEET_PHASE_FIELDS[phase]
        require(index > previous and set(record) == fields.keys() | {"version", "dialog", "phase"},
                "Unexpected or overlapping fixture observations")
        require(all(type(record[key]) is int and record[key] == 1 for key in ("version", "dialog")),
                "Wrong fixture observation version or dialog")
        for name, allowed in fields.items():
            value = record[name]
            require(type(value) is bool if allowed is bool else type(value) is str and value in allowed,
                    "Invalid fixture observation value")
        records[phase] = record
        previous = index
    # This is a fresh per-launch sink, so no pre-arm records can be
    # attributed to the current alert. A valid incomplete prefix stays usable.
    require("armed" in records, "Observation without the probe's first arm receipt")
    armed = records["armed"]["monitor_armed"]
    shown = records.get("presented", {}).get("monitor_armed") is True
    # The installed monitor may expire before the snapshot, but this
    # one-shot probe never installs a new one after the arm record.
    require(not shown or armed, "Presentation reports a monitor that was not armed")
    if "return-observed" in records:
        require(armed and shown, "Return observation without an armed sheet")
    if "completion" in records:
        end = records["completion"]
        require(end["presented"] == ("presented" in records) and end["return_observed"] == ("return-observed" in records),
                "Incomplete fixture observation trail")
    return records


def sheet_probe_evidence(receipt):
    if receipt is None:
        return "AppKit sheet observations (diagnostic only): not captured."
    fd, path = receipt
    try:
        before = probe_file_info(os.fstat(fd))
        require(before == probe_file_info(path.lstat()), "Fixture observation path changed")
        require(before[1] <= SHEET_PROBE_LIMIT, "Oversize fixture observation")
        raw = os.pread(fd, SHEET_PROBE_LIMIT + 1, 0)
        require(before == probe_file_info(os.fstat(fd)) == probe_file_info(path.lstat()) and len(raw) == before[1],
                "Fixture observation did not stay stable during capture")
        records = parse_sheet_records(raw)
    except (OSError, ValueError, RecursionError):
        return "AppKit sheet observations (diagnostic only): unusable; no UI outcome inferred."
    report = []
    for phase, label in (("armed", "Probe arming"), ("presented", "Presented sheet"),
                         ("return-observed", "Return event at app"), ("completion", "AppKit modal completion")):
        record = records.get(phase)
        fields = SHEET_PHASE_FIELDS[phase]
        values = ", ".join(f"{key}={record[key]}" for key in fields) if record else "not captured"
        report.append(f"{label}: {values}.")
    return "AppKit sheet observations (diagnostic only):\n" + "\n".join(report)


def smoke(app, root, *, observe_presented=False):
    env = environment(root)
    with own_sheet_probe(root, env, observe_presented) as receipt:
        try:
            smoke_fixture(app, root, env)
        finally:
            # Incomplete or missing diagnostics do not change the XCTest,
            # actual draft, and byte-for-byte fixture verdict above.
            if observe_presented:
                try:
                    print(sheet_probe_evidence(receipt), flush=True)
                except OSError:
                    # Reporting I/O must not mask an existing fixture failure.
                    pass


def smoke_fixture(app, root, env):
    sources = root / "Sources"
    sources.mkdir()
    fixtures = {"cancel": sources / CANCEL, "escape": sources / ESCAPE, "confirmed": sources / KERNEL}
    confirmed = fixtures["confirmed"]
    require(len(set(fixtures.values())) == 3, "The negative and positive fixtures must be distinct")
    for repo in fixtures.values():
        make_repo(repo, env)
    originals = {repo: snapshot(repo, env) for repo in fixtures.values()}
    original_git = {repo: files(repo / ".git") for repo in fixtures.values()}
    ledger = Path(env["ARCHMAP_TASK_ROOT"])
    before_ledger = files(ledger)
    require(not before_ledger and not drafts(env), "Fixture state was not empty initially")

    mac = app / "Contents" / "MacOS"
    paths = [mac / name for name in ("coevon-desktop", "coevon-host", "coevon")]
    require(all(p.is_file() and p.resolve(strict=True) == p and os.access(p, os.X_OK) for p in paths),
            "Preview must include its own desktop executable, CLI and native Rust Host")
    paths.append(app / "Contents" / "Info.plist")
    require(paths[-1].resolve(strict=True) == paths[-1], "Preview Info.plist must be inside the bundle")
    package = bundle_hashes(paths)
    # Preserve a full on-disk Git baseline, including refs/index and worktree
    # metadata. On red we can compare it without running Git against changed state.
    checks = []
    for role, repo in fixtures.items():
        checks.extend([
            (f"{role} source", lambda repo=repo: files(repo, excluding=(".git",)), originals[repo][-1]),
            (f"{role} Git", lambda repo=repo: files(repo / ".git"), original_git[repo]),
        ])
    checks.extend([
        ("task ledger", lambda: files(ledger), before_ledger),
        ("staged package", lambda: bundle_hashes(paths), package),
    ])

    runner = root / "runner"
    runner.mkdir()
    # Reuse only the existing, separately-built UI test target template.
    project = runner / "WorkflowUITests.xcodeproj"
    shutil.copytree(HERE / "workflow_ui" / project.name, project)
    shutil.copyfile(HERE / "beginner_first_map_ui" / "FirstMapTests.swift", runner / "WorkflowTests.swift")
    (runner / "fixture.json").write_text(json.dumps({
        "app": str(app),
        "sourceParent": str(sources),
        "cancel": fixtures["cancel"].name,
        "escape": fixtures["escape"].name,
        "confirmed": confirmed.name,
        "environment": env,
    }), encoding="utf-8")
    launch = ["/usr/bin/xcrun", "xcodebuild", "-project", str(project),
              "-scheme", "WorkflowUITests", "-configuration", "Debug",
              "-destination", "platform=macOS", "-parallel-testing-enabled", "NO",
              "-derivedDataPath", str(root / "derived"), "-resultBundlePath",
              str(root / "FirstMap.xcresult"), "test"]
    # Do not inherit model keys or GitHub tokens into Xcode or into the application it launches.
    build_env = {key: env[key] for key in ("PATH", "HOME", "TMPDIR", "LC_ALL")}
    if os.environ.get("DEVELOPER_DIR"):
        build_env["DEVELOPER_DIR"] = os.environ["DEVELOPER_DIR"]
    try:
        result = run_xcode(launch, runner, build_env, root, app)
        # A passing build alone cannot replace the exact completed XCTest method.
        completed = any("testCancelThenCreateRealOfflineDraft" in line and "passed (" in line
                        for line in (result.stdout or "").splitlines())
        if result.returncode or not completed:
            raise ValueError(f"The AppKit test did not pass (exit {result.returncode}); no native pass was recorded.\n"
                             + xcode_evidence(result.stdout, root, app, tail_chars=8000, tail_lines=55))

        check_draft(env, confirmed)
        for repo, before in originals.items():
            require(snapshot(repo, env) == before,
                    f"{repo.name}: source bytes, Git refs/index or worktree state changed")
            require(files(repo / ".git") == original_git[repo], f"{repo.name}: on-disk Git metadata changed")
        require(files(ledger) == before_ledger, "Drafting created or changed a task ledger")
        require(bundle_hashes(paths) == package, "The packaged app or its sidecars changed during the smoke")
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise ValueError(f"{error}\n{red_path_evidence(checks, env, fixtures)}") from error
    print("Packaged AppKit first map: plain Return and plain Escape each cancelled a separately "
          "selected source without a draft. Explicit Create alone produced the kernel overview in the "
          "staged Host. All source, Git, task ledger, and bundled binary snapshots were unchanged.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path, required=True, help="staged beginner preview directory")
    parser.add_argument("--observe-presented-sheet", action="store_true",
                        help="collect optional window observations from an instrumented diagnostic preview")
    args = parser.parse_args()
    if args.observe_presented_sheet:
        print("Optional diagnostic preview observations requested; not an ordinary preview receipt.", flush=True)
    try:
        require(sys.platform == "darwin", "A macOS GUI and Xcode are required; no pass was recorded")
        app = args.preview.resolve(strict=True) / "Coevon.app"
        require(app.is_dir() and app.resolve(strict=True) == app, "Expected the original staged Coevon.app")
        with tempfile.TemporaryDirectory(prefix="coevon-first-map-") as tmp:
            smoke(app, Path(tmp).resolve(strict=True), observe_presented=args.observe_presented_sheet)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f"First-map AppKit smoke failed: {error}\n")


if __name__ == "__main__":
    main()
