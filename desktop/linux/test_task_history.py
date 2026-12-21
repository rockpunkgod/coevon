"""Offline GTK client protocol regression; no display, worker or broker needed.

Run with /usr/bin/python3 -B desktop/linux/test_task_history.py (requires GTK 3 GI).
The transport is scripted to publish host-v1 state before each reply. Use
native GTK CI with the actual host for independent widget/host verification.
"""
import copy
from pathlib import Path
import os
import subprocess
import tempfile
from types import SimpleNamespace
import unittest

from coevon_desktop import Window


class Transport:
    def __init__(self):
        self.calls = []
        self.ready, self.closed = True, False

    def call(self, method, params):
        if method not in {"openTask", "stageDiff", "taskDiff", "taskLog", "runTask"}:
            raise AssertionError(f"Unexpected request: {method}")
        if method == "runTask":
            assert set(params) == {"seen", "run"} and set(params["seen"]) == {"task", "attempt"}
            assert params["run"]["action"] == "tests" and set(params["run"]) == {"action", "stage"}
        self.calls.append((method, params))
        return len(self.calls)


class Client:
    """Exercise the real handlers with a scripted transport and no paint loop."""
    action, on_message = Window.action, Window.on_message
    history_binding, delivery_options = Window.history_binding, Window.delivery_options
    request_delivery_diff, finish_delivery_diff = Window.request_delivery_diff, Window.finish_delivery_diff
    can_page_activity, read_task_log = Window.can_page_activity, Window.read_task_log
    show_task, task_binding, stage_binding = Window.show_task, Window.task_binding, Window.stage_binding
    acceptance_binding, merge_binding = Window.acceptance_binding, Window.merge_binding
    integration_wait_lines = Window.integration_wait_lines
    required_test_stages, test_read_binding = Window.required_test_stages, Window.test_read_binding
    request_stage_tests = Window.request_stage_tests
    task_id, project_binding = Window.task_id, Window.project_binding
    interactive, connected = Window.interactive, Window.connected
    selected, selection_changed = Window.selected, Window.selection_changed

    def __init__(self, project):
        self.project = {"map": str(project / "map.json"), "repo": str(project), "revision": "project"}
        self.host = Transport()
        self.task = self.host_task = self.review = self.pending_action = self.opening_task = None
        self.integration_decisions = None
        self.delivery_query = self.delivery_diff = None
        self.revert_epoch = 0
        self.page = self.worktrees_page = 2
        self.strict = True
        self.waiting_for_dispatch = False
        self.selected_id = "first"
        self.selection = SimpleNamespace(
            get_selected=lambda: ([[self.selected_id]], 0) if self.selected_id else ([], None),
        )
        self.delivery_button = SimpleNamespace(get_sensitive=self.interactive)
        self.tests_button = SimpleNamespace(get_sensitive=lambda: self.test_read_binding() is not None)
        self.status = SimpleNamespace(set_text=lambda message: setattr(self, "notice", message))
        self.log_buttons = {key: self.delivery_button for key in ("latest", "newer", "older", "earliest")}
        self.detail_text = ""

    def controls(self):
        pass

    def strict_enabled(self):
        return self.strict

    def show_details(self, text):
        self.detail_text = text

    def render_page(self):
        self.show_task(self.task)

    def state(self, task):
        self.on_message({"event": "state", "scope": "task", "data": copy.deepcopy(task)})

    def decisions(self, items):
        self.on_message({"event": "state", "scope": "decisions", "data": {"items": items}})

    def reply(self, error=None):
        message = {"id": len(self.host.calls)}
        message.update({"error": error} if error else {"result": None})
        self.on_message(message)

    def read_delivery(self, stage):
        self.request_delivery_diff(self.history_binding(), stage, self.delivery_options()[stage])

    def select(self, id_):
        self.selected_id = id_
        self.selected(self.selection)


