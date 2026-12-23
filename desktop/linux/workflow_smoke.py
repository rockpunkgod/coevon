#!/usr/bin/env python3
"""Drive native GTK controls against the real host and disposable Git/SQLite fixtures.

Build coevon-host and the archmap-runtime example ledger_seed, then run:
    xvfb-run -a /usr/bin/python3 desktop/linux/workflow_smoke.py HOST LEDGER_SEED

The ledger example seeds deliveries and test results offline. The review and
integration checkpoint crosses two real GTK/host processes, never a provider.
Two opt-in worktrees additionally carry real saved checks from their second
stage so that GUI readback at acceptance cannot fall back to the first stage.
"""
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

from coevon_desktop import Gio, GLib, Gtk, Window


class ObservedWindow(Window):
    """Record normal protocol errors without changing the window's behavior."""

    def __init__(self, *args):
        self.host_errors = []
        self.replies = {}
        self.sent_actions = []
        super().__init__(*args)

    def action(self, method, params=None):
        request_id = super().action(method, params)
        if request_id is not None:
            self.sent_actions.append((method, params))
        return request_id

    def on_message(self, message):
        if "id" in message:
            self.replies[message["id"]] = message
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


def integration_guidance(window):
    return [line for line in detail(window).splitlines()
            if line == "Integration review" or line.startswith("Waiting for you · ")]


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


def read_test(window, name, stage="build"):
    def select_stage(form):
        choice, = [w for w in descendants(form) if isinstance(w, Gtk.ComboBoxText)]
        assert choice.set_active_id(stage)
        labels = "\n".join(w.get_text() for w in descendants(form) if isinstance(w, Gtk.Label))
        assert "does not run tests" in labels and window.task["path"] in labels
        return Gtk.ResponseType.ACCEPT

    dialog(window, window.tests_button, select_stage)

    def reported():
        task = window.task or {}
        reports = (task.get("tests") or {}).get(stage, [])
        return not task.get("running") and any(row.get("name") == name for row in reports)

    wait(window, f"read {name} evidence", reported)
    assert f"Recorded tests · {stage} (round {window.task['attempt']}, last read)" in detail(window)
    assert name in detail(window)
    return next(row for row in window.task["tests"][stage] if row["name"] == name)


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


