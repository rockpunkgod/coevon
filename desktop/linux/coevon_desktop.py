#!/usr/bin/env python3
"""GTK desktop client for the versioned Coevon host protocol.

The window inspects real projects and worktrees, and presents the host's
revision-bound dispatch review. It never edits a task or Git directly.
"""
import argparse
import copy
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
        self.task = None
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
        self.edit_review_button = self.button(tools, "Edit role or scope…", self.edit_review)
        self.check_button = self.button(
            tools, "Check dispatch permissions", lambda *_: self.host.call("checkReview"),
        )
        self.freeze_button = self.button(tools, "Confirm dispatch…", self.confirm_dispatch)
        self.close_review_button = self.button(
            tools, "Close review", lambda *_: self.host.call("closeReview"),
        )
        decisions = Gtk.Box(spacing=8)
        box.pack_start(decisions, False, False, 0)
        self.diff_button = self.button(
            decisions, "Load changes", lambda *_: self.host.call("taskDiff"),
        )
        self.accept_button = self.button(decisions, "Review acceptance…", self.review_acceptance)
        self.merge_preview_button = self.button(
            decisions, "Prepare merge preview", lambda *_: self.task_action("prepareMerge"),
        )
        self.confirm_merge_button = self.button(decisions, "Confirm integration…", self.confirm_merge)
        self.manual_button = self.button(decisions, "Review stage…", self.review_stage)
        self.stop_button = self.button(decisions, "Stop stage…", self.stop_stage)
        self.run_stage_button = self.button(decisions, "Start next stage…", self.run_stage)
        self.tests_button = self.button(decisions, "Read next-stage tests", self.read_stage_tests)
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
        self.task_buttons()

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
        self.task = None
        self.review_buttons()
        self.task_buttons()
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
                self.task_buttons()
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
        self.edit_review_button.set_sensitive(bool(live and review.get("revision") and review.get("roles")
                                                   and not review.get("busy")))
        self.check_button.set_sensitive(bool(ready))
        self.freeze_button.set_sensitive(bool(ready and review.get("passed") and review.get("revision")))
        self.close_review_button.set_sensitive(bool(live and self.review))
        self.task_list.set_sensitive(live and not self.review)

    def edit_review(self, *_):
        if not self.edit_review_button.get_sensitive():
            return
        shown = self.review or {}
        token = shown["revision"]
        roles = shown["roles"]
        dialog = Gtk.Dialog(title="Edit one dispatch rule", transient_for=self, modal=True)
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        confirm = dialog.add_button("_Save and require a new check", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10, margin=12)
        dialog.get_content_area().pack_start(panel, True, True, 0)
        pick_role, pick_change = Gtk.ComboBoxText(), Gtk.ComboBoxText()
        value = Gtk.Entry()
        for role in roles:
            pick_role.append_text(f'{role["name"]} ({role["id"]})')
        for widget in (pick_role, pick_change, value):
            panel.pack_start(widget, False, False, 0)
        settings = (
            ("provider", "provider", "Implementing agent"), ("model", "model", "Implementing model"),
            ("effort", "effort", "Implementing effort"), ("reviewer", "reviewer", "Reviewer"),
            ("reviewAgent", "review_agent", "Review agent"), ("reviewModel", "review_model", "Review model"),
            ("reviewEffort", "review_effort", "Review effort"),
        )
        changes = []

        def change_choice(*_):
            i = pick_change.get_active()
            if not 0 <= i < len(changes):
                confirm.set_sensitive(False)
                return
            _, _, initial = changes[i]
            value.set_visible(initial is not None)
            value.set_text(initial or "")
            confirm.set_sensitive(True)

        def role_choice(*_):
            changes.clear()
            pick_change.remove_all()
            i = pick_role.get_active()
            if not 0 <= i < len(roles):
                return
            role = roles[i]
            current = role.get("setting") or {}
            for key, source, label in settings:
                changes.append((label, ("setRole", {"field": key}), str(current.get(source) or "")))
            enabled = role.get("files") or []
            for file in role.get("candidates") or enabled:
                on = file not in enabled
                changes.append((("Allow " if on else "Remove ") + file, ("setScope", {"file": file, "on": on}), None))
            for other in roles:
                if other["id"] == role["id"]:
                    continue
                on = other["id"] not in (role.get("dependsOn") or [])
                changes.append((("Depend on " if on else "Remove dependency on ") + other["name"],
                                ("setDependency", {"stage": other["id"], "on": on}), None))
            changes.append(("Add required test by name", ("requireTest", {}), ""))
            for label, _, _ in changes:
                pick_change.append_text(label)
            pick_change.set_active(0)

        pick_change.connect("changed", change_choice)
        pick_role.connect("changed", role_choice)
        dialog.show_all()
        pick_role.set_active(0)
        try:
            ok = dialog.run() == Gtk.ResponseType.ACCEPT
            i, j = pick_role.get_active(), pick_change.get_active()
            edited = value.get_text().strip()
        finally:
            dialog.destroy()
        if not ok or not (0 <= i < len(roles) and 0 <= j < len(changes)):
            return
        if (self.review or {}).get("revision") != token or not self.edit_review_button.get_sensitive():
            self.status.set_text("The dispatch review changed. Open the current editor first.")
            return
        _, (method, parameters), before = changes[j]
        if method == "requireTest" and not edited:
            self.status.set_text("Enter a required test name.")
            return
        if method == "setRole":
            if edited == before:
                return
            parameters = {**parameters, "value": edited}
        elif method == "requireTest":
            parameters = {"name": edited}
        self.host.call(method, {**parameters, "role": roles[i]["id"], "revision": token})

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

    def task_binding(self):
        task = self.task or {}
        model, selection = self.selection.get_selected()
        if selection is None or self.review or not task.get("stamp"):
            return None
        if model[selection][0] != task.get("id") or type(task.get("attempt")) is not int:
            return None
        return task["id"], task["attempt"], task["stamp"]

    def task_buttons(self):
        task = self.task or {}
        binding = self.task_binding() is not None
        live = self.host is not None and self.host.ready and not self.host.closed
        self.diff_button.set_sensitive(bool(live and task.get("id") and not self.review))
        available = binding and live and not task.get("running") and not task.get("merge")
        self.accept_button.set_sensitive(
            bool(available and task.get("next") == "accept" and not task.get("acceptBlocked")),
        )
        self.merge_preview_button.set_sensitive(
            bool(available and task.get("next") in ("merge", "resolve")),
        )

        self.confirm_merge_button.set_sensitive(bool(live and self.merge_binding()))
        self.manual_button.set_sensitive(bool(live and self.stage_binding()))
        self.stop_button.set_sensitive(bool(live and self.stop_binding()))
        self.run_stage_button.set_sensitive(bool(live and self.execution_binding()))
        selected = self.next_stage()
        self.tests_button.set_sensitive(bool(live and selected and selected[2].get("requiredTests")))

    def next_stage(self):
        task = self.task or {}
        model, row = self.selection.get_selected()
        if (self.review or row is None or model[row][0] != task.get("id") or task.get("running")
            or type(task.get("attempt")) is not int):
            return None
        choice = next((x for x in task.get("stages", []) if x.get("id") == task.get("suggested")), None)
        if choice is None:
            return None
        return task["id"], task["attempt"], choice

    def read_stage_tests(self, *_):
        shown = self.next_stage()
        if shown and self.tests_button.get_sensitive():
            task, round_, stage = shown
            self.host.call("runTask", {"seen":{"task":task,"attempt":round_},
                                      "run":{"action":"tests","stage":stage["id"]}})

    def execution_binding(self):
        shown = self.next_stage()
        task = self.task or {}
        if not shown or task.get("executionBlocked"):
            return None
        id_, round_, stage = shown
        kind = stage.get("expected")
        if kind == "start" and not stage.get("startBlocked"):
            return id_, round_, stage["id"], kind
        if (kind == "review" and not task.get("reviewBlocked")
                and stage.get("reviewProvider") not in (None, "manual")):
            return id_, round_, stage["id"], kind
        return None

    def run_stage(self, *_):
        shown = self.execution_binding()
        if not shown or not self.run_stage_button.get_sensitive():
            return
        id_, round_, stage, kind = shown
        alert = Gtk.MessageDialog(transient_for=self, modal=True, buttons=Gtk.ButtonsType.NONE,
                                  text=f"Start {kind} for {stage}, round {round_}?")
        alert.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        alert.add_button("_Start", Gtk.ResponseType.ACCEPT)
        alert.set_default_response(Gtk.ResponseType.CANCEL)
        try:
            ok = alert.run() == Gtk.ResponseType.ACCEPT
        finally:
            alert.destroy()
        if ok and shown == self.execution_binding() and self.run_stage_button.get_sensitive():
            self.host.call("runTask", {"seen":{"task":id_,"attempt":round_},"run":{
                "action":"implement" if kind == "start" else "review","stage":stage,"expected":kind}})

    def stage_binding(self):
        task = self.task or {}
        token = self.task_binding()
        delta = task.get("changes")
        candidates = [s for s in task.get("stages", []) if s.get("expected") == "review"]
        if not token or task.get("running") or task.get("reviewBlocked") or not isinstance(delta, dict):
            return None
        if delta.get("truncated") is not False or len(candidates) != 1:
            return None
        stage = candidates[0]
        if stage.get("reviewProvider") not in (None, "manual") or not stage.get("id"):
            return None
        return token, copy.deepcopy(stage), copy.deepcopy(delta)

    def stop_binding(self):
        task = self.task or {}
        running = task.get("running") or {}
        model, row = self.selection.get_selected()
        if (self.review or row is None or model[row][0] != task.get("id")
                or type(task.get("attempt")) is not int or running.get("stoppable") is not True
                or running.get("stopping") or not isinstance(running.get("stage"), str)
                or type(running.get("startedAt")) is not int or running.get("id") != task.get("id")):
            return None
        return task["id"], task["attempt"], running["stage"], running["startedAt"]

    def stop_stage(self, *_):
        shown = self.stop_binding()
        if not shown or not self.stop_button.get_sensitive():
            return
        task, attempt, stage, started = shown
        alert = Gtk.MessageDialog(transient_for=self, modal=True, buttons=Gtk.ButtonsType.NONE,
                                  text=f"Stop stage {stage} in {task}, round {attempt}?")
        alert.format_secondary_text("The host will keep the worktree changes.")
        alert.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        alert.add_button("_Stop this stage", Gtk.ResponseType.ACCEPT)
        alert.set_default_response(Gtk.ResponseType.CANCEL)
        try:
            ok = alert.run() == Gtk.ResponseType.ACCEPT
        finally:
            alert.destroy()
        if ok and shown == self.stop_binding() and self.stop_button.get_sensitive():
            self.host.call("stopTask", {"task": task, "seen": {
                "attempt": attempt, "stage": stage, "startedAt": started,
            }})

    def review_stage(self, *_):
        shown = self.stage_binding()
        if not shown or not self.manual_button.get_sensitive():
            return
        token, stage, changes = shown
        dialog = Gtk.Dialog(title=f'Manual review: {stage["id"]}', transient_for=self, modal=True)
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        dialog.add_button("Send _back", Gtk.ResponseType.REJECT)
        dialog.add_button("_Pass stage", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        dialog.set_default_size(720, 520)
        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8, margin=12)
        dialog.get_content_area().pack_start(self.scroll(panel), True, True, 0)
        preview = "\n".join(changes.get("files") or []) + "\n" + (changes.get("diff") or "")
        panel.pack_start(Gtk.Label(label=preview, xalign=0, selectable=True, wrap=True), False, False, 0)
        checked = Gtk.CheckButton(label="I reviewed these exact changes")
        reason = Gtk.Entry(placeholder_text="Overall review reason")
        for widget in (checked, reason):
            panel.pack_start(widget, False, False, 0)
        fields = []
        verdicts = ("passed", "failed", "not_applicable", "unverifiable")
        for item in stage.get("acceptance") or []:
            panel.pack_start(Gtk.Label(label=item["text"], xalign=0, wrap=True), False, False, 0)
            choice, basis = Gtk.ComboBoxText(), Gtk.Entry(placeholder_text="Reason for this item")
            for verdict in verdicts:
                choice.append_text(verdict.replace("_", " "))
            for widget in (choice, basis):
                panel.pack_start(widget, False, False, 0)
            fields.append((item["key"], choice, basis))
        dialog.show_all()
        try:
            decision = dialog.run()
            items = [{"key": key, "verdict": verdicts[choice.get_active()] if choice.get_active() >= 0 else "",
                      "reason": basis.get_text().strip()} for key, choice, basis in fields]
            why, did_review = reason.get_text().strip(), checked.get_active()
        finally:
            dialog.destroy()
        if decision not in (Gtk.ResponseType.ACCEPT, Gtk.ResponseType.REJECT):
            return
        passed = decision == Gtk.ResponseType.ACCEPT
        if shown != self.stage_binding() or not self.manual_button.get_sensitive():
            self.status.set_text("The stage or changes moved. Reopen the current review.")
        elif not did_review or not why or not all(item["verdict"] and item["reason"] for item in items):
            self.status.set_text("Confirm the changes and provide a verdict and reason for every item.")
        elif passed and any(item["verdict"] == "failed" for item in items):
            self.status.set_text("A stage with a failed item cannot be passed.")
        else:
            self.task_action("manual", stage=stage["id"], stamp=token[2], reason=why, passed=passed, items=items)

    def merge_binding(self):
        task = self.task or {}
        token = self.task_binding()
        form = task.get("merge")
        if not token or task.get("running") or task.get("receipt") is not True or not isinstance(form, dict):
            return None
        if form.get("attempt") != token[1] or not all(
            isinstance(form.get(key), str) and form[key].strip() for key in ("target", "base", "snapshot")
        ) or not isinstance(form.get("files"), list) or not all(isinstance(path, str) for path in form["files"]):
            return None
        external = form.get("external")
        if external is not None and (
            not isinstance(external, dict) or external.get("truncated") is not False
            or not isinstance(external.get("target"), str) or not external["target"].strip()
            or not isinstance(external.get("diff"), str) or not external["diff"].strip()
        ):
            return None
        if not form["files"] and external is None:
            return None
        return token, copy.deepcopy(form)

    def confirm_merge(self, *_):
        binding = self.merge_binding()
        if not binding or not self.confirm_merge_button.get_sensitive():
            return
        _, form = binding
        external = form.get("external")
        dialog = Gtk.Dialog(title="Confirm exact integration snapshot", transient_for=self, modal=True)
        dialog.add_button("_Close", Gtk.ResponseType.CLOSE)
        dialog.add_button("_Discard preview", Gtk.ResponseType.REJECT)
        confirm = dialog.add_button("_Apply confirmed integration", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CLOSE)
        dialog.set_default_size(650, 460)
        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12, margin=12)
        dialog.get_content_area().pack_start(self.scroll(panel), True, True, 0)
        files = "\n".join(form["files"]) or "No repository files; external map only."
        details = f'Target: {form["target"]}\nBase: {form["base"]}\nSnapshot: {form["snapshot"]}\n\n{files}'
        if external:
            details += f'\n\nExternal map: {external["target"]}\n{external["diff"]}'
        panel.pack_start(Gtk.Label(label=details, xalign=0, selectable=True, wrap=True), False, False, 0)
        message = Gtk.Entry(placeholder_text="Commit message or map update note")
        panel.pack_start(message, False, False, 0)
        external_check = Gtk.CheckButton(label="Also write the external map shown above")
        if external:
            panel.pack_start(external_check, False, False, 0)

        def check(*_):
            confirm.set_sensitive(bool(message.get_text().strip()) and (not external or external_check.get_active()))

        message.connect("changed", check)
        external_check.connect("toggled", check)
        check()
        dialog.show_all()
        try:
            decision = dialog.run()
            note = message.get_text().strip()
            authorized_external = external is not None and external_check.get_active()
        finally:
            dialog.destroy()
        if decision not in (Gtk.ResponseType.REJECT, Gtk.ResponseType.ACCEPT):
            return
        if binding != self.merge_binding() or not self.confirm_merge_button.get_sensitive():
            self.status.set_text("The integration preview changed. Reopen it before confirming.")
            return
        if decision == Gtk.ResponseType.REJECT:
            self.host.call("cancelMerge")
        elif note and (not external or authorized_external):
            self.task_action("merge", snapshot=form["snapshot"], message=note, external=authorized_external)

    def task_action(self, action, **args):
        binding = self.task_binding()
        if binding and self.host:
            task, attempt, _stamp = binding
            self.host.call("runTask", {
                "seen": {"task": task, "attempt": attempt},
                "run": {"action": action, **args},
            })

    def review_acceptance(self, *_):
        token = self.task_binding()
        if not token or not self.accept_button.get_sensitive():
            return
        rows = (self.task.get("acceptance") or {}).get("rows", [])
        pending = [row for row in rows if row.get("status") == "needs_reason"]
        dialog = Gtk.Dialog(title="Review acceptance evidence", transient_for=self, modal=True)
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        confirm = dialog.add_button("_Verify and prepare preview", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        dialog.set_default_size(620, 420)
        content = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10, margin=12)
        dialog.get_content_area().pack_start(self.scroll(content), True, True, 0)
        note = Gtk.Label(label="The Rust host verifies this round again. This does not merge.",
                         xalign=0, wrap=True)
        content.pack_start(note, False, False, 0)
        fields = {}
        for row in rows:
            key = str(row.get("key") or "")
            label = Gtk.Label(label=f'{key}  {row.get("text") or ""}  [{row.get("status", "—")}]',
                              xalign=0, wrap=True, selectable=True)
            content.pack_start(label, False, False, 0)
            if row in pending and key:
                field = Gtk.Entry(placeholder_text="Your reason for accepting this item")
                fields[key] = field
                content.pack_start(field, False, False, 0)
        def check(*_):
            confirm.set_sensitive(
                len(fields) == len(pending) and all(field.get_text().strip() for field in fields.values()),
            )
        for field in fields.values():
            field.connect("changed", check)
        check()
        dialog.show_all()
        try:
            accepted = dialog.run() == Gtk.ResponseType.ACCEPT
            reasons = [{"key": key, "reason": field.get_text().strip()} for key, field in fields.items()]
        finally:
            dialog.destroy()
        current = ((self.task or {}).get("acceptance") or {}).get("rows", [])
        if accepted:
            if self.task_binding() != token or current != rows or not self.accept_button.get_sensitive():
                self.status.set_text("Acceptance evidence changed. Review the current round first.")
            elif len(reasons) == len(pending) and all(row["reason"] for row in reasons):
                self.task_action("accept", prepare=True, waivers=reasons)

    def show_task(self, data):
        self.task = data
        self.task_buttons()
        if not data:
            self.detail.get_buffer().set_text("")
            return
        rows = [
            ("Task", data.get("id")), ("Round", data.get("attempt")),
            ("Phase", data.get("phase")), ("Worktree", data.get("path")),
            ("Base commit", data.get("base")),
        ]
        indexed = [f"{label}: {value}" for label, value in rows if value is not None]
        for stage in data.get("stages") or []:
            indexed.append(f'\n{stage.get("id")} • {stage.get("state")}')
            delivery = stage.get("delivery") or {}
            if delivery:
                indexed.append(str(delivery.get("note") or ""))
                indexed.extend(delivery.get("files") or [])
        for row in (data.get("log") or {}).get("rows", [])[-40:]:
            indexed.append(" ".join(str(row.get(key) or "") for key in ("time", "title", "detail")))
        if data.get("executionBlocked"):
            indexed.append("\nAutomated stages disabled: strict host isolation is not verified.")
        for stage, reports in (data.get("tests") or {}).items():
            indexed.append(f"\nRecorded tests · {stage} (last read)")
            for item in reports:
                indexed.append(f'{item.get("name")}: {item.get("status")} {item.get("detail") or ""}')
        items = data.get("requirements") or []
        if items:
            indexed.append("\nAcceptance requirements")
            for requirement in items:
                indexed.append(str(requirement.get("goal") or ""))
                indexed.extend(f"  • {item}" for item in requirement.get("items", []))
        if data.get("acceptBlocked"):
            indexed.append("\nAcceptance blocked: " + data["acceptBlocked"])
        merge = data.get("merge") or {}
        if merge:
            indexed.append("\nVerified integration snapshot (review separately before applying)")
            for key in ("target", "base", "snapshot", "attempt", "files"):
                indexed.append(f'  {key}: {merge.get(key, "—")}')
            if merge.get("external"):
                indexed.append("External map requires a separate confirmation.")
                indexed.append(merge["external"].get("diff") or "")
        changes = data.get("changes") or {}
        if changes.get("diff"):
            indexed.append("\nChange preview" + (" (truncated)" if changes.get("truncated") else ""))
            indexed.append(changes["diff"])
        self.detail.get_buffer().set_text("\n".join(indexed))

    def selected(self, selection):
        if self.review:
            return
        self.detail.get_buffer().set_text("")
        self.task = None
        self.task_buttons()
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
