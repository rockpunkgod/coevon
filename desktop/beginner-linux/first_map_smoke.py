"""Smoke-test first-map intake in the staged GTK window with its real Rust Host.

Run in an isolated X11 session:
    xvfb-run -a -s '-screen 0 1600x1000x24 -nolisten tcp' \
        /usr/bin/python3 -I -B desktop/beginner-linux/first_map_smoke.py --preview "$PREVIEW"
"""
import argparse
from contextlib import contextmanager
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def load_oracle():
    # The existing first-map fixture and filesystem oracle are platform-neutral.
    # Reuse exactly the AppKit test's deterministic source tree and Git checks.
    path = Path(__file__).resolve().parents[1] / "macos" / "beginner_first_map_smoke.py"
    spec = importlib.util.spec_from_file_location("coevon_first_map_fixture", path)
    require(spec is not None and spec.loader is not None, "Could not load the shared first-map fixture")
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    return oracle


def make_ordinary(repo, env, oracle):
    repo.mkdir()
    (repo / "bin").mkdir()
    (repo / "bin/fixtures.js").write_text("export function answer() { return 42; }\n", encoding="utf-8")
    # An empty business map can still import a real, grantable package module.
    package = {"name": "first-map-ordinary", "bin": {"fixture": "./bin/fixtures.js"}}
    (repo / "package.json").write_text(json.dumps(package), encoding="utf-8")
    oracle.git(repo, env, "init", "--quiet", "--initial-branch=main")
    oracle.git(repo, env, "add", "--all")
    oracle.git(repo, env, "-c", "user.name=Coevon Fixture", "-c", "user.email=fixture@example.invalid",
               "commit", "--quiet", "-m", "Ordinary no-reader fixture")


def verify_empty(oracle, env, repo):
    maps = oracle.drafts(env)
    require(len(maps) == 1 and maps[0].resolve(strict=True) == maps[0]
            and not maps[0].is_relative_to(repo), "No-reader result did not retain exactly one external map")
    body = json.loads(maps[0].read_text(encoding="utf-8"))
    require(body.get("schema") == 2 and body.get("repo") == str(repo)
            and body.get("project") == repo.name and body.get("root") == "."
            and body.get("stages") == [] and body.get("history") == []
            and any(m.get("id") == "bin-fixture" for m in body.get("modules", [])),
            "The no-reader result must be a real zero-stage draft with its known imported module")
    return maps[0]


class Driver:
    """Observe and drive native dialogs. The Host and its replies stay real."""
    def __init__(self, window, gtk, glib):
        self.window, self.gtk, self.glib = window, gtk, glib
        self.context = glib.MainContext.default()

    def wait(self, predicate, label, timeout=16):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            while self.context.pending() and time.monotonic() < deadline:
                self.context.iteration(False)
            if predicate():
                return
            time.sleep(0.015)
        raise AssertionError(f"{label}: {self.window.notice.get_text()[:300]}")

    def select_folder(self, repo, *, approve):
        w, gtk, glib = self.window, self.gtk, self.glib
        require(w.open_source_button.get_visible() and w.open_source_button.get_sensitive(),
                "The source-folder control was not available")
        steps, errors = [], []
        selected, finished = False, False
        deadline = time.monotonic() + 14

        def drive():
            nonlocal selected, finished
            dialogs = [d for d in gtk.Window.list_toplevels() if isinstance(d, gtk.Dialog)
                       and d.get_transient_for() == w and d.get_visible()]
            try:
                require(time.monotonic() < deadline, f"Timed out driving the native chooser for {repo.name}")
                require(len(dialogs) <= 1, "Ambiguous fixture dialogs")
                if not dialogs:
                    return glib.SOURCE_CONTINUE
                d = dialogs[0]
                if not d.get_mapped():
                    return glib.SOURCE_CONTINUE
                if isinstance(d, gtk.FileChooserDialog):
                    require(d.get_title() == "Choose a source folder"
                            and d.get_action() == gtk.FileChooserAction.SELECT_FOLDER,
                            "Not the expected native source chooser")
                    if steps == ["chooser"]:
                        return glib.SOURCE_CONTINUE
                    require(not steps, "An unexpected chooser reopened")
                    if not selected and d.get_filename() != str(repo):
                        selected = d.select_filename(str(repo))
                    if d.get_filename() != str(repo):
                        return glib.SOURCE_CONTINUE
                    ok = d.get_widget_for_response(gtk.ResponseType.ACCEPT)
                    if not ok or not ok.get_sensitive():
                        return glib.SOURCE_CONTINUE
                    steps.append("chooser")
                    d.response(gtk.ResponseType.ACCEPT)
                    return glib.SOURCE_CONTINUE
                require(isinstance(d, gtk.MessageDialog) and steps == ["chooser"]
                        and d.get_property("text") == "Open or draft the first map?",
                        "Not the expected first-map confirmation")
                require(str(repo) in (d.get_property("secondary-text") or ""),
                        "The confirmation did not identify the selected folder")
                default = d.get_default_widget()
                require(default is not None and d.get_response_for_widget(default) == gtk.ResponseType.CANCEL,
                        "A draft must not be the default confirmation")
                steps.append("confirm" if approve else "cancel")
                if approve:
                    create = d.get_widget_for_response(gtk.ResponseType.OK)
                    require(create is not None and create.get_label() == "Create offline draft",
                            "Expected the explicit offline creation control")
                    d.response(gtk.ResponseType.OK)
                else:
                    require(d.activate_default(), "Could not activate default Cancel")
                finished = True
                return glib.SOURCE_REMOVE
            except (AssertionError, RuntimeError, TypeError, ValueError) as error:
                errors.append(str(error))
                for d in dialogs:
                    d.response(gtk.ResponseType.CANCEL)
                finished = True
                return glib.SOURCE_REMOVE

        tick = glib.timeout_add(30, drive)
        try:
            w.open_source_button.clicked()
        finally:
            if not finished:
                glib.Source.remove(tick)
        require(not errors, "; ".join(errors))
        require(steps == ["chooser", "confirm" if approve else "cancel"], "The real modal flow did not complete")


