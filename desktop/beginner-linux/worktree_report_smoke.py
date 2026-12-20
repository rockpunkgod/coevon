"""Exercise staged Feature Map GTK task reports against a real, provider-free fixture host."""
import argparse
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace


CASES = {
    "missing": ("missing.txt", "+synthetic delivery: missing"),
    "stale": ("stale.txt", "+edited after the test and independent review"),
}


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def command(argv, *, timeout=10, env=None):
    return subprocess.check_output(argv, stdin=subprocess.DEVNULL, timeout=timeout, env=env)


def fixture_environment(root, display):
    keys = ("DISPLAY", "XAUTHORITY")
    env = {key: display[key] for key in keys if key in display}
    env.update(
        PATH="/usr/bin:/bin", LC_ALL="C.UTF-8", ARCHMAP_LANGUAGE="en", GDK_BACKEND="x11",
        GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull, GIT_ATTR_NOSYSTEM="1",
        GIT_OPTIONAL_LOCKS="0", GIT_TERMINAL_PROMPT="0",
    )
    for key, leaf in (
        ("HOME", "home"), ("TMPDIR", "tmp"), ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"), ("XDG_STATE_HOME", "state"),
        ("COEVON_HOME", "coevon"), ("ARCHMAP_DATA_DIR", "coevon-data"),
        ("ARCHMAP_LEGACY_DATA_DIR", "legacy"), ("ARCHMAP_ACTIVITY_ROOT", "activity"),
    ):
        path = root / leaf
        path.mkdir(mode=0o700)
        env[key] = str(path)
    env["ARCHMAP_DESKTOP_STATE"] = str(root / "workspace.json")
    return env


def fixture_paths(root, manifest):
    project, map_path, task_root = (Path(manifest[k]).resolve(strict=True) for k in ("project", "map", "tasks"))
    require(project == root / "project" and map_path == project / "docs/arch-map.json"
            and task_root == root / "tasks", "Ledger seed returned unexpected fixture roots")
    selected = {}
    for row in manifest["fixtures"]:
        if (case := row["case"]) not in CASES:
            continue
        task = row["id"]
        require(isinstance(task, str) and task.startswith("run-") and Path(task).name == task
                and case not in selected, "Unexpected fixture task identity")
        path = (task_root / task / "work").resolve(strict=True)
        require(path == task_root / task / "work" and path.is_dir(), "Fixture worktree escaped its task")
        selected[case] = (task, path)
    require(selected.keys() == CASES.keys() and len(set(selected.values())) == len(CASES),
            "Expected two distinct ledger worktrees")
    return project, map_path, task_root, selected


def git(path, *args):
    return command(["git", "-C", str(path), *args])


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def checkpoint(project, map_path, cases):
    def checkout_state(path):
        index_path = git(path, "rev-parse", "--path-format=absolute", "--git-path", "index").rstrip(b"\n")
        files = git(path, "ls-files", "--cached", "--others", "--exclude-standard", "-z").split(b"\0")
        file_bytes = {}
        for name in filter(None, files):
            file = path / os.fsdecode(name)
            require(file.resolve(strict=True).is_relative_to(path) and file.is_file(), "Not a fixture source file")
            file_bytes[name] = digest(file)
        return (git(path, "rev-parse", "HEAD"), git(path, "status", "--porcelain=v1", "-z"),
                git(path, "ls-files", "--stage", "-z"), digest(Path(os.fsdecode(index_path))), file_bytes)

    def ledger_state(path):
        uri = (path.parent / "v31.sqlite").as_uri() + "?mode=ro"
        with closing(sqlite3.connect(uri, uri=True, timeout=3)) as db:
            return (
                db.execute("SELECT task, rev, state FROM v31_tasks ORDER BY task").fetchall(),
                db.execute("SELECT task, seq, attempt, at, body FROM v31_activity ORDER BY task, seq").fetchall(),
            )

    return (
        git(project, "for-each-ref", "--format=%(refname)%00%(objectname)"),
        git(project, "worktree", "list", "--porcelain", "-z"), checkout_state(project), digest(map_path),
        {case: (checkout_state(path), ledger_state(path)) for case, (_, path) in cases.items()},
    )


