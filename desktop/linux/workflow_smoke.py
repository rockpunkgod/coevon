#!/usr/bin/env python3
"""Drive native GTK controls against the real host and disposable Git/SQLite fixtures.

Build coevon-host and the archmap-runtime example ledger_seed, then run:
    xvfb-run -a /usr/bin/python3 desktop/linux/workflow_smoke.py HOST LEDGER_SEED

The ledger example seeds deliveries and test results offline. This exercises the
real review and integration controls, not provider execution or Unix confinement.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
from types import SimpleNamespace

from coevon_desktop import Gio, GLib, Gtk, Window


class ObservedWindow(Window):
    """Record normal protocol errors without changing the window's behavior."""

    def __init__(self, *args):
        self.host_errors = []
        super().__init__(*args)

    def on_message(self, message):
        if message.get("error"):
            self.host_errors.append(message["error"])
        elif message.get("event") == "message" and message.get("tone") == "danger":
            self.host_errors.append(message.get("text"))
        super().on_message(message)


def git(repo, *args):
    return subprocess.check_output(
        ["git", "-C", str(repo), *args], text=True, timeout=20,
    ).strip()


def detail(window):
    buf = window.detail.get_buffer()
    return buf.get_text(buf.get_start_iter(), buf.get_end_iter(), False)


def wait(window, description, predicate):
    context = GLib.MainContext.default()
    deadline = time.monotonic() + 25
    while time.monotonic() < deadline:
        if predicate():
            return
        if context.pending():
            context.iteration(False)
        else:
            time.sleep(0.01)
    raise AssertionError(f"{description}: {window.status.get_text()}\n{detail(window)}")


def descendants(widget):
    yield widget
    if isinstance(widget, Gtk.Container):
        for child in widget.get_children():
            yield from descendants(child)


def dialog(window, button, interact):
    """Use the active real GTK dialog; fail if the clicked control never opens it."""
    wait(window, f"enable {button.get_label()}", button.is_sensitive)
    handled = []

    def respond():
        opened = [
            widget for widget in Gtk.Window.list_toplevels()
            if isinstance(widget, Gtk.Dialog) and widget.get_visible()
            and widget.get_transient_for() is window
        ]
        if not opened:
            return GLib.SOURCE_CONTINUE
        active = opened[0]
        response = Gtk.ResponseType.CANCEL
        try:
            assert len(opened) == 1
            response = interact(active)
            handled.append(None)
        except Exception as exc:
            handled.append(exc)
        active.response(response)
        return GLib.SOURCE_REMOVE

    timer = GLib.timeout_add(10, respond)
    button.clicked()
    if not handled:
        GLib.source_remove(timer)
        raise AssertionError(f"{button.get_label()} did not open a dialog")
    if handled[0]:
        raise handled[0]


def select(window, id_):
    # The same TreeView selection signal as clicking a row.
    wait(window, "enable the task picker", window.task_list.is_sensitive)
    row = next(row for row in window.rows if row[0] == id_)
    window.task_list.set_cursor(row.path, None, False)
    wait(window, f"load worktree {id_}", lambda: (window.task or {}).get("id") == id_)
    assert window.task["attempt"] == 1
    assert "Worktree:" in detail(window)
    return Path(window.task["path"]).resolve(strict=True)


def read_test(window, name):
    wait(window, "enable the recorded test button", window.tests_button.get_sensitive)
    window.tests_button.clicked()

    def reported():
        return any(row.get("name") == name for row in ((window.task or {}).get("tests") or {}).get("build", []))

    wait(window, f"read {name} evidence", reported)
    assert name in detail(window)
    return next(row for row in window.task["tests"]["build"] if row["name"] == name)


def load_changes(window, file):
    wait(window, f"enable Load changes for {file}", window.diff_button.is_sensitive)
    window.diff_button.clicked()
    wait(window, f"show {file} diff", lambda: (
        (window.task or {}).get("stamp")
        and file in window.task.get("changes", {}).get("files", [])
        and file in detail(window)
        and window.diff_button.is_sensitive()
    ))