@contextmanager
def desktop(preview, expected):
    sidecars = preview / "libexec"
    require(sidecars.resolve(strict=True) == sidecars, "The preview sidecars are not local to the staged app")
    sys.path.insert(0, str(sidecars))
    from coevon_desktop import Desktop, GLib, Gtk, Host

    require(Gtk.init_check(None)[0], "An isolated GTK X11 display is required")
    calls = []
    send = Host.send

    def record(self, request_id, method, params):
        try:
            expected_call = next(expected)
        except StopIteration:
            expected_call = None
        call = (method, params)
        calls.append((call, expected_call))
        # Reject out-of-scope operations before they reach the genuine Host.
        # Keep the mismatch even if GLib swallows a callback exception.
        require(call == expected_call, f"Unexpected GTK first-map request: {method}")
        return send(self, request_id, method, params)

    Host.send = record
    app = Desktop(SimpleNamespace(cli=sidecars / "coevon", host=sidecars / "coevon-host", map=None, repo=None))
    try:
        require(app.register() and not app.get_is_remote(), "Could not register the isolated GTK preview")
        app.activate()
        w = app.window
        ui = Driver(w, Gtk, GLib)
        ui.wait(lambda: w.host is not None and w.get_mapped() and w.open_source_button.get_sensitive(),
                "Open the real GTK cold-start window")
        yield ui, calls
    finally:
        app.stop()
        if app.window is not None and app.window.host:
            app.window.host.reap()
        Host.send = send
        sys.path.remove(str(sidecars))
    require(app.window is not None and app.window.host is not None and app.window.host.child.returncode == 0,
            "The staged Rust Host did not exit normally")
    require(all(actual == anticipated for actual, anticipated in calls) and next(expected, None) is None,
            "The GTK controls did not send exactly the expected authorizations")


def first_map_call(repo):
    return "createMap", {"repo": str(repo), "aside": False}


def opened(ui, repo, status, path_check):
    w = ui.window
    ui.wait(lambda: w.first_map is None and w.bound() and w.project.repo == repo
            and status in w.first_map_status.get_text(), "Bind and display precisely the new local draft", timeout=35)
    path = path_check()
    require(w.project.map == path and w.project.revision and not w.open_source_button.get_sensitive(),
            "The visible guide did not bind to exactly the persisted, cold-start map")
    require(str(repo) in w.project_note.get_text(), "The visible project did not name the selected checkout")
    return w