def scoped_revert(window, manifest, cases, original_head, task_path):
    repo = Path(manifest["project"])
    project_map = Path(manifest["map"])
    map_bytes = project_map.read_bytes()
    id_ = cases["not-applicable"]
    integrated = git(repo, "rev-parse", "HEAD")
    proof = (task_path / "not-applicable.txt").read_bytes()
    other = select(window, cases["missing"])
    other_bytes = (other / "missing.txt").read_bytes()
    assert not window.revert_button.get_visible()
    assert select(window, id_) == task_path
    assert window.task["next"] == "done" and window.task.get("stamp") is None
    button = window.revert_button
    wait(window, "enable revert without loading changes", button.get_mapped)

    later = repo / "later work.txt"
    later.write_bytes(b"Independent work after integration.\n")
    git(repo, "add", "--", later.name)
    git(repo, "commit", "-qm", "Keep a later change outside the reverted files")
    head = git(repo, "rev-parse", "HEAD")
    assert git(repo, "rev-parse", "HEAD^") == integrated

    def worktrees():
        return {line for line in git(repo, "worktree", "list", "--porcelain", "-z").split("\0")
                if line.startswith("worktree ")}

    trees = worktrees()

    def prepare(ready):
        wait(window, "allow preparation", button.is_sensitive)
        button.clicked()
        wait(window, "return a host revert preview", lambda: (
            (window.task or {}).get("revert") and button.is_sensitive()
        ))
        view = window.task["revert"]
        assert view["ready"] is ready and view["target"] == "qa-ledger"
        assert git(repo, "rev-parse", "HEAD") == head
        return view

    def cancelled():
        wait(window, "cancel the revert and remove its temporary worktree", lambda: (
            window.task and not window.task.get("revert") and button.is_sensitive() and worktrees() == trees
        ))
        assert git(repo, "rev-parse", "HEAD") == head

    dirty = repo / "uncommitted draft.txt"
    dirty.write_bytes(b"Must not be moved or modified.\n")
    blocked = prepare(False)
    assert blocked["why"] and dirty.name in blocked["files"]

    def read_blocker(form):
        labels = "\n".join(w.get_text() for w in descendants(form) if isinstance(w, Gtk.Label))
        assert blocked["why"] in labels and dirty.name in labels
        assert form.get_widget_for_response(Gtk.ResponseType.ACCEPT) is None
        return Gtk.ResponseType.CANCEL

    dialog(window, button, read_blocker)
    cancelled()
    assert dirty.read_bytes() == b"Must not be moved or modified.\n"
    dirty.unlink()
    assert not git(repo, "status", "--porcelain")
    preview = prepare(True)
    assert preview["files"] == ["not-applicable.txt"] and preview["external"] is False
    assert len(worktrees() - trees) == 1

    def review(form, response):
        text = "\n".join(w.get_text() for w in descendants(form) if isinstance(w, Gtk.Label))
        assert all(x in text for x in (id_, str(task_path), "qa-ledger", "not-applicable.txt", preview["message"]))
        field, = [w for w in descendants(form) if isinstance(w, Gtk.Entry)]
        confirm = form.get_widget_for_response(Gtk.ResponseType.ACCEPT)
        field.set_text("  ")
        assert not confirm.get_sensitive()
        if response == Gtk.ResponseType.ACCEPT:
            field.set_text("Only undo the reviewed integration; keep the subsequent commit.")
            assert confirm.get_sensitive()
        return response

    dialog(window, button, lambda form: review(form, Gtk.ResponseType.CANCEL))
    cancelled()

    # Navigation drops a prepared form. An older dialog must never confirm
    # against the now-selected worktree, even after an explicit response.
    preview = prepare(True)

    def select_away(form):
        decision = review(form, Gtk.ResponseType.ACCEPT)
        assert select(window, cases["missing"]) == other
        return decision

    dialog(window, button, select_away)
    assert "preview changed" in window.status.get_text()
    assert not button.get_visible() and worktrees() == trees
    assert git(repo, "rev-parse", "HEAD") == head
    assert select(window, id_) == task_path
    assert not window.task.get("revert")

    preview = prepare(True)
    dialog(window, button, lambda form: review(form, Gtk.ResponseType.ACCEPT))
    wait(window, "verify the revert receipt for the original integration", lambda: (
        ((window.task or {}).get("outcome") or {}).get("kind") == "merge_reverted"
    ))
    assert window.task["outcome"]["commit"] == integrated
    assert "Integration reverted." in detail(window)
    assert not button.get_visible() and not button.is_sensitive()
    assert git(repo, "rev-parse", "HEAD^") == head
    assert git(repo, "log", "-1", "--format=%B") == preview["message"].strip()
    assert git(repo, "diff", "--name-only", head, "HEAD") == "not-applicable.txt"
    assert git(repo, "diff", original_head, "HEAD", "--", "not-applicable.txt") == ""
    assert later.read_bytes() == b"Independent work after integration.\n"
    assert (task_path / "not-applicable.txt").read_bytes() == proof
    assert (other / "missing.txt").read_bytes() == other_bytes
    assert project_map.read_bytes() == map_bytes and not git(repo, "status", "--porcelain")
    select(window, cases["missing"])
    assert worktrees() == trees


def open_fixture(window, manifest):
    repo = Path(manifest["project"])
    cases = {item["case"]: item["id"] for item in manifest["fixtures"]}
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
    return repo, cases


def git_snapshot(repo, paths, files):
    checkouts = {"target": repo, **{case: Path(path) for case, path in paths.items()}}
    return {
        "registrations": git(repo, "worktree", "list", "--porcelain", "-z"),
        "checkouts": {
            case: {
                "head": git(path, "rev-parse", "HEAD"),
                "shared_git": git(path, "rev-parse", "--path-format=absolute", "--git-common-dir"),
                # Compare index contents, not mutable stat-cache metadata.
                "index": git(path, "ls-files", "--stage", "-z"),
                "status": git(path, "status", "--porcelain", "-z"),
            }
            for case, path in checkouts.items()
        },
        "files": {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in files},
    }


def git_checkpoint(manifest, paths):
    files = [Path(manifest["map"]), Path(paths["missing"]) / "cold-reopen-witness.txt"]
    files.extend(Path(path) / f"{case}.txt" for case, path in paths.items())
    return git_snapshot(Path(manifest["project"]), paths, files)


def merge_authorizations(worktree):
    uri = (worktree.parent / "v31.sqlite").as_uri() + "?mode=ro"
    with closing(sqlite3.connect(uri, uri=True)) as db:
        return db.execute(
            "SELECT COUNT(*) FROM v31_activity WHERE json_extract(body, '$.kind') = 'merge_requested'"
        ).fetchone()[0]