class HistoryTest(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix="coevon 历史 ")
        self.addCleanup(scratch.cleanup)
        root = Path(scratch.name)
        self.repo = root / "original"
        self.repo.mkdir()
        self.git(self.repo, "init", "-q")
        (self.repo / "shared.txt").write_text("original\n", encoding="utf-8")
        self.git(self.repo, "add", "--", "shared.txt")
        self.git(self.repo, "commit", "-qm", "isolated history fixture")
        self.one, self.two = root / "worktree one", root / "工作树二"
        for number, tree in enumerate((self.one, self.two)):
            self.git(self.repo, "worktree", "add", "-qd", str(tree))
            (tree / "shared.txt").write_text(f"pending worktree {number}\n", encoding="utf-8")
        self.before = self.git_guard()
        self.addCleanup(lambda: self.assertEqual(self.git_guard(), self.before))
        self.client = Client(self.repo)
        self.client.state(self.task())

    @staticmethod
    def git(repo, *args):
        # A developer's GIT_DIR, GIT_INDEX_FILE, config overrides or worktree
        # must never leak into disposable fixture commands.
        env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1", GIT_OPTIONAL_LOCKS="0")
        return subprocess.check_output(
            ["git", "-C", str(repo), "-c", f"core.hooksPath={os.devnull}", "-c", "user.name=Fixture",
             "-c", "user.email=fixture@example.invalid", *args], env=env,
        )

    def git_guard(self):
        def evidence(tree):
            index = self.git(tree, "rev-parse", "--git-path", "index").decode().strip()
            return (self.git(tree, "rev-parse", "HEAD"), (tree / index).read_bytes(),
                    (tree / "shared.txt").read_bytes())
        return tuple(evidence(tree) for tree in (self.repo, self.one, self.two))

    @staticmethod
    def delta(value, truncated=False):
        return {"files": ["shared.txt"], "diff": f"--- shared.txt\n+++ shared.txt\n@@ -1 +1 @@\n-original\n+{value}\n",
                "truncated": truncated}

    def task(self, diff=None, *, stamp="current-proof", attempt=1, second=False):
        return {
            "id": "second" if second else "first", "attempt": attempt,
            "path": str(self.two if second else self.one), "changes": diff or self.delta("current"),
            "stamp": stamp, "stages": [
                {"id": stage, "state": "delivered", "expected": "review" if stage == "B" else None,
                 "delivery": {"snapshot": f"{stage}-{attempt}", "hasDiff": True, "files": ["shared.txt"]}}
                for stage in ("A", "B")
            ],
        }

    def test_a_b_same_file_never_authorizes_review(self):
        client = self.client
        self.assertTrue(client.stage_binding())
        for stage in ("A", "B"):
            client.read_delivery(stage)
            self.assertEqual(client.host.calls[-1], ("stageDiff", {"stage": stage}))
            client.state(self.task(self.delta(f"historical-{stage}", stage == "B"), stamp=None))
            self.assertNotIn(f"+historical-{stage}", client.detail_text)
            client.reply()
            self.assertIn(f"Saved delivery diff · {stage} (round 1)", client.detail_text)
            self.assertIn(f"+historical-{stage}", client.detail_text)
            self.assertNotIn("+current", client.detail_text)
            self.assertIsNone(client.stage_binding())
        self.assertIn("(truncated)", client.detail_text)
        client.action("taskDiff")
        client.state(self.task())
        client.reply()
        self.assertIn("+current", client.detail_text)
        self.assertNotIn("+historical-", client.detail_text)
        self.assertTrue(client.stage_binding())

    def test_dialog_scope_change_and_delayed_round_reply(self):
        client = self.client
        scope, delivery = client.history_binding(), client.delivery_options()["A"]
        client.selected_id = "second"
        client.state(self.task(second=True))
        client.request_delivery_diff(scope, "A", delivery)
        self.assertEqual(client.host.calls, [])
        client.read_delivery("A")
        client.state(self.task(self.delta("unrelated-old-round"), stamp=None, attempt=2, second=True))
        client.reply()
        self.assertNotIn("+unrelated-old-round", client.detail_text)
        self.assertNotIn("Saved delivery diff", client.detail_text)
        self.assertIsNone(client.stage_binding())

    def test_ack_with_unexpected_stamp_stays_read_only_until_reload(self):
        client = self.client
        client.read_delivery("A")
        client.state(self.task(self.delta("unexpected-stamped-output"), stamp="not-a-review"))
        client.reply()
        self.assertNotIn("+unexpected-stamped-output", client.detail_text)
        self.assertIsNone(client.stage_binding())
        client.action("taskDiff")
        client.state(self.task())
        client.reply()
        self.assertIsNotNone(client.stage_binding())

    def test_deselect_reopen_same_task_and_retry_keep_historical_provenance(self):
        client = self.client
        delivered = self.task(self.delta("retained-delivery-A"), stamp=None)
        client.read_delivery("A")
        client.state(delivered)
        client.reply()
        client.select(None)
        self.assertNotIn("retained-delivery-A", client.detail_text)
        client.select("first")
        self.assertEqual(client.host.calls[-1], ("openTask", {"id": "first"}))
        # keep_changes may retain identical state and produce no state event.
        client.reply()
        self.assertIn("Saved delivery diff · A", client.detail_text)
        self.assertIn("+retained-delivery-A", client.detail_text)
        self.assertNotIn("Current worktree changes", client.detail_text)
        self.assertIsNone(client.stage_binding())
        client.read_delivery("A")
        client.reply(error="Could not read delivery")
        self.assertIn("Saved delivery diff · A", client.detail_text)
        client.read_delivery("A")
        client.reply()  # Retrying the same diff need not emit new state either.
        self.assertIn("Saved delivery diff · A", client.detail_text)
        self.assertIsNone(client.stage_binding())
        client.action("taskDiff")
        client.state(self.task())
        client.reply()
        self.assertIn("Current worktree changes", client.detail_text)
        self.assertNotIn("retained-delivery-A", client.detail_text)
        self.assertIsNotNone(client.stage_binding())

    def test_lost_provenance_never_claims_current_changes(self):
        client = self.client
        client.state(self.task(self.delta("unbound-delivery"), stamp=None))
        self.assertIn("Read-only change preview (no review stamp)", client.detail_text)
        self.assertNotIn("Current worktree changes", client.detail_text)
        self.assertIsNone(client.stage_binding())

    def test_log_uses_host_directions_without_arming_any_action(self):
        client = self.client
        task = self.task()
        task["log"] = {"page": 1, "pages": 3, "newer": False, "older": True,
                       "rows": [{"title": "newest from B", "facts": "Round 2 · B"}]}
        client.state(task)
        client.read_task_log("newer")
        self.assertEqual(client.host.calls, [])
        client.read_task_log("older")
        self.assertEqual(client.host.calls, [("taskLog", {"page": "older"})])
        task["log"].update(page=2, newer=True,
                           rows=[{"title": "old review", "facts": "Round 1 · A", "payload": "raw payload"}])
        client.state(task)
        client.reply()
        self.assertIn("Earlier task activity · page 2 of 3", client.detail_text)
        self.assertIn("Round 1 · A · old review", client.detail_text)
        self.assertNotIn("raw payload", client.detail_text)
        task["log"]["page"] = 1  # A v1 host refresh can retain old rows but reset numbering.
        client.state(task)
        self.assertNotIn("page 1 of 3", client.detail_text)
        self.assertNotIn("Latest task activity", client.detail_text)
        for page in ("earliest", "latest", "newer"):
            client.read_task_log(page)
            self.assertEqual(client.host.calls[-1], ("taskLog", {"page": page}))
            client.reply()
        self.assertTrue(client.stage_binding())


    def proof_task(self, *, second=False, attempt=1, stamp=None, next_="accept"):
        task = self.task(second=second, attempt=attempt, stamp=stamp)
        task.update(next=next_, suggested="A", running=None, merge=None, revert=None, tests={},
                    receipt=False, executionBlocked="UNIX_EXECUTION_CONFINEMENT_UNVERIFIED")
        task["stages"] = [
            {"id": "A", "role": "Prepare", "requiredTests": []},
            {"id": "B", "role": "Validate", "requiredTests": ["verify-local"]},
        ]
        if stamp:
            task["acceptance"] = {
                "proof": {"revision": "45", "snapshot": stamp}, "rows": [], "evidenceState": "ready"
            }
            task["redlines"] = {"state": "ready", "rows": [
                {"title": "Workspace integrity", "result": "passed"}
            ]}
        return task

    @staticmethod
    def saved_report(path, *, status="Passed"):
        return {"B": [{"name": "verify-local", "status": status, "detail": "Host readback",
                       "report": str(path), "command": "not displayed"}]}

    def test_read_later_stage_at_cold_acceptance_without_diff_stamp(self):
        client = self.client
        task = self.proof_task()
        client.state(task)
        shown = client.test_read_binding()
        self.assertEqual(shown[-1], {"B": ("Validate", ("verify-local",))})
        self.assertIsNone(client.task_binding())
        client.request_stage_tests(shown, "A")
        self.assertEqual(client.host.calls, [])
        client.request_stage_tests(shown, "B")
        self.assertEqual(client.host.calls, [("runTask", {"seen": {"task": "first", "attempt": 1},
                                                        "run": {"action": "tests", "stage": "B"}})])
        self.assertIsNone(client.test_read_binding(), "duplicate read while awaiting ACK")
        client.reply()  # ACK may precede the asynchronous result.
        self.assertNotIn("Recorded tests", client.detail_text)
        client.state({**task, "running": {"id": "first", "stage": None}})
        self.assertIsNone(client.test_read_binding(), "host read is already in flight")
        client.state({**task, "tests": self.saved_report(self.one / "result-B.log")})
        self.assertIn("Recorded tests · B (round 1, last read)", client.detail_text)
        self.assertIn("verify-local: Passed", client.detail_text)
        self.assertIn("result-B.log", client.detail_text)
        self.assertNotIn("not displayed", client.detail_text)
        self.assertIsNone(client.task_binding(), "reading evidence cannot load a current review stamp")
        self.assertIsNone(client.acceptance_binding())
        self.assertIn("Automated stages disabled", client.detail_text)

    def test_saved_tests_preserve_current_review_and_do_not_claim_ack_is_evidence(self):
        client = self.client
        task = self.proof_task(stamp="reviewed")
        task["tests"] = self.saved_report(self.one / "first-B.log")
        task["stages"][0]["requiredTests"] = ["quick-check"]
        client.state(task)
        acceptance = client.acceptance_binding()
        self.assertIsNotNone(acceptance)
        self.assertEqual(tuple(client.test_read_binding()[-1]), ("A", "B"))
        client.request_stage_tests(client.test_read_binding(), "B")
        self.assertEqual(client.host.calls[-1][1]["run"], {"action": "tests", "stage": "B"})
        client.reply()  # Host can deduplicate an unchanged result.
        self.assertIn("round 1, last read", client.detail_text)
        self.assertEqual(client.acceptance_binding(), acceptance)
        client.request_stage_tests(client.test_read_binding(), "B")
        client.state({**task, "tests": self.saved_report(self.one / "first-B.log", status="Stale")})
        client.reply()  # State can also precede the launch ACK.
        self.assertIn("verify-local: Stale", client.detail_text)
        self.assertNotIn("verify-local: Passed", client.detail_text)
        self.assertEqual(client.acceptance_binding(), acceptance)

    def test_recheck_task_round_stage_and_forms_after_the_picker_opens(self):
        client = self.client
        task = self.proof_task()
        client.state(task)
        shown = client.test_read_binding()
        for change in (
            {"attempt": 2}, {"path": str(self.two)}, {"next": "merge", "receipt": True},
            {"stages": [{**task["stages"][1], "requiredTests": ["replacement"]}]},
            {"running": {"id": "first"}}, {"merge": {"snapshot": "reserved"}},
            {"revert": {"form": "reserved"}},
        ):
            with self.subTest(change=change):
                client.state({**task, **change})
                client.request_stage_tests(shown, "B")
                self.assertEqual(client.host.calls, [])
                if any(key in change for key in ("running", "merge", "revert")):
                    self.assertIsNone(client.test_read_binding())
                for key in ("merge", "revert"):
                    if key in change:
                        self.assertEqual(client.task[key], change[key])
        client.state(task)
        for attr, value in (
            ("strict", False), ("page", 0), ("opening_task", (9, "first")),
            ("pending_action", (99, "runTask")), ("review", {"revision": "other"}),
        ):
            before = getattr(client, attr)
            shown = client.test_read_binding()
            self.assertIsNotNone(shown)
            setattr(client, attr, value)
            client.request_stage_tests(shown, "B")
            self.assertEqual(client.host.calls, [])
            setattr(client, attr, before)
        shown = client.test_read_binding()
        client.host = Transport()  # Even a same-project reconnect invalidates a picker.
        client.request_stage_tests(shown, "B")
        self.assertEqual(client.host.calls, [])
        shown = client.test_read_binding()
        client.project["revision"] = "changed-map"
        client.request_stage_tests(shown, "B")
        self.assertEqual(client.host.calls, [])
        shown = client.test_read_binding()
        client.select(None)
        client.select("first")
        client.reply()
        client.request_stage_tests(shown, "B")
        self.assertEqual(client.host.calls, [("openTask", {"id": "first"})])

    def test_late_result_cannot_cross_worktrees_or_rounds(self):
        client = self.client
        first, second = self.proof_task(), self.proof_task(second=True)
        old_first = {**first, "tests": self.saved_report(self.one / "first-B.log")}
        client.state(first)
        client.request_stage_tests(client.test_read_binding(), "B")
        client.reply()
        client.select("second")
        client.state(old_first)
        self.assertNotIn("first-B.log", client.detail_text)
        client.state(second)
        client.reply()
        self.assertIsNone(client.task_binding())
        self.assertNotIn("Recorded tests", client.detail_text)
        client.request_stage_tests(client.test_read_binding(), "B")
        self.assertEqual(client.host.calls[-1][1]["seen"], {"task": "second", "attempt": 1})
        # A delayed launch ACK does not carry evidence or replace task state.
        client.state(self.proof_task(second=True, attempt=2))
        client.reply()
        self.assertNotIn("Recorded tests", client.detail_text)
        client.request_stage_tests(client.test_read_binding(), "B")
        self.assertEqual(client.host.calls[-1][1]["seen"], {"task": "second", "attempt": 2})
        current = self.saved_report(self.two / "second-round-2.log")
        client.state({**self.proof_task(second=True, attempt=2), "tests": current})
        client.reply()
        self.assertIn("Recorded tests · B (round 2, last read)", client.detail_text)
        self.assertIn("second-round-2.log", client.detail_text)
        self.assertNotIn("first-B.log", client.detail_text)

    def test_only_complete_rows_for_the_planned_stage_are_labeled(self):
        client = self.client
        task = self.proof_task()
        proof = self.saved_report(self.one / "report.log")["B"][0]
        for reports in ({"A": [proof]}, {"unplanned": [proof]}, {"B": [proof, proof]},
                        {"B": [{**proof, "name": "old-requirement"}]}, {"B": []}):
            with self.subTest(reports=reports):
                client.state({**task, "tests": reports})
                self.assertNotIn("Recorded tests", client.detail_text)
                self.assertNotIn("report.log", client.detail_text)


    def test_cold_integration_outcome_keeps_host_reason_and_commit_meaning(self):
        client = self.client
        task = self.proof_task()
        for kind, next_, title, reason, commit, prefix in (
            ("committed_only", "resolve", "Task committed; not merged",
             "Target worktree is dirty.", "task-only-sha", "Task-branch commit (not integrated): "),
            ("merge_refused", "resolve", "Integration refused",
             "The target moved after the preview.", None, None),
            ("merged_with_warning", "inspect", "Merged, but a check found a problem",
             "Host could not finish the post-merge check.", "integrated-sha", "Integration commit: "),
            ("external_map_applied", "done", "External map applied; code did not change",
             "", "unchanged-head", None),
            ("merge_reverted", "done", "Reverted",
             "", "original-sha", "Original integration commit: "),
        ):
            with self.subTest(kind=kind):
                client.state({**task, "next": next_, "phase": title,
                              "outcome": {"kind": kind, "text": title, "reason": reason, "commit": commit}})
                self.assertEqual(client.detail_text.count(title), 1)
                if reason:
                    self.assertIn(reason, client.detail_text)
                if prefix:
                    self.assertIn(prefix + commit, client.detail_text)
                if kind != "merged_with_warning":
                    self.assertNotIn("Integration commit:", client.detail_text)
                if kind == "external_map_applied":
                    self.assertNotIn(commit, client.detail_text)
                if kind == "merge_reverted":
                    self.assertIn("Integration reverted.", client.detail_text)
                self.assertIsNone(client.merge_binding())
        self.assertEqual(client.host.calls, [])

    @staticmethod
    def merge_decision(task, title, reason="The host says the target has not changed yet."):
        return {"key": f'task:{task["id"]}:{task["attempt"]}:{task["next"]}',
                "kind": "task", "target": {"page": "tasks", "task": task["id"]},
                "title": title, "why": reason}

    def test_cold_merge_guidance_reads_host_decision_without_a_request(self):
        client = self.client
        task = {**self.proof_task(next_="merge"), "receipt": True}
        label = "Waiting for you · Review what will be merged"
        client.state(task)
        self.assertNotIn(label, client.detail_text)
        self.assertIn("Integration review", client.detail_text)
        self.assertIn("Choose Load changes, then Prepare merge preview.", client.detail_text)
        decision = self.merge_decision(task, "Review what will be merged")
        client.decisions([decision])
        self.assertIn(label, client.detail_text)
        self.assertIn(decision["why"], client.detail_text)
        self.assertIn("Choose Load changes, then Prepare merge preview.", client.detail_text)
        self.assertIn("The original target checkout must be clean", client.detail_text)
        self.assertIn("do not confirm an old preview", client.detail_text)
        self.assertIsNone(client.task_binding())
        self.assertIsNone(client.merge_binding())

        # A subsequent explicit comparison may change the hint, but rendering
        # is not a request, and a stamp by itself is never an integration form.
        client.state({**task, "stamp": "checked"})
        self.assertIn("Choose Prepare merge preview", client.detail_text)
        self.assertNotIn("Choose Load changes", client.detail_text)
        self.assertIsNone(client.merge_binding())
        client.action("taskDiff")
        client.reply(error="Original checkout changed; task work retained")
        self.assertEqual(client.notice, "Original checkout changed; task work retained")
        self.assertEqual(client.host.calls, [("taskDiff", None)])

    def test_cold_merge_guidance_never_uses_other_task_round_phase_or_project(self):
        client = self.client
        first = {**self.proof_task(next_="merge"), "receipt": True}
        first_decision = self.merge_decision(first, "Awaiting A")
        second = {**self.proof_task(second=True, attempt=2, next_="resolve"), "receipt": True}
        right = self.merge_decision(second, "处理原因，再审阅一次", "仍未合入。")
        client.state(first)
        client.decisions([first_decision, right])
        self.assertIn("Waiting for you · Awaiting A", client.detail_text)
        self.assertNotIn(right["title"], client.detail_text)
        client.select("second")
        self.assertNotIn("Waiting for you", client.detail_text)
        client.state(second)
        self.assertNotIn("Waiting for you", client.detail_text)  # openTask is not yet acknowledged
        client.reply()
        self.assertIn("Waiting for you · " + right["title"], client.detail_text)
        self.assertNotIn(first_decision["title"], client.detail_text)
        for wrong in (
            self.merge_decision({**second, "attempt": 1}, "Old round"),
            self.merge_decision({**second, "next": "merge"}, "Old phase"),
            {**right, "target": {**right["target"], "stage": "other-stage"}},
            {**right, "kind": "proposal"},
            {**right, "title": ""},
            first_decision,
        ):
            with self.subTest(wrong=wrong):
                client.decisions([wrong])
                self.assertNotIn("Waiting for you", client.detail_text)
        client.decisions([right, right])
        self.assertNotIn("Waiting for you", client.detail_text)
        client.decisions([right])
        self.assertIn(right["title"], client.detail_text)
        client.project = {**client.project, "map": "other/project/map.json"}
        client.state(second)
        self.assertNotIn("Waiting for you", client.detail_text)
        self.assertEqual(client.host.calls, [("openTask", {"id": "second"})])

    def test_revision_change_without_new_decisions_uses_neutral_manual_guidance(self):
        client = self.client
        task = {**self.proof_task(stamp="previously-loaded", next_="merge"), "receipt": True}
        decision = self.merge_decision(task, "Old decision title", "Do not copy this previous reason.")
        client.state(task)
        client.decisions([decision])
        self.assertIn(decision["title"], client.detail_text)
        self.assertIn(decision["why"], client.detail_text)
        self.assertIn("Choose Prepare merge preview", client.detail_text)

        # The host's project scope changes after a whitespace-only map edit.
        # Identical task and decisions scopes are not re-published in host v1.
        client.summary = SimpleNamespace(set_text=lambda _: None)
        client.load_steps = lambda: None
        client.clear_project_selection = lambda: self.fail("Only the project revision changed")
        client.on_message({"event": "state", "scope": "project", "data": {
            **client.project, "name": "Current project", "revision": "new-revision",
        }})
        self.assertIsNone(client.integration_decisions)
        self.assertNotIn(decision["title"], client.detail_text)
        self.assertNotIn(decision["why"], client.detail_text)
        self.assertNotIn("Waiting for you", client.detail_text)
        self.assertIn("Integration review", client.detail_text)
        self.assertIn("Choose Load changes, then Prepare merge preview.", client.detail_text)
        self.assertIn("do not confirm an old preview", client.detail_text)
        self.assertIsNone(client.merge_binding())
        self.assertEqual(client.host.calls, [])
        client.host.closed = True
        client.render_page()
        self.assertNotIn("Integration review", client.detail_text)

    def test_cold_merge_guidance_does_not_cover_active_or_unverified_forms(self):
        client = self.client
        task = {**self.proof_task(next_="resolve"), "receipt": True}
        decision = self.merge_decision(task, "Review again")
        client.decisions([decision])
        client.state(task)
        self.assertIn("Waiting for you", client.detail_text)
        for state in ({"receipt": False}, {"merged": True}, {"running": {"label": "Busy"}},
                      {"merge": {"attempt": 1, "files": []}}, {"revert": {}}, {"next": "inspect"}):
            with self.subTest(state=state):
                client.state({**task, **state})
                self.assertNotIn("Waiting for you", client.detail_text)
                self.assertNotIn("Integration review", client.detail_text)
        client.state(task)
        client.strict = False
        client.state(task)
        self.assertNotIn("Waiting for you", client.detail_text)
        client.strict = True
        client.decisions([])
        self.assertNotIn("Waiting for you", client.detail_text)
        self.assertIn("Integration review", client.detail_text)
        self.assertEqual(client.host.calls, [])

    def test_current_redlines_do_not_relabel_saved_tests_or_change_acceptance_binding(self):
        client = self.client
        task = self.proof_task(stamp="current-diff")
        task["tests"] = self.saved_report(self.one / "last-read-B.log")
        client.state(task)
        acceptance = client.acceptance_binding()
        self.assertIsNotNone(acceptance)
        stale = {"title": "Read-only review · Validate · Expired", "result": "stale",
                 "detail": "The reviewed snapshot no longer matches the worktree."}
        failed = {"title": "Required tests · Validate · Failed", "result": "failed",
                  "detail": "The host could not verify the saved report."}
        for row in (stale, failed):
            client.state({**task, "redlines": {"state": "ready", "rows": [row], "passed": 0, "total": 1}})
            detail = client.detail_text
            self.assertIn("Host checks · current status", detail)
            self.assertIn("failed or expired evidence", detail)
            self.assertIn("not an acceptance receipt", detail)
            self.assertIn(row["title"], detail)
            self.assertIn(row["detail"], detail)
            self.assertIn("Recorded tests · B (round 1, last read)", detail)
            self.assertIn("verify-local: Passed", detail)
            self.assertEqual(client.acceptance_binding(), acceptance)
            self.assertIsNone(client.merge_binding())
        self.assertEqual(client.host.calls, [])

    def test_cached_proof_cannot_open_unready_or_archived_acceptance(self):
        client = self.client
        task = self.proof_task(stamp="reviewed")
        task["acceptance"]["rows"] = [{
            "key": "1", "text": "Complete result", "status": "passed",
            "stages": [{"stage": "A", "role": "Prepare", "verdict": "passed", "reason": "Old record"}],
        }]
        client.state(task)
        before = client.acceptance_binding()
        self.assertIsNotNone(before)
        for evidence, checks in (
            ("checking", {"state": "checking"}),
            ("error", {"state": "error", "error": "Cannot verify the selected tree"}),
            ("waiting", {"state": "waiting"}),
            ("ready", {"state": "ready", "rows": []}),
            ("ready", {"state": "checking"}),
            (None, task["redlines"]),
        ):
            with self.subTest(evidence=evidence, checks=checks):
                acceptance = {**task["acceptance"], "evidenceState": evidence}
                client.state({**task, "acceptance": acceptance, "redlines": checks})
                self.assertEqual(client.task_binding(), before[0], "the diff stays available")
                self.assertIsNone(client.acceptance_binding(), "cached proof is not a ready readout")
        archived = {**task["acceptance"], "evidenceState": "archived"}
        client.state({**task, "acceptance": archived})
        self.assertIsNone(client.acceptance_binding())
        self.assertIn("archived final review", client.detail_text)
        self.assertNotIn("Host checks · current status", client.detail_text)
        client.state(task)
        self.assertEqual(client.acceptance_binding(), before)
        self.assertEqual(client.host.calls, [])

    def test_unknown_or_in_progress_host_checks_do_not_show_cached_success(self):
        client = self.client
        first = self.proof_task()
        before = {"state": "ready", "rows": [{"title": "Previous task scope passed", "result": "passed"}]}
        client.state({**first, "redlines": before})
        self.assertIn("Previous task scope passed", client.detail_text)
        client.selected_id = "second"
        second = self.proof_task(second=True)
        for redlines, label in (
            ({"state": "checking"}, "checking current evidence"),
            ({"state": "waiting"}, "waiting for the active step"),
            ({"state": "error", "error": "Cannot read the frozen worktree."}, "Cannot read the frozen worktree."),
            ({"state": "ready", "rows": []}, "no results available"),
            (None, None),
        ):
            client.state({**second, "redlines": redlines})
            if label:
                self.assertIn(label, client.detail_text)
            self.assertNotIn("Previous task scope passed", client.detail_text)
            self.assertNotIn("all checks passed", client.detail_text.lower())
            self.assertIsNone(client.acceptance_binding())
        self.assertEqual(client.host.calls, [])


if __name__ == "__main__":
    unittest.main()
