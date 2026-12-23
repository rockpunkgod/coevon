#!/usr/bin/env python3
"""GTK desktop client for the versioned Coevon host protocol.

The window prepares and inspects real projects and worktrees through the
host's revision-bound dispatch workflow. It never edits a task or Git directly.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import threading


def parse_options():
    parser = argparse.ArgumentParser(prog="coevon-desktop")
    parser.add_argument("--host", type=Path, required=True,
                        help="Absolute path to the matching coevon-host executable")
    parser.add_argument("--map", type=Path)
    parser.add_argument("--repo", type=Path)
    options = parser.parse_args()
    if not options.host.is_absolute() or not options.host.is_file():
        parser.error("--host must name an existing absolute executable path")
    if options.repo and not options.map:
        parser.error("--repo requires --map")
    return options


if __name__ == "__main__":
    # Help and argument validation must also work before GTK is installed.
    launch_options = parse_options()

try:
    import gi
    gi.require_version("Gtk", "3.0")
    from gi.repository import Gio, GLib, Gtk, Pango
except (ImportError, OSError, ValueError) as error:
    if __name__ != "__main__":
        raise
    raise SystemExit(
        "Coevon Desktop requires PyGObject and GTK 3 for the system Python "
        "(Debian/Ubuntu: python3-gi and gir1.2-gtk-3.0).\n"
        f"GTK load failed: {error}"
    ) from None


def map_snapshot(project):
    """Read the host-acknowledged map, not a newer edit or a different link target."""
    path = Path(project["map"]).resolve(strict=True)
    raw = path.read_bytes()
    digest = hashlib.sha256(str(path).encode("utf-8") + b"\0" + raw).hexdigest()
    if digest != project.get("revision"):
        raise ValueError("The map changed on disk. Wait for the host to reload it.")
    return json.loads(raw.decode("utf-8-sig"))


def run_limits(actions, minutes):
    limits = {}
    for key, raw in (("actions", actions), ("minutes", minutes)):
        value = raw.strip()
        if not value:
            continue
        if not value.isascii() or not value.isdecimal() or len(value) > 10:
            raise ValueError("Enter a whole number from 1 to 4294967295, or leave it blank.")
        number = int(value)
        if not 1 <= number <= 0xFFFFFFFF:
            raise ValueError("Enter a whole number from 1 to 4294967295, or leave it blank.")
        limits[key] = number
    return limits


def acceptance_text(row):
    """Keep each recorded verdict and its original reason next to its requirement."""
    lines = [f'{row["key"]}  {row["text"]}  [{row["status"]}]']
    for record in row["stages"]:
        source = record.get("role") or record["stage"]
        lines.append(f'  Recorded stage review · {source} · {record["verdict"]}: {record["reason"]}')
    if not row["stages"]:
        lines.append("  No stage verdict recorded.")
    return "\n".join(lines)


def integration_outcome_lines(outcome, phase):
    """Show the host's last result without treating every commit as integrated."""
    if not isinstance(outcome, dict):
        return []
    kind = outcome.get("kind")
    lines = []
    if kind == "merge_reverted":
        lines.append("Integration reverted.")
    else:
        title = outcome.get("text")
        if isinstance(title, str) and title.strip() and title != phase:
            lines.append(title)
    label = {
        "committed_only": "Task-branch commit (not integrated)",
        "merged": "Integration commit",
        "merged_with_warning": "Integration commit",
        "merge_reverted": "Original integration commit",
    }.get(kind) if isinstance(kind, str) else None
    commit = outcome.get("commit")
    if label and isinstance(commit, str) and commit.strip():
        lines.append(f"{label}: {commit}")
    reason = outcome.get("reason")
    if isinstance(reason, str) and reason.strip():
        lines.append(reason)
    return lines


def acceptance_evidence_ready(task):
    acceptance, checks = task.get("acceptance"), task.get("redlines")
    return ("running" in task and task["running"] is None and isinstance(acceptance, dict)
            and acceptance.get("evidenceState") == "ready" and isinstance(checks, dict)
            and checks.get("state") == "ready" and isinstance(checks.get("rows"), list)
            and bool(checks["rows"]))


def host_check_lines(redlines, *, archived=False):
    """Keep the current check projection separate from saved test readbacks."""
    archive_title = "\nHost checks · archived final review (not a current worktree check)"
    if archived and (not isinstance(redlines, dict) or redlines.get("state") != "ready"):
        return [archive_title, "Archived check details are unavailable."]
    if not isinstance(redlines, dict):
        return []
    state = redlines.get("state")
    if state == "waiting":
        return ["\nHost checks · waiting for the active step"]
    if state == "checking":
        return ["\nHost checks · checking current evidence"]
    if state == "error":
        error = redlines.get("error")
        lines = ["\nHost checks · could not verify"]
        if isinstance(error, str) and error.strip():
            lines.append(error)
        return lines
    if state != "ready":
        return []
    rows = redlines.get("rows")
    rows = [row for row in rows if isinstance(row, dict) and isinstance(row.get("title"), str)
            and row["title"].strip()] if isinstance(rows, list) else []
    if not rows:
        return [archive_title, "Archived check details are unavailable."] if archived else [
            "\nHost checks · no results available"]
    lines = [archive_title if archived else "\nHost checks · current status"]
    if any(row.get("result") in ("stale", "failed") for row in rows):
        lines.append("The host reports failed or expired evidence. These checks are not an acceptance receipt.")
    for row in rows:
        lines.append(row["title"])
        detail = row.get("detail")
        if isinstance(detail, str) and detail.strip():
            lines.append(f"  {detail}")
    return lines


def revert_ready(preview):
    """Do not arm confirmation without the host's exact form and visible write scope."""
    return (preview.get("ready") is True
            and all(isinstance(preview.get(k), str) and preview[k].strip()
                    for k in ("form", "target", "message"))
            and type(preview.get("external")) is bool
            and isinstance(preview.get("files"), list)
            and all(isinstance(path, str) and path for path in preview["files"])
            and bool(preview["files"] or preview["external"]))