def scoped_rounds(window, cases, unchanged):
    returned = select(window, cases["returned"])
    orphan = select(window, cases["orphan"])
    assert returned != orphan and window.task["next"] == "recover"
    paths = [returned / "returned.txt", orphan / "orphan.txt"]
    before = [p.read_bytes() for p in paths]
    button = window.round_button
    wait(window, "show the interrupted worktree control", button.get_mapped)
    dialog(window, button, lambda _: Gtk.ResponseType.CANCEL)
    assert window.task["next"] == "recover" and window.task["attempt"] == 1
    dialog(window, button, lambda _: Gtk.ResponseType.ACCEPT)
    wait(window, "recover without changing rounds", lambda: (
        window.task and window.task["next"] == "rework" and window.task["attempt"] == 1
        and button.is_sensitive()
    ))

    def retry(form, replace):
        entries = {w.get_placeholder_text(): w for w in descendants(form) if isinstance(w, Gtk.Entry)}
        confirm = form.get_widget_for_response(Gtk.ResponseType.ACCEPT)
        reason = entries["Reason for the new round"]
        reason.set_text("  ")
        assert not confirm.get_sensitive()
        reason.set_text("Preserve the worktree and recheck the returned change.")
        assert confirm.get_sensitive()
        if replace:
            toggle, = [w for w in descendants(form) if isinstance(w, Gtk.CheckButton)]
            toggle.set_active(True)
            actions = entries["Action limit (blank for no limit)"]
            actions.set_text("-1")
            assert not confirm.get_sensitive()
            actions.set_text("7")
            assert confirm.get_sensitive()
        return Gtk.ResponseType.ACCEPT

    for case in ("orphan", "returned"):
        if case == "returned":
            assert select(window, cases[case]) == returned
        assert window.task["next"] == "rework"
        wait(window, "show the new round control", button.get_mapped)
        dialog(window, button, lambda _: Gtk.ResponseType.CANCEL)
        assert window.task["attempt"] == 1
        dialog(window, button, lambda form: retry(form, case == "returned"))
        wait(window, f"reopen {case} without execution", lambda: (
            window.task and window.task["id"] == cases[case] and window.task["attempt"] == 2
            and window.task["next"] == "start" and window.interactive()
        ))
        assert not window.task["running"] and not window.task["receipt"] and not window.task["merge"]
        assert all(not stage["review"] for stage in window.task["stages"])
        if case == "returned":
            assert all(stage.get("limits") == {"actions": 7} for stage in window.task["stages"])
        assert not window.run_stage_button.is_sensitive()
        assert [p.read_bytes() for p in paths] == before
        unchanged()


