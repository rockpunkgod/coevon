"""Drive the staged beginner AppKit first-map flow with a separate XCTest runner.

No test flags, direct host RPC, provider, user project, or signing identity
are needed. Run on a macOS host with Xcode and an interactive GUI session:

    python3 -I -B desktop/macos/beginner_first_map_smoke.py --preview "$PREVIEW"
"""
import argparse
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
KERNEL = "First Map Kernel Fixture"
XCTEST_TIMEOUT = 300
ANSI = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
PHASE = re.compile(r"\bCOEVON_FIRST_MAP_PHASE ([a-z][a-z-]{0,47})\b")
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
        ("Return sheet dismissed", "default-cancel-sheet-dismissed"),
        ("Return unmapped view", "default-cancel-observed"),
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


def failed_draft_inventory(env, cancel, confirmed):
    # Observe only bounded, canonical files in the disposable state directory.
    # Absence here is not evidence that a request was never attempted.
    counts = {"cancel": 0, "confirmed": 0, "other-or-unreadable": 0}
    state = Path(env["ARCHMAP_DESKTOP_STATE"]).parent
    require(state.is_dir() and state.resolve(strict=True) == state, "Fixture state directory is not canonical")
    maps = state / "maps"
    try:
        present = stat.S_ISDIR(maps.lstat().st_mode)
    except FileNotFoundError:
        return counts
    require(present, "Fixture maps directory is not a directory")
    bindings = {str(cancel): "cancel", str(confirmed): "confirmed"}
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


def red_path_evidence(checks, env, cancel, confirmed):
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
        drafts_seen = failed_draft_inventory(env, cancel, confirmed)
        draft_text = ", ".join(f"{key}={count}" for key, count in drafts_seen.items())
    except (OSError, ValueError):
        draft_text = "unavailable"
    return ("Red-path fixture snapshots (at observation time): " + "; ".join(states) + ".\n"
            + "Persisted fixture drafts: " + draft_text
            + " (not evidence of whether a request was attempted; no acceptance inferred).")


def smoke(app, root):
    env = environment(root)
    sources = root / "Sources"
    sources.mkdir()
    cancel, confirmed = sources / CANCEL, sources / KERNEL
    for repo in (cancel, confirmed):
        make_repo(repo, env)
    originals = {repo: snapshot(repo, env) for repo in (cancel, confirmed)}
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
    for role, repo in (("cancel", cancel), ("confirmed", confirmed)):
        checks.extend([
            (f"{role} source", lambda repo=repo: files(repo, excluding=(".git",)), originals[repo][-1]),
            (f"{role} Git", lambda repo=repo: files(repo / ".git"), files(repo / ".git")),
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
        "cancel": cancel.name,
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
        require(files(ledger) == before_ledger, "Drafting created or changed a task ledger")
        require(bundle_hashes(paths) == package, "The packaged app or its sidecars changed during the smoke")
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise ValueError(f"{error}\n{red_path_evidence(checks, env, cancel, confirmed)}") from error
    print("Packaged AppKit first map: cancelled control produced no map; confirmed kernel overview "
          "came from the staged Host; source, Git, task ledger, and bundled binaries unchanged.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path, required=True, help="staged beginner preview directory")
    args = parser.parse_args()
    try:
        require(sys.platform == "darwin", "A macOS GUI and Xcode are required; no pass was recorded")
        app = args.preview.resolve(strict=True) / "Coevon.app"
        require(app.is_dir() and app.resolve(strict=True) == app, "Expected the original staged Coevon.app")
        with tempfile.TemporaryDirectory(prefix="coevon-first-map-") as tmp:
            smoke(app, Path(tmp).resolve(strict=True))
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f"First-map AppKit smoke failed: {error}\n")


if __name__ == "__main__":
    main()