def case(preview, root, mode, display):
    oracle = load_oracle()
    env = oracle.environment(root)
    env.update(display, GDK_BACKEND="x11")
    package = [preview / "coevon-desktop", *(preview / "libexec" / n for n in (
        "coevon_desktop.py", "feature_map.py", "first_map.py", "coevon-host", "coevon",
    ))]
    require(all(p.is_file() and p.resolve(strict=True) == p for p in package)
            and all(os.access(p, os.X_OK) for p in (package[0], *package[-2:])),
            "Expected staged GTK sources and adjacent real native executables")
    digests = {p: oracle.sha256(p) for p in package}
    ledger = Path(env["ARCHMAP_TASK_ROOT"])
    ledger_before = oracle.files(ledger)
    require(not ledger_before and not oracle.drafts(env), "First-map state was not isolated")

    if mode == "overview":
        cancel, wrong, right = root / oracle.CANCEL, root / "Broken Git Control", root / oracle.KERNEL
        for repo in (cancel, right):
            oracle.make_repo(repo, env)
        wrong.mkdir()
        # Non-Git source folders are deliberately valid. A folder advertising
        # broken Git metadata is the known, safe negative backend case.
        (wrong / ".git").write_text("gitdir: intentionally-absent-checkout-metadata\n", encoding="utf-8")
        wrong_before = oracle.files(wrong)
        originals = {repo: oracle.snapshot(repo, env) for repo in (cancel, right)}
        expected = [first_map_call(wrong), first_map_call(right)]
    else:
        right = root / "Ordinary Repository"
        make_ordinary(right, env, oracle)
        originals = {right: oracle.snapshot(right, env)}
        expected = [first_map_call(right)]

    # Limit GTK and both matching sidecars to disposable app/config/credential state.
    os.environ.clear()
    os.environ.update(env)
    try:
        with desktop(preview, iter(expected)) as (ui, calls):
            w = ui.window
            if mode == "overview":
                ui.select_folder(cancel, approve=False)
                require(not calls and w.project is None and not oracle.drafts(env),
                        "Default Cancel requested a draft or adopted a checkout")
                ui.select_folder(wrong, approve=True)
                ui.wait(lambda: w.first_map is None and w.project is None
                        and w.open_source_button.get_sensitive()
                        and ("Git checkout cannot be inspected" in w.notice.get_text()
                             or "Git checkout cannot be inspected" in w.first_map_status.get_text()),
                        "Refuse the broken checkout and make the source chooser available again")
                require(len(calls) == 1 and not oracle.drafts(env), "A refused checkout produced a map")
                ui.select_folder(right, approve=True)
                opened(ui, right, "First map drafted locally. It has not been reviewed. All features start locked.",
                       lambda: oracle.check_draft(env, right))
                require(w.can_edit_map() and not w.chosen and not w.try_button.get_sensitive(),
                        "A valid draft did not enable honest inspection with all trial scope locked")
            else:
                ui.select_folder(right, approve=True)
                opened(ui, right, "No steps were found. The empty draft is read-only.",
                       lambda: verify_empty(oracle, env, right))
                # A real grantable imported module exists; lack of an enabled
                # scope grant therefore proves more than an empty widget list.
                require(any(w.guide.groups[i].grantable for i in w.toggles),
                        "The ordinary fixture did not exercise its grantable module")
                w.goal.get_buffer().set_text("Do not allow a trial on an empty draft.")
                require(not w.can_edit_map() and w.toggles and not any(t.get_sensitive() for t in w.toggles.values())
                        and not w.chosen and not w.try_button.get_sensitive(),
                        "An empty draft allowed selecting scope or preparing a trial")
    finally:
        for repo, before in originals.items():
            require(oracle.snapshot(repo, env) == before, f"Source, Git refs/index or worktrees changed: {repo.name}")
        require(oracle.files(ledger) == ledger_before, "First-map intake wrote a task record")
        require(all(oracle.sha256(p) == h for p, h in digests.items()), "The GTK package changed during the smoke")
        if mode == "overview":
            require(oracle.files(wrong) == wrong_before, "The refused checkout was changed")
    print(f"GTK real host first map [{mode}]: native chooser/confirmation, exact external draft and "
          "unchanged source/Git/worktrees/task ledger/package verified.", flush=True)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--preview", type=Path, required=True)
    p.add_argument("--empty-only", action="store_true")
    args = p.parse_args()
    try:
        preview = args.preview.resolve(strict=True)
        display = {key: os.environ[key] for key in ("DISPLAY", "XAUTHORITY") if key in os.environ}
        require(sys.platform.startswith("linux") and display.get("DISPLAY"),
                "Run the native GTK test under an isolated Linux X11 display; no pass was recorded")
        with tempfile.TemporaryDirectory(prefix="coevon-gtk-first-map-") as tmp:
            case(preview, Path(tmp).resolve(strict=True), "empty" if args.empty_only else "overview", display)
        if not args.empty_only:
            # Fresh app/Host and storage; this case really is a cold-start no-reader repo.
            subprocess.run([sys.executable, "-I", "-B", str(Path(__file__).resolve()),
                            "--preview", str(preview), "--empty-only"],
                           env={**display, "PATH": "/usr/bin:/bin", "LC_ALL": "C.UTF-8"},
                           check=True, timeout=100)
    except (AssertionError, ImportError, OSError, ValueError, subprocess.SubprocessError) as error:
        p.exit(1, f"GTK first-map smoke failed: {error}\n")


if __name__ == "__main__":
    main()
