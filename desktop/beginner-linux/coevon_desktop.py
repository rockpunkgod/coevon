#!/usr/bin/env python3
"""Native GTK 3 client for Coevon's beginner feature-map projection."""
import argparse
import json
import os
from pathlib import Path
from queue import Queue
import signal
import subprocess
import sys
import threading


def options(argv=None):
    parser = argparse.ArgumentParser(prog="coevon-desktop")
    parser.add_argument("--cli", required=True, type=Path, help="Absolute path to the matching coevon executable")
    parser.add_argument("--host", required=True, type=Path, help="Absolute path to the matching coevon-host executable")
    parser.add_argument("--map", type=Path, help="Existing feature map (optional)")
    parser.add_argument("--repo", type=Path, help="Git checkout bound to --map (optional)")
    args = parser.parse_args(argv)
    for name in ("cli", "host"):
        value = getattr(args, name)
        if not value.is_absolute() or not value.is_file() or not os.access(value, os.X_OK):
            parser.error(f"--{name} must be an existing absolute executable")
    if args.repo and not args.map:
        parser.error("--repo requires --map")
    return args


if __name__ == "__main__":
    args = options()  # --help and validation need no display or GTK.

try:
    import gi
    gi.require_version("Gtk", "3.0")
    gi.require_version("Gdk", "3.0")
    from gi.repository import Gdk, GLib, Gtk, Pango
except (ImportError, ValueError, OSError) as error:
    if __name__ != "__main__":
        raise
    sys.exit(f"Coevon Desktop requires GTK 3 and PyGObject for the system Python: {error}")

# A packaged launcher invokes Python with -I. Only add the installed sibling
# directory; never search the current working directory or project for code.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from feature_map import (
    Guide, Project, TrialReviewRequest, change_report_checks, read_source, task_acceptance_lines,
    task_diff_identity, task_diff_preview,
)
from first_map import FirstMapIntake, WAIT_MESSAGES, bound_project, map_flags, round_number


class Host:
    """One local JSONL host and ordered messages, never a network connection."""
    def __init__(self, exe, received, failed):
        self.queue = Queue()
        self.failed = failed
        self.received = received
        self.closed = False
        self.child = subprocess.Popen(
            [str(exe)], cwd=exe.parent, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            text=True, encoding="utf-8", bufsize=1,
        )
        threading.Thread(target=self.read, daemon=True).start()
        threading.Thread(target=self.write, daemon=True).start()

    def read(self):
        try:
            for line in self.child.stdout:
                data = json.loads(line)
                if not isinstance(data, dict):
                    raise ValueError("Host message is not an object")
                GLib.idle_add(self.received, data)
        except (OSError, ValueError) as ex:
            GLib.idle_add(self.failed, f"Host protocol error: {ex}")
        else:
            GLib.idle_add(self.failed, "The local host disconnected. Reopen Coevon to retry.")

    def write(self):
        try:
            with self.child.stdin as stream:
                while (request := self.queue.get()) is not None:
                    stream.write(json.dumps(request, ensure_ascii=True) + "\n")
                    stream.flush()
        except (OSError, ValueError) as ex:
            GLib.idle_add(self.failed, f"Cannot send to the local host: {ex}")

    def send(self, request_id, method, params):
        self.queue.put({"id": request_id, "method": method, "params": params})

    def close(self):
        if self.closed:
            return
        self.closed = True
        self.queue.put(None)

    def reap(self):
        self.close()
        try:
            self.child.wait(timeout=3)
        except subprocess.TimeoutExpired:
            self.child.terminate()
            try:
                self.child.wait(timeout=2)
            except subprocess.TimeoutExpired:
                self.child.kill()
                self.child.wait()


def column(spacing=8):
    return Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=spacing)


def row(spacing=8):
    return Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=spacing)


def padded(box, size=12):
    for side in ("top", "bottom", "start", "end"):
        getattr(box, f"set_margin_{side}")(size)
    return box


def label(text="", size=40, selectable=False):
    widget = Gtk.Label(label=text, xalign=0)
    widget.set_line_wrap(True)
    widget.set_line_wrap_mode(Pango.WrapMode.WORD_CHAR)
    widget.set_max_width_chars(size)
    widget.set_selectable(selectable)
    return widget


def button(text, action):
    control = Gtk.Button(label=text)
    control.connect("clicked", lambda *_: action())
    return control


def scroll(child):
    box = Gtk.ScrolledWindow()
    box.set_policy(Gtk.PolicyType.AUTOMATIC, Gtk.PolicyType.AUTOMATIC)
    box.add(child)
    return box


def readonly_text():
    text = Gtk.TextView(editable=False, cursor_visible=False, monospace=True)
    text.set_wrap_mode(Gtk.WrapMode.WORD_CHAR)
    text.set_left_margin(10)
    text.set_right_margin(10)
    return text


def copy_text(text):
    # Only called after the user presses Copy in the local draft dialog.
    Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD).set_text(text, -1)