def scoped_workflow(window, manifest):
    repo = Path(manifest["project"])
    cases = {item["case"]: item["id"] for item in manifest["fixtures"]}
    heads = git(repo, "rev-parse", "HEAD")
    map_bytes = Path(manifest["map"]).read_bytes()
    assert not git(repo, "status", "--porcelain")

    def unchanged():
        assert git(repo, "rev-parse", "HEAD") == heads
        assert not git(repo, "status", "--porcelain")
        assert Path(manifest["map"]).read_bytes() == map_bytes

    ids = {id_ for case, id_ in cases.items() if case != "foreign"}
    wait(window, "map a native window and receive this project's tasks", lambda: (
        window.get_mapped() and window.get_window() is not None
        and window.project and len(window.rows) == len(ids)
    ))
    assert {row[0] for row in window.rows} == ids
    assert Path(window.project["repo"]).resolve() == repo
    if hasattr(window, "worktrees_page"):
        window.pages.set_current_page(window.worktrees_page)
    wait(window, "show the native task list", window.task_list.get_mapped)
    assert "验收" in window.summary.get_text()
    scoped_rounds(window, cases, unchanged)
    missing = select(window, cases["missing"])
    assert not window.run_stage_button.get_sensitive()
    assert not window.accept_button.get_sensitive()
    assert window.task["executionBlocked"] == "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
    assert "Automated stages disabled" in detail(window)
    proof = read_test(window, "missing-check")
    assert proof["hasCommand"] is False and proof["exitCode"] is None and proof["report"] is None
    assert not (missing.parent / "test-results").exists()
    unchanged()

    stale = select(window, cases["stale"])
    assert stale != missing
    worktrees = git(repo, "worktree", "list", "--porcelain", "-z").split("\0")
    assert worktrees.count(f"worktree {stale}") == 1
    assert worktrees.count(f"worktree {missing}") == 1
    missing_text = (missing / "missing.txt").read_bytes()
    stale_text = (stale / "stale.txt").read_bytes()
    assert (stale / "missing.txt").read_bytes() != missing_text
    assert (missing / "stale.txt").read_bytes() != stale_text
    assert not window.task["tests"], "the previously selected worktree's tests must clear"
    assert read_test(window, "stale-check")["tone"] == "warn"
    load_changes(window, "stale.txt")
    # Complete-but-expired recorded review is refused by the actual host. The
    # window may instead make it unavailable earlier as long as it cannot apply.
    if window.accept_button.get_sensitive():
        previous_errors = len(window.host_errors)
        dialog(window, window.accept_button, lambda _: Gtk.ResponseType.ACCEPT)
        wait(window, "reject stale acceptance", lambda: (
            len(window.host_errors) > previous_errors
            and window.task and window.task.get("running") is None
        ))
    assert window.task["receipt"] is False and window.task["merge"] is None
    assert not window.confirm_merge_button.get_sensitive()
    unchanged()

    current = select(window, cases["not-applicable"])
    load_changes(window, "not-applicable.txt")
    dialog(window, window.manual_button, lambda _: Gtk.ResponseType.ACCEPT)
    assert "reason" in window.status.get_text().lower()
    assert window.task["next"] == "review"
    unchanged()

    def review(form):
        check, = [w for w in descendants(form) if isinstance(w, Gtk.CheckButton)]
        reason, = [w for w in descendants(form) if isinstance(w, Gtk.Entry)]
        check.set_active(True)
        reason.set_text("Compared the displayed fixture changes.")
        return Gtk.ResponseType.ACCEPT

    dialog(window, window.manual_button, review)
    wait(window, "manual review recorded", lambda: (window.task or {}).get("next") == "accept")
    # Recording the review changes the journal version. Ask for a fresh
    # reviewed snapshot rather than reusing the previous stamp.
    if not window.task.get("stamp"):
        load_changes(window, "not-applicable.txt")

    def verify_worktree(form):
        labels = "\n".join(w.get_text() for w in descendants(form) if isinstance(w, Gtk.Label))
        assert str(current) in labels and cases["not-applicable"] in labels and "Round 1" in labels
        assert "No itemized acceptance criteria" in labels
        return Gtk.ResponseType.ACCEPT

    dialog(window, window.accept_button, verify_worktree)
    wait(window, "verified preview, but not integration", lambda: (
        (window.task or {}).get("receipt") and window.task.get("merge")
    ))
    if not window.task.get("stamp"):
        load_changes(window, "not-applicable.txt")
    wait(window, "enable the confirmed snapshot control", window.confirm_merge_button.is_sensitive)
    assert window.task["receipt"] is True
    preview = window.task["merge"]
    assert preview["target"] == "qa-ledger" and preview["base"] == heads
    assert preview["files"] == ["not-applicable.txt"] and preview["external"] is None
    unchanged()

    def close_uncommitted_dialog(form):
        # A blank integration reason must not arm confirmation.
        assert not form.get_widget_for_response(Gtk.ResponseType.ACCEPT).get_sensitive()
        return Gtk.ResponseType.CLOSE

    dialog(window, window.confirm_merge_button, close_uncommitted_dialog)
    assert window.task["merge"]["snapshot"] == preview["snapshot"]
    unchanged()
    if hasattr(window, "discard_merge_button"):
        dialog(window, window.discard_merge_button, lambda _: Gtk.ResponseType.ACCEPT)
    else:
        dialog(window, window.confirm_merge_button, lambda _: Gtk.ResponseType.REJECT)
    wait(window, "discard preview", window.merge_preview_button.get_sensitive)
    assert not window.task["merge"]
    unchanged()

    window.merge_preview_button.clicked()
    wait(window, "fresh preview", lambda: (window.task or {}).get("merge"))
    if not window.task.get("stamp"):
        load_changes(window, "not-applicable.txt")
    wait(window, "enable the confirmed snapshot control", window.confirm_merge_button.is_sensitive)
    unchanged()
    message = "Apply the exact reviewed GTK fixture"

    def confirm(form):
        entry, = [w for w in descendants(form) if isinstance(w, Gtk.Entry)]
        entry.set_text(message)
        assert form.get_widget_for_response(Gtk.ResponseType.ACCEPT).get_sensitive()
        return Gtk.ResponseType.ACCEPT

    dialog(window, window.confirm_merge_button, confirm)
    wait(window, "integration completed", lambda: (
        ((window.task or {}).get("outcome") or {}).get("kind") == "merged"
    ))
    assert git(repo, "rev-parse", "HEAD^") == heads
    assert git(repo, "log", "-1", "--format=%s") == message
    assert git(repo, "diff", "--name-only", heads, "HEAD") == "not-applicable.txt"
    assert (current / "not-applicable.txt").read_bytes() == (repo / "not-applicable.txt").read_bytes()
    assert (missing / "missing.txt").read_bytes() == missing_text
    assert (stale / "stale.txt").read_bytes() == stale_text
    assert Path(manifest["map"]).read_bytes() == map_bytes
    assert not git(repo, "status", "--porcelain")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("host", type=Path)
    parser.add_argument("seed", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="coevon 验收 ") as temporary:
        root = Path(temporary).resolve()
        os.environ["COEVON_HOME"] = str(root / "coevon-home")
        os.environ["ARCHMAP_DESKTOP_STATE"] = str(root / "state" / "workspace.json")
        os.environ["ARCHMAP_EXTENSIONS"] = "strict"
        os.environ["GIT_CONFIG_NOSYSTEM"] = "1"
        os.environ["GIT_CONFIG_GLOBAL"] = os.devnull
        for name in ("ACTIVITY_ROOT", "DATA_DIR", "LEGACY_DATA_DIR"):
            os.environ["ARCHMAP_" + name] = str(root / name.lower())
        manifest = json.loads(subprocess.check_output(
            [str(args.seed.resolve(strict=True)), str(root / "fixture"), "--lifecycle"],
            text=True, encoding="utf-8", timeout=90,
        ))
        os.environ["ARCHMAP_TASK_ROOT"] = manifest["tasks"]
        app = Gtk.Application(application_id="io.github.rockpunkgod.Coevon.WorkflowSmoke",
                              flags=Gio.ApplicationFlags.NON_UNIQUE)
        assert app.register(None)
        window = ObservedWindow(app, SimpleNamespace(
            host=args.host.resolve(strict=True), map=Path(manifest["map"]), repo=Path(manifest["project"]),
        ))
        window.show_all()
        try:
            scoped_workflow(window, manifest)
        finally:
            window.closing()
            window.destroy()
            if window.host:
                assert window.host.proc.wait(timeout=15) == 0, "host did not close normally"
        print("GTK native window: native task selection, Git worktree isolation, read-only tests, "
              "recover and rework, stale review refusal, explicit review and integration passed")


if __name__ == "__main__":
    main()