def scoped_saved_test_stages(window, manifest, cases):
    names = ("stage-proof-one", "stage-proof-two")
    stage_id, test_name = "validate", "validate-delivery-file"

    def open_case(case):
        path = select(window, cases[case])
        task = window.task
        assert task["next"] == "accept" and task["suggested"] == "build"
        assert task["stamp"] is None and task["receipt"] is False and task["merge"] is None
        assert task["executionBlocked"] == "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
        assert not task["running"] and not task["tests"]
        assert [(stage["id"], stage["requiredTests"]) for stage in task["stages"]] == [
            ("build", []), (stage_id, [test_name]),
        ]
        assert all(stage["review"]["passed"] for stage in task["stages"])
        assert window.tests_button.is_sensitive() and not window.accept_button.is_sensitive()
        return path

    paths = {name: open_case(name) for name in names}
    assert len(set(paths.values())) == 2
    reports = {}
    files = [Path(manifest["map"])]
    for case, path in paths.items():
        report, = (path.parent / "test-results").glob("test-*.log")
        reports[case] = report
        files.extend((report, path / f"{case}.txt", path / f"{case}-validated.txt"))

    def snapshot():
        journals = {}
        for case, path in paths.items():
            uri = (path.parent / "v31.sqlite").as_uri() + "?mode=ro"
            with closing(sqlite3.connect(uri, uri=True)) as db:
                rows = db.execute("SELECT seq, attempt, body FROM v31_activity ORDER BY seq").fetchall()
            events = [json.loads(body) for _, _, body in rows]
            checked = [event for event in events if event["kind"].startswith("test_")]
            assert [event["kind"] for event in checked] == ["test_command", "test_started", "test_finished"]
            assert all(event["stage_id"] == stage_id for event in checked)
            assert all(event["kind"] != "merge_requested" for event in events)
            journals[case] = rows
        return git_snapshot(Path(manifest["project"]), paths, files), journals

    before = snapshot()
    for case, other in (names, names[::-1]):
        assert open_case(case) == paths[case]
        count = len(window.sent_actions)
        proof = read_test(window, test_name, stage_id)
        assert window.sent_actions[count:] == [("runTask", {
            "seen": {"task": cases[case], "attempt": 1},
            "run": {"action": "tests", "stage": stage_id},
        })]
        assert proof["tone"] == "success" and proof["exitCode"] == 0 and proof["hasCommand"] is True
        assert set(window.task["tests"]) == {stage_id}
        assert Path(proof["report"]).resolve(strict=True) == reports[case]
        assert str(reports[case]) in detail(window) and str(reports[other]) not in detail(window)
        assert window.task["stamp"] is None and window.task["receipt"] is False
        assert not window.confirm_merge_button.is_sensitive()
        assert snapshot() == before
    assert open_case(names[0]) == paths[names[0]], "a different task cannot keep the last-read test rows"


def scoped_workflow(window, manifest):
    repo, cases = open_fixture(window, manifest)
    heads = git(repo, "rev-parse", "HEAD")
    map_bytes = Path(manifest["map"]).read_bytes()
    assert not git(repo, "status", "--porcelain")

    def unchanged():
        assert git(repo, "rev-parse", "HEAD") == heads
        assert not git(repo, "status", "--porcelain")
        assert Path(manifest["map"]).read_bytes() == map_bytes

    scoped_saved_test_stages(window, manifest, cases)
    unchanged()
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
    assert not integration_guidance(window), "a pending confirmation is not a cold wait"
    unchanged()

    # A sibling worktree has distinct staged and unstaged contents to make the
    # index/working-directory preservation check meaningful.
    witness = missing / "cold-reopen-witness.txt"
    witness.write_bytes(b"Sibling stage must survive closing the app.\n")
    git(missing, "add", "--", witness.name)
    witness.write_bytes(b"Sibling draft must also survive.\n")
    paths = {"not-applicable": str(current), "missing": str(missing), "stale": str(stale)}
    before = git_checkpoint(manifest, paths)
    assert merge_authorizations(current) == 0
    draft = "Discard this reason when the preview window closes."

    def close_uncommitted_dialog(form):
        confirm = form.get_widget_for_response(Gtk.ResponseType.ACCEPT)
        assert not confirm.get_sensitive()
        field, = [w for w in descendants(form) if isinstance(w, Gtk.Entry)]
        field.set_text(draft)
        assert confirm.get_sensitive()
        # The dialog is armed, but never authorized.
        return Gtk.ResponseType.CLOSE

    dialog(window, window.confirm_merge_button, close_uncommitted_dialog)
    assert window.task["merge"]["snapshot"] == preview["snapshot"]
    assert git_checkpoint(manifest, paths) == before and merge_authorizations(current) == 0
    return {"paths": paths, "git": before, "snapshot": preview["snapshot"], "reason": draft}