class Window(Gtk.ApplicationWindow):
    PAGE_SIZE = 24

    def __init__(self, application, config):
        super().__init__(application=application, title="Coevon Feature Map")
        self.config = config
        self.alive = True
        self.host = None
        self.connected = False
        self.project = None
        self.guide = None
        self.opening = False
        self.opened_binding = None
        self.has_bound_project = False
        self.host_empty = None
        self.host_draft = False
        self.first_map = None
        self.creating_round = 0
        self.first_map_read_only = None
        self.operation = None
        self.trial_review = None
        self.report_target = None
        self.report_pending = None
        self.report_diff = None
        self.report_export = None
        self.report_selection = 0
        self.task_attempts = {}
        self.guideline = 0
        self.scopes = {}
        self.callbacks = {}
        self.sequence = 0
        self.chosen = set()
        self.toggles = {}
        self.cards = []
        self.set_default_size(1110, 760)
        self.connect("destroy", self.on_destroy)

        header = Gtk.HeaderBar(show_close_button=True, title="Coevon", subtitle="Feature Map")
        self.set_titlebar(header)
        self.open_button = button("Open map…", self.choose_map)
        self.reload_button = button("Reload", self.reload_map)
        self.open_source_button = button("Open source folder…", self.choose_first_map_source)
        self.open_source_button.set_no_show_all(True)
        header.pack_start(self.open_button)
        header.pack_start(self.open_source_button)
        header.pack_end(self.reload_button)
        self.notice = label("Opening the local Coevon host…", 90, True)
        self.project_note = label("Open a source folder or choose an existing map JSON.", 90, True)
        self.project_note.get_style_context().add_class("dim-label")
        self.first_map_status = label("", 80, True)
        self.stop_first_map_button = button("Stop draft", self.stop_first_map)
        self.close_first_map_button = button("Close window", self.close)
        first_map_row = row()
        self.first_map_status.set_hexpand(True)
        for w in (self.first_map_status, self.stop_first_map_button, self.close_first_map_button):
            w.set_no_show_all(True)
            first_map_row.pack_start(w, False, False, 0)
        top = padded(column())
        top.pack_start(self.project_note, False, False, 0)
        top.pack_start(self.notice, False, False, 0)
        top.pack_start(first_map_row, False, False, 0)
        self.tabs = Gtk.Notebook()
        top.pack_start(self.tabs, True, True, 0)
        self.add(top)

        self.search = Gtk.SearchEntry(placeholder_text="Find a feature, route or file")
        self.search.connect("search-changed", lambda *_: self.render_cards())
        self.coverage = label("", 80, True)
        self.flow = Gtk.FlowBox(selection_mode=Gtk.SelectionMode.NONE)
        self.flow.set_valign(Gtk.Align.START)
        self.flow.set_row_spacing(9)
        self.flow.set_column_spacing(9)
        self.flow.set_max_children_per_line(3)
        self.flow.set_homogeneous(True)
        self.more = button("Show more features", self.more_cards)
        self.more.set_no_show_all(True)
        left = padded(column())
        for w in (self.search, self.coverage):
            left.pack_start(w, False, False, 0)
        left.pack_start(scroll(self.flow), True, True, 0)
        left.pack_start(self.more, False, False, 0)

        # Search/pagination hides cards, never grants. Keep the complete selection
        # inspectable and let the user narrow it without disturbing the map.
        self.scope_rows = Gtk.ListStore(int, str, str)
        self.scope_features = Gtk.TreeView(model=self.scope_rows, search_column=1)
        self.scope_features.get_accessible().set_name("Selected features for this trial")
        for title, field in (("Feature", 1), ("Map ID", 2)):
            cell = Gtk.CellRendererText(ellipsize=Pango.EllipsizeMode.END)
            col = Gtk.TreeViewColumn(title, cell, text=field)
            col.set_expand(True)
            col.set_resizable(True)
            self.scope_features.append_column(col)
        self.scope_features.set_tooltip_column(2)
        self.scope_selection = self.scope_features.get_selection()
        self.scope_selection.set_mode(Gtk.SelectionMode.SINGLE)
        self.lock_scope_feature_button = button("Lock selected feature", self.lock_scope_feature)
        self.scope_snapshot = None
        self.scope_selection.connect("changed", lambda *_: self.update_lock_scope_feature())
        self.scope_picker = column(4)
        scope_list = scroll(self.scope_features)
        scope_list.set_min_content_height(92)
        self.scope_picker.pack_start(scope_list, True, True, 0)
        self.scope_picker.pack_start(self.lock_scope_feature_button, False, False, 0)
        self.scope_picker.set_no_show_all(True)
        self.scope_label = label("", 46, True)
        self.goal = Gtk.TextView(wrap_mode=Gtk.WrapMode.WORD_CHAR)
        self.goal.get_buffer().connect("changed", lambda *_: self.update_actions())
        goal_box = scroll(self.goal)
        goal_box.set_min_content_height(94)
        self.goal_label = label("What should change?")
        self.goal_label.set_mnemonic_widget(self.goal)
        self.try_button = button("Prepare trial review", self.try_review)
        self.try_button.get_style_context().add_class("suggested-action")
        self.clear_button = button("Lock all again", self.clear_selection)
        right = padded(column(12))
        heading = label("Trial scope")
        heading.get_style_context().add_class("title")
        for w in (
            heading, self.scope_picker, self.scope_label, self.goal_label, goal_box, self.try_button, self.clear_button,
            label("Linux preview: review only. Does not start an agent, create a worktree or change file permissions."),
        ):
            right.pack_start(w, False, False, 0)
        right_panel = scroll(right)
        right_panel.set_min_content_width(280)
        split = Gtk.Paned(orientation=Gtk.Orientation.HORIZONTAL)
        split.pack1(left, True, False)
        split.pack2(right_panel, True, False)
        split.set_position(700)
        self.tabs.append_page(split, Gtk.Label(label="Feature map"))

        self.review_text = readonly_text()
        review_pane = padded(column())
        review_pane.pack_start(
            label("Host-confirmed scope. This preview cannot create or run a worktree.", 85), False, False, 0
        )
        review_pane.pack_start(scroll(self.review_text), True, True, 0)
        self.close_review = button("Discard trial review", self.discard_review)
        review_pane.pack_start(self.close_review, False, False, 0)
        self.tabs.append_page(review_pane, Gtk.Label(label="Trial review"))

        self.tasks = Gtk.ComboBoxText()
        self.task_selection_handler = self.tasks.connect("changed", self.report_selection_changed)
        self.open_task = button("Read change report", self.open_task_report)
        self.read_diff = button("Read worktree diff", self.read_task_diff)
        self.export_diff = button("Export full Git diff", self.export_task_diff)
        self.export_diff.set_tooltip_text("Save a new .diff in this task’s folder, without changing the checkout.")
        self.report = readonly_text()
        report_pane = padded(column())
        task_header = row()
        task_header.pack_start(self.tasks, True, True, 0)
        task_header.pack_start(self.open_task, False, False, 0)
        task_header.pack_start(self.read_diff, False, False, 0)
        task_header.pack_start(self.export_diff, False, False, 0)
        report_pane.pack_start(task_header, False, False, 0)
        report_pane.pack_start(scroll(self.report), True, True, 0)
        self.tabs.append_page(report_pane, Gtk.Label(label="Change reports"))

        self.render_cards()
        self.update_review()
        self.refresh_report()
        self.show_all()
        try:
            self.host = Host(config.host, self.receive, self.fail_host)
        except OSError as ex:
            self.fail_host(f"Cannot start the local Coevon host: {ex}")
        GLib.timeout_add_seconds(10, self.check_ready)

    def on_destroy(self, *_):
        self.alive = False
        if self.host:
            self.host.close()

    def say(self, text):
        self.notice.set_text(str(text))

    def check_ready(self):
        if self.alive and not self.connected and self.host and not self.host.closed:
            self.fail_host("The local host did not complete the protocol handshake.")
        return GLib.SOURCE_REMOVE

    def fail_host(self, error):
        if self.alive:
            self.connected = False
            self.opening = False
            self.opened_binding = None
            interrupted = self.first_map is not None
            self.first_map = None
            self.operation = None
            self.trial_review = None
            self.callbacks.clear()
            self.scopes.clear()
            if self.host:
                self.host.close()
            self.apply_project(None)
            self.update_review()
            self.reset_report()
            self.update_tasks()
            if interrupted:
                self.set_first_map_status(
                    "The local host disconnected before confirming the draft. "
                    "A draft may already have been saved. Reopen Coevon before trying again."
                )
            self.say(error)
        return GLib.SOURCE_REMOVE

    def request(self, method, params, done=None, *, watchdog=True):
        if self.first_map is not None and method not in {"createMap", "cancelCreateMap"}:
            return False
        if not self.connected or not self.host:
            self.say("The local host is not connected.")
            return False
        self.sequence += 1
        request_id = self.sequence
        self.callbacks[request_id] = done or (lambda _, error: self.say(error) if error else None)
        self.host.send(request_id, method, params)
        if watchdog:
            GLib.timeout_add_seconds(15, self.request_timeout, request_id)
        return True

    def request_timeout(self, request_id):
        if self.alive and request_id in self.callbacks:
            self.fail_host("The local host stopped responding. Reopen Coevon to see the current project state.")
        return GLib.SOURCE_REMOVE

    def receive(self, msg):
        if not self.alive or not self.host or self.host.closed:
            return GLib.SOURCE_REMOVE
        event = msg.get("event")
        if event == "ready":
            if self.connected or type(msg.get("protocol")) is not int or msg["protocol"] != 1:
                return self.fail_host("Coevon and its host use different protocols.")
            self.connected = True
            self.say("Choose a source folder or map to inspect. All files start locked.")
            if self.config.map is not None:
                self.open_project(self.config.map, self.config.repo)
        elif not self.connected:
            return self.fail_host("The local host sent state before its protocol handshake.")
        elif event == "state":
            scope = msg.get("scope")
            data = msg.get("data")
            if scope in {"project", "review", "todos", "extensions", "tasks", "task", "creating"}:
                self.scopes[scope] = data if isinstance(data, dict) else None
            if scope == "creating" and isinstance(data, dict):
                asked = round_number(data.get("asked"))
                if asked is not None:
                    self.creating_round = max(asked, self.creating_round)
            if self.first_map is not None and scope in {"project", "creating"}:
                if scope == "project":
                    self.first_map.project_data = self.scopes["project"]
                else:
                    self.first_map.observe(data)
                self.reconcile_first_map()
            elif scope == "project" and not self.opening:
                # Notifications never authorize a new binding. A pending explicit
                # open or first-map receipt is matched before changing projects.
                candidate = bound_project(data)
                matched = candidate and self.opened_binding == (candidate.map, candidate.repo)
                self.apply_project(data if matched else None)
            if scope in {"project", "review", "todos"}:
                self.update_review()
            if scope == "tasks":
                self.update_tasks()
            if scope == "task":
                self.refresh_report()
        elif event == "message" and isinstance(msg.get("text"), str):
            # openTask can emit a danger message, then reply with JSON success.
            # A same-ID error may leave the old host detail in place.
            if self.report_pending and self.report_pending[0] == "openTask" and msg.get("tone") == "danger":
                self.report_pending = None
            if (self.operation and self.operation[0] == "trial"
                    and msg.get("tone") == "danger"
                    and not (self.scopes.get("todos") or {}).get("preparing")):
                self.operation = None
            self.say(msg["text"])
        elif type(msg.get("id")) is int and msg["id"] in self.callbacks:
            done = self.callbacks.pop(msg["id"])
            done(msg.get("result"), msg.get("error"))
        self.update_actions()
        return GLib.SOURCE_REMOVE

    def choose_map(self):
        if not self.open_button.get_sensitive():
            return
        picker = Gtk.FileChooserDialog(
            title="Open an existing map", transient_for=self, modal=True,
            action=Gtk.FileChooserAction.OPEN,
        )
        picker.add_buttons("Cancel", Gtk.ResponseType.CANCEL, "Open", Gtk.ResponseType.ACCEPT)
        types = Gtk.FileFilter()
        types.set_name("JSON maps")
        types.add_pattern("*.json")
        picker.add_filter(types)
        extra = row()
        extra.pack_start(label("Git checkout (optional)"), False, False, 0)
        folder = Gtk.FileChooserButton(title="Choose project folder", action=Gtk.FileChooserAction.SELECT_FOLDER)
        extra.pack_start(folder, True, True, 0)
        extra.show_all()
        picker.set_extra_widget(extra)
        response = picker.run()
        map_name, repo_name = picker.get_filename(), folder.get_filename()
        picker.destroy()
        if response == Gtk.ResponseType.ACCEPT and map_name:
            self.open_project(Path(map_name), Path(repo_name) if repo_name else None)

    def open_project(self, map_path, repo):
        if not self.connected or self.opening or self.host_busy():
            return
        try:
            map_path = map_path.resolve(strict=True)
            repo = repo.resolve(strict=True) if repo else None
        except (OSError, RuntimeError) as error:
            self.say(error)
            return
        self.opening = True
        self.set_first_map_status("")
        self.reset_report()
        self.invalidate_guide()
        self.say("Checking the map and checkout with the local host…")
        self.update_actions()

        def opened(_, error):
            self.opening = False
            data = self.scopes.get("project")
            bound = None
            if data:
                try:
                    bound = Project.parse(data)
                except ValueError:
                    pass
            if error or not bound or bound.map != map_path or (repo and bound.repo != repo):
                self.opened_binding = None
                self.apply_project(None, force=True)
                self.say(error or "The host did not open the selected map and checkout.")
                return
            self.opened_binding = (bound.map, bound.repo)
            self.apply_project(data, force=True)

        params = {"map": str(map_path)}
        if repo:
            params["repo"] = str(repo)
        self.request("openProject", params, opened)

    def shows_first_map_entry(self):
        return not self.has_bound_project and self.project is None

    def can_start_first_map(self):
        return bool(self.alive and self.connected and not self.opening
                    and self.shows_first_map_entry() and not self.host_busy() and not self.report_pending)

    def choose_first_map_source(self):
        if not self.can_start_first_map():
            return
        picker = Gtk.FileChooserDialog(
            title="Choose a source folder", transient_for=self, modal=True,
            action=Gtk.FileChooserAction.SELECT_FOLDER,
        )
        picker.add_buttons("Cancel", Gtk.ResponseType.CANCEL, "Choose source folder", Gtk.ResponseType.ACCEPT)
        response, name = picker.run(), picker.get_filename()
        picker.destroy()
        if response == Gtk.ResponseType.ACCEPT and name:
            self.open_source_folder(Path(name))

    def open_source_folder(self, source):
        if not self.can_start_first_map():
            return
        try:
            source = source.resolve(strict=True)
            if not source.is_dir() or not str(source).isprintable():
                raise ValueError("Choose an accessible source folder.")
            conventional = source / "docs" / "arch-map.json"
            try:
                conventional.lstat()
            except FileNotFoundError:
                pass
            else:
                # The existing JSON still goes through the ordinary open flow.
                # A broken symlink or unreadable map must not silently draft.
                # Explicitly bind the selected source: a legacy JSON may
                # name an unrelated checkout as its default repository.
                self.open_project(conventional, source)
                return
        except (OSError, RuntimeError, ValueError) as error:
            self.say(error)
            return
        if self.ask(
            "Open or draft the first map?",
            f"{source}\n\nCoevon reopens a kept map with steps. Otherwise the local service reads "
            "the source and saves a draft, or redrafts a kept empty map, in Coevon’s data folder, "
            "not the checkout. No model or task starts. To open an existing JSON elsewhere, use Open map.",
            "Create offline draft",
        ):
            self.begin_first_map(source)

    def begin_first_map(self, source):
        if not self.can_start_first_map():
            return
        intake = FirstMapIntake(source, self.creating_round)
        self.first_map = intake
        self.tabs.set_current_page(0)
        self.say("Preparing a first map with the local service…")
        self.reset_report()
        self.reconcile_first_map()

        def acknowledged(result, error):
            if self.first_map is not intake:
                return
            if error is not None:
                self.end_first_map(f"The local service could not start the draft: {error}")
            elif intake.acknowledge(result):
                self.reconcile_first_map()
            else:
                intake.recovery = "reply"
                self.reconcile_first_map()

        if self.request("createMap", intake.params, acknowledged, watchdog=False):
            GLib.timeout_add_seconds(15, self.first_map_watchdog, intake, "reply")
            GLib.timeout_add_seconds(120, self.first_map_watchdog, intake, "scan")
        else:
            self.end_first_map("The request was not sent. Reopen Coevon before trying again.")

    def set_first_map_status(self, text):
        self.first_map_status.set_text(text.replace("\0", "␀"))
        self.first_map_status.set_visible(bool(text))

    def first_map_watchdog(self, intake, reason):
        if self.alive and self.first_map is intake and intake.watchdog(reason):
            self.reconcile_first_map()
        return GLib.SOURCE_REMOVE

    def end_first_map(self, text):
        self.first_map = None
        self.say("Choose a source folder or map to inspect. All files start locked.")
        self.set_first_map_status(text)
        self.update_actions()

    def stop_first_map(self):
        intake = self.first_map
        if intake is not None and intake.can_stop:
            intake.stop_requested = True
            intake.recovery = None
            GLib.timeout_add_seconds(15, self.first_map_watchdog, intake, "stop")
            self.reconcile_first_map()

    def reconcile_first_map(self):
        intake = self.first_map
        if intake is None:
            return
        result = intake.outcome()
        if result.kind == "closed":
            self.end_first_map(result.message)
            return
        if result.project is not None:
            self.first_map = None
            self.opened_binding = (result.project.map, result.project.repo)
            if result.kind == "readonly":
                self.first_map_read_only = self.opened_binding
            self.apply_project(result.data, force=True)
            self.set_first_map_status(result.message)
            return

        asked = intake.take_stop()
        if asked is not None:
            def stop_reply(_, error):
                if self.first_map is intake and error is not None:
                    intake.stop_error = "The stop request returned an error; the draft may still finish."
                    self.reconcile_first_map()

            # A success reply does not prove the stop. Keep this intake locked
            # until the matched creating state says cancelled or reports a result.
            self.request("cancelCreateMap", {"asked": asked}, stop_reply, watchdog=False)
        if not intake.binding_watch and intake.awaiting_project:
            intake.binding_watch = True
            intake.recovery = None
            GLib.timeout_add_seconds(10, self.first_map_watchdog, intake, "binding")
        if intake.recovery:
            text = (WAIT_MESSAGES[intake.recovery] + " A draft may already have been saved. "
                    "Keep waiting, or close and reopen Coevon before trying again.")
        elif intake.awaiting_project:
            text = "Waiting for the service to confirm the opened map and checkout."
        elif intake.stop_requested:
            text = intake.stop_error or "Waiting for the service to confirm the stop."
        else:
            stage = intake.frame.get("stage")
            stage = f" ({stage[:80]})" if isinstance(stage, str) and stage.isprintable() else ""
            text = f"Reading {intake.source}{stage}. No model or task starts."
        self.set_first_map_status(text)
        self.update_actions()

    def reload_map(self):
        if self.project:
            self.open_project(self.project.map, self.project.repo)

    def invalidate_guide(self):
        self.guideline += 1
        self.guide = None
        self.chosen.clear()
        self.set_title("Coevon Feature Map")
        self.render_cards()

    def apply_project(self, data, force=False):
        try:
            project = Project.parse(data) if data else None
        except ValueError as error:
            self.say(error)
            project = None
        old_flags = self.host_empty, self.host_draft
        self.host_empty, self.host_draft = map_flags(data if project else None)
        if project == self.project and not force:
            if old_flags != (self.host_empty, self.host_draft):
                if not self.can_edit_map():
                    self.chosen.clear()
                self.show_project_note()
                self.render_cards()
            return
        old = self.project
        self.project = project
        self.has_bound_project |= project is not None
        self.reset_report()
        if self.operation and self.operation[0] == "trial" and self.operation[1].project != project:
            # The host drops a pending trial when its watched map revision
            # changes. No review or danger message need follow that update.
            self.operation = None
        self.invalidate_guide()
        if not old or not project or (old.map, old.repo) != (project.map, project.repo):
            self.goal.get_buffer().set_text("")
            self.search.set_text("")
        self.show_project_note()
        if not project:
            self.update_actions()
            return
        self.say("Reading the feature map…")
        generation = self.guideline

        def read():
            out, error = None, None
            try:
                result = subprocess.run(
                    [str(self.config.cli), "--repo", str(project.repo), "--map", str(project.map), "guide"],
                    cwd=project.repo, stdin=subprocess.DEVNULL, capture_output=True,
                    text=True, encoding="utf-8", errors="strict", timeout=45, check=False,
                )
                if result.returncode:
                    detail = result.stderr.strip()[-1800:]
                    raise ValueError(detail or f"Guide returned exit {result.returncode}")
                out = Guide(json.loads(result.stdout), project)
            except (OSError, ValueError, subprocess.TimeoutExpired) as ex:
                error = str(ex)
            GLib.idle_add(self.finish_read, generation, out, error)

        threading.Thread(target=read, daemon=True).start()

    def show_project_note(self):
        if not self.project:
            text = ("Open a source folder or choose an existing map JSON." if self.shows_first_map_entry()
                    else "Choose an existing map JSON to open a different project.")
        else:
            text = f"{self.project.repo}\nMap: {self.project.map}"
            if not self.can_edit_map():
                text += "\nRead only · empty, retained, or unconfirmed map."
            elif self.host_draft:
                text += "\nOffline draft · not yet reviewed. No file permission is granted."
        self.project_note.set_text(text)

    def finish_read(self, generation, guide, error):
        if not self.alive or generation != self.guideline:
            return GLib.SOURCE_REMOVE
        if error:
            self.say(f"Cannot read the feature map: {error}")
        else:
            self.guide = guide
            count = len(guide.groups)
            self.set_title(f"Coevon Feature Map · {count} features")
            self.say("All features start locked. Select only the ones you intend to change."
                     if self.can_edit_map() else "You can inspect details and evidence without changing the map.")
        self.render_cards()
        return GLib.SOURCE_REMOVE

    def render_cards(self):
        if not self.alive:
            return
        for existing in self.flow.get_children():
            existing.destroy()
        self.toggles.clear()
        self.cards = []
        self.shown = 0
        self.more.hide()
        if self.guide:
            self.cards = list(self.guide.ordered(self.search.get_text()))
            cov = self.guide
            coverage = f"{len(self.cards)} features · parsed {cov.parsed} · skipped {cov.skipped} · unmatched {cov.unmatched}"
            if cov.limited:
                coverage += " · scanner limit reached"
            self.coverage.set_text(coverage + "\nStatic evidence can miss runtime links.")
            if self.cards:
                self.more_cards()
            else:
                self.flow.add(label("No matching features."))
                self.flow.show_all()
        else:
            self.coverage.set_text("")
        self.show_scope()

    def more_cards(self):
        if not self.guide:
            return
        end = min(len(self.cards), self.shown + self.PAGE_SIZE)
        for i in self.cards[self.shown:end]:
            self.flow.add(self.card(self.guide, i))
        self.shown = end
        self.flow.show_all()
        self.more.set_visible(self.shown < len(self.cards))

    def card(self, guide, i):
        g = guide.groups[i]
        card = Gtk.Frame()
        body = padded(column(), 10)
        heading = label(guide.names[i], 28, True)
        body.pack_start(heading, False, False, 0)
        routes = list(dict.fromkeys(r.label for r in g.routes if r.label))
        if routes or g.read_only_file:
            body.pack_start(label(" · ".join(routes[:2]) or g.read_only_file, 26), False, False, 0)
        outgoing = list(dict.fromkeys(guide.names[n] for n in guide.neighbours[i]))
        if outgoing:
            body.pack_start(label("→ " + " · ".join(outgoing[:2]), 26), False, False, 0)

        toggle = Gtk.ToggleButton()
        self.toggles[i] = toggle
        toggle.set_sensitive(g.grantable and self.can_edit_map() and self.bound() and not self.host_busy())
        toggle.set_active(i in self.chosen)

        def paint():
            word = ("View only" if not g.grantable or not self.can_edit_map()
                    else "May change" if i in self.chosen else "Locked")
            toggle.set_label(word)
            toggle.get_accessible().set_name(f"{guide.names[i]} · {word}")
            style = toggle.get_style_context()
            if i in self.chosen:
                style.add_class("suggested-action")
            else:
                style.remove_class("suggested-action")

        def change(control):
            if (guide is not self.guide or not g.grantable or not self.can_edit_map()
                    or not self.bound() or self.host_busy()):
                return
            if control.get_active():
                self.chosen.add(i)
            else:
                self.chosen.discard(i)
            paint()
            self.show_scope()

        paint()
        toggle.connect("toggled", change)
        body.pack_start(toggle, False, False, 0)
        body.pack_start(button("Details & evidence", lambda: self.details(guide, i)), False, False, 0)
        explain = button("Explanation draft…", lambda: self.explain(guide, i))
        explain.get_accessible().set_name(f"{guide.names[i]} · Explanation draft")
        body.pack_start(explain, False, False, 0)
        card.add(body)
        return card

    def explain(self, guide, i):
        if guide is not self.guide or not self.bound():
            return
        draft = guide.explanation_draft(i)
        dialog = Gtk.Dialog(title="Explanation draft", transient_for=self, modal=True)
        dialog.set_default_size(680, 440)
        dialog.add_buttons("Close", Gtk.ResponseType.CLOSE, "Copy draft", Gtk.ResponseType.APPLY)
        dialog.set_default_response(Gtk.ResponseType.CLOSE)
        box = padded(column())
        box.pack_start(label("Local draft only. No model request is sent and no files are unlocked.", 72),
                       False, False, 0)
        view = readonly_text()
        view.get_buffer().set_text(draft)
        box.pack_start(scroll(view), True, True, 0)
        dialog.get_content_area().pack_start(box, True, True, 0)
        dialog.show_all()
        response = dialog.run()
        dialog.destroy()
        if response == Gtk.ResponseType.APPLY and self.alive and guide is self.guide and self.bound():
            copy_text(draft)

    def details(self, guide, i):
        if guide is not self.guide:
            return
        dialog = Gtk.Dialog(title=guide.names[i], transient_for=self, modal=True)
        dialog.set_default_size(690, 520)
        dialog.add_button("Close", Gtk.ResponseType.CLOSE)
        g = guide.groups[i]
        if self.can_add_feature(guide, i):
            dialog.add_button("Add to map…", Gtk.ResponseType.APPLY)
        dialog.set_default_response(Gtk.ResponseType.CLOSE)
        box = padded(column())
        select = Gtk.SearchEntry(placeholder_text="Find evidence by route, file or relation")
        box.pack_start(select, False, False, 0)
        list_box = column()
        box.pack_start(scroll(list_box), True, True, 0)
        rows = guide.evidence(i)
        if g.tests:
            rows.append(("Map lists these tests: " + ", ".join(g.tests), ()))

        def render(*_):
            for child in list_box.get_children():
                child.destroy()
            query = select.get_text().strip().casefold()
            matches = [
                (description, positions) for description, positions in rows
                if query in description.casefold() or any(query in p.label.casefold() for p in positions)
            ]
            if not matches:
                list_box.pack_start(label("No matching evidence was recorded."), False, False, 0)

            def page(at):
                for desc, positions in matches[at:at + self.PAGE_SIZE]:
                    list_box.pack_start(label(desc, 75, True), False, False, 0)
                    for source in positions:
                        if source.file:
                            list_box.pack_start(
                                button(source.label, lambda s=source: self.open_source(guide, s, dialog)),
                                False, False, 0,
                            )
                next_at = at + self.PAGE_SIZE
                if next_at < len(matches):
                    def load_more():
                        more.destroy()
                        page(next_at)

                    more = button("Show more evidence", load_more)
                    list_box.pack_start(more, False, False, 0)
                list_box.show_all()

            page(0)

        select.connect("search-changed", render)
        dialog.get_content_area().pack_start(box, True, True, 0)
        render()
        dialog.show_all()
        response = dialog.run()
        dialog.destroy()
        if response == Gtk.ResponseType.APPLY:
            self.add_feature(guide, i)

    def open_source(self, guide, location, parent):
        if guide is not self.guide:
            self.say("The map changed; reopen its evidence before reading a file.")
            return
        try:
            source = read_source(guide.project.repo, location.file)
        except (OSError, ValueError) as error:
            self.say(f"Cannot preview {location.label}: {error}")
            return
        dialog = Gtk.Dialog(title=location.label, transient_for=parent, modal=True)
        dialog.set_default_size(790, 550)
        dialog.add_button("Close", Gtk.ResponseType.CLOSE)
        view = readonly_text()
        view.set_wrap_mode(Gtk.WrapMode.NONE)
        buffer = view.get_buffer()
        buffer.set_text(source)
        if 0 < location.line <= buffer.get_line_count():
            start = buffer.get_iter_at_line(location.line - 1)
            if isinstance(start, tuple):
                start = start[-1]
            end = start.copy()
            end.forward_to_line_end()
            buffer.select_range(start, end)
        dialog.get_content_area().pack_start(scroll(view), True, True, 0)
        dialog.show_all()
        view.scroll_mark_onscreen(buffer.get_insert())
        dialog.run()
        dialog.destroy()

    def scope(self):
        return self.guide.scope(self.chosen) if self.guide else None

    def sync_scope_picker(self):
        # Keep native keyboard selection/focus while filtering, paging, or
        # refreshing unchanged scope. Indices are meaningful only in this Guide.
        indices = tuple(sorted(self.chosen))
        snapshot = (self.guide, indices)
        if snapshot == self.scope_snapshot:
            return
        model, selected = self.scope_selection.get_selected()
        keep = (model[selected][2] if selected is not None and self.scope_snapshot
                and self.scope_snapshot[0] is self.guide else None)
        self.scope_snapshot = snapshot
        self.scope_rows.clear()
        for i in indices:
            group_id = self.guide.groups[i].id
            entry = self.scope_rows.append((i, self.guide.names[i], group_id))
            if group_id == keep:
                self.scope_selection.select_iter(entry)
        self.scope_picker.set_visible(bool(indices))
        if indices:
            # no-show-all on the group prevents the main window from
            # presenting an empty list before any feature is allowed.
            for child in self.scope_picker.get_children():
                child.show_all()

    def selected_scope_feature(self):
        if (not self.bound() or not self.can_edit_map() or self.host_busy() or not self.scope_snapshot
                or self.scope_snapshot[0] is not self.guide):
            return None
        model, selected = self.scope_selection.get_selected()
        if selected is not None:
            i, _, group_id = model[selected]
            if i in self.chosen and self.guide.groups[i].id == group_id:
                return i
        return None

    def update_lock_scope_feature(self):
        self.lock_scope_feature_button.set_sensitive(self.selected_scope_feature() is not None)

    def lock_scope_feature(self):
        i = self.selected_scope_feature()
        if i is None:
            return
        self.chosen.remove(i)
        # A visible card emits a synchronous toggled signal. Preserve all
        # other cards and the user's search, keyboard focus, paging and goal.
        toggle = self.toggles.get(i)
        if toggle is not None and toggle.get_active():
            toggle.set_active(False)
        else:
            self.show_scope()

    def show_scope(self):
        self.sync_scope_picker()
        s = self.scope()
        if not s or not s.ids:
            self.scope_label.set_text("No features selected. No files may change.")
        else:
            report = [
                f"{len(s.ids)} selected · {len(s.files)} permitted files",
                *s.files,
            ]
            if s.shared:
                report.extend(("", "Shared files stay locked:", *s.shared))
            if s.affected:
                report.extend(("", "Possible impact · not granted:", *(self.guide.names[i] for i in s.affected)))
            if s.affected_limited:
                report.extend(("", "Impact list is incomplete. Additional features may be affected."))
            if s.empty_group:
                report.extend(("", "At least one selected feature has no unshared files."))
            self.scope_label.set_text("\n".join(report))
        self.update_actions()

    def clear_selection(self):
        if not self.bound() or not self.can_edit_map() or self.host_busy():
            return
        self.chosen.clear()
        self.render_cards()

    def goal_text(self):
        buffer = self.goal.get_buffer()
        return buffer.get_text(buffer.get_start_iter(), buffer.get_end_iter(), False).strip()

    def bound(self):
        return bool(self.connected and not self.opening and self.guide and self.guide.project == self.project)

    def can_edit_map(self):
        # A failed/uncertain intake cannot become writable just because a
        # watched revision or Reload reuses the same path this session.
        return bool(self.project and self.host_empty is False
                    and self.first_map_read_only != (self.project.map, self.project.repo))

    def host_busy(self):
        todo = self.scopes.get("todos") or {}
        return bool(self.first_map or self.operation or todo.get("preparing") or self.scopes.get("review") is not None)

    def update_actions(self):
        if not self.alive:
            return
        self.open_button.set_sensitive(self.connected and not self.opening and not self.host_busy())
        self.reload_button.set_sensitive(self.open_button.get_sensitive() and self.project is not None)
        intake = self.first_map
        self.open_source_button.set_visible(self.shows_first_map_entry() and intake is None)
        self.open_source_button.set_sensitive(self.can_start_first_map())
        self.stop_first_map_button.set_visible(intake is not None)
        self.stop_first_map_button.set_sensitive(bool(intake and intake.can_stop))
        self.close_first_map_button.set_visible(bool(intake and intake.recovery))
        self.tasks.set_sensitive(intake is None)
        self.goal.set_editable(self.can_edit_map() and not self.host_busy())
        s = self.scope()
        self.try_button.set_sensitive(
            bool(self.bound() and self.can_edit_map() and not self.host_busy() and s and s.files and not s.empty_group
                 and 0 < len(self.goal_text()) <= 2000)
        )
        self.clear_button.set_sensitive(bool(self.chosen and self.bound() and self.can_edit_map()
                                             and not self.host_busy()))
        self.update_lock_scope_feature()
        self.close_review.set_sensitive(bool(self.connected and self.owns_review() and not self.operation))
        for i, toggle in self.toggles.items():
            toggle.set_sensitive(bool(self.bound() and self.can_edit_map() and not self.host_busy()
                                      and self.guide.groups[i].grantable))
        self.open_task.set_sensitive(bool(self.selected_report_target() and not self.report_pending))
        self.read_diff.set_sensitive(bool(self.current_diff_key() and not self.report_pending))
        self.export_diff.set_sensitive(bool(self.current_export_key() and not self.report_pending))

    def ask(self, title, text, action):
        dialog = Gtk.MessageDialog(
            transient_for=self, modal=True, message_type=Gtk.MessageType.QUESTION, text=title,
        )
        dialog.format_secondary_text(text)
        dialog.add_buttons("Cancel", Gtk.ResponseType.CANCEL, action, Gtk.ResponseType.OK)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        answer = dialog.run()
        dialog.destroy()
        return answer == Gtk.ResponseType.OK

    def try_review(self):
        if not self.try_button.get_sensitive() or not self.bound():
            return
        guide, scope, note = self.guide, self.scope(), self.goal_text()
        trial = TrialReviewRequest(guide.project, scope.ids, scope.files)
        params = {**trial.project.params(), "groups": list(trial.groups), "files": list(trial.files), "note": note}

        def current():
            return (self.bound() and self.can_edit_map() and self.guide is guide
                    and self.scope() == scope and self.goal_text() == note)

        def prepare():
            if not current() or self.host_busy():
                self.say("The selection changed. Check it before preparing a trial review.")
                return
            pending = ("trial", trial)
            self.operation = pending
            self.update_actions()
            self.say("Checking the exact file scope with the local host…")

            def acknowledged(_, error):
                if self.operation is not pending:
                    return
                if error:
                    self.operation = None
                    self.say(error)
                self.update_review()

            def no_review():
                if self.alive and self.operation is pending:
                    self.operation = None
                    self.say("The host did not return a trial review. Check the project and try again.")
                    self.update_actions()
                return GLib.SOURCE_REMOVE

            if self.request("prepareTrial", params, acknowledged):
                GLib.timeout_add_seconds(45, no_review)

        if (self.scopes.get("extensions") or {}).get("strict") is True:
            prepare()
            return
        if not self.ask(
            "Enable strict task checks?",
            "This saves a Coevon-wide setting. Preparing a review does not start an agent or create a worktree.",
            "Enable checks",
        ) or not current() or self.host_busy():
            return
        self.operation = ("setting",)
        self.update_actions()

        def enabled(_, error):
            self.operation = None
            if error or (self.scopes.get("extensions") or {}).get("strict") is not True:
                self.say(error or "The host did not enable strict task checks.")
            else:
                prepare()
            self.update_actions()

        self.request("setExtension", {"name": "strict", "on": True}, enabled)

    def can_add_feature(self, guide, i):
        return (self.alive and guide is self.guide and self.bound() and self.can_edit_map()
                and not self.host_busy() and guide.groups[i].pinnable)

    def add_feature(self, guide, i):
        if not self.can_add_feature(guide, i):
            return
        group = guide.groups[i]
        dialog = Gtk.Dialog(title="Add one file to the map", transient_for=self, modal=True)
        dialog.add_buttons("Cancel", Gtk.ResponseType.CANCEL, "Update map", Gtk.ResponseType.APPLY)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        box = padded(column())
        content = (
            f"File: {group.read_only_file}\nMap: {guide.project.map}\n\n"
            "Writes one source anchor to the map. It does not commit or grant access. "
            "After the reload, all features will be locked."
        )
        name = Gtk.Entry(text=group.name, max_length=160, placeholder_text="Feature name")
        box.pack_start(label(content, 72, True), False, False, 0)
        box.pack_start(name, False, False, 0)
        dialog.get_content_area().pack_start(box, True, True, 0)
        name.connect("changed", lambda *_: dialog.set_response_sensitive(
            Gtk.ResponseType.APPLY, bool(name.get_text().strip())
        ))
        dialog.set_response_sensitive(Gtk.ResponseType.APPLY, bool(name.get_text().strip()))
        dialog.show_all()
        response = dialog.run()
        chosen_name = name.get_text().strip()
        dialog.destroy()
        if response != Gtk.ResponseType.APPLY or not chosen_name or not self.can_add_feature(guide, i):
            return
        self.operation = ("map_write",)
        self.update_actions()

        def updated(_, error):
            self.operation = None
            if error:
                self.say(error)
            else:
                if self.guide is guide:
                    self.invalidate_guide()  # never reuse grants if the expected state did not arrive
                self.say("Map updated. All features are locked until you select them again.")
            self.update_actions()

        self.request(
            "addFeature",
            {**guide.project.params(), "file": group.read_only_file, "name": chosen_name},
            updated,
        )

    def same_checkout(self, other):
        return bool(self.project and (self.project.map, self.project.repo) == (other.map, other.repo))

    def owns_review(self):
        data = self.scopes.get("review")
        if not data or not self.trial_review:
            return False
        trial, revision = self.trial_review
        return self.same_checkout(trial.project) and trial.matching_revision(data) == revision

    def update_review(self):
        data = self.scopes.get("review")
        if self.operation and self.operation[0] == "trial" and data is not None:
            _, trial = self.operation
            # The host can publish preparing=false before it publishes review.
            # Only claim a host response for the current, exact file selection.
            self.operation = None
            revision = trial.matching_revision(data) if self.project == trial.project else None
            if revision is not None:
                self.trial_review = (trial, revision)
                self.tabs.set_current_page(1)
                self.say("Trial scope prepared. No agent or worktree was started.")
            else:
                self.say("The host review did not match this selection. Coevon will not discard it here.")
        if data is None:
            self.trial_review = None
            self.review_text.get_buffer().set_text("No host trial review is open.")
        elif self.trial_review:
            trial, _ = self.trial_review
            if not self.owns_review():
                self.trial_review = None
                self.review_text.get_buffer().set_text("The review changed. Check its current scope before proceeding.")
            elif self.project != trial.project:
                self.review_text.get_buffer().set_text("The map changed after this trial was prepared. Discard the stale review to make a fresh selection.")
            else:
                lines = [f"Branch: {data.get('branch', '')}", f"Baseline: {data.get('base', '')}", ""]
                for entry in data.get("entries", []):
                    lines.append(f"Goal: {entry.get('note', '')}")
                for role in data.get("roles", []):
                    lines.extend(("", f"Role: {role.get('name') or role.get('id', '')}",
                                  *role.get("files", [])))
                    if role.get("tests"):
                        lines.extend(("Recorded test requirements:", *role["tests"]))
                if data.get("problems"):
                    lines.extend(("", "Host blockers:", *data["problems"]))
                self.review_text.get_buffer().set_text("\n".join(lines))
        else:
            self.review_text.get_buffer().set_text("A different review is open. Coevon will not discard it here.")
        self.update_actions()

    def discard_review(self):
        if not self.owns_review() or not self.connected or self.operation:
            return
        self.operation = ("discard",)

        def finished(_, error):
            self.operation = None
            if error:
                self.say(error)
            else:
                self.say("Trial review discarded. No worktree was created.")
                self.tabs.set_current_page(0)
            self.update_actions()

        self.request("closeReview", {}, finished)
        self.update_actions()

    def update_tasks(self):
        current = self.tasks.get_active_id()
        self.tasks.handler_block(self.task_selection_handler)
        try:
            self.tasks.remove_all()
            self.task_attempts.clear()
            for card in (self.scopes.get("tasks") or {}).get("cards", []):
                if isinstance(card, dict) and isinstance(card.get("id"), str):
                    self.task_attempts[card["id"]] = card.get("attempt")
                    self.tasks.append(card["id"], f"{card.get('title') or card['id']} · {card['id']}")
            if current:
                self.tasks.set_active_id(current)
        finally:
            self.tasks.handler_unblock(self.task_selection_handler)
        if self.tasks.get_active_id() != current:
            self.report_selection_changed()
        else:
            self.refresh_report()

    def report_selection_changed(self, *_):
        self.report_selection += 1
        self.report_target = self.report_diff = self.report_export = None
        self.refresh_report()

    def selected_report_target(self):
        key = self.tasks.get_active_id()
        return ((self.project, key) if self.connected and not self.opening and self.first_map is None
                and self.project and key else None)

    def current_report(self):
        target = self.selected_report_target()
        data = self.scopes.get("task")
        if target and target == self.report_target and data and data.get("id") == target[1]:
            attempt = self.task_attempts.get(target[1])
            read_attempt = data.get("attempt")
            if attempt is None or (type(attempt) is int and type(read_attempt) is int and read_attempt == attempt):
                return data
        return None

    def current_diff_key(self):
        identity = task_diff_identity(self.current_report())
        return (self.report_target, identity) if identity is not None else None

    def current_export_key(self):
        key = self.current_diff_key()
        if key is None:
            return None
        task, attempt, _, _ = key[1]
        listed = self.task_attempts.get(task)
        return key if self.can_edit_map() and type(listed) is int and listed == attempt else None

    def refresh_report(self):
        data = self.current_report()
        preview = task_diff_preview(data) if self.report_diff is not None else None
        if not preview or self.report_diff != (self.current_diff_key(), preview):
            self.report_diff = None
            preview = None
        if self.report_export and self.report_export[0] != self.current_export_key():
            self.report_export = None
        self.set_report(data, preview, self.report_export[1] if self.report_export else None)
        self.update_actions()

    def reset_report(self):
        self.report_target = self.report_pending = self.report_diff = self.report_export = None
        self.set_report(None)

    def report_command(self, target, method, params, accept, *, current=None):
        pending = (method, target, self.report_selection)
        self.report_pending = pending
        self.refresh_report()

        def done(result, error):
            if self.report_pending is not pending:
                return
            self.report_pending = None
            if (self.selected_report_target() == target and self.report_selection == pending[2]
                    and (current is None or current())):
                if error is not None:
                    self.say(error)
                else:
                    accept(result)
            self.refresh_report()

        if not self.request(method, params, done):
            self.report_pending = None
            self.refresh_report()

    def open_task_report(self):
        target = self.selected_report_target()
        if target is None or self.report_pending:
            return
        self.report_target = self.report_diff = self.report_export = None

        def opened(_):
            self.report_target = target

        self.report_command(target, "openTask", {"id": target[1]}, opened)

    def read_task_diff(self):
        key = self.current_diff_key()
        if key is None or self.report_pending:
            return
        self.report_diff = self.report_export = None

        def received(_):
            # State for a changed snapshot arrives before the host reply.
            # A failed call can leave the old diff on the host; an unchanged
            # successful read may legitimately send no new state event.
            preview = task_diff_preview(self.current_report())
            if preview and self.current_diff_key() == key:
                self.report_diff = (key, preview)
            else:
                self.say("The selected worktree changed or no diff was returned. Read it again.")

        self.report_command(self.report_target, "taskDiff", {}, received)

    def export_task_diff(self):
        key = self.current_export_key()
        if key is None or self.report_pending:
            return
        self.report_export = None
        task, attempt, _, _ = key[1]

        def saved(result):
            file = result.get("file") if isinstance(result, dict) else None
            if not isinstance(file, str) or not file.startswith("/") or not file.isprintable():
                self.say("The host did not return a displayable export path. Inspect the task folder before trying again.")
                return
            # Display only: the host owns the destination and the file write.
            self.report_export = (key, file)

        self.report_command(key[0], "exportTaskDiff", {"seen": {"task": task, "attempt": attempt}}, saved,
                            current=lambda: self.current_export_key() == key)

    def set_report(self, data, preview=None, exported=None):
        if not data:
            text = "Choose a recorded task to inspect its host evidence."
        elif data.get("error"):
            text = str(data["error"])
        else:
            fields = {
                key: data[key] for key in (
                    "id", "title", "phase", "trialGoal", "attempt", "base", "planBase", "path", "worktree",
                    "stages", "outcome",
                ) if key in data and data[key] is not None
            }
            # Stage acceptance is historical. The host's item statuses above
            # already account for stale reviews, unlike those raw verdicts.
            stages = fields.get("stages")
            if isinstance(stages, list):
                fields["stages"] = [{k: v for k, v in stage.items() if k != "acceptance"}
                                    for stage in stages if isinstance(stage, dict)]
            else:
                fields.pop("stages", None)
            text = "\n".join(change_report_checks(data))
            criteria = task_acceptance_lines(data)
            if criteria:
                text += "\n\n" + "\n".join(criteria)
            if exported:
                text = "Last explicit export for this round (not a live diff):\n" + exported + "\n\n" + text
            if fields:
                text += "\n\nTask details (not verification):\n" + json.dumps(fields, indent=2, ensure_ascii=False)
            if preview:
                text += "\n\n" + preview
        self.report.get_buffer().set_text(text.replace("\0", "␀"))


class Desktop(Gtk.Application):
    def __init__(self, config):
        super().__init__()
        self.config = config
        self.window = None

    def do_activate(self):
        if self.window is None:
            self.window = Window(self, self.config)
        self.window.present()

    def stop(self, *args):
        if self.window:
            self.window.destroy()
        self.quit()
        return GLib.SOURCE_REMOVE


if __name__ == "__main__":
    if not Gtk.init_check(None)[0]:
        sys.exit("Coevon Desktop needs an X11 or Wayland desktop session.")
    app = Desktop(args)
    GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGTERM, app.stop)
    result = app.run([sys.argv[0]])
    if app.window and app.window.host:
        app.window.host.reap()
    raise SystemExit(result)
