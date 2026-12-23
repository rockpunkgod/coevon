#!/usr/bin/env python3
"""Open the real GTK window against a throwaway project and a real Coevon host."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
from types import SimpleNamespace

from coevon_desktop import (
    Gio, GLib, Gtk, Host, Window, acceptance_text, map_snapshot, revert_ready, revert_text, run_limits,
)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("host", type=Path)
    parser.add_argument("--transport-only", action="store_true")
    args = parser.parse_args()
    host = args.host.resolve(strict=True)
    verify_execution_gate()
    verify_integration_binding()
    verify_stage_binding()
    verify_acceptance_binding()
    verify_round_binding()
    verify_revert_binding()
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp).resolve()
        repo = root / "fixture 项目"
        repo.mkdir()

        def git(*args):
            return subprocess.check_output(
                ["git", "-C", str(repo), "-c", "core.hooksPath=/dev/null",
                 "-c", "commit.gpgsign=false", *args], text=True,
            )

        git("init", "-q", "-b", "main")
        (repo / "first.py").write_text("def first():\n    return 1\n", encoding="utf-8")
        (repo / "second.py").write_text("def second():\n    return 2\n", encoding="utf-8")
        fixture = root / "项目 map.json"
        fixture.write_text(json.dumps({
            "schema": 2, "project": "Coevon desktop smoke",
            "stages": [{"id": "A", "name": "Entry", "main": True, "nodes": [
                {"id": "A1", "title": "First", "what": "First entry", "code": ["first.py:first"]},
                {"id": "A2", "title": "第二步", "what": "Second entry", "code": ["second.py:second"]},
            ]}],
            "team": {"roles": [{"id": "design", "accepts": None}]},
        }), encoding="utf-8")
        git("add", "--", "first.py", "second.py")
        git("-c", "user.name=Desktop smoke", "-c", "user.email=desktop-smoke@example.invalid",
            "commit", "-qm", "Fixture")
        before = git("rev-parse", "HEAD")
        before_worktrees = git("worktree", "list", "--porcelain")
        os.environ["ARCHMAP_EXTENSIONS"] = ""
        os.environ["ARCHMAP_DESKTOP_STATE"] = str(root / "state" / "workspace.json")
        for name in ("TASK_ROOT", "ACTIVITY_ROOT", "DATA_DIR", "LEGACY_DATA_DIR"):
            os.environ["ARCHMAP_" + name] = str(root / name.lower())
        for name in ("CONFIG", "STATE", "CACHE", "DATA"):
            os.environ["XDG_" + name + "_HOME"] = str(root / name.lower())

        if args.transport_only:
            verify_transport(host, fixture, repo)
            print("Real GTK-client transport: project, checked to-do, review revision and no unchecked freeze passed")
            print("No native display tested")
        else:
            verify_window(host, fixture, repo)
            print("Native GTK: mapped project, step selection, checked queue and guarded review passed")
        assert git("rev-parse", "HEAD") == before
        assert git("worktree", "list", "--porcelain") == before_worktrees
        assert not git("status", "--porcelain")


def poll_scenario(flow, finish, describe):
    """Drive ordered GUI or transport assertions; surface GLib callback failures."""
    step = None
    deadline = time.monotonic() + 30

    def advance():
        nonlocal step
        try:
            while step is None or step[1]():
                step = next(flow)
            if time.monotonic() >= deadline:
                raise AssertionError(f"Timed out at {step[0]}: {describe()}")
        except StopIteration:
            finish(None)
            return GLib.SOURCE_REMOVE
        except Exception as error:
            finish(error)
            return GLib.SOURCE_REMOVE
        return GLib.SOURCE_CONTINUE

    return GLib.timeout_add(25, advance)


def close_fixture_host(client):
    # The production GUI closes the pipe and reaps in a background thread.
    # The temporary project and settings must outlive that child process.
    client.close()
    status = client.proc.wait(timeout=15)
    if status != 0:
        raise AssertionError(f"fixture host did not close normally (exit {status})")


def verify_window(host, fixture, repo):
    app = Gtk.Application(application_id="io.github.rockpunkgod.Coevon.Smoke",
                          flags=Gio.ApplicationFlags.NON_UNIQUE)
    result = []
    window = timer = None

    def scenario(window):
        yield "project and default extension state", lambda: (
            window.get_mapped() and window.project and window.open_button.get_sensitive()
            and window.strict_toggle.get_sensitive()
        )
        assert Path(window.project["repo"]).resolve() == repo
        assert window.summary.get_text().startswith("Coevon desktop smoke")
        assert [row[0] for row in window.step_rows] == ["A1", "A2"]
        assert not window.strict_toggle.get_active()
        window.strict_toggle.clicked()
        yield "explicit strict workflow opt-in", lambda: window.strict_enabled() and window.interactive()
        for index in range(2):
            window.step_selection.select_path(Gtk.TreePath.new_from_indices([index]))
        assert window.add_steps_button.get_sensitive()
        window.add_steps_button.clicked()
        yield "host queue", lambda: (
            len(window.todo_rows) == 2 and window.pages.get_current_page() == window.queue_page
            and window.review_button.get_sensitive()
        )
        window.todo_check.emit("toggled", "1")
        yield "one checked dispatch row", lambda: window.todos.get("selected") == 1 and window.interactive()
        assert [row[1] for row in window.todo_rows] == [True, False]
        window.review_button.clicked()
        yield "review of checked steps", lambda: window.review and window.interactive()
        check_review_contents(window.review)
        assert window.check_button.get_sensitive()
        assert not window.freeze_button.get_sensitive(), "a new review must require a host check"
        assert window.actions.get_visible_child_name() == "review"
        assert "first.py" in window.detail_text
        window.check_button.clicked()
        yield "unverified Unix permission check", lambda: (
            window.review and window.review.get("problems") and not window.review.get("busy")
            and window.interactive()
        )
        assert not window.freeze_button.get_sensitive()
        window.close_review_button.clicked()
        yield "review closed", lambda: not window.review and window.interactive()
        assert window.todos.get("selected") == 1 and len(window.todo_rows) == 2

    def start(application):
        nonlocal window, timer
        window = Window(application, SimpleNamespace(host=host, map=fixture, repo=repo))
        window.show_all()

        def complete(error):
            result.append(error)
            app.quit()

        timer = poll_scenario(scenario(window), complete, window.status.get_text)

    app.connect("activate", start)
    try:
        app.run([])
        assert result, "native GTK application did not start"
        if result[0]:
            raise result[0]
    finally:
        if timer is not None and GLib.MainContext.default().find_source_by_id(timer):
            GLib.source_remove(timer)
        if window is not None:
            try:
                if window.host is not None:
                    close_fixture_host(window.host)
            finally:
                window.destroy()


def verify_integration_binding():
    token = ("sample", 2, "stamp")
    form = dict(attempt=2, target="work", base="base", snapshot="shown", files=["src.c"], external=None)
    task = dict(receipt=True, merge=form)
    window = SimpleNamespace(task=task, task_binding=lambda: token)
    saved = Window.merge_binding(window)
    assert saved == (token, form)
    form["snapshot"] = "replaced"
    assert saved != Window.merge_binding(window)
    task["receipt"] = False
    assert Window.merge_binding(window) is None
    task["receipt"] = True
    form["attempt"] = 3
    assert Window.merge_binding(window) is None
    form["attempt"] = 2
    task["running"] = {"stage": "review"}
    assert Window.merge_binding(window) is None
    task["running"] = None
    form["external"] = dict(target="/elsewhere/map.json", diff="+changed", truncated=True)
    assert Window.merge_binding(window) is None
    form["external"]["truncated"] = False
    assert Window.merge_binding(window) is not None
    form["external"]["target"] = ""
    assert Window.merge_binding(window) is None


def verify_stage_binding():
    token = ("task", 2, "stamp")
    stages = [{"id": "stage", "expected": "review", "reviewProvider": "manual", "acceptance": []}]
    task = dict(id="task", attempt=2, stages=stages, changes=dict(files=["a"], diff="+a", truncated=False))
    window = SimpleNamespace(task=task, review=None, task_binding=lambda: token,
                             selection=SimpleNamespace(get_selected=lambda: ([["task"]], 0)))
    shown = Window.stage_binding(window)
    assert shown[0] == token and shown[1]["id"] == "stage"
    task["changes"]["truncated"] = True
    assert Window.stage_binding(window) is None
    task["changes"]["truncated"] = False
    stages[0]["reviewProvider"] = "codex"
    assert Window.stage_binding(window) is None
    task["running"] = dict(id="task", stage="stage", startedAt=123, stoppable=True, stopping=False)
    assert Window.stop_binding(window) == ("task", 2, "stage", 123)
    task["running"]["id"] = "other"
    assert Window.stop_binding(window) is None


def verify_acceptance_binding():
    token = ("worktree", 2, "loaded-diff")
    item = {"key": "1", "text": "Reading order", "status": "needs_reason", "stages": [
        {"stage": "build", "role": "Builder", "verdict": "unverifiable", "reason": "No screen reader."},
        {"stage": "audit", "role": "", "verdict": "not_applicable", "reason": "仅检查打印视图。"},
    ]}
    assert acceptance_text(item).splitlines() == [
        "1  Reading order  [needs_reason]",
        "  Recorded stage review · Builder · unverifiable: No screen reader.",
        "  Recorded stage review · audit · not_applicable: 仅检查打印视图。",
    ]
    assert "No stage verdict recorded." in acceptance_text({**item, "stages": []})
    acceptance = {"rows": [item], "evidenceState": "ready"}
    checks = {"state": "ready", "rows": [{"result": "passed", "title": "Workspace integrity"}]}
    task = dict(next="accept", running=None, acceptance=acceptance, redlines=checks)
    window = SimpleNamespace(task=task, task_binding=lambda: token)
    assert Window.acceptance_binding(window) is None
    proof = {"revision": "51", "snapshot": "loaded-diff"}
    acceptance["proof"] = proof
    acceptance["evidenceState"] = "checking"
    assert Window.acceptance_binding(window) is None, "cached proof and rows are not current evidence"
    acceptance["evidenceState"] = "ready"
    shown = Window.acceptance_binding(window)
    assert shown == (token, proof, acceptance["rows"])
    item["stages"][0]["reason"] = "Updated assessment"
    assert shown != Window.acceptance_binding(window), "changed reviewer evidence must invalidate the dialog"
    shown = Window.acceptance_binding(window)
    proof["revision"] = "52"
    assert shown != Window.acceptance_binding(window), "a journal update must invalidate the dialog"
    proof["snapshot"] = "new-diff"
    assert Window.acceptance_binding(window) is None


def verify_round_binding():
    task = dict(id="task", attempt=1, next="recover", path="/repo/worktree", receipt=False,
                stages=[{"id": "build", "limits": {"actions": 32}}, {"id": "audit"}])
    w = SimpleNamespace(task=task, review=None, project_binding=lambda: ("host", "map", "repo", "rev"),
                        task_id=lambda: "task")
    original = Window.round_binding(w)
    assert original[1:4] == ("task", 1, "recover")
    task["next"] = "rework"
    assert original != Window.round_binding(w)
    retry = Window.round_binding(w)
    task["stages"][0]["limits"]["actions"] = 64
    assert retry != Window.round_binding(w)
    for key, invalid in (("id", "different"), ("next", "start"), ("attempt", 0),
                         ("running", {"stage": "build"}), ("receipt", True), ("merge", {}), ("merged", True)):
        w.task = {**task, key: invalid}
        assert Window.round_binding(w) is None, key


def verify_revert_binding():
    task = dict(id="task", attempt=1, next="done", path="/repo/worktree", canPrepareRevert=True)
    window = SimpleNamespace(
        task=task, host_task=task, opening_task=None, review=None, revert_epoch=0,
        project_binding=lambda: ("host", "map", "repo", "rev"), task_id=lambda: "task",
    )
    pending = Window.revert_binding(window)
    assert pending[2:] == ("task", 1, "/repo/worktree", None), "landed tasks need no diff stamp"
    preview = dict(ready=True, target="main", files=["撤回 file.py"], external=False,
                   why="", message="Revert accepted work", form="exact host token")
    task["revert"] = preview
    shown = Window.revert_binding(window)
    assert shown != pending and revert_ready(preview)
    assert all(text in revert_text(preview) for text in ("main", "撤回 file.py", "Revert accepted work"))
    for key, value in (("ready", False), ("form", ""), ("target", ""), ("external", None), ("files", [])):
        assert not revert_ready({**preview, key: value}), key
    assert revert_ready({**preview, "files": [], "external": True})
    assert "external project map" in revert_text({**preview, "files": [], "external": True})
    preview["form"] = "fresh token"
    assert shown != Window.revert_binding(window)
    preview["form"] = shown[-1]["form"]
    window.revert_epoch += 1
    assert shown != Window.revert_binding(window), "same content after switching is not the same preview"
    window.opening_task = (3, "task")
    assert Window.revert_binding(window) is None
    window.opening_task = None
    stale_task = {**task, "id": "other"}
    window.host_task = stale_task
    assert Window.revert_binding(window) is None
    window.host_task = task
    task["outcome"] = {"kind": "merge_reverted"}
    assert Window.revert_binding(window) is None
    task.update(next="inspect", outcome={"kind": "merged_with_warning"}, revert=None)
    assert Window.revert_binding(window) is not None, "an already landed merge can be reverted despite a warning"
    task["canPrepareRevert"] = False
    assert Window.revert_binding(window) is None
    task["canPrepareRevert"] = True
    for kind in (None, "committed_only", "merge_refused", "merge_reverted"):
        task["outcome"] = {"kind": kind}
        assert Window.revert_binding(window) is None, kind
    blocked = dict(ready=False, why="File was edited after integration.", target="main",
                   files=["file.py"], conflicts=[
                       {"file": "file.py", "commits": [{"when": "2026-12-19", "subject": "Keep later work"}]},
                   ])
    assert not revert_ready(blocked)
    assert all(value in revert_text(blocked) for value in (
        "File was edited", "Conflict: file.py", "2026-12-19 · Keep later work",
    ))


def verify_execution_gate():
    stage = {"id":"build", "expected":"start", "startBlocked":None}
    task = dict(id="task",attempt=1,stages=[stage],suggested="build")
    window = SimpleNamespace(task=task, review=None,
        selection=SimpleNamespace(get_selected=lambda: ([["task"]], 0)))
    window.next_stage = lambda: Window.next_stage(window)
    assert Window.execution_binding(window) == ("task",1,"build","start")
    task["executionBlocked"] = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
    assert Window.execution_binding(window) is None


def check_review_contents(review):
    assert [item["step"] for item in review["entries"]] == ["A1"]
    assert [path for role in review["roles"] for path in role["files"]] == ["first.py"]
    assert review["branch"] == "main"
    assert review["revision"]
    assert not review["passed"]


def verify_transport(executable, fixture, repo):
    loop, state, replies, result = GLib.MainLoop(), {}, {}, []
    notice = ""

    def receive(msg):
        nonlocal notice
        if msg.get("event") == "state":
            state[msg["scope"]] = msg.get("data")
        if msg.get("event") == "message":
            notice = msg.get("text") or ""
        if "id" in msg:
            replies[msg["id"]] = msg

    def finish(error):
        result.append(error)
        loop.quit()

    client = Host(executable, receive, lambda reason: finish(AssertionError(reason)))

    def request(method, params=None, *, error=False):
        id_ = client.call(method, params)
        assert id_ is not None
        yield method, lambda: id_ in replies
        assert ("error" in replies[id_]) == error, replies[id_]

    def scenario():
        yield "host ready", lambda: client.ready and "extensions" in state
        yield from request("openProject", {"map": str(fixture), "repo": str(repo)})
        assert state["project"]["name"] == "Coevon desktop smoke"
        assert Path(state["project"]["repo"]).resolve() == repo
        assert [node["id"] for node in map_snapshot(state["project"])["stages"][0]["nodes"]] == ["A1", "A2"]
        try:
            map_snapshot({**state["project"], "revision": "stale"})
        except ValueError:
            pass
        else:
            raise AssertionError("An outdated map revision was accepted")

        assert not state["extensions"]["strict"]
        yield from request("prepareReview", {"proposal": None}, error=True)
        yield from request("setExtension", {"name": "strict", "on": True})
        yield from request("addTodos", {"steps": ["A1", "A2", "A1", "missing"]})
        a, b = state["todos"]["items"]
        assert (a["step"], b["step"]) == ("A1", "A2")
        yield from request("moveTodo", {"key": b["key"], "up": True})
        yield from request("checkTodo", {"key": b["key"], "on": False})
        yield from request("editTodo", {"key": a["key"], "note": "核对改动 / check scope"})
        yield from request("prepareReview", {"proposal": None})
        yield "one checked review", lambda: state.get("review") is not None
        check_review_contents(state["review"])
        assert state["review"]["entries"][0]["note"] == "核对改动 / check scope"
        revision = state["review"]["revision"]
        assert run_limits("40", "") == {"actions": 40}
        for invalid in ("0", "-1", "2.5", "１２", "4294967296"):
            try:
                run_limits(invalid, "")
            except ValueError:
                continue
            raise AssertionError(f"Invalid run limit accepted: {invalid}")
        yield from request("setLimits", {"revision": revision, **run_limits("40", "")})
        assert state["review"]["limits"] == {"actions": 40}
        active_revision = state["review"]["revision"]
        assert active_revision != revision
        yield from request("freezeReview", {"revision": revision}, error=True)
        yield from request("freezeReview", {"revision": active_revision}, error=True)
        yield from request("checkReview")
        yield "Unix refuses to verify write confinement", lambda: (
            state["review"].get("problems") and not state["review"].get("busy")
        )
        assert not state["review"]["passed"]
        yield from request("freezeReview", {"revision": active_revision}, error=True)
        yield from request("closeReview")
        assert state["review"] is None
        assert state["todos"]["selected"] == 1 and not state["tasks"]["cards"]

    timer = poll_scenario(scenario(), finish, lambda: notice)
    try:
        loop.run()
        assert result, "real host workflow did not run"
        if result[0]:
            raise result[0]
    finally:
        if GLib.MainContext.default().find_source_by_id(timer):
            GLib.source_remove(timer)
        close_fixture_host(client)


if __name__ == "__main__":
    main()
