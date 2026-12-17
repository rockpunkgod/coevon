#!/usr/bin/env python3
"""Open the real GTK window against a throwaway project and a real Coevon host."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
from types import SimpleNamespace

from coevon_desktop import Gio, GLib, Gtk, Host, Window


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("host", type=Path)
    parser.add_argument("--transport-only", action="store_true")
    args = parser.parse_args()
    host = args.host.resolve(strict=True)
    verify_execution_gate()
    verify_integration_binding()
    verify_stage_binding()
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        repo = root / "fixture"
        repo.mkdir()

        def git(*args):
            return subprocess.check_output(["git", "-C", str(repo), *args], text=True)

        git("init", "-q", "-b", "main")
        (repo / "src.c").write_text("int main(void) { return 0; }\n", encoding="utf-8")
        fixture = repo / "map.json"
        fixture.write_text(json.dumps({
            "schema": 2, "project": "Coevon desktop smoke",
            "stages": [{"id": "A", "name": "Entry", "nodes": [{
                "id": "A1", "title": "Main", "what": "Entry point", "code": ["src.c"],
            }]}],
        }), encoding="utf-8")
        git("add", "--", "src.c", "map.json")
        git("-c", "user.name=Desktop smoke", "-c", "user.email=desktop-smoke@example.invalid",
            "commit", "-qm", "Fixture")
        before = git("rev-parse", "HEAD")
        os.environ["ARCHMAP_DESKTOP_STATE"] = str(root / "state" / "workspace.json")
        for name in ("TASK_ROOT", "ACTIVITY_ROOT", "DATA_DIR", "LEGACY_DATA_DIR"):
            os.environ["ARCHMAP_" + name] = str(root / name.lower())

        if args.transport_only:
            verify_transport(host, fixture, repo)
            assert git("rev-parse", "HEAD") == before
            assert not git("status", "--porcelain")
            print("GTK client's real host handshake and project transport passed; no display tested")
            return

        app = Gtk.Application(application_id="io.github.rockpunkgod.Coevon.Smoke",
                              flags=Gio.ApplicationFlags.NON_UNIQUE)
        result = {"passed": False}

        def start(application):
            window = Window(application, SimpleNamespace(host=host, map=fixture, repo=repo))
            window.show_all()

            def complete():
                if not window.get_mapped() or not window.project:
                    return GLib.SOURCE_CONTINUE
                assert window.project["name"] == "Coevon desktop smoke"
                assert Path(window.project["repo"]).resolve() == repo
                assert window.open_button.get_sensitive()
                assert window.summary.get_text().startswith("Coevon desktop smoke")
                result["passed"] = True
                window.close()
                app.quit()
                return GLib.SOURCE_REMOVE

            def timeout():
                if not result["passed"]:
                    print(window.status.get_text())
                    window.close()
                    app.quit()
                return GLib.SOURCE_REMOVE

            GLib.timeout_add(50, complete)
            GLib.timeout_add_seconds(12, timeout)

        app.connect("activate", start)
        app.run([])
        assert result["passed"], "native window did not open the host project"
        assert git("rev-parse", "HEAD") == before
        assert not git("status", "--porcelain")
        print("GTK native window mapped, real host project shown, repository unchanged")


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


def verify_execution_gate():
    stage = {"id":"build", "expected":"start", "startBlocked":None}
    task = dict(id="task",attempt=1,stages=[stage],suggested="build")
    window = SimpleNamespace(task=task, review=None,
        selection=SimpleNamespace(get_selected=lambda: ([["task"]], 0)))
    window.next_stage = lambda: Window.next_stage(window)
    assert Window.execution_binding(window) == ("task",1,"build","start")
    task["executionBlocked"] = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
    assert Window.execution_binding(window) is None


def verify_transport(executable, fixture, repo):
    loop = GLib.MainLoop()
    result = {}

    def receive(msg):
        if msg.get("event") == "ready":
            client.call("openProject", {"map": str(fixture), "repo": str(repo)})
        if msg.get("event") == "state" and msg.get("scope") == "project" and msg.get("data"):
            result["project"] = msg["data"]
        if msg.get("id") is not None and "error" not in msg:
            result["replied"] = True
            loop.quit()
        if msg.get("error"):
            problem(msg["error"])

    def problem(reason):
        result["error"] = reason
        loop.quit()

    def timeout():
        problem("Transport smoke timed out")
        return GLib.SOURCE_REMOVE

    client = Host(executable, receive, problem)
    timer = GLib.timeout_add_seconds(15, timeout)
    try:
        loop.run()
    finally:
        if result.get("error") != "Transport smoke timed out":
            GLib.source_remove(timer)
        client.close()
    assert not result.get("error"), result.get("error")
    assert result.get("replied")
    assert result["project"]["name"] == "Coevon desktop smoke"
    assert Path(result["project"]["repo"]).resolve() == repo


if __name__ == "__main__":
    main()