def reopen_workflow(window, manifest, checkpoint):
    repo, cases = open_fixture(window, manifest)
    paths = checkpoint["paths"]
    heads = checkpoint["git"]["checkouts"]["target"]["head"]
    map_bytes = Path(manifest["map"]).read_bytes()
    for case in ("missing", "stale", "not-applicable"):
        # Count the real transport, not just Window.action: selection itself
        # sends openTask directly. Rendering may not also request a diff.
        request = window.host.next_id
        assert select(window, cases[case]) == Path(paths[case])
        assert window.host.next_id == request + 1
        assert window.replies[request + 1] == {"id": request + 1, "result": None}
        assert f"Worktree: {paths[case]}" in detail(window)
        if case != "not-applicable":
            assert not integration_guidance(window)
    missing, stale, current = (Path(paths[case]) for case in ("missing", "stale", "not-applicable"))
    missing_text = (missing / "missing.txt").read_bytes()
    stale_text = (stale / "stale.txt").read_bytes()

    def unchanged():
        assert git_checkpoint(manifest, paths) == checkpoint["git"]
        assert merge_authorizations(current) == 0

    # Acceptance is durable, but the old host's preview and draft are not.
    assert window.task["receipt"] is True and window.task["next"] == "merge"
    assert not window.task.get("merge") and not window.confirm_merge_button.is_sensitive()
    project, decisions = window.integration_decisions
    assert project == window.project_binding()
    decision, = [item for item in decisions if item["kind"] == "task" and item["target"] == {
        "page": "tasks", "task": cases["not-applicable"],
    }]
    # Host titles are localized. Compare with the actual decision for this task.
    expected_hint = ["Waiting for you · " + decision["title"]]
    assert integration_guidance(window) == expected_hint
    assert "Choose Load changes, then Prepare merge preview." in detail(window)
    assert "The original target checkout must be clean" in detail(window)
    assert "do not confirm an old preview" in detail(window)
    request = window.host.next_id
    load_changes(window, "not-applicable.txt")
    assert window.host.next_id == request + 1  # only the existing explicit taskDiff
    assert integration_guidance(window) == expected_hint
    assert "Choose Prepare merge preview to recheck the current snapshot." in detail(window)
    assert "Choose Load changes, then Prepare merge preview." not in detail(window)
    assert not window.confirm_merge_button.is_sensitive()
    window.confirm_merge_button.clicked()
    assert window.pending_action is None

    # The wire reply has a localized error, not a machine-readable code.
    # Pin this test host's language and verify it before checking the guard.
    language = window.host.call("setLanguage", {"code": "en"})
    assert language is not None
    wait(window, "select deterministic host error language", lambda: language in window.replies)
    assert window.replies[language] == {"id": language, "result": {"language": "en"}}
    stale_confirmation = window.host.call("runTask", {
        "seen": {"task": cases["not-applicable"], "attempt": 1},
        "run": {"action": "merge", "snapshot": checkpoint["snapshot"],
                "message": checkpoint["reason"], "external": False},
    })
    assert stale_confirmation is not None
    wait(window, "new host refuses the exact old confirmation", lambda: stale_confirmation in window.replies)
    refusal = window.replies[stale_confirmation]
    assert refusal == {
        "id": stale_confirmation,
        "error": "What will be merged has changed; review it again.",
    }, refusal
    assert not window.task.get("merge") and not window.task.get("outcome")
    unchanged()

    wait(window, "enable a new integration preview", window.merge_preview_button.is_sensitive)
    window.merge_preview_button.clicked()
    wait(window, "new host preview", lambda: (window.task or {}).get("merge"))
    assert not integration_guidance(window)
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
    assert merge_authorizations(current) == 1
    assert (current / "not-applicable.txt").read_bytes() == (repo / "not-applicable.txt").read_bytes()
    assert (missing / "missing.txt").read_bytes() == missing_text
    assert (stale / "stale.txt").read_bytes() == stale_text
    assert Path(manifest["map"]).read_bytes() == map_bytes
    assert not git(repo, "status", "--porcelain")
    scoped_revert(window, manifest, cases, heads, current)


