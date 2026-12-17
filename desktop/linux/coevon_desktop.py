#!/usr/bin/env python3
"""GTK desktop client for the versioned Coevon host protocol.

The window inspects real projects and worktrees, and presents the host's
revision-bound dispatch review. It never edits a task or Git directly.
"""
import argparse
import json
from pathlib import Path
import subprocess
import threading

import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gio, GLib, Gtk


class Host:
    def __init__(self, executable, receive, gone):
        self.receive, self.gone = receive, gone
        self.proc = subprocess.Popen(
            [str(executable)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            text=True, encoding="utf-8", bufsize=1,
        )
        self.ready = False
        self.next_id = 0
        self.pending = {}
        self.closed = False
        self.deadline = GLib.timeout_add_seconds(8, self.expire_handshake)
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        try:
            with self.proc.stdout as stream:
                for line in stream:
                    message = json.loads(line)
                    if not isinstance(message, dict):
                        raise ValueError("expected a host message object")
                    GLib.idle_add(self.deliver, message)
            GLib.idle_add(self.lost, "Host disconnected")
        except (OSError, UnicodeError, ValueError):
            GLib.idle_add(self.lost, "Host sent an invalid response or disconnected")

    def expire_handshake(self):
        self.deadline = 0
        if not self.ready:
            self.lost("Host did not finish the handshake")
        return GLib.SOURCE_REMOVE

    def deliver(self, message):
        if self.closed:
            return GLib.SOURCE_REMOVE
        if message.get("event") == "ready":
            if self.ready or message.get("protocol") != 1:
                self.lost("Unsupported host protocol")
                return GLib.SOURCE_REMOVE
            self.ready = True
            GLib.source_remove(self.deadline)
            self.deadline = 0
        elif not self.ready:
            self.lost("Host did not negotiate a protocol")
            return GLib.SOURCE_REMOVE
        if "id" in message:
            timer = self.pending.pop(message["id"], None)
            if timer is None:
                return GLib.SOURCE_REMOVE
            GLib.source_remove(timer)
        self.receive(message)
        return GLib.SOURCE_REMOVE

    def call(self, method, params=None):
        if not self.ready or self.closed:
            return
        self.next_id += 1
        request_id = self.next_id
        try:
            request = {"id": request_id, "method": method, "params": params or {}}
            self.proc.stdin.write(json.dumps(request) + "\n")
            self.proc.stdin.flush()
            self.pending[request_id] = GLib.timeout_add_seconds(
                90, self.expire_request, request_id,
            )
        except OSError:
            self.lost("Host disconnected while sending the request")

    def expire_request(self, request_id):
        self.pending.pop(request_id, None)
        self.receive({"error": "The host did not answer this request in time"})
        return GLib.SOURCE_REMOVE

    def lost(self, reason):
        if not self.closed:
            self.close()
            self.gone(reason)
        return GLib.SOURCE_REMOVE

    def close(self):
        if self.closed:
            return
        self.closed = True
        if self.deadline:
            GLib.source_remove(self.deadline)
            self.deadline = 0
        for timer in self.pending.values():
            GLib.source_remove(timer)
        self.pending.clear()
        try:
            self.proc.stdin.close()
        except OSError:
            pass
        # EOF gives the managed host time to clean up. No task is launched by
        # this client; a broken host is still reaped if it ignores EOF.
        threading.Thread(target=self.reap, daemon=False).start()

    def reap(self):
        try:
            self.proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()


class Window(Gtk.ApplicationWindow):
    def __init__(self, app, options):
        super().__init__(application=app, title="Coevon")
        self.options = options
        self.host = None
        self.project = None
        self.review = None
        self.set_default_size(1040, 680)
        self.connect("delete-event", self.closing)
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10, margin=16)
        self.add(box)
        tools = Gtk.Box(spacing=8)
        box.pack_start(tools, False, False, 0)
        self.open_button = self.button(tools, "Open project map…", self.choose_map)
        self.refresh_button = self.button(
            tools, "Refresh worktrees", lambda *_: self.host.call("refreshTasks"),
        )
        self.reconnect_button = self.button(tools, "Reconnect host", lambda *_: self.start())
        self.status = Gtk.Label(label="Starting Coevon host…", xalign=0, wrap=True, selectable=True)
        self.status.set_line_wrap(True)
        box.pack_start(self.status, False, False, 0)
        self.review_button = self.button(
            tools, "Prepare dispatch…", lambda *_: self.host.call("prepareReview"),
        )
        self.check_button = self.button(
            tools, "Check dispatch permissions", lambda *_: self.host.call("checkReview"),
        )
        self.freeze_button = self.button(tools, "Confirm dispatch…", self.confirm_dispatch)
        self.close_review_button = self.button(
            tools, "Close review", lambda *_: self.host.call("closeReview"),
        )
        self.summary = Gtk.Label(label="No project open", xalign=0, selectable=True)
        box.pack_start(self.summary, False, False, 0)
        pane = Gtk.Paned(orientation=Gtk.Orientation.HORIZONTAL, position=350)
        box.pack_start(pane, True, True, 0)
        self.rows = Gtk.ListStore(str, str, str, str)
        tasks = Gtk.TreeView(model=self.rows, headers_visible=True)
        for label, index in (("Task", 1), ("Phase", 2), ("Round", 3)):
            tasks.append_column(Gtk.TreeViewColumn(label, Gtk.CellRendererText(), text=index))
        self.task_list = tasks
        self.selection = tasks.get_selection()
        self.selection_handler = self.selection.connect("changed", self.selected)
        pane.pack1(self.scroll(tasks), True, False)
        self.detail = Gtk.TextView(editable=False, cursor_visible=False, monospace=True)
        self.detail.set_wrap_mode(Gtk.WrapMode.WORD_CHAR)
        pane.pack2(self.scroll(self.detail), True, False)
        self.start()

    @staticmethod
    def scroll(widget):
        scroll = Gtk.ScrolledWindow()
        scroll.add(widget)
        return scroll

    @staticmethod
    def button(parent, label, action):
        button = Gtk.Button(label=label)
        button.connect("clicked", action)
        parent.pack_start(button, False, False, 0)
        return button

    def enabled(self, ready):
        self.open_button.set_sensitive(ready)
        self.refresh_button.set_sensitive(ready)
        self.reconnect_button.set_sensitive(not ready)
        self.review_buttons()

    def start(self):
        if self.host and not self.host.closed:
            return
        self.enabled(False)
        self.reconnect_button.set_sensitive(False)
        self.status.set_text("Starting Coevon host…")
        try:
            self.host = Host(self.options.host, self.on_message, self.disconnected)
        except OSError as error:
            self.disconnected(str(error))

    def disconnected(self, reason):
        self.enabled(False)
        self.project = None
        self.review = None
        self.review_buttons()
        self.summary.set_text("No live project")
        self.detail.get_buffer().set_text("")
        self.rows.clear()
        self.status.set_text(reason)

    def on_message(self, msg):
        event = msg.get("event")
        if event == "ready":
            self.enabled(True)
            self.status.set_text("Connected • desktop preview • project and task inspection")
            if self.options.map:
                self.open_project(self.options.map, self.options.repo)
        elif event == "state":
            scope, data = msg.get("scope"), msg.get("data")
            if scope == "project":
                self.project = data
                desc = f'{data["name"]}  •  {data["repo"]}' if data else "No project open"
                self.summary.set_text(desc)
                self.review_buttons()
            elif scope == "tasks":
                current, selected = self.selection.get_selected()
                task_id = current[selected][0] if selected is not None else None
                self.selection.handler_block(self.selection_handler)
                try:
                    self.rows.clear()
                    for card in (data or {}).get("cards", []):
                        it = self.rows.append([
                            card["id"], card.get("title") or card["id"],
                            card.get("phase") or card.get("group", ""),
                            str(card["attempt"]) if card.get("attempt") is not None else "—",
                        ])
                        if card["id"] == task_id:
                            self.selection.select_iter(it)
                finally:
                    self.selection.handler_unblock(self.selection_handler)
                if (data or {}).get("error"):
                    self.status.set_text(data["error"])
            elif scope == "review":
                had_review = self.review is not None
                self.review = data
                self.review_buttons()
                if data:
                    self.show_review(data)
                elif had_review:
                    self.detail.get_buffer().set_text("")
                    self.selected(self.selection)
            elif scope == "task":
                if self.review:
                    return
                model, row = self.selection.get_selected()
                if data is None or (row is not None and model[row][0] == data.get("id")):
                    self.show_task(data)
        elif event == "message" or msg.get("error"):
            self.status.set_text(msg.get("error") or msg.get("text") or "")

    def review_buttons(self):
        live = self.host is not None and self.host.ready and not self.host.closed
        review = self.review or {}
        ready = live and bool(review.get("ready")) and not review.get("busy")
        self.review_button.set_sensitive(live and self.project is not None and not self.review)
        self.check_button.set_sensitive(bool(ready))
        self.freeze_button.set_sensitive(bool(ready and review.get("passed") and review.get("revision")))
        self.close_review_button.set_sensitive(bool(live and self.review))
        self.task_list.set_sensitive(live and not self.review)

    def show_review(self, data):
        rows = [
            "Dispatch review • host-verified",
            f'Branch: {data.get("branch", "—")}',
            f'Base: {data.get("base", "—")}',
            f'Review revision: {data.get("revision", "—")}',
        ]
        for entry in data.get("entries", []):
            rows.append(f'  {entry.get("step")}: {entry.get("note") or ""}')
        for role in data.get("roles", []):
            rows.append(f'\n{role.get("id")}  {role.get("name") or ""}')
            for key in ("steps", "files", "dependsOn", "tests"):
                rows.append(f'  {key}: {", ".join(role.get(key) or []) or "—"}')
            for key in ("setting", "acceptance", "reviewer", "prompt"):
                if role.get(key):
                    value = role[key]
                    text = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False)
                    rows.append(f"  {key}: {text}")
        for problem in data.get("problems", []):
            rows.append(f"Blocked: {problem}")
        for result in data.get("results") or []:
            rows.append(str(result.get("text") or ""))
            if result.get("detail"):
                rows.append(str(result["detail"]))
        if data.get("limits"):
            rows.append("Limits: " + json.dumps(data["limits"], ensure_ascii=False))
        self.detail.get_buffer().set_text("\n".join(rows))

    def confirm_dispatch(self, *_):
        shown = self.review or {}
        token = shown.get("revision")
        if not token or not self.freeze_button.get_sensitive():
            return
        dialog = Gtk.MessageDialog(
            transient_for=self, modal=True, message_type=Gtk.MessageType.QUESTION,
            buttons=Gtk.ButtonsType.NONE, text="Create the reviewed task worktree?",
        )
        dialog.format_secondary_text(
            f'Target: {shown.get("branch", "—")}\nBase: {shown.get("base", "—")}\n'
            f'Review: {token}\nThe host will check this exact review again.'
        )
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        dialog.add_button("_Confirm", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        try:
            confirmed = dialog.run() == Gtk.ResponseType.ACCEPT
        finally:
            dialog.destroy()
        if not confirmed:
            return
        if (self.review or {}).get("revision") != token or not self.freeze_button.get_sensitive():
            self.status.set_text("The review changed. Read the current review before confirming.")
            return
        self.host.call("freezeReview", {"revision": token})

    def show_task(self, data):
        if not data:
            self.detail.get_buffer().set_text("")
            return
        rows = [
            ("Task", data.get("id")), ("Round", data.get("attempt")),
            ("Phase", data.get("phase")), ("Worktree", data.get("path")),
            ("Base commit", data.get("base")),
        ]
        indexed = [f"{label}: {value}" for label, value in rows if value is not None]
        items = data.get("requirements") or []
        if items:
            indexed.append("\nAcceptance requirements")
            for requirement in items:
                indexed.append(str(requirement.get("goal") or ""))
                indexed.extend(f"  • {item}" for item in requirement.get("items", []))
        changes = data.get("changes") or {}
        if changes.get("diff"):
            indexed.append("\nChange preview" + (" (truncated)" if changes.get("truncated") else ""))
            indexed.append(changes["diff"])
        self.detail.get_buffer().set_text("\n".join(indexed))

    def selected(self, selection):
        if self.review:
            return
        self.detail.get_buffer().set_text("")
        model, row = selection.get_selected()
        if row is not None and self.host:
            self.host.call("openTask", {"id": model[row][0]})

    def open_project(self, map_path, repo):
        params = {"map": str(Path(map_path).resolve())}
        if repo:
            params["repo"] = str(Path(repo).resolve())
        self.host.call("openProject", params)

    def choose_map(self, *_):
        dialog = Gtk.FileChooserNative.new(
            "Open Coevon project map", self, Gtk.FileChooserAction.OPEN, "_Open", "_Cancel",
        )
        try:
            if dialog.run() == Gtk.ResponseType.ACCEPT:
                filename = dialog.get_filename()
                if filename:
                    self.open_project(filename, None)
        finally:
            dialog.destroy()

    def closing(self, *_):
        if self.host:
            self.host.close()
        return False


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--host", type=Path, required=True,
                        help="Absolute path to the matching coevon-host executable")
    parser.add_argument("--map", type=Path)
    parser.add_argument("--repo", type=Path)
    options = parser.parse_args()
    if not options.host.is_absolute() or not options.host.is_file():
        parser.error("--host must name an existing absolute executable path")
    if options.repo and not options.map:
        parser.error("--repo requires --map")
    app = Gtk.Application(
        application_id="io.github.rockpunkgod.Coevon", flags=Gio.ApplicationFlags.NON_UNIQUE,
    )
    app.connect("activate", lambda application: Window(application, options).show_all())
    return app.run([])


if __name__ == "__main__":
    raise SystemExit(main())