def displayed(buffer):
    return buffer.get_text(buffer.get_start_iter(), buffer.get_end_iter(), True)


def diff_matches(task, task_id, path, filename, addition, other_addition):
    changes = task.get("changes")
    if not isinstance(changes, dict):
        return False
    body = changes.get("diff")
    return (task.get("id") == task_id and task.get("path") == str(path) and
            type(task.get("attempt")) is int and task["attempt"] == 1 and
            changes.get("files") == [filename] and changes.get("truncated") is False and
            isinstance(body, str) and addition in body.splitlines() and other_addition not in body.splitlines())


EXPORT_TAIL = "+END isolated full diff fixture"


def verify_full_export(window, wait, cases, task_id, path, filename, added, other_added):
    text = displayed(window.report.get_buffer())
    changes = window.current_report()["changes"]
    require(changes["files"] == [filename] and changes["truncated"] is True
            and "Worktree diff preview · truncated" in text and added in text.splitlines()
            and EXPORT_TAIL not in text and other_added not in text, "Expected only the bounded large-diff preview")
    task_root = path.parent.parent
    def artifacts():
        return {file: digest(file) for file in task_root.glob("*/changes-*.diff")}

    before = artifacts()
    require(not before and window.export_diff.get_sensitive(), "A read wrote an export or explicit export is disabled")
    expected = git(path, "diff", "--no-ext-diff", "--no-textconv", "HEAD", "--", filename)
    require(len(expected) > 48 * 1024 and EXPORT_TAIL.encode() in expected.splitlines(),
            "The independent fixture diff does not exceed the host's preview limit")
    window.export_diff.clicked()
    wait(lambda: window.report_pending is None and window.report_export is not None, "Export the full selected diff")
    saved = Path(window.report_export[1])
    require(saved.is_absolute() and saved.parent == path.parent and saved.is_file() and not saved.is_symlink()
            and set(artifacts()) == {saved} and saved.read_bytes() == expected
            and str(saved) in displayed(window.report.get_buffer()),
            "Expected one new byte-exact full diff in the selected task folder and a matching visible receipt")
    other_id = next(task for task, _ in cases.values() if task != task_id)
    require(window.tasks.set_active_id(other_id) and window.report_export is None
            and str(saved) not in displayed(window.report.get_buffer()) and not window.export_diff.get_sensitive(),
            "The export receipt survived a worktree switch")