def revert_text(preview):
    lines = [f'Target branch: {preview.get("target") or "—"}']
    if revert_ready(preview):
        lines.extend((
            "Adds one revert commit without rewriting history.",
            f'Git commit message:\n{preview["message"]}',
        ))
        if preview["external"]:
            lines.append("Also restores the external project map to its pre-merge state.")
    else:
        lines.append(preview.get("why") or "The host did not provide a confirmable revert preview.")
    files = preview.get("files")
    if isinstance(files, list) and files and all(isinstance(path, str) for path in files):
        lines.append("Files:\n" + "\n".join(files))
    for conflict in preview.get("conflicts") or []:
        commits = "\n".join(f'  {entry["when"]} · {entry["subject"]}' for entry in conflict["commits"])
        lines.append(f'Conflict: {conflict["file"]}\n{commits}'.rstrip())
    return "\n\n".join(lines)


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
            if type(message["id"]) is not int:
                return self.lost("Host sent an invalid request ID")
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
            return request_id
        except OSError:
            self.lost("Host disconnected while sending the request")

    def expire_request(self, request_id):
        self.pending.pop(request_id, None)
        return self.lost("The host did not answer in time. Reconnect and review current state before retrying.")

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
        self.reopen = options.map, options.repo
        self.host = None
        self.project = None
        self.review = None
        self.task = None
        self.host_task = None
        self.integration_decisions = None
        self.todos = {}
        self.extensions = None
        self.pending_action = None
        self.opening_task = None
        self.delivery_query = None
        self.delivery_diff = None
        self.revert_epoch = 0
        self.waiting_for_dispatch = False
        self.steps_binding = None
        self.steps = {}
        self.steps_problem = ""
        self.page = 0
        self.set_default_size(1040, 680)
        self.connect("delete-event", self.closing)
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10, margin=16)
        self.add(box)
        tools = Gtk.Box(spacing=8)
        box.pack_start(tools, False, False, 0)
        self.open_button = self.button(tools, "Open project map…", self.choose_map)
        self.open_external_button = self.button(tools, "Open map with repo…", self.choose_bound_map)
        self.refresh_button = self.button(
            tools, "Refresh worktrees", lambda *_: self.host.call("refreshTasks"),
        )
        self.reconnect_button = self.button(tools, "Reconnect host", lambda *_: self.start())
        self.strict_toggle = Gtk.CheckButton(label="Strict workflow")
        self.strict_handler = self.strict_toggle.connect("toggled", self.toggle_strict)
        tools.pack_start(self.strict_toggle, False, False, 0)
        self.status = Gtk.Label(label="Starting Coevon host…", xalign=0, wrap=True, selectable=True)
        self.status.set_line_wrap(True)
        box.pack_start(self.status, False, False, 0)
        self.actions = Gtk.Stack(hhomogeneous=False, vhomogeneous=False)
        box.pack_start(self.actions, False, False, 0)
        steps = Gtk.Box(spacing=8)
        self.actions.add_named(steps, "steps")
        self.add_steps_button = self.button(steps, "Add selected steps", self.add_steps)
        queue = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
        queue_edit, queue_review = Gtk.Box(spacing=8), Gtk.Box(spacing=8)
        queue.pack_start(queue_edit, False, False, 0)
        queue.pack_start(queue_review, False, False, 0)
        self.actions.add_named(queue, "queue")
        self.edit_todo_button = self.button(queue_edit, "Edit note…", self.edit_todo)
        self.edit_files_button = self.button(queue_edit, "Edit allowed files…", self.edit_todo_files)
        self.todo_up_button = self.button(queue_edit, "Move up", lambda *_: self.move_todo(True))
        self.todo_down_button = self.button(queue_edit, "Move down", lambda *_: self.move_todo(False))
        self.remove_todo_button = self.button(queue_edit, "Remove…", self.remove_todo)
        self.review_button = self.button(queue_review, "Prepare dispatch…", self.prepare_review)
        review = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
        review_edit, review_check = Gtk.Box(spacing=8), Gtk.Box(spacing=8)
        review.pack_start(review_edit, False, False, 0)
        review.pack_start(review_check, False, False, 0)
        self.actions.add_named(review, "review")
        self.edit_review_button = self.button(review_edit, "Edit role or scope…", self.edit_review)
        self.edit_limits_button = self.button(review_edit, "Edit run limits…", self.edit_limits)
        self.check_button = self.button(
            review_check, "Check dispatch permissions", lambda *_: self.action("checkReview"),
        )
        self.freeze_button = self.button(review_check, "Confirm dispatch…", self.confirm_dispatch)
        self.close_review_button = self.button(review_check, "Close review", self.close_review)
        worktrees = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
        decisions, stages = Gtk.Box(spacing=8), Gtk.Box(spacing=8)
        worktrees.pack_start(decisions, False, False, 0)
        worktrees.pack_start(stages, False, False, 0)
        self.actions.add_named(worktrees, "worktrees")
        self.diff_button = self.button(
            decisions, "Load changes", lambda *_: self.action("taskDiff"),
        )
        self.accept_button = self.button(decisions, "Review acceptance…", self.review_acceptance)
        self.merge_preview_button = self.button(
            decisions, "Prepare merge preview", lambda *_: self.task_action("prepareMerge"),
        )
        self.confirm_merge_button = self.button(decisions, "Confirm integration…", self.confirm_merge)
        self.discard_merge_button = self.button(stages, "Discard preview…", self.discard_merge)
        self.manual_button = self.button(stages, "Review stage…", self.review_stage)
        self.stop_button = self.button(stages, "Stop stage…", self.stop_stage)
        self.run_stage_button = self.button(stages, "Start next stage…", self.run_stage)
        self.tests_button = self.button(stages, "Read saved tests…", self.read_stage_tests)
        lifecycle = Gtk.Box(spacing=8)
        worktrees.pack_start(lifecycle, False, False, 0)
        self.round_button = self.button(lifecycle, "Recover interrupted round…", self.change_round)
        self.round_button.set_no_show_all(True)
        self.revert_button = self.button(lifecycle, "Prepare revert", self.revert_merge)
        self.revert_button.set_no_show_all(True)
        history = Gtk.Box(spacing=8)
        worktrees.pack_start(history, False, False, 0)
        self.delivery_button = self.button(history, "Stage delivery diff…", self.read_delivery_diff)
        self.delivery_button.set_tooltip_text("Read the saved diff from a stage's delivery, not current changes")
        history.pack_start(Gtk.Label(label="Task activity:"), False, False, 0)
        self.log_buttons = {
            page: self.button(history, label, lambda *_, page=page: self.read_task_log(page))
            for page, label in (("latest", "Newest"), ("newer", "Newer"),
                                ("older", "Older"), ("earliest", "Oldest"))
        }
        self.summary = Gtk.Label(label="No project open", xalign=0, selectable=True)
        self.summary.set_line_wrap(True)
        box.pack_start(self.summary, False, False, 0)
        pane = Gtk.Paned(orientation=Gtk.Orientation.HORIZONTAL, position=350)
        box.pack_start(pane, True, True, 0)
        self.pages = Gtk.Notebook(scrollable=True)
        pane.pack1(self.pages, True, False)
        self.step_rows = Gtk.ListStore(str, str, str)
        self.step_list = Gtk.TreeView(model=self.step_rows, search_column=2)
        for label, index in (("Step", 0), ("Stage", 1), ("Title", 2)):
            self.add_column(self.step_list, label, index)
        self.step_selection = self.step_list.get_selection()
        self.step_selection.set_mode(Gtk.SelectionMode.MULTIPLE)
        self.steps_page = self.pages.append_page(self.scroll(self.step_list), Gtk.Label(label="Map steps"))
        self.todo_rows = Gtk.ListStore(str, bool, str, str, str)
        self.todo_list = Gtk.TreeView(model=self.todo_rows, search_column=3)
        self.todo_check = Gtk.CellRendererToggle()
        self.todo_check.connect("toggled", self.toggle_todo)
        self.todo_list.append_column(Gtk.TreeViewColumn("Dispatch", self.todo_check, active=1))
        for label, index in (("Step", 2), ("To-do", 3), ("Roles", 4)):
            self.add_column(self.todo_list, label, index)
        self.todo_selection = self.todo_list.get_selection()
        self.queue_page = self.pages.append_page(self.scroll(self.todo_list), Gtk.Label(label="Dispatch queue"))
        self.rows = Gtk.ListStore(str, str, str, str)
        tasks = Gtk.TreeView(model=self.rows, headers_visible=True)
        for label, index in (("Task", 1), ("Phase", 2), ("Round", 3)):
            self.add_column(tasks, label, index)
        self.task_list = tasks
        self.selection = tasks.get_selection()
        self.selection_handler = self.selection.connect("changed", self.selected)
        self.worktrees_page = self.pages.append_page(self.scroll(tasks), Gtk.Label(label="Worktrees"))
        self.detail = Gtk.TextView(editable=False, cursor_visible=False, monospace=True)
        self.detail_text = ""
        self.detail.set_wrap_mode(Gtk.WrapMode.WORD_CHAR)
        pane.pack2(self.scroll(self.detail), True, False)
        self.step_selection.connect("changed", self.selection_changed)
        self.todo_selection_handler = self.todo_selection.connect("changed", self.selection_changed)
        self.pages.connect("switch-page", self.switch_page)
        self.start()

    @staticmethod
    def add_column(view, label, index):
        column = Gtk.TreeViewColumn(
            label, Gtk.CellRendererText(ellipsize=Pango.EllipsizeMode.END), text=index,
        )
        column.set_resizable(True)
        column.set_min_width(54)
        view.append_column(column)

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

    def connected(self):
        return bool(self.host and self.host.ready and not self.host.closed)

    def interactive(self):
        return self.connected() and self.pending_action is None

    def strict_enabled(self):
        return bool((self.extensions or {}).get("strict"))

    def controls(self):
        live = self.interactive()
        self.open_button.set_sensitive(live and not self.review)
        self.open_external_button.set_sensitive(live and not self.review)
        self.refresh_button.set_sensitive(live and self.project is not None and not self.review)
        self.strict_toggle.set_sensitive(live and self.extensions is not None and not self.review)
        self.reconnect_button.set_sensitive(not self.host or self.host.closed)
        self.pages.set_sensitive(live and bool(self.project) and not self.review)
        self.actions.set_visible_child_name(
            "review" if self.review else
            {self.steps_page: "steps", self.queue_page: "queue", self.worktrees_page: "worktrees"}[self.page]
        )
        self.queue_buttons()
        self.review_buttons()
        self.task_buttons()

    def action(self, method, params=None):
        """Serialize single-window state changes until the host returns their result."""
        if not self.interactive():
            return
        request_id = self.host.call(method, params)
        if request_id is not None:
            self.pending_action = (request_id, method)
            self.controls()
            return request_id

    def start(self):
        if self.host and not self.host.closed:
            return
        self.status.set_text("Starting Coevon host…")
        try:
            self.host = Host(self.options.host, self.on_message, self.disconnected)
        except OSError as error:
            self.disconnected(str(error))
        self.controls()

    def disconnected(self, reason):
        self.revert_epoch += 1
        self.project = None
        self.review = None
        self.task = None
        self.host_task = None
        self.integration_decisions = None
        self.todos = {}
        self.extensions = None
        self.steps_binding = None
        self.steps.clear()
        self.steps_problem = ""
        self.pending_action = None
        self.opening_task = None
        self.delivery_query = None
        self.delivery_diff = None
        self.waiting_for_dispatch = False
        self.set_strict_indicator(False)
        self.step_rows.clear()
        self.todo_rows.clear()
        self.summary.set_text("No live project")
        self.show_details("")
        self.rows.clear()
        self.status.set_text(reason)
        self.controls()

    def on_message(self, msg):
        event = msg.get("event")
        if event == "ready":
            self.controls()
            self.status.set_text("Connected to Coevon host")
            if self.reopen[0]:
                self.open_project(*self.reopen)
        elif event == "state":
            scope, data = msg.get("scope"), msg.get("data")
            if scope == "project":
                previous = self.project_binding()
                self.project = data
                self.summary.set_text(f'{data["name"]}  •  {data["repo"]}' if data else "No project open")
                if data:
                    self.reopen = data["map"], data["repo"]
                if self.project_binding() != previous:
                    self.integration_decisions = None
                    self.load_steps()
                if not previous or not data or previous[:3] != self.project_binding()[:3]:
                    self.clear_project_selection()
            elif scope == "extensions":
                self.extensions = data
                self.set_strict_indicator(self.strict_enabled())
            elif scope == "todos":
                self.replace_todos(data)
            elif scope == "tasks":
                task_id = self.task_id()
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
                if not self.task_id():
                    self.task = None
                    if task_id:
                        self.revert_epoch += 1
                if (data or {}).get("error"):
                    self.status.set_text(data["error"])
                elif (data or {}).get("warnings"):
                    self.status.set_text("\n".join(data["warnings"]))
            elif scope == "review":
                self.review = data
                if data and not data.get("busy") and not data.get("passed"):
                    self.waiting_for_dispatch = False
            elif scope == "decisions":
                items = data.get("items") if isinstance(data, dict) else None
                project = self.project_binding()
                # The host publishes these after project/tasks/task. Keep the
                # binding rather than handing another project's hint to its task.
                self.integration_decisions = (
                    (project, tuple(items)) if project and isinstance(items, list) else None
                )
            elif scope == "task":
                if (self.host_task or {}).get("revert") != (data or {}).get("revert"):
                    self.revert_epoch += 1
                self.host_task = data
                if data and not self.review and self.waiting_for_dispatch:
                    self.waiting_for_dispatch = False
                    for row in self.rows:
                        if row[0] == data.get("id"):
                            self.selection.handler_block(self.selection_handler)
                            try:
                                self.selection.select_iter(row.iter)
                            finally:
                                self.selection.handler_unblock(self.selection_handler)
                            self.pages.set_current_page(self.worktrees_page)
                            break
                self.task = data if not self.opening_task and data and data.get("id") == self.task_id() else None
            else:
                return
            self.render_page()
            self.controls()
        elif event == "message" or msg.get("error"):
            self.status.set_text(msg.get("error") or msg.get("text") or "")
        if self.pending_action and msg.get("id") == self.pending_action[0]:
            _, method = self.pending_action
            self.pending_action = None
            if method == "openProject" and not msg.get("error"):
                self.clear_project_selection()
                self.render_page()
            if method == "addTodos" and not msg.get("error"):
                self.pages.set_current_page(self.queue_page)
            if method == "setExtension":
                self.set_strict_indicator(self.strict_enabled())
            if method == "freezeReview" and msg.get("error"):
                self.waiting_for_dispatch = False
            if method == "stageDiff":
                self.finish_delivery_diff(msg.get("error"))
            if method == "taskDiff" and not msg.get("error"):
                self.delivery_diff = None
            if method in ("stageDiff", "taskDiff"):
                self.render_page()
            self.controls()
        if self.opening_task and msg.get("id") == self.opening_task[0]:
            _, task_id = self.opening_task
            self.opening_task = None
            current = self.host_task
            if not msg.get("error") and current and task_id == self.task_id() == current.get("id"):
                self.task = current
            self.selection_changed()

    def project_binding(self):
        if self.project:
            return self.host, self.project["map"], self.project["repo"], self.project["revision"]
        return None

    def clear_project_selection(self):
        self.revert_epoch += 1
        self.waiting_for_dispatch = False
        self.opening_task = None
        self.host_task = None
        self.task = None
        self.delivery_diff = None
        self.selection.handler_block(self.selection_handler)
        try:
            self.selection.unselect_all()
        finally:
            self.selection.handler_unblock(self.selection_handler)
        self.todo_selection.unselect_all()

    def set_strict_indicator(self, enabled):
        self.strict_toggle.handler_block(self.strict_handler)
        try:
            self.strict_toggle.set_active(enabled)
        finally:
            self.strict_toggle.handler_unblock(self.strict_handler)

    def toggle_strict(self, *_):
        if self.strict_toggle.get_sensitive():
            self.action("setExtension", {"name": "strict", "on": self.strict_toggle.get_active()})

    def switch_page(self, _pages, _tab, page):
        self.page = page
        self.selection_changed()

    def selection_changed(self, *_):
        self.render_page()
        self.controls()

    def show_details(self, text):
        if self.detail_text != text:
            self.detail.get_buffer().set_text(text)
            self.detail_text = text

    def render_page(self):
        if self.review:
            self.show_review(self.review)
            return
        if self.page == self.worktrees_page and self.task:
            self.show_task(self.task)
            return
        if self.page == self.steps_page:
            lines = [self.steps_problem or "Select one or more map steps, then add them to the dispatch queue."]
            for step in self.selected_steps():
                stage, title, description = self.steps[step]
                lines.append(f"\n{step} · {title}\n{stage}\n{description}")
        elif self.page == self.queue_page:
            lines = [f'{self.todos.get("selected", 0)} checked for dispatch. Only checked to-dos enter review.']
            if not self.strict_enabled():
                lines.append("Turn on Strict workflow to prepare a reviewed worktree.")
            if self.todos.get("preparing"):
                lines.append("The host is preparing a review of the checked to-dos…")
            if self.todos.get("unowned"):
                lines.append("No assigned role: " + ", ".join(self.todos["unowned"]))
            item = self.selected_todo()
            if item:
                lines.append(f'\n{item.get("step") or ""} · {item.get("title") or "To-do"}')
                lines.append("Roles: " + (", ".join(item.get("roles") or []) or "None assigned"))
                lines.append("Targets: " + (", ".join(item.get("targets") or []) or "—"))
                lines.append(f'\nNote:\n{item.get("note") or "—"}')
                if isinstance(item.get("work"), dict):
                    lines.append(f'\nAllowed files:\n{item["work"].get("files") or "—"}')
        else:
            lines = ["Select a task worktree. Refresh to read any new worktrees from the host."]
        self.show_details("\n".join(lines))

    def load_steps(self):
        self.steps.clear()
        self.step_rows.clear()
        self.steps_problem = ""
        self.steps_binding = None
        if not self.project:
            return
        try:
            doc = map_snapshot(self.project)
        except (OSError, ValueError, RuntimeError) as error:
            self.steps_problem = f"Couldn't load map steps: {error}"
            return
        for stage in doc["stages"]:
            label = stage.get("name") or stage["id"]
            for node in stage["nodes"]:
                step, title = node["id"], node["title"]
                self.steps[step] = (label, title, node.get("what") or "")
                self.step_rows.append([step, label, title])
        self.steps_binding = self.project_binding()
        if not self.steps:
            self.steps_problem = "The current map has no business steps to dispatch."

    def selected_steps(self):
        model, paths = self.step_selection.get_selected_rows()
        return [model[path][0] for path in paths if model[path][0] in self.steps]

    def steps_not_queued(self):
        queued = {step for item in self.todos.get("items", []) if not item.get("map")
                  for step in (item.get("targets") or [item.get("step")])}
        return [step for step in self.selected_steps() if step not in queued]

    def add_steps(self, *_):
        if not self.add_steps_button.get_sensitive():
            return
        shown = self.steps_binding
        if not shown or shown != self.project_binding():
            return
        try:
            map_snapshot(self.project)
        except (OSError, ValueError, RuntimeError) as error:
            self.status.set_text(f"Can't queue steps from an outdated map: {error}")
            return
        steps = self.steps_not_queued()
        if steps:
            self.action("addTodos", {"steps": steps})

    def replace_todos(self, data):
        old = self.selected_todo()
        self.todos = data or {}
        self.todo_selection.handler_block(self.todo_selection_handler)
        try:
            self.todo_rows.clear()
            for item in self.todos.get("items", []):
                row = self.todo_rows.append([
                    item["key"], item.get("checked") is True, item.get("step") or "—",
                    item.get("title") or item.get("step") or "To-do", ", ".join(item.get("roles") or []),
                ])
                if old and old["key"] == item["key"]:
                    self.todo_selection.select_iter(row)
        finally:
            self.todo_selection.handler_unblock(self.todo_selection_handler)

    def selected_todo(self):
        model, row = self.todo_selection.get_selected()
        if row is not None:
            key = model[row][0]
            return next((item for item in self.todos.get("items", []) if item["key"] == key), None)
        return None

    def queue_active(self):
        return bool(self.interactive() and self.project and self.page == self.queue_page
                    and not self.review and not self.todos.get("preparing"))

    def queue_buttons(self):
        self.add_steps_button.set_sensitive(bool(
            self.interactive() and self.page == self.steps_page and not self.review
            and self.steps_binding and self.steps_binding == self.project_binding()
            and self.steps_not_queued()
        ))
        active, selected = self.queue_active(), self.selected_todo()
        self.todo_check.set_activatable(active)
        self.edit_todo_button.set_sensitive(bool(active and selected and selected.get("editable")))
        self.edit_files_button.set_sensitive(bool(active and selected and isinstance(selected.get("work"), dict)))
        self.remove_todo_button.set_sensitive(bool(active and selected))
        items = self.todos.get("items", [])
        self.todo_up_button.set_sensitive(bool(active and selected and selected != items[0]))
        self.todo_down_button.set_sensitive(bool(active and selected and selected != items[-1]))

    def toggle_todo(self, _renderer, path):
        if self.queue_active():
            row = self.todo_rows[path]
            self.action("checkTodo", {"key": row[0], "on": not row[1]})

    def move_todo(self, up):
        enabled = self.todo_up_button if up else self.todo_down_button
        item = self.selected_todo()
        if enabled.get_sensitive() and item:
            self.action("moveTodo", {"key": item["key"], "up": up})

    def todo_binding(self):
        item = self.selected_todo()
        if item and self.queue_active():
            return self.project_binding(), copy.deepcopy(item)
        return None

    def edit_todo(self, *_):
        if self.edit_todo_button.get_sensitive():
            self.edit_queue_text(False)

    def edit_todo_files(self, *_):
        if self.edit_files_button.get_sensitive():
            self.edit_queue_text(True)

    def edit_queue_text(self, files):
        shown = self.todo_binding()
        if not shown:
            return
        _, item = shown
        dialog = Gtk.Dialog(title="Edit allowed files" if files else "Edit to-do note",
                            transient_for=self, modal=True)
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        dialog.add_button("_Save", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        dialog.set_default_size(600, 330)
        field = Gtk.TextView()
        field.set_wrap_mode(Gtk.WrapMode.WORD_CHAR)
        before = item["work"].get("files") if files else item.get("note")
        buffer = field.get_buffer()
        buffer.set_text(before or "")
        panel = dialog.get_content_area()
        intro = Gtk.Label(
            label="One repository-relative path per line." if files else
            f'Note for {item.get("step") or item.get("title") or "this to-do"}.', xalign=0,
        )
        panel.pack_start(intro, False, False, 6)
        panel.pack_start(self.scroll(field), True, True, 6)
        dialog.show_all()
        field.grab_focus()
        try:
            ok = dialog.run() == Gtk.ResponseType.ACCEPT
            text = buffer.get_text(*buffer.get_bounds(), False)
        finally:
            dialog.destroy()
        if ok and text != (before or ""):
            if self.todo_binding() != shown:
                self.status.set_text("The to-do changed; open the current note before editing.")
                return
            key = "files" if files else "note"
            self.action("todoFiles" if files else "editTodo", {"key": item["key"], key: text})

    def remove_todo(self, *_):
        shown = self.todo_binding()
        if not shown or not self.remove_todo_button.get_sensitive():
            return
        _, item = shown
        dialog = Gtk.MessageDialog(transient_for=self, modal=True,
                                   message_type=Gtk.MessageType.QUESTION,
                                   buttons=Gtk.ButtonsType.NONE,
                                   text=f'Remove {item.get("step") or item.get("title") or "this to-do"}?')
        dialog.format_secondary_text("This removes the draft from the queue, not the project map or worktree.")
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        dialog.add_button("_Remove draft", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        try:
            ok = dialog.run() == Gtk.ResponseType.ACCEPT
        finally:
            dialog.destroy()
        if ok and shown == self.todo_binding():
            self.action("removeTodo", {"key": item["key"]})

    def prepare_review(self, *_):
        if self.review_button.get_sensitive():
            self.action("prepareReview", {"proposal": None})

    def close_review(self, *_):
        self.waiting_for_dispatch = False
        self.action("closeReview")

    def review_buttons(self):
        live = self.interactive() and self.strict_enabled()
        review = self.review or {}
        editable = bool(live and review.get("revision") and not review.get("busy"))
        ready = editable and bool(review.get("ready"))
        self.review_button.set_sensitive(bool(live and self.queue_active() and self.todos.get("selected")))
        self.edit_review_button.set_sensitive(bool(editable and review.get("roles")))
        self.edit_limits_button.set_sensitive(editable)
        self.check_button.set_sensitive(bool(ready))
        self.freeze_button.set_sensitive(bool(ready and review.get("passed") and review.get("revision")))
        self.close_review_button.set_sensitive(bool(self.interactive() and self.review))

    def edit_limits(self, *_):
        shown = self.review or {}
        if not self.edit_limits_button.get_sensitive():
            return
        binding = self.project_binding(), shown.get("revision")
        dialog = Gtk.Dialog(title="Dispatch run limits", transient_for=self, modal=True)
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        save = dialog.add_button("_Save and require a new check", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8, margin=12)
        dialog.get_content_area().pack_start(panel, True, True, 0)
        fields = {}
        limits = shown.get("limits") or {}
        for key, label in (("actions", "Action limit"), ("minutes", "Time limit (minutes)")):
            field = Gtk.Entry(text=str(limits.get(key) or ""), placeholder_text="Blank clears this limit")
            heading = Gtk.Label.new_with_mnemonic("_" + label)
            heading.set_xalign(0)
            heading.set_mnemonic_widget(field)
            panel.pack_start(heading, False, False, 0)
            panel.pack_start(field, False, False, 0)
            fields[key] = field
        message = Gtk.Label(xalign=0, wrap=True)
        panel.pack_start(message, False, False, 0)

        def validated(*_):
            try:
                values = run_limits(fields["actions"].get_text(), fields["minutes"].get_text())
            except ValueError as error:
                message.set_text(str(error))
                save.set_sensitive(False)
                return None
            message.set_text("The host will recheck the new review before creating a worktree.")
            save.set_sensitive(values != limits)
            return values

        for field in fields.values():
            field.connect("changed", validated)
        validated()
        dialog.show_all()
        try:
            ok = dialog.run() == Gtk.ResponseType.ACCEPT
            values = validated()
        finally:
            dialog.destroy()
        if ok and values is not None and values != limits:
            current = self.project_binding(), (self.review or {}).get("revision")
            if binding != current or not self.edit_limits_button.get_sensitive():
                self.status.set_text("The dispatch review changed. Open the current limits first.")
                return
            self.action("setLimits", {**values, "revision": binding[1]})

    def edit_review(self, *_):
        if not self.edit_review_button.get_sensitive():
            return
        shown = self.review or {}
        token = shown["revision"]
        project = self.project_binding()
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
        if (self.project_binding() != project or (self.review or {}).get("revision") != token
                or not self.edit_review_button.get_sensitive()):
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
        self.action(method, {**parameters, "role": roles[i]["id"], "revision": token})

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
        self.show_details("\n".join(rows))

    def confirm_dispatch(self, *_):
        shown = self.review or {}
        token = shown.get("revision")
        project = self.project_binding()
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
        if (self.project_binding() != project or (self.review or {}).get("revision") != token
                or not self.freeze_button.get_sensitive()):
            self.status.set_text("The review changed. Read the current review before confirming.")
            return
        self.waiting_for_dispatch = True
        self.action("freezeReview", {"revision": token})

    def task_id(self):
        model, row = self.selection.get_selected()
        return model[row][0] if row is not None else None

    def task_binding(self):
        task = self.task or {}
        model, selection = self.selection.get_selected()
        if selection is None or self.review or self.delivery_diff is not None or not task.get("stamp"):
            return None
        if model[selection][0] != task.get("id") or type(task.get("attempt")) is not int:
            return None
        return task["id"], task["attempt"], task["stamp"]

    def task_buttons(self):
        task = self.task or {}
        binding = self.task_binding() is not None
        live = self.interactive() and self.page == self.worktrees_page and not self.review
        strict = live and self.strict_enabled()
        self.diff_button.set_sensitive(bool(live and task.get("id") and task["id"] == self.task_id()))
        available = binding and strict and not task.get("running") and not task.get("merge")
        self.accept_button.set_sensitive(
            bool(available and self.acceptance_binding()),
        )
        self.merge_preview_button.set_sensitive(
            bool(available and task.get("next") in ("merge", "resolve")),
        )

        self.confirm_merge_button.set_sensitive(bool(strict and self.merge_binding()))
        self.discard_merge_button.set_sensitive(bool(live and self.discard_binding()))
        self.manual_button.set_sensitive(bool(strict and self.stage_binding()))
        self.stop_button.set_sensitive(bool(live and self.stop_binding()))
        self.run_stage_button.set_sensitive(bool(strict and self.execution_binding()))
        self.tests_button.set_sensitive(self.test_read_binding() is not None)
        round_ = self.round_binding()
        self.round_button.set_visible(round_ is not None)
        self.round_button.set_sensitive(bool(strict and round_))
        if round_:
            self.round_button.set_label("Recover interrupted round…" if round_[3] == "recover"
                                        else "Start rework round…")
        revert = self.revert_binding()
        self.revert_button.set_visible(revert is not None)
        self.revert_button.set_sensitive(bool(strict and revert))
        if revert:
            self.revert_button.set_label("Prepare revert" if revert[-1] is None else "Review revert…")
        self.delivery_button.set_sensitive(bool(live and self.delivery_options()))
        for page, button in self.log_buttons.items():
            button.set_sensitive(bool(live and self.can_page_activity(page)))

    def history_binding(self):
        """Unlike acceptance, a read of historical evidence needs no diff stamp."""
        task, project = self.task, self.project_binding()
        if (not project or not task or task is not self.host_task or self.opening_task or self.review
                or not task.get("id") or task["id"] != self.task_id() or not task.get("path")
                or type(task.get("attempt")) is not int or task["attempt"] < 1):
            return None
        return project, task["id"], task["attempt"], task["path"]

    def delivery_options(self):
        if not self.history_binding() or self.task.get("running") or self.task.get("merge"):
            return {}
        options = {}
        for stage in self.task.get("stages") or []:
            delivery = stage.get("delivery") or {}
            files, snapshot = delivery.get("files"), delivery.get("snapshot")
            if (delivery.get("hasDiff") is True and isinstance(snapshot, str) and snapshot
                    and isinstance(files, list) and all(isinstance(file, str) for file in files)
                    and stage.get("id")):
                options[stage["id"]] = snapshot, tuple(files)
        return options

    def read_delivery_diff(self, *_):
        scope, options = self.history_binding(), self.delivery_options()
        if not scope or not options or not self.delivery_button.get_sensitive():
            return
        _, task, attempt, path = scope
        dialog = Gtk.Dialog(title="Read stage delivery diff", transient_for=self, modal=True)
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        dialog.add_button("_Read saved diff", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        panel = dialog.get_content_area()
        panel.set_spacing(8)
        panel.set_border_width(12)
        panel.pack_start(Gtk.Label(label=f"Task: {task} · Round {attempt}\nWorktree: {path}",
                                   xalign=0, wrap=True, selectable=True), False, False, 0)
        choice = Gtk.ComboBoxText()
        for stage in options:
            choice.append(stage, stage)
        choice.set_active(0)
        label = Gtk.Label(label="_Stage with a saved diff", use_underline=True, xalign=0)
        label.set_mnemonic_widget(choice)
        panel.pack_start(label, False, False, 0)
        panel.pack_start(choice, False, False, 0)
        dialog.show_all()
        try:
            confirmed = dialog.run() == Gtk.ResponseType.ACCEPT
            stage = choice.get_active_id()
        finally:
            dialog.destroy()
        if confirmed and stage in options:
            self.request_delivery_diff(scope, stage, options[stage])

    def request_delivery_diff(self, scope, stage, delivery):
        if (scope is None or delivery is None or scope != self.history_binding()
                or self.delivery_options().get(stage) != delivery
                or not self.delivery_button.get_sensitive()):
            self.status.set_text("The task, round or delivery changed. Select the stage again.")
            return
        if self.action("stageDiff", {"stage": stage}) is not None:
            self.delivery_query = scope, stage, delivery
            self.render_page()

    def finish_delivery_diff(self, error):
        query, self.delivery_query = self.delivery_query, None
        if error or not query:
            return
        scope, stage, delivery = query
        task = self.task or {}
        changes = task.get("changes")
        # Host v1 publishes the new task state before the matching reply. Both
        # diff methods use task.changes, but stageDiff clears the review stamp.
        # Never label an unrelated (or stamped current) preview as a delivery.
        valid = (scope == self.history_binding() and delivery == self.delivery_options().get(stage)
                 and task.get("stamp") is None and isinstance(changes, dict)
                 and isinstance(changes.get("files"), list) and tuple(changes["files"]) == delivery[1]
                 and isinstance(changes.get("diff"), str) and type(changes.get("truncated")) is bool)
        self.delivery_diff = scope, stage, delivery, copy.deepcopy(changes) if valid else None
        if not valid:
            self.status.set_text("The saved delivery no longer matches the selected task. Read it again.")

    def can_page_activity(self, page):
        if not self.history_binding():
            return False
        log = self.task.get("log") or {}
        return (page in ("latest", "newer") and log.get("newer") is True
                or page in ("older", "earliest") and log.get("older") is True)

    def read_task_log(self, page):
        if self.can_page_activity(page) and self.log_buttons[page].get_sensitive():
            self.action("taskLog", {"page": page})

    def revert_binding(self):
        task = self.task or {}
        project = self.project_binding()
        kind = (task.get("outcome") or {}).get("kind")
        next_ = task.get("next")
        landed = next_ == "done" or (next_ == "inspect" and kind == "merged_with_warning")
        preview = task.get("revert")
        if (not project or self.review or self.opening_task is not None or self.task is not self.host_task
                or not landed or task.get("canPrepareRevert") is not True
                or task.get("running") is not None or task.get("merge") is not None
                or kind == "merge_reverted" or not task.get("path")
                or not task.get("id") or task["id"] != self.task_id()
                or type(task.get("attempt")) is not int or task["attempt"] < 1
                or (preview is not None and not isinstance(preview, dict))):
            return None
        # A landed task can be reopened without loading a diff. Bind to the
        # selected host task/round and exact preview instead of the diff stamp.
        return project, self.revert_epoch, task["id"], task["attempt"], task["path"], copy.deepcopy(preview)

    def revert_merge(self, *_):
        shown = self.revert_binding()
        if not shown or not self.revert_button.is_sensitive():
            return
        _, _, task, attempt, path, preview = shown
        seen = {"task": task, "attempt": attempt}
        if preview is None:
            self.action("runTask", {"seen": seen, "run": {"action": "prepareRevert"}})
            return

        ready = revert_ready(preview)
        dialog = Gtk.Dialog(title="Review revert" if ready else "Revert blocked", transient_for=self, modal=True)
        dialog.add_button("_Cancel preview" if ready else "_Close", Gtk.ResponseType.CANCEL)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        dialog.set_default_size(640, 420)
        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10, margin=12)
        dialog.get_content_area().pack_start(self.scroll(panel), True, True, 0)
        detail = f"Task: {task} · Round {attempt}\nWorktree: {path}\n\n" + revert_text(preview)
        panel.pack_start(Gtk.Label(label=detail, xalign=0, wrap=True, selectable=True), False, False, 0)
        reason = None
        if ready:
            confirm = dialog.add_button("_Apply revert", Gtk.ResponseType.ACCEPT)
            reason = Gtk.Entry(placeholder_text="Reason for reverting (recorded in the task log)")
            panel.pack_start(reason, False, False, 0)
            reason.connect("changed", lambda field: confirm.set_sensitive(bool(field.get_text().strip())))
            confirm.set_sensitive(False)
        dialog.show_all()
        try:
            response = dialog.run()
            message = reason.get_text().strip() if reason is not None else ""
        finally:
            dialog.destroy()
        if shown != self.revert_binding() or not self.revert_button.is_sensitive():
            self.status.set_text("The task or revert preview changed. Review the current preview before continuing.")
            return
        if response == Gtk.ResponseType.ACCEPT:
            if not ready or not message:
                return
            request = {"action": "revert", "form": preview["form"], "message": message}
        else:
            request = {"action": "cancelRevert"}
        self.action("runTask", {"seen": seen, "run": request})

    def round_binding(self):
        task = self.task or {}
        project = self.project_binding()
        if (not project or self.review or task.get("next") not in ("recover", "rework")
                or not task.get("id") or task["id"] != self.task_id()
                or type(task.get("attempt")) is not int or task["attempt"] < 1
                or not task.get("path") or task.get("running") is not None
                or task.get("merge") is not None or task.get("receipt") is not False or task.get("merged")):
            return None
        # These actions close an abandoned round or open a new one, not sign
        # a diff. No loaded diff/stamp is required. Bind the selection and the
        # limits shown in the sheet so a refreshed task cannot inherit a click.
        limits = [(stage["id"], copy.deepcopy(stage.get("limits") or {}))
                  for stage in task.get("stages") or []]
        return project, task["id"], task["attempt"], task["next"], task["path"], limits

    def change_round(self, *_):
        shown = self.round_binding()
        if not shown or not self.round_button.get_sensitive():
            return
        _, task, attempt, step, path, limits = shown
        recover = step == "recover"
        title = "Recover interrupted round" if recover else "Start rework round"
        form = Gtk.Dialog(title=title, transient_for=self, modal=True)
        form.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        confirm = form.add_button("_Recover" if recover else "_Open new round", Gtk.ResponseType.ACCEPT)
        form.set_default_response(Gtk.ResponseType.CANCEL)
        form.set_default_size(540, 220 if recover else 420)
        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8, margin=12)
        form.get_content_area().pack_start(self.scroll(panel), True, True, 0)
        explanation = ("The host will check whether the previous run still owns this worktree. "
                       "An abandoned run will be marked interrupted; no new round or agent starts."
                       if recover else "Keep the worktree files and open the next round. Previous reviews "
                       "do not authorize this round. No agent will start.")
        panel.pack_start(Gtk.Label(label=f"Task: {task} · Round {attempt}\nWorktree: {path}\n{explanation}",
                                   xalign=0, wrap=True, selectable=True), False, False, 0)
        request = {"action": "recover"}
        if not recover:
            reason = Gtk.Entry(placeholder_text="Reason for the new round")
            change_limits = Gtk.CheckButton(label="Replace run limits for every stage")
            actions = Gtk.Entry(placeholder_text="Action limit (blank for no limit)")
            minutes = Gtk.Entry(placeholder_text="Time limit in minutes (blank for no limit)")
            hint = Gtk.Label(xalign=0, wrap=True)
            # Preserve even differing per-stage limits unless explicitly replaced.
            for key, existing in limits:
                panel.pack_start(Gtk.Label(label=f'{key}: actions {existing.get("actions", "unlimited")}, '
                                                 f'minutes {existing.get("minutes", "unlimited")}',
                                           xalign=0, wrap=True), False, False, 0)
            for widget in (reason, change_limits, actions, minutes, hint):
                panel.pack_start(widget, False, False, 0)

            def request_from_fields(*_):
                replace = change_limits.get_active()
                actions.set_sensitive(replace)
                minutes.set_sensitive(replace)
                result = {"action": "retry", "reason": reason.get_text().strip()}
                try:
                    if replace:
                        result["limits"] = run_limits(actions.get_text(), minutes.get_text())
                    valid = bool(result["reason"])
                    hint.set_text("Previous limits are kept." if not replace else
                                  "Both limits will be replaced; a blank field clears that limit.")
                except ValueError as error:
                    valid = False
                    hint.set_text(str(error))
                confirm.set_sensitive(valid)
                return result if valid else None

            for field in (reason, actions, minutes):
                field.connect("changed", request_from_fields)
            change_limits.connect("toggled", request_from_fields)
            request_from_fields()
        form.show_all()
        try:
            ok = form.run() == Gtk.ResponseType.ACCEPT
            if ok and not recover:
                request = request_from_fields()
        finally:
            form.destroy()
        if not ok or not request:
            return
        if shown != self.round_binding() or not self.round_button.get_sensitive():
            self.status.set_text("The task or round changed. Review the current worktree before continuing.")
            return
        self.action("runTask", {"seen": {"task": task, "attempt": attempt}, "run": request})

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

    def required_test_stages(self):
        if not self.history_binding():
            return {}
        choices = {}
        for stage in self.task.get("stages") or []:
            id_, names = stage.get("id"), stage.get("requiredTests")
            if (isinstance(id_, str) and id_ and isinstance(names, list) and names
                    and all(isinstance(name, str) and name for name in names)):
                choices[id_] = stage.get("role") or id_, tuple(names)
        return choices

    def test_read_binding(self):
        scope = self.history_binding()
        task = self.task or {}
        if (not scope or not self.interactive() or not self.strict_enabled()
                or self.page != self.worktrees_page
                or any(task.get(key) is not None for key in ("running", "merge", "revert"))):
            # runTask clears session-owned previews. Never dismiss a decision
            # by reading evidence while one is open.
            return None
        choices = self.required_test_stages()
        if not choices:
            return None
        # Also stale a picker if its selection left and returned or a revert
        # preview appeared and then disappeared while the picker was open.
        view = self.revert_epoch, task.get("next"), task.get("receipt"), task.get("stamp")
        return scope, view, choices

    def read_stage_tests(self, *_):
        shown = self.test_read_binding()
        if not shown or not self.tests_button.get_sensitive():
            return
        (_, task, attempt, path), _, choices = shown
        dialog = Gtk.Dialog(title="Read saved required tests", transient_for=self, modal=True)
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        dialog.add_button("_Read saved results", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        panel = dialog.get_content_area()
        panel.set_spacing(8)
        panel.set_border_width(12)
        panel.pack_start(Gtk.Label(label=f"Task: {task} · Round {attempt}\nWorktree: {path}\n"
                                         "Only reads recorded results; does not run tests.",
                                   xalign=0, wrap=True, selectable=True), False, False, 0)
        choice = Gtk.ComboBoxText()
        for stage, (role, _) in choices.items():
            choice.append(stage, stage if role == stage else f"{role} · {stage}")
        choice.set_active(0)
        label = Gtk.Label(label="_Stage with required tests", use_underline=True, xalign=0)
        label.set_mnemonic_widget(choice)
        panel.pack_start(label, False, False, 0)
        panel.pack_start(choice, False, False, 0)
        dialog.show_all()
        try:
            accepted = dialog.run() == Gtk.ResponseType.ACCEPT
            stage = choice.get_active_id()
        finally:
            dialog.destroy()
        if accepted:
            self.request_stage_tests(shown, stage)

    def request_stage_tests(self, shown, stage):
        if (not shown or shown != self.test_read_binding() or stage not in shown[-1]
                or not self.tests_button.get_sensitive()):
            self.status.set_text("The task, round or stage changed. Select the test stage again.")
            return
        (_, task, attempt, _), _, _ = shown
        self.action("runTask", {"seen": {"task": task, "attempt": attempt},
                                "run": {"action": "tests", "stage": stage}})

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
            self.action("runTask", {"seen":{"task":id_,"attempt":round_},"run":{
                "action":"implement" if kind == "start" else "review","stage":stage,"expected":kind}})

    def stage_binding(self):
        task = self.task or {}
        token = self.task_binding()
        delta = task.get("changes")
        candidates = [s for s in task.get("stages", []) if s.get("expected") == "review"]
        if not token or task.get("running") or task.get("reviewBlocked") or not isinstance(delta, dict):
            return None
        if (delta.get("truncated") is not False or not isinstance(delta.get("files"), list)
                or not isinstance(delta.get("diff"), str) or len(candidates) != 1):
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
            self.action("stopTask", {"task": task, "seen": {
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

    def discard_binding(self):
        task = self.task or {}
        form = task.get("merge")
        if (self.review or not task.get("id") or task.get("id") != self.task_id()
                or type(task.get("attempt")) is not int or task.get("running")
                or not isinstance(form, dict) or form.get("attempt") != task["attempt"]):
            return None
        return self.project_binding(), task["id"], task["attempt"], copy.deepcopy(form)

    def discard_merge(self, *_):
        shown = self.discard_binding()
        if not shown or not self.discard_merge_button.get_sensitive():
            return
        alert = Gtk.MessageDialog(transient_for=self, modal=True, buttons=Gtk.ButtonsType.NONE,
                                  message_type=Gtk.MessageType.QUESTION,
                                  text="Discard the displayed integration preview?")
        alert.format_secondary_text("This will not change Git or the project map.")
        alert.add_button("_Keep preview", Gtk.ResponseType.CANCEL)
        alert.add_button("_Discard preview", Gtk.ResponseType.ACCEPT)
        alert.set_default_response(Gtk.ResponseType.CANCEL)
        try:
            ok = alert.run() == Gtk.ResponseType.ACCEPT
        finally:
            alert.destroy()
        if ok and shown == self.discard_binding() and self.discard_merge_button.get_sensitive():
            self.action("cancelMerge")

    def confirm_merge(self, *_):
        binding = self.merge_binding()
        if not binding or not self.confirm_merge_button.get_sensitive():
            return
        _, form = binding
        external = form.get("external")
        dialog = Gtk.Dialog(title="Confirm exact integration snapshot", transient_for=self, modal=True)
        dialog.add_button("_Close", Gtk.ResponseType.CLOSE)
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
        if decision != Gtk.ResponseType.ACCEPT:
            return
        if binding != self.merge_binding() or not self.confirm_merge_button.get_sensitive():
            self.status.set_text("The integration preview changed. Reopen it before confirming.")
            return
        if note and (not external or authorized_external):
            self.task_action("merge", snapshot=form["snapshot"], message=note, external=authorized_external)

    def task_action(self, action, **args):
        binding = self.task_binding()
        if binding and self.host:
            task, attempt, _stamp = binding
            self.action("runTask", {
                "seen": {"task": task, "attempt": attempt},
                "run": {"action": action, **args},
            })

    def acceptance_binding(self):
        token = self.task_binding()
        task = self.task or {}
        if (not token or task.get("next") != "accept" or task.get("acceptBlocked")
                or task.get("merge") or not acceptance_evidence_ready(task)):
            return None
        acceptance = task.get("acceptance") or {}
        proof = acceptance.get("proof")
        rows = acceptance.get("rows")
        if (not isinstance(rows, list) or not isinstance(proof, dict)
                or not isinstance(proof.get("revision"), str) or not proof["revision"].strip()
                or proof.get("snapshot") != token[2]):
            return None
        return token, copy.deepcopy(proof), copy.deepcopy(rows)

    def review_acceptance(self, *_):
        shown = self.acceptance_binding()
        if not shown or not self.accept_button.get_sensitive():
            return
        (task, attempt, _), proof, rows = shown
        pending = [row for row in rows if row.get("status") == "needs_reason"]
        dialog = Gtk.Dialog(title="Review acceptance evidence", transient_for=self, modal=True)
        dialog.add_button("_Cancel", Gtk.ResponseType.CANCEL)
        confirm = dialog.add_button("_Verify and prepare preview", Gtk.ResponseType.ACCEPT)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        dialog.set_default_size(620, 420)
        content = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10, margin=12)
        dialog.get_content_area().pack_start(self.scroll(content), True, True, 0)
        note = Gtk.Label(label=f'Task: {task} · Round {attempt}\nWorktree: {self.task["path"]}\n'
                               "The host verifies this round again. This does not merge.",
                         xalign=0, wrap=True)
        content.pack_start(note, False, False, 0)
        if not rows:
            content.pack_start(Gtk.Label(
                label="No itemized acceptance criteria. Required tests and worktree checks still apply.",
                xalign=0, wrap=True,
            ), False, False, 0)
        fields = {}
        for row in rows:
            key = str(row.get("key") or "")
            label = Gtk.Label(label=acceptance_text(row), xalign=0, wrap=True, selectable=True)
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
        if accepted:
            if self.acceptance_binding() != shown or not self.accept_button.get_sensitive():
                self.status.set_text("Acceptance evidence changed. Review the current round first.")
            elif len(reasons) == len(pending) and all(row["reason"] for row in reasons):
                self.task_action("accept", prepare=True, waivers=reasons, proof=proof)

    def integration_wait_lines(self):
        """Explain the next manual action without fetching or changing anything."""
        scope, stored = self.history_binding(), self.integration_decisions
        task = self.task or {}
        next_ = task.get("next")
        if (not scope or not self.connected() or not self.strict_enabled()
                or next_ not in ("merge", "resolve") or task.get("receipt") is not True
                or task.get("merged") is True
                or any(task.get(key) is not None for key in ("running", "merge", "revert"))):
            return []
        _, id_, attempt, _ = scope
        # decisions::task identifies the exact round and next action with this
        # key. Do not guess from the localized title, list position, or phase.
        key = f"task:{id_}:{attempt}:{next_}"
        target = {"page": "tasks", "task": id_}
        items = stored[1] if stored and scope[0] == stored[0] else ()
        matches = [item for item in items if isinstance(item, dict)
                   and item.get("kind") == "task" and item.get("key") == key
                   and item.get("target") == target]
        decision = matches[0] if len(matches) == 1 else {}
        title, why = decision.get("title"), decision.get("why")
        waiting = isinstance(title, str) and bool(title.strip())
        # The host deduplicates scopes independently. A map revision can change
        # without another decisions packet. Show only neutral instructions based
        # on the live task, never keep an old title or reason across that change.
        lines = [f"\nWaiting for you · {title}" if waiting else "\nIntegration review"]
        if waiting and isinstance(why, str) and why.strip():
            lines.append(why)
        action = ("Choose Prepare merge preview to recheck the current snapshot."
                  if waiting and self.task_binding() else
                  "Choose Load changes, then Prepare merge preview.")
        lines.extend((action + " Neither action applies the integration.",
                      "The original target checkout must be clean and at the reviewed base. "
                      "If it changed, do not confirm an old preview."))
        return lines

    def show_task(self, data):
        self.task = data
        if not data:
            self.show_details("")
            return
        rows = [
            ("Task", data.get("id")), ("Round", data.get("attempt")),
            ("Phase", data.get("phase")), ("Worktree", data.get("path")),
            ("Base commit", data.get("base")),
        ]
        indexed = [f"{label}: {value}" for label, value in rows if value is not None]
        indexed.extend(integration_outcome_lines(data.get("outcome"), data.get("phase")))
        indexed.extend(self.integration_wait_lines())
        for stage in data.get("stages") or []:
            indexed.append(f'\n{stage.get("id")} • {stage.get("state")}')
            delivery = stage.get("delivery") or {}
            if delivery:
                indexed.append(str(delivery.get("note") or ""))
                indexed.extend(delivery.get("files") or [])
        log = data.get("log") or {}
        if log.get("rows"):
            heading = "Earlier task activity" if log.get("newer") else "Latest task activity"
            page, pages = log.get("page"), log.get("pages")
            # Host v1 can preserve old rows on refresh without preserving the
            # page number. Use the direction flags if the numbers disagree.
            if (type(page) is int and type(pages) is int and 1 <= page <= pages
                    and (page > 1) == log.get("newer") and (page < pages) == log.get("older")):
                heading += f" · page {page} of {pages}"
            indexed.append("\n" + heading)
            for row in log["rows"][:40]:
                indexed.append(" · ".join(str(value) for value in
                               (row.get("fullTime") or row.get("time"), row.get("facts"),
                                row.get("title"), row.get("detail")) if value))
        if data.get("executionBlocked"):
            indexed.append("\nAutomated stages disabled: strict host isolation is not verified.")
        acceptance = data.get("acceptance")
        archived = isinstance(acceptance, dict) and acceptance.get("evidenceState") == "archived"
        indexed.extend(host_check_lines(data.get("redlines"), archived=archived))
        tests = data.get("tests") or {}
        # A runTask acknowledgement only starts the read. The same-round
        # results arrive in a later host task state, never in the reply.
        for stage, (_, names) in self.required_test_stages().items():
            reports = tests.get(stage)
            if (not isinstance(reports, list) or len(reports) != len(names)
                    or any(not isinstance(item, dict) or not isinstance(item.get("name"), str)
                           for item in reports)
                    or {item["name"] for item in reports} != set(names)):
                continue
            indexed.append(f'\nRecorded tests · {stage} (round {data["attempt"]}, last read)')
            for item in reports:
                indexed.append(f'{item["name"]}: {item.get("status")} {item.get("detail") or ""}'.rstrip())
                if isinstance(item.get("report"), str) and item["report"]:
                    indexed.append(f'  Report: {item["report"]}')
        items = data.get("requirements") or []
        if items:
            indexed.append("\nAcceptance requirements")
            for requirement in items:
                indexed.append(str(requirement.get("goal") or ""))
                indexed.extend(f"  • {item}" for item in requirement.get("items", []))
        if data.get("acceptBlocked"):
            indexed.append("\nAcceptance blocked: " + data["acceptBlocked"])
        elif data.get("next") == "accept" and not self.acceptance_binding():
            if self.task_binding() and not acceptance_evidence_ready(data):
                indexed.append("\nCurrent acceptance checks are not ready. If they cannot be verified, refresh the worktree and load changes again.")
            else:
                indexed.append("\nLoad changes to review current acceptance evidence. A matching host proof is required.")
        merge = data.get("merge") or {}
        if merge:
            indexed.append("\nVerified integration snapshot (review separately before applying)")
            for key in ("target", "base", "snapshot", "attempt", "files"):
                indexed.append(f'  {key}: {merge.get(key, "—")}')
            if merge.get("external"):
                indexed.append("External map requires a separate confirmation.")
                indexed.append(merge["external"].get("diff") or "")
            if not self.merge_binding():
                indexed.append("The current snapshot cannot be confirmed. Load changes or discard this preview.")
        changes = data.get("changes") or {}
        reading = self.pending_action and self.pending_action[1] in ("stageDiff", "taskDiff")
        if reading:
            indexed.append("\nReading changes…")
        elif self.delivery_diff is not None:
            scope, stage, delivery, saved = self.delivery_diff
            if (data.get("stamp") is None and saved is not None and changes == saved
                    and scope == self.history_binding()
                    and delivery == self.delivery_options().get(stage)):
                title = f"\nSaved delivery diff · {stage} (round {scope[2]})"
                indexed.append(title + (" (truncated)" if saved["truncated"] else ""))
                indexed.append("Historical only. Load changes to review or accept the current worktree.")
                if saved["files"]:
                    indexed.append("Files at delivery:\n" + "\n".join(saved["files"]))
                indexed.append(saved["diff"])
            elif changes:
                indexed.append("\nThe previous delivery view is no longer current. Read it again or load current changes.")
        elif changes.get("diff"):
            # An opened task may inherit host changes with no local provenance.
            # In particular, the host keeps its stage diff when the same task
            # is reselected. An unstamped preview is never current review proof.
            heading = "Current worktree changes" if data.get("stamp") else "Read-only change preview (no review stamp)"
            indexed.append("\n" + heading + (" (truncated)" if changes.get("truncated") else ""))
            indexed.append(changes["diff"])
        self.show_details("\n".join(indexed))

    def selected(self, _selection):
        self.revert_epoch += 1
        if self.review:
            return
        self.task = None
        self.opening_task = None
        task_id = self.task_id()
        # Temporary deselection does not close the host's task. Its next
        # openTask for this same task can keep the stored diff. The renderer
        # still checks the full project, worktree, round, delivery and payload.
        if task_id and self.delivery_diff is not None and task_id != self.delivery_diff[0][1]:
            self.delivery_diff = None
        if task_id and self.interactive():
            request_id = self.host.call("openTask", {"id": task_id})
            if request_id is not None:
                self.opening_task = request_id, task_id
        self.selection_changed()

    def open_project(self, map_path, repo):
        try:
            params = {"map": str(Path(map_path).resolve(strict=True))}
            if repo:
                params["repo"] = str(Path(repo).resolve(strict=True))
        except (OSError, RuntimeError) as error:
            self.status.set_text(f"Can't open project: {error}")
            return
        self.action("openProject", params)

    def choose_map(self, *_):
        filename = self.choose_path("Open Coevon project map", Gtk.FileChooserAction.OPEN)
        if filename:
            self.open_project(filename, None)

    def choose_bound_map(self, *_):
        filename = self.choose_path("Choose the Coevon map to bind", Gtk.FileChooserAction.OPEN)
        if filename:
            repo = self.choose_path("Choose the corresponding Git checkout", Gtk.FileChooserAction.SELECT_FOLDER)
            if repo:
                self.open_project(filename, repo)

    def choose_path(self, label, action):
        dialog = Gtk.FileChooserNative.new(
            label, self, action, "_Open", "_Cancel",
        )
        try:
            if dialog.run() == Gtk.ResponseType.ACCEPT:
                return dialog.get_filename()
        finally:
            dialog.destroy()

    def closing(self, *_):
        if self.host:
            self.host.close()
        return False


def main(options):
    # Let GTK choose its backend. Do not require DISPLAY in a Wayland session
    # or change any environment setting to make a connection.
    if not Gtk.init_check([])[0]:
        print("Coevon Desktop could not open a GTK display. "
              "Start it from a terminal in a working Wayland or X11 session.", file=sys.stderr)
        return 1
    app = Gtk.Application(
        application_id="io.github.rockpunkgod.Coevon", flags=Gio.ApplicationFlags.NON_UNIQUE,
    )
    app.connect("activate", lambda application: Window(application, options).show_all())
    return app.run([])


if __name__ == "__main__":
    raise SystemExit(main(launch_options))