def window_process(host, phase):
    request = json.load(sys.stdin)
    manifest = request["manifest"]
    fixture = Path(os.environ["COEVON_WORKFLOW_FIXTURE"]).resolve(strict=True)
    assert Path(manifest["project"]).resolve(strict=True) == fixture / "project"
    assert Path(manifest["map"]).resolve(strict=True) == fixture / "project/docs/arch-map.json"
    assert Path(manifest["tasks"]).resolve(strict=True) == fixture / "tasks"
    assert Path(os.environ["ARCHMAP_TASK_ROOT"]).resolve(strict=True) == fixture / "tasks"
    app = Gtk.Application(application_id="io.github.rockpunkgod.Coevon.WorkflowSmoke",
                          flags=Gio.ApplicationFlags.NON_UNIQUE)
    assert app.register(None)
    window = ObservedWindow(app, SimpleNamespace(
        host=host, map=Path(manifest["map"]), repo=Path(manifest["project"]),
    ))
    destroyed = []
    window.connect("destroy", lambda *_: destroyed.append(True))
    window.show_all()
    try:
        if phase == "prepare":
            result = scoped_workflow(window, manifest)
        else:
            reopen_workflow(window, manifest, request["checkpoint"])
            result = {}
        # The WM-style close runs the production delete-event handler. Poll
        # it before reporting success, then wait for the old host to exit.
        window.close()
        wait(window, "close the native app and its host input", lambda: (
            window.host.closed and bool(destroyed)
        ))
    finally:
        window.closing()
        if not destroyed:
            window.destroy()
        if window.host:
            assert window.host.proc.wait(timeout=15) == 0, "host did not close normally"
    print(json.dumps({"pid": os.getpid(), "host_pid": window.host.proc.pid, **result}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("host", type=Path)
    parser.add_argument("seed", type=Path)
    parser.add_argument("--window-process", choices=("prepare", "resume"), help=argparse.SUPPRESS)
    args = parser.parse_args()
    host, seed = (str(path.resolve(strict=True)) for path in (args.host, args.seed))
    if args.window_process:
        window_process(Path(host), args.window_process)
        return
    with tempfile.TemporaryDirectory(prefix="coevon 验收 ") as temporary:
        root = Path(temporary).resolve()
        home = root / "home"
        home.mkdir()
        os.environ["HOME"] = str(home)
        for name in ("CONFIG", "DATA", "CACHE", "STATE"):
            os.environ["XDG_" + name + "_HOME"] = str(home / name.lower())
        os.environ["COEVON_HOME"] = str(root / "coevon-home")
        os.environ["ARCHMAP_DESKTOP_STATE"] = str(root / "state" / "workspace.json")
        os.environ["ARCHMAP_EXTENSIONS"] = "strict"
        os.environ["GIT_CONFIG_NOSYSTEM"] = "1"
        os.environ["GIT_CONFIG_GLOBAL"] = os.devnull
        for name in ("ACTIVITY_ROOT", "DATA_DIR", "LEGACY_DATA_DIR"):
            os.environ["ARCHMAP_" + name] = str(root / name.lower())
        fixture = str(root / "fixture")
        manifest = json.loads(subprocess.check_output(
            [seed, fixture, "--lifecycle", "--stage-evidence"],
            text=True, encoding="utf-8", timeout=90,
        ))
        os.environ["ARCHMAP_TASK_ROOT"] = manifest["tasks"]
        os.environ["COEVON_WORKFLOW_FIXTURE"] = fixture

        def launch(phase, checkpoint=None):
            # The timeout bounds the test window process. If it is killed,
            # its private host pipe closes and the host owns EOF shutdown.
            reply = subprocess.run(
                [sys.executable, "-B", str(Path(__file__).resolve()), host, seed, "--window-process", phase],
                input=json.dumps({"manifest": manifest, "checkpoint": checkpoint}),
                check=True, text=True, encoding="utf-8", stdout=subprocess.PIPE, timeout=120,
            )
            return json.loads(reply.stdout)

        first = launch("prepare")
        second = launch("resume", first)
        assert first["pid"] != second["pid"] and first["host_pid"] != second["host_pid"]
        print("GTK native window: native task selection, Git worktree isolation, saved tests by stage, "
              "recover and rework, cold reopen and old confirmation refusal, integration and exact revert passed")


if __name__ == "__main__":
    main()