def verify_window(preview, project, map_path, cases, export_only):
    sidecars = (preview / "libexec").resolve(strict=True)
    require(sidecars.parent == preview, "Expected staged GTK sidecars")
    sys.path.insert(0, str(sidecars))
    from coevon_desktop import Desktop, GLib, Gtk, Host

    require(Gtk.init_check(None)[0], "An isolated GTK display is required")
    pairs = (("missing", "stale"),) if export_only else (("missing", "stale"), ("stale", "missing"), ("missing", "stale"))
    expected = [("openProject", {"map": str(map_path), "repo": str(project)})]
    for current, _ in pairs:
        expected.extend((("openTask", {"id": cases[current][0]}), ("taskDiff", {})))
    if export_only:
        expected.append(("exportTaskDiff", {"seen": {"task": cases["missing"][0], "attempt": 1}}))
    calls = []
    sent = Host.send

    def record(self, request_id, method, params):
        # Reject an unexpected outbound call before it reaches the Rust host.
        call = (method, params)
        index = len(calls)
        calls.append(call)
        # GLib may log a callback exception and continue. Retain even a
        # rejected attempt so the final comparison cannot pass.
        require(index < len(expected) and call == expected[index], "Unexpected GUI request")
        return sent(self, request_id, method, params)

    # Run from staged code. Only record/limit the UI-to-host requests in this
    # fixture-specific process; never replace responses or simulate the host.
    Host.send = record
    app = Desktop(SimpleNamespace(cli=sidecars / "coevon", host=sidecars / "coevon-host", map=map_path, repo=project))
    require(app.register() and not app.get_is_remote(), "Could not register an isolated GTK application")
    app.activate()
    window = app.window
    context = GLib.MainContext.default()

    def wait(condition, label):
        deadline = time.monotonic() + 12
        while time.monotonic() < deadline:
            while context.pending() and time.monotonic() < deadline:
                context.iteration(False)
            if condition():
                return
            time.sleep(.015)
        raise AssertionError(f"{label}: {window.notice.get_text()[:300]}")

    try:
        wait(lambda: window.bound() and window.get_visible(), "Open the staged feature map")
        window.tabs.set_current_page(2)
        for current, other in pairs:
            task_id, path = cases[current]
            filename, added = CASES[current]
            _, other_added = CASES[other]
            require(window.tasks.set_active_id(task_id), "Selected fixture task was absent")
            require(not window.read_diff.get_sensitive() and other_added not in displayed(window.report.get_buffer()),
                    "Obsolete worktree diff survived the selection change")
            window.open_task.clicked()
            wait(lambda: window.report_pending is None and window.read_diff.get_sensitive(),
                 "Load selected Rust task")
            selected = window.current_report()
            require(selected and (selected.get("id"), selected.get("path"), selected.get("attempt"))
                    == (task_id, str(path), 1), "Opened the wrong worktree or round")
            require("Worktree diff preview" not in displayed(window.report.get_buffer()),
                    "Opening the report unexpectedly displayed an old diff")
            window.read_diff.clicked()
            wait(lambda: window.report_pending is None and window.report_diff is not None, "Read the selected diff")
            if export_only:
                verify_full_export(window, wait, cases, task_id, path, filename, added, other_added)
                continue
            text = displayed(window.report.get_buffer())
            require(diff_matches(window.current_report(), task_id, path, filename, added, other_added)
                    and "Worktree diff preview" in text and added in text.splitlines()
                    and other_added not in text.splitlines(), "The diff crossed worktree or round boundaries")
    finally:
        app.stop()
        if window.host:
            window.host.reap()
        Host.send = sent
    require(window.host is not None and window.host.child.returncode == 0, "The Rust fixture host did not close")
    require(calls == expected, "A click sent extra or unbound host requests")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path, required=True)
    parser.add_argument("--seed", type=Path, required=True)
    parser.add_argument("--export-only", action="store_true",
                        help="Exercise one explicit full-diff export in a fresh isolated fixture")
    args = parser.parse_args()
    # Forward only the isolated display, never CI credentials, to the second process.
    caller_env = {k: os.environ[k] for k in ("DISPLAY", "XAUTHORITY") if k in os.environ}
    caller_env.update(PATH="/usr/bin:/bin", LC_ALL="C.UTF-8")
    preview, seed = args.preview.resolve(strict=True), args.seed.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="coevon-worktree-report-") as tmp:
        root = Path(tmp).resolve()
        env = fixture_environment(root, os.environ)
        ledger = root / "ledger"
        manifest = json.loads(command([str(seed), str(ledger)], timeout=60, env=env))
        project, map_path, task_root, cases = fixture_paths(ledger, manifest)
        env["ARCHMAP_TASK_ROOT"] = str(task_root)
        # GTK and its bundled CLI/host inherit only the isolated fixture env.
        os.environ.clear()
        os.environ.update(env)
        if args.export_only:
            target = cases["missing"][1] / CASES["missing"][0]
            with target.open("a", encoding="utf-8") as out:
                for i in range(4000):
                    print(f"Full Git diff isolated export fixture line {i:04d}.", file=out)
                print(EXPORT_TAIL[1:], file=out)
        before = checkpoint(project, map_path, cases)
        try:
            verify_window(preview, project, map_path, cases, args.export_only)
        finally:
            require(checkpoint(project, map_path, cases) == before,
                    "Inspecting worktree reports changed source, Git refs/index or logical ledger rows")
    if args.export_only:
        print("GTK real host: explicit export wrote one byte-exact full diff in its own task folder; "
              "inspected source, refs/index and ledger rows unchanged.")
    else:
        print("GTK real host: three bound worktree diff reads; inspected source, refs/index and task ledger rows unchanged.",
              flush=True)
        # A second GTK process, host, home and fixture keep this explicit write
        # entirely separate from the seven read-only calls verified above.
        subprocess.run([sys.executable, "-I", "-B", str(Path(__file__).resolve()), "--preview", str(preview),
                        "--seed", str(seed), "--export-only"], env=caller_env, check=True, timeout=150)


if __name__ == "__main__":
    main()
