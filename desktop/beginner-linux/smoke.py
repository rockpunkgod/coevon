#!/usr/bin/env python3
"""Linux feature-map smoke. Test fixtures only; never start an executor."""
import argparse
import copy
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace
import unittest
from unittest.mock import patch

# The callback subprocess uses isolated Python; import only this script's
# sibling sources, not the caller's working directory or PYTHONPATH.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from feature_map import (
    Guide, Project, TrialReviewRequest, change_report_checks, read_source, task_acceptance_lines,
    task_diff_identity, task_diff_preview,
)


FIRST_MAP_CALLBACKS_OK = "GTK first-map callback fixture passed."

PROJECTION = {
    "revision": "synthetic-r1",
    "groups": [
        {
            "id": "file:checkout", "name": "Checkout", "ids": ["checkout"],
            "files": ["src/checkout.py", "src/shared.py"], "tests": [], "shared": [1],
            "routes": [], "topic": "checkout", "affected": [],
        },
        {
            "id": "file:orders", "name": "Orders", "ids": ["orders"],
            "files": ["src/orders.py", "src/shared.py"], "tests": [], "shared": [0],
            "routes": [{"kind": "api", "path": "/api/orders", "method": "POST", "file": "src/orders.py", "line": 2}],
            "topic": "order", "affected": [0],
        },
        {
            "id": "file:help", "name": "Help", "ids": [], "files": [], "tests": [],
            "readOnlyFile": "src/help.py", "shared": [], "routes": [], "topic": "", "affected": [],
        },
    ],
    "links": [{"from": 0, "to": 1, "kind": "http", "label": "POST /api/orders",
               "file": "src/checkout.py", "line": 1, "targetFile": "src/orders.py", "targetLine": 2}],
    "coverage": {"parsed": 3, "skipped": 0, "unmatched": 0, "limited": False},
}


def evidence_only_group():
    # main reports untracked linked source as evidence without map eligibility.
    return {**PROJECTION["groups"][2], "id": "file:referral", "name": "Untracked referral",
            "readOnlyFile": "src/referral.py", "evidenceOnly": True}


def require(condition, message):
    if not condition:
        raise AssertionError(message)


class ModelTest(unittest.TestCase):
    def guide(self, raw=None):
        return Guide(raw or PROJECTION, Project(Path("/map"), Path("/repo"), "synthetic-r1"))

    def test_defaults_and_shared(self):
        g = self.guide()
        self.assertEqual(g.scope(set()).files, ())
        scope = g.scope({1})
        self.assertEqual(scope.ids, ("file:orders",))
        self.assertEqual(scope.files, ("src/orders.py",))
        self.assertEqual(scope.shared, ("src/shared.py",))
        self.assertEqual(scope.affected, (0,))
        self.assertEqual(scope.locked_by, (0,))
        self.assertFalse(scope.empty_group)
        self.assertEqual(g.scope({0, 1}).files, ("src/checkout.py", "src/orders.py", "src/shared.py"))

    def test_shared_only_or_bad_selection(self):
        raw = copy.deepcopy(PROJECTION)
        raw["groups"][1]["files"] = ["src/shared.py"]
        self.assertTrue(self.guide(raw).scope({1}).empty_group)
        for bad in ({2}, {-1}, {True}, {4}):
            with self.assertRaises(ValueError):
                self.guide().scope(bad)

    def test_stale_and_malformed(self):
        raw = copy.deepcopy(PROJECTION)
        raw["revision"] = "synthetic-r2"
        with self.assertRaisesRegex(ValueError, "map changed"):
            self.guide(raw)
        raw = copy.deepcopy(PROJECTION)
        raw["links"][0]["to"] = 3
        with self.assertRaisesRegex(ValueError, "index"):
            self.guide(raw)

    def test_links_keep_locations_searchable(self):
        guide = self.guide()
        self.assertEqual(list(guide.ordered("/api/orders")), [1])
        self.assertEqual(list(guide.ordered("")), [0, 1, 2])
        self.assertEqual(guide.evidence(1)[1][1][1].label, "src/orders.py:2")
        self.assertEqual(guide.evidence(2)[0][1][0].file, "src/help.py")

    def test_main_evidence_only_and_limited_impact_flags(self):
        raw = copy.deepcopy(PROJECTION)
        raw["groups"].append(evidence_only_group())
        raw["groups"][1].update(affectedLimited=True, affected=[])
        guide = self.guide(raw)
        self.assertTrue(guide.groups[2].pinnable)  # An older tracked read-only result still works.
        self.assertFalse(guide.groups[2].grantable)
        self.assertFalse(guide.groups[3].pinnable)
        self.assertFalse(guide.groups[3].grantable)
        self.assertEqual(guide.evidence(3)[0][0], "Evidence only · cannot add to map")
        self.assertEqual(guide.evidence(3)[0][1][0].file, "src/referral.py")
        with self.assertRaisesRegex(ValueError, "view-only"):
            guide.scope({3})
        self.assertFalse(guide.scope(set()).affected_limited)
        self.assertFalse(guide.scope({0}).affected_limited)
        limited = guide.scope({1})
        self.assertTrue(limited.affected_limited)
        self.assertEqual(limited.affected, ())
        self.assertEqual(limited.files, ("src/orders.py",))
        self.assertEqual(limited.shared, ("src/shared.py",))
        ordinary = self.guide().scope({1})
        self.assertFalse(ordinary.affected_limited)
        self.assertEqual(limited.files, ordinary.files)
        self.assertEqual(limited.ids, ordinary.ids)
        for key in ("evidenceOnly", "affectedLimited"):
            for bad in (None, "false", 0, {}):
                broken = copy.deepcopy(raw)
                broken["groups"][1][key] = bad
                with self.assertRaisesRegex(ValueError, key):
                    self.guide(broken)
        raw["groups"][1]["evidenceOnly"] = True
        with self.assertRaisesRegex(ValueError, "feature identity or file scope"):
            self.guide(raw)

    def test_local_explanation_uses_bounded_projection_evidence(self):
        guide = self.guide()
        draft = guide.explanation_draft(1)
        for bit in ("Orders", "POST /api/orders", "src/orders.py:2", "src/checkout.py:1", "Do not edit files."):
            self.assertIn(bit, draft)
        self.assertIn("src/help.py", guide.explanation_draft(2))
        self.assertFalse(guide.groups[2].grantable)
        self.assertEqual(guide.scope(set()).files, ())

        raw = copy.deepcopy(PROJECTION)
        group = raw["groups"][1]
        group["name"] = "Long\n\u001b" + "a" * 500
        route = group["routes"][0]
        group["routes"] = [{**route, "path": "/a/" + "b" * 500} for _ in range(14)]
        bounded = self.guide(raw).explanation_draft(1)
        self.assertEqual(bounded.count("\n- "), 12)
        self.assertLess(len(bounded), 5400)
        self.assertIn("More locations are available", bounded)
        self.assertNotIn("\x1b", bounded)

    def test_trial_review_checks_exact_project_group_and_file_scope(self):
        trial = TrialReviewRequest(Project(Path("/map"), Path("/repo"), "r1"),
                                   ("checkout", "orders"), ("src/checkout.py", "src/orders.py"))
        review = {
            "trial": True, "mapRevision": "r1", "revision": "review-r1",
            "trialGroups": ["orders", "checkout"],
            "roles": [{"files": ["src/orders.py", "src/checkout.py"]}, {"files": ["src/orders.py"]}],
        }
        self.assertEqual(trial.matching_revision(review), "review-r1")
        cases = (
            {"trial": False}, {"mapRevision": "r2"}, {"revision": ""}, {"revision": "   "},
            {"trialGroups": ["orders", "checkout", "checkout"]}, {"trialGroups": ["orders"]},
            {"roles": [{"files": ["src/orders.py", "src/other.py"]}]},
            {"roles": [{"files": ["src/orders.py"]}]},
            {"roles": [{"files": ["src/orders.py", "src/checkout.py", "src/extra.py"]}]},
            {"roles": [{"files": "src/orders.py"}]}, {"roles": ["malformed"]},
        )
        for changes in cases:
            with self.subTest(changes=changes):
                self.assertIsNone(trial.matching_revision({**review, **changes}))

    def test_current_report_does_not_use_cached_test_status(self):
        task = {"running": None, "tests": {"A": [{"name": "old-result", "status": "Passed"}]}}
        rows = [{"test": "checkout", "result": "failed"}, {"title": "Internal map", "result": "passed"}]
        for state in ("waiting", "checking", "error"):
            with self.subTest(state=state):
                task["redlines"] = {"state": state, "rows": rows}
                report = "\n".join(change_report_checks(task))
                self.assertIn("No verified project-test result", report)
                self.assertNotIn("checkout", report)
                self.assertNotIn("old-result", report)
        task["redlines"] = {"state": "ready", "scope": "clean", "rows": rows}
        for result in ("failed", "stale", "unverified", "passed"):
            rows[0]["result"] = result
            report = "\n".join(change_report_checks(task))
            self.assertIn(f"Project test · checkout: {result}", report)
            self.assertNotIn("old-result", report)
            self.assertNotIn("Project test · Internal map", report)
            self.assertEqual("No verified project-test result" in report, result in ("stale", "unverified"))
        task["running"] = {}
        self.assertIn("No verified project-test result", "\n".join(change_report_checks(task)))
        task["running"] = None
        rows.pop(0)
        self.assertIn("No verified project-test result", "\n".join(change_report_checks(task)))

    def test_same_test_name_keeps_its_host_stage_title(self):
        report = "\n".join(change_report_checks({
            "tests": {"cached": [{"name": "old-command", "status": "Passed"}]},
            "redlines": {"state": "ready", "rows": [
                {"test": "checkout", "title": "Required test · Build · checkout", "result": "passed"},
                {"test": "checkout", "title": "Required test · Review · checkout", "result": "failed",
                 "detail": "Current fixture did not pass."},
            ]},
        }))
        self.assertIn("Project test · Required test · Build · checkout: passed", report)
        self.assertIn("Project test · Required test · Review · checkout: failed", report)
        self.assertEqual(report.count("Current fixture did not pass."), 1)
        self.assertNotIn("old-command", report)

    def test_acceptance_items_keep_host_status_and_failure_reason_separate(self):
        rows = [
            {"key": "1", "text": "Only show one receipt", "status": "open",
             "stages": [{"verdict": "passed", "reason": "STALE_PASSED_REASON"}]},
            {"key": "2", "text": "Keep the order ID", "status": "passed"},
            {"key": "3", "text": "Write refund evidence", "status": "failed",
             "stages": [{"role": "Review", "verdict": "failed", "reason": "Refund step was absent."}]},
            {"key": "4", "text": "Alternative scope", "status": "waived"},
            {"key": "5", "text": "Archived UI", "status": "needs_reason"},
            {"key": "6", "text": "Unknown status", "status": False},
        ]
        task = {"running": None, "redlines": {"state": "ready", "scope": "violated", "rows": [
                    {"title": "Role scope", "result": "failed"}]},
                "acceptance": {"applies": True, "evidenceState": "ready", "rows": rows,
                               "proof": {"revision": "HIDDEN_PROOF"}}}
        summary = "\n".join(task_acceptance_lines(task))
        self.assertIn("last host check (not a sign-off)", summary)
        for line in ("Only show one receipt — Open · no current verdict", "Keep the order ID — Passed",
                     "Write refund evidence — Failed", "Recorded failure reason (may be from an earlier review) · Review: Refund step was absent.",
                     "Alternative scope — Waived · not a pass", "Archived UI — Sign-off reason required",
                     "Unknown status — Not verified"):
            self.assertIn(line, summary)
        self.assertNotIn("STALE_PASSED_REASON", summary)
        self.assertNotIn("HIDDEN_PROOF", summary)
        for change in ({"running": {}}, {"redlines": {"state": "checking"}},
                       {"redlines": {"state": "waiting"}}, {"redlines": {"state": "error"}}, {"redlines": None}):
            with self.subTest(change=change):
                pending = "\n".join(task_acceptance_lines({**task, **change}))
                self.assertIn("Only show one receipt — Not verified", pending)
                self.assertNotIn("— Passed", pending)
                self.assertNotIn("Refund step was absent.", pending)
        del task["running"]
        self.assertIn("Keep the order ID — Not verified", "\n".join(task_acceptance_lines(task)))
        self.assertEqual(task_acceptance_lines({}), [])
        self.assertIn("No itemized acceptance criteria", "\n".join(task_acceptance_lines(
            {"acceptance": {"applies": False, "rows": []}})))

    def test_archived_report_labels_scope_without_changing_verdicts(self):
        checks = {"state": "ready", "scope": "violated", "rows": [
            {"test": "checkout", "title": "Checkout", "result": "passed"},
        ]}
        acceptance = {"applies": True, "evidenceState": "ready",
                      "rows": [{"key": "1", "text": "Keep the receipt", "status": "passed"}]}
        task = {"running": None, "redlines": checks, "acceptance": acceptance}
        current_items = task_acceptance_lines(task)
        self.assertEqual(change_report_checks(task)[0], "Current scope: violated")
        archived = {**task, "acceptance": {**acceptance, "evidenceState": "archived"}}
        archived_items = task_acceptance_lines(archived)
        self.assertEqual(change_report_checks(archived)[0],
                         "Archived scope: violated (not a current worktree check)")
        self.assertEqual(change_report_checks(archived)[1:], change_report_checks(task)[1:])
        self.assertEqual(archived_items[0], "Acceptance criteria · archived host check (not a sign-off)")
        self.assertNotIn("Read the change report again", "\n".join(archived_items))
        self.assertEqual(archived_items[2:], current_items[2:])
        unavailable = {**archived, "redlines": {**checks, "state": "checking"}}
        self.assertEqual(change_report_checks(unavailable),
                         ["Archived host checks: checking. No verified project-test result."])
        self.assertEqual(task_acceptance_lines(unavailable)[0],
                         "Acceptance criteria · archived host results unavailable")
        self.assertIn("1. Keep the receipt — Not verified", task_acceptance_lines(unavailable))

    def test_acceptance_labels_only_render_verdicts_with_host_evidence(self):
        rows = [{"key": "1", "text": "Keep the receipt", "status": "passed"},
                {"key": "2", "text": "Retry", "status": "failed",
                 "stages": [{"role": "Review", "verdict": "failed", "reason": "Recorded failure"}]}]
        facts = [{"title": "Workspace integrity", "result": "passed"}]

        def show(evidence, checks):
            return task_acceptance_lines({"running": None, "redlines": {"state": "ready", "rows": checks},
                                          "acceptance": {"applies": True, "rows": rows, **evidence}})

        for state in ("ready", "archived"):
            evidence = {"evidenceState": state}
            shown = show(evidence, facts)
            self.assertIn("1. Keep the receipt — Passed", shown)
            self.assertEqual("archived" in shown[0], state == "archived")
            for bad in ([], [None], [{"title": "Workspace integrity"}], facts + [{"title": " ", "result": "passed"}]):
                with self.subTest(state=state, checks=bad):
                    quiet = show(evidence, bad)
                    self.assertEqual(quiet[0], "Acceptance criteria · archived host results unavailable" if state == "archived"
                                     else "Acceptance criteria · awaiting verified host results")
                    self.assertIn("1. Keep the receipt — Not verified", quiet)
                    self.assertNotIn("Recorded failure", "\n".join(quiet))
        for evidence in ({}, {"evidenceState": "checking"}, {"evidenceState": "waiting"}, {"evidenceState": "error"}):
            with self.subTest(evidence=evidence):
                self.assertIn("1. Keep the receipt — Not verified", show(evidence, facts))

    def test_worktree_diff_is_bound_to_idle_task_and_uses_host_projection(self):
        task = {"id": "test-report", "attempt": 2, "path": "/fixture/worktree", "base": "old-base",
                "running": None, "changes": {"files": ["src/orders.py"], "diff": "+fixture", "truncated": True}}
        self.assertEqual(task_diff_identity(task), ("test-report", 2, "/fixture/worktree", "old-base"))
        self.assertIn("Worktree diff preview · truncated", task_diff_preview(task))
        self.assertIn("+fixture", task_diff_preview(task))
        escaped = task_diff_preview({**task, "changes": {**task["changes"], "diff": "prefix\0suffix"}})
        self.assertTrue(escaped.endswith("prefix␀suffix"))
        for change in ({"attempt": True}, {"path": ""}, {"running": {}}, {"base": None}):
            self.assertIsNone(task_diff_identity({**task, **change}))
        old_task = dict(task)
        del old_task["running"]
        self.assertIsNone(task_diff_identity(old_task))
        for change in ({"files": None}, {"diff": {}}, {"truncated": "true"}):
            self.assertIsNone(task_diff_preview({**task, "changes": {**task["changes"], **change}}))

    def test_source_read_only_bounded(self):
        with tempfile.TemporaryDirectory(prefix="coevon-model-") as directory:
            parent = Path(directory)
            root = parent / "repo"
            root.mkdir()
            (root / "small.py").write_bytes(b"def f(): pass\n")
            self.assertEqual(read_source(root, "small.py"), "def f(): pass\n")
            (root / "max.py").write_bytes(b"x" * 1_048_577)
            (root / "link.py").symlink_to(root / "small.py")
            for path in ("/small.py", "../small.py", ".git/config", ".GIT/config", "max.py", "link.py"):
                with self.subTest(path=path), self.assertRaises((OSError, ValueError)):
                    read_source(root, path)


FAKE_CLI = '''import json
from pathlib import Path
import sys

root = Path(__file__).parent
with (root / "cli-calls").open("a", encoding="utf-8") as fp:
    fp.write(json.dumps(sys.argv[1:]) + "\\n")
assert sys.argv[1:] == ["--repo", str(root / "fixture repo"), "--map", str(root / "fixture map.json"), "guide"]
print((root / "projection.json").read_text())
'''
FAKE_HOST = '''import json
from pathlib import Path
import sys

root = Path(__file__).parent

def send(**values):
    print(json.dumps(values), flush=True)

def state(scope, data):
    send(event="state", scope=scope, data=data)

send(event="ready", protocol=1)
state("extensions", {"strict": True})
state("todos", {"preparing": False})
state("review", None)
revision = "synthetic-r1"
trials = 0
diff_reads = 0
exports = 0
report_attempt = 1
opened = None
binding = {"map": str(root / "fixture map.json"), "repo": str(root / "fixture repo")}

def cards():
    state("tasks", {"cards": [{"id": "test-report", "title": "Fixture report", "attempt": report_attempt},
                              {"id": "other-report", "title": "Fixture report", "attempt": 1}]})

def task(key, changes=None):
    if key == "other-report":
        return {
            "id": key, "attempt": 1, "path": "/fixture/other worktree", "base": "other-base",
            "running": {"id": "fixture-run"}, "redlines": {"state": "waiting"},
            "acceptance": {"applies": True, "evidenceState": "waiting", "rows": [
                {"key": "1", "text": "Review the other checkout", "status": "passed"},
            ]},
        }
    assert key == "test-report"
    return {
        "id": key, "attempt": report_attempt, "path": "/fixture/orders worktree", "base": "orders-base",
        "running": None, "trialGoal": "Fixture only", "changes": changes,
        "stages": [{"role": "Review", "acceptance": [
            {"key": "1", "text": "Only show one receipt", "verdict": "passed", "reason": "old-stage-reason"},
        ]}],
        "acceptance": {"applies": True, "evidenceState": "ready", "proof": {"revision": "hidden-proof-fixture"}, "rows": [
            {"key": "1", "text": "Only show one receipt", "status": "open",
             "stages": [{"role": "Review", "verdict": "passed", "reason": "old-stage-reason"}]},
            {"key": "2", "text": "Keep the order ID", "status": "failed",
             "stages": [{"role": "Review", "verdict": "failed", "reason": "Order ID was missing."}]},
            {"key": "3", "text": "Exclude cancelled orders", "status": "waived"},
        ]},
        "tests": {"stage": [{"name": "old-result", "status": "Passed"}]},
        "redlines": {"state": "ready", "scope": "violated", "rows": [
            {"test": None, "title": "Role scope", "result": "failed", "outside": ["src/example.py"]},
            {"test": "checkout", "title": "Required test · Build · checkout", "result": "passed"},
            {"test": "checkout", "title": "Required test · Review · checkout", "result": "failed",
             "detail": "Current fixture did not pass."},
        ]},
    }

diff = {"files": ["src/orders.py"], "diff": "+fixture-only diff content", "truncated": True}
for line in sys.stdin:
    req = json.loads(line)
    with (root / "host-calls").open("a", encoding="utf-8") as fp:
        fp.write(json.dumps(req) + "\\n")
    method, params = req["method"], req["params"]
    if method == "openProject":
        assert params == binding
        state("project", {**binding, "revision": revision, "mapState": {"empty": False}})
        cards()
    elif method == "prepareTrial":
        assert params == {"map": str(root / "fixture map.json"), "repo": str(root / "fixture repo"),
                          "revision": "synthetic-r1", "groups": ["file:orders"], "files": ["src/orders.py"],
                          "note": "Show one confirmation"}
        trials += 1
        state("todos", {"preparing": True})
        send(id=req["id"], result=None)
        if trials == 2:
            # Model a response for the same groups and revision but different files.
            state("todos", {"preparing": False})
            state("review", {"mapRevision": "synthetic-r1", "revision": "review-foreign", "trial": True,
                             "trialGroups": ["file:orders"],
                             "roles": [{"id": "implement", "files": ["src/other.py"]}]})
            continue
        if trials == 3:
            # A watched map edit drops unfinished preparation without opening
            # a review or reporting an error.
            revision = "synthetic-r2"
            state("project", {**binding, "revision": revision, "mapState": {"empty": False}})
            state("todos", {"preparing": False})
            send(event="message", tone="accent", text="Map changed on disk")
            continue
        assert trials == 1
        # The actual Rust host publishes todos before review on completion.
        state("todos", {"preparing": False})
        state("review", {"mapRevision": "synthetic-r1", "revision": "review-r1", "trial": True,
                         "trialGroups": ["file:orders"], "roles": [{"id": "implement", "files": ["src/orders.py"]}],
                         "entries": [{"note": "Show one confirmation"}],
                         "problems": ["Synthetic host: provider execution is unavailable"]})
        continue
    elif method == "closeReview":
        assert params == {}
        state("review", None)
    elif method == "openTask":
        requested = params.get("id")
        assert requested in ("test-report", "other-report")
        if requested == opened == "other-report":
            send(event="message", tone="danger", text="Fixture report could not be reopened.")
            send(id=req["id"], result=None)
            continue
        opened = requested
        if trials == 2:
            # This later host state, not a close command, releases the foreign review.
            state("review", None)
        state("task", task(opened))
    elif method == "exportTaskDiff":
        assert opened == "test-report" and params == {"seen": {"task": opened, "attempt": report_attempt}}
        exports += 1
        if exports == 2:
            send(id=req["id"], error="Fixture export failed.")
        elif exports == 3:
            send(id=req["id"], result={"file": 12})
        elif exports == 4:
            report_attempt += 1
            cards()
            state("task", task(opened))
            send(id=req["id"], result={"file": "/fixture/outdated-round.diff"})
        else:
            assert exports in (1, 5)
            name = "saved fixture.diff" if exports == 1 else "outdated-selection.diff"
            send(id=req["id"], result={"file": "/fixture/" + name})
        continue
    elif method == "taskDiff":
        assert params == {} and opened == "test-report"
        diff_reads += 1
        if diff_reads == 1:
            state("task", task(opened, diff))
        elif diff_reads == 2:
            # A synchronous successful re-read can publish no new task state.
            pass
        elif diff_reads == 3:
            # The preceding state can still contain an old preview on failure.
            state("task", {**task(opened, diff), "stamp": None})
            send(id=req["id"], error="Fixture worktree changed while reading.")
            continue
        elif diff_reads == 4:
            report_attempt = 2
            cards()
            state("task", task(opened, {**diff, "diff": "+different attempt should stay hidden"}))
        else:
            assert diff_reads == 5
            state("task", task(opened, {**diff, "diff": "+obsolete selection should stay hidden"}))
    else:
        raise AssertionError(f"Unexpected request: {method}")
    send(id=req["id"], result=None)
'''


def fixture_app(root):
    from coevon_desktop import Desktop, GLib, Gtk

    require(Gtk.init_check(None)[0], "Run GTK smoke with an isolated X11 or Wayland display")
    repo = root / "fixture repo"
    repo.mkdir()
    (repo / "src").mkdir()
    (repo / "src/orders.py").write_text("# fixture\nx = 1\n", encoding="utf-8")
    m = root / "fixture map.json"
    m.write_text("{}\n", encoding="utf-8")
    # Duplicate display names are valid; only the stable IDs distinguish grants.
    widget_projection = copy.deepcopy(PROJECTION)
    widget_projection["groups"].append(dict(widget_projection["groups"][0], id="file:checkout-other",
                                            ids=["checkout-other"], files=["src/other.py"], shared=[]))
    widget_projection["groups"].append(evidence_only_group())
    widget_projection["groups"][1]["affectedLimited"] = True
    widget_projection["coverage"]["parsed"] += 2
    (root / "projection.json").write_text(json.dumps(widget_projection), encoding="utf-8")
    for name, program in (("fake-cli", FAKE_CLI), ("fake-host", FAKE_HOST)):
        path = root / name
        path.write_text("#!/usr/bin/python3\n" + program, encoding="utf-8")
        path.chmod(0o700)
    app = Desktop(SimpleNamespace(cli=root / "fake-cli", host=root / "fake-host", map=m, repo=repo))
    app.register()
    app.activate()
    w = app.window
    context = GLib.MainContext.default()

    def wait_for(condition, description):
        deadline = time.monotonic() + 8
        while time.monotonic() < deadline:
            while context.pending():
                context.iteration(False)
            if condition():
                return
            time.sleep(.015)
        raise AssertionError(f"Timed out: {description}. GTK status: {w.notice.get_text()}")

    def text(view):
        buf = view.get_buffer()
        return buf.get_text(buf.get_start_iter(), buf.get_end_iter(), True)

    def descendants(widget):
        yield widget
        if isinstance(widget, Gtk.Container):
            for child in widget.get_children():
                yield from descendants(child)

    try:
        wait_for(lambda: w.guide is not None, "host-bound guide")
        require(w.get_visible() and w.get_title().endswith("5 features"), "No mapped GTK feature map")
        require(not w.chosen and not w.try_button.get_sensitive(), "A file was pre-granted")
        require(not w.toggles[2].get_sensitive(), "Read-only discovery was grantable")
        # Exercise duplicate names, then the two owners of a shared file. Looking at
        # a row in the native inspector must not relock it or contact the host.
        from gi.repository import Gdk
        w.toggles[0].set_active(True)
        w.toggles[1].set_active(True)
        w.toggles[3].set_active(True)
        w.goal.get_buffer().set_text("Keep this typed goal")
        sequence = w.sequence
        tree = w.scope_features
        lock = w.lock_scope_feature_button
        require(isinstance(tree, Gtk.TreeView) and tree.get_can_focus()
                and tree.get_accessible().get_name() == "Selected features for this trial",
                "The scope inspector was not a keyboard-focusable, named native tree")
        # Two mounted pages; the other same-name Checkout is on a later page.
        with patch.object(w, "PAGE_SIZE", 1):
            w.render_cards()
            w.more.clicked()
            mounted = dict(w.toggles)
            require(w.shown == 2 and set(mounted) == {0, 1}, "Expected two pages before the duplicate card")
            rows = {item[2]: (item[1], item.path) for item in tree.get_model()}
            require(set(rows) == {"file:orders", "file:checkout", "file:checkout-other"}
                    and rows["file:checkout"][0] == "Checkout · file:checkout"
                    and rows["file:checkout-other"][0] == "Checkout · file:checkout-other",
                    "The inspector conflated the two Checkout grants")
            tree.set_cursor(rows["file:checkout-other"][1])
            require(lock.get_sensitive() and w.chosen == {0, 1, 3}, "Inspecting a grant changed the selection")
            lock.clicked()
            require(w.chosen == {0, 1} and w.shown == 2 and w.toggles == mounted
                    and w.toggles[0].get_active() and w.goal_text() == "Keep this typed goal"
                    and w.search.get_text() == "" and w.sequence == sequence,
                    "Relocking the paged-out grant lost its namesake or discarded loaded pages")
        both = w.scope()
        require(both.ids == ("file:checkout", "file:orders") and "src/shared.py" in both.files,
                "Selecting both owners did not allow their shared file")
        after_relock = {item[2]: item.path for item in tree.get_model()}
        tree.set_cursor(after_relock["file:checkout"])
        query = "No matching feature in this fixture"
        w.search.set_text(query)
        wait_for(lambda: not w.toggles and w.scope_features.get_mapped(), "Hide cards, retain the scope inspector")
        rows = {item[2]: item.path for item in tree.get_model()}
        require(set(rows) == {"file:checkout", "file:orders"}, "Filtered grants lost their inspector identities")
        model, selected = tree.get_selection().get_selected()
        require(selected is not None and model[selected][2] == "file:checkout",
                "Filtering the cards lost the inspector's selected stable ID")
        require(lock.get_sensitive() and w.chosen == {0, 1} and w.scope() == both and w.sequence == sequence,
                "Selecting an inspector row changed permissions or sent a request")
        # Exercise GTK's standard Space -> activate-focus binding. This is a
        # real focused widget action, not a direct call to the product handler.
        lock.grab_focus()
        require(w.get_focus() == lock and Gtk.bindings_activate(w, Gdk.KEY_space, Gdk.ModifierType(0)),
                "The focused native relock control did not accept GTK's Space binding")
        wait_for(lambda: w.chosen == {1}, "Relock exactly the hidden Checkout feature using the keyboard")
        require(tuple(item[2] for item in tree.get_model()) == ("file:orders",)
                and w.search.get_text() == query and not w.toggles and w.goal_text() == "Keep this typed goal"
                and w.scope().files == ("src/orders.py",) and w.scope().shared == ("src/shared.py",)
                and w.scope().affected == (0,) and w.sequence == sequence and w.try_button.get_sensitive(),
                "Relocking lost the draft, changed the search, or left the shared file authorized")
        w.search.set_text("")
        wait_for(lambda: set(w.toggles) == {0, 1, 2, 3, 4}, "Restore the filtered cards")
        require(not w.toggles[0].get_active() and w.toggles[1].get_active(),
                "The restored cards disagree with the inspector")
        w.toggles[1].set_active(False)
        w.toggles[0].set_active(True)
        require("Impact list is incomplete." not in w.scope_label.get_text(),
                "A known-complete selection inherited another group's impact warning")
        w.goal.get_buffer().set_text("Unsent trial goal")
        before_draft = (w.chosen.copy(), w.scope(), w.goal_text(), w.sequence)
        controls = [b for b in descendants(w.flow) if isinstance(b, Gtk.Button)
                    and b.get_accessible().get_name() == "Orders · Explanation draft"]
        require(len(controls) == 1 and not w.toggles[1].get_active(), "No draft control on the locked card")
        copied = []
        expected_draft = w.guide.explanation_draft(1)
        for response in (Gtk.ResponseType.CLOSE, Gtk.ResponseType.APPLY):
            shown = []

            def inspect_draft():
                dialogs = [d for d in Gtk.Window.list_toplevels() if isinstance(d, Gtk.Dialog)
                           and d.get_transient_for() == w and d.get_visible()]
                if not dialogs:
                    return GLib.SOURCE_CONTINUE
                d = dialogs[0]
                views = [child for child in descendants(d) if isinstance(child, Gtk.TextView)]
                close = d.get_widget_for_response(Gtk.ResponseType.CLOSE)
                copy_button = d.get_widget_for_response(Gtk.ResponseType.APPLY)
                shown.append(len(dialogs) == 1 and d.get_title() == "Explanation draft"
                             and len(views) == 1 and not views[0].get_editable()
                             and text(views[0]) == expected_draft and close is not None
                             and d.get_default_widget() == close and copy_button is not None
                             and copy_button.get_label() == "Copy draft")
                if shown[-1]:
                    (copy_button if response == Gtk.ResponseType.APPLY else close).clicked()
                else:
                    d.response(Gtk.ResponseType.CANCEL)
                return GLib.SOURCE_REMOVE

            source_id = GLib.idle_add(inspect_draft)
            try:
                # Exercise the real dialog without touching a caller's clipboard.
                with patch("coevon_desktop.copy_text", copied.append):
                    controls[0].clicked()
            finally:
                if not shown:
                    GLib.source_remove(source_id)
            require(shown == [True], "The local draft content or default Close was wrong")
            require(copied == ([expected_draft] if response == Gtk.ResponseType.APPLY else []),
                    "The draft was copied without an explicit Copy")
            require((w.chosen, w.scope(), w.goal_text(), w.sequence) == before_draft
                    and not w.toggles[1].get_active(), "Opening a draft changed permissions, goal or RPC log")
        w.toggles[0].set_active(False)
        w.goal.get_buffer().set_text("")
        w.toggles[1].set_active(True)
        require(not w.toggles[0].get_active() and w.chosen == {1}, "A caller was automatically granted")
        plan = w.scope_label.get_text()
        require("src/orders.py" in plan and "Shared files stay locked:\nsrc/shared.py" in plan
                and "Possible impact · not granted:\nCheckout" in plan, "Wrong permit/impact presentation")
        require("Impact list is incomplete." in plan, "Main's bounded impact list looked exhaustive")
        require(not w.try_button.get_sensitive(), "Trial was allowed without a user goal")
        w.goal.get_buffer().set_text("Show one confirmation")

        checked = []
        def inspect_evidence():
            dialogs = [d for d in Gtk.Window.list_toplevels() if isinstance(d, Gtk.Dialog) and d.get_visible()]
            if not dialogs:
                return GLib.SOURCE_CONTINUE
            d = dialogs[-1]
            labels = [a.get_label() for a in descendants(d) if isinstance(a, Gtk.Button)]
            checked.append("src/orders.py:2" in labels and "src/checkout.py:1" in labels)
            d.response(Gtk.ResponseType.CLOSE)
            return GLib.SOURCE_REMOVE

        GLib.idle_add(inspect_evidence)
        w.details(w.guide, 1)
        require(checked == [True] and w.chosen == {1}, "Native details lost source links or changed a grant")
        no_changes = (w.chosen.copy(), w.scope(), w.goal_text(), w.sequence)
        for index, file, can_pin in ((2, "src/help.py", True), (4, "src/referral.py", False)):
            inspected = []

            def inspect_pin():
                visible = [d for d in Gtk.Window.list_toplevels() if isinstance(d, Gtk.Dialog)
                           and d.get_transient_for() == w and d.get_visible()]
                if not visible:
                    return GLib.SOURCE_CONTINUE
                d = visible[0]
                labels = [child.get_label() for child in descendants(d) if isinstance(child, Gtk.Button)]
                pin = d.get_widget_for_response(Gtk.ResponseType.APPLY)
                inspected.append(len(visible) == 1 and file in labels
                                 and ((pin is not None and pin.get_label() == "Add to map…") if can_pin
                                      else pin is None))
                d.response(Gtk.ResponseType.CLOSE)
                return GLib.SOURCE_REMOVE

            source_id = GLib.idle_add(inspect_pin)
            try:
                w.details(w.guide, index)
            finally:
                if not inspected:
                    GLib.source_remove(source_id)
            require(inspected == [True] and not w.toggles[index].get_sensitive(),
                    "Native details advertised pinning an evidence-only file, or hid an ordinary mapped discovery")
        # A stale/programmatic activation may not bypass a missing dialog action.
        with patch("coevon_desktop.Gtk.Dialog", side_effect=AssertionError("Unexpected evidence-only pin dialog")):
            w.add_feature(w.guide, 4)
        require((w.chosen, w.scope(), w.goal_text(), w.sequence) == no_changes,
                "Inspecting an evidence-only file altered allowed files, draft or Host calls")
        require(w.try_button.get_sensitive(), "Exact valid trial scope was not available")
        w.try_button.clicked()
        wait_for(lambda: w.trial_review is not None, "async trial review after preparing=false")
        require("src/orders.py" in text(w.review_text) and "src/shared.py" not in text(w.review_text),
                "The review did not use host-confirmed file scope")
        require("provider execution is unavailable" in text(w.review_text), "Host blocker is not visible")
        w.close_review.clicked()
        wait_for(lambda: w.trial_review is None and w.operation is None, "discarded own review")

        w.tasks.set_active_id("test-report")
        require(not w.read_diff.get_sensitive() and not w.export_diff.get_sensitive(),
                "A selected but unopened report could read/export a diff")
        w.export_task_diff()  # Direct invocation while disabled must send nothing.
        w.open_task.clicked()
        wait_for(lambda: "Outside scope: src/example.py" in text(w.report), "read-only change report")
        summary = text(w.report)
        require("Project test · Required test · Build · checkout: passed" in summary
                and "Project test · Required test · Review · checkout: failed" in summary
                and summary.count("Current fixture did not pass.") == 1 and "old-result" not in summary,
                "The report lost a stage title, current result or evidence boundary")
        require("Only show one receipt — Open · no current verdict" in summary
                and "Keep the order ID — Failed" in summary
                and "Recorded failure reason (may be from an earlier review) · Review: Order ID was missing." in summary
                and "Exclude cancelled orders — Waived · not a pass" in summary
                and "old-stage-reason" not in summary and "hidden-proof-fixture" not in summary,
                "The report lost the business criteria or exposed hidden/stale detail")
        require(w.read_diff.get_sensitive() and "fixture-only diff content" not in summary,
                "Read diff was disabled after opening the same idle task, or leaked automatically")
        for attempt in ("first read", "deduplicated host state"):
            w.read_diff.clicked()
            wait_for(lambda: w.report_pending is None and "fixture-only diff content" in text(w.report), attempt)
            require("Worktree diff preview · truncated" in text(w.report), "Truncation was not visible")
        w.export_diff.clicked()
        w.export_task_diff()  # A second activation while pending must send nothing.
        wait_for(lambda: "/fixture/saved fixture.diff" in text(w.report), "explicit scoped export")
        w.export_diff.clicked()
        wait_for(lambda: w.report_pending is None and "Fixture export failed." in w.notice.get_text(),
                 "failed scoped export")
        require("saved fixture.diff" not in text(w.report), "A prior export survived a failed request")
        w.export_diff.clicked()
        wait_for(lambda: w.report_pending is None and "did not return a displayable export path" in w.notice.get_text(),
                 "malformed export response")
        w.read_diff.clicked()
        wait_for(lambda: "Fixture worktree changed while reading." in w.notice.get_text(), "failed host diff")
        require("fixture-only diff content" not in text(w.report), "An old cached diff became visible after a failed read")
        w.read_diff.clicked()
        wait_for(lambda: w.report_pending is None and (w.current_report() or {}).get("attempt") == 2,
                 "host selected a different attempt")
        require("different attempt should stay hidden" not in text(w.report), "A diff from another attempt was displayed")
        w.export_diff.clicked()
        wait_for(lambda: w.report_pending is None and (w.current_report() or {}).get("attempt") == 3,
                 "new attempt before export acknowledgement")
        require("outdated-round.diff" not in text(w.report), "A previous round’s export receipt was accepted")
        w.export_diff.clicked()
        w.tasks.set_active_id("other-report")
        w.tasks.set_active_id("test-report")
        wait_for(lambda: w.report_pending is None, "delayed export after switching away and back")
        require("outdated-selection.diff" not in text(w.report) and not w.export_diff.get_sensitive(),
                "The round had changed selection but its old export receipt survived")
        w.open_task.clicked()
        wait_for(lambda: w.report_pending is None and w.read_diff.get_sensitive(),
                 "reopened after the discarded export response")
        w.read_diff.clicked()
        w.tasks.set_active_id("other-report")
        w.tasks.set_active_id("test-report")
        wait_for(lambda: w.report_pending is None, "original selection's late completion")
        require(not w.read_diff.get_sensitive() and "obsolete selection should stay hidden" not in text(w.report),
                "The former selection's receipt was accepted after changing away and back")
        w.tasks.set_active_id("other-report")
        require(not w.read_diff.get_sensitive() and "orders worktree" not in text(w.report),
                "Previous worktree remained visible after changing selection")
        w.read_task_diff()
        w.open_task.clicked()
        wait_for(lambda: "other worktree" in text(w.report), "opened selected other worktree")
        require(not w.read_diff.get_sensitive() and not w.export_diff.get_sensitive(),
                "An active worktree was offered as a stable diff or export")
        w.export_task_diff()
        require("Review the other checkout — Not verified" in text(w.report)
                and "Review the other checkout — Passed" not in text(w.report),
                "A running worktree appeared to have verified the previous criteria")
        w.open_task.clicked()
        wait_for(lambda: "Fixture report could not be reopened." in w.notice.get_text(),
                 "host error followed by an otherwise successful openTask acknowledgement")
        require("other worktree" not in text(w.report), "Failed reopen redisplayed the last detail")
        w.tasks.set_active_id("test-report")
        require(not w.read_diff.get_sensitive() and "other worktree" not in text(w.report),
                "Other worktree remained visible after returning to the selection")
        w.try_button.clicked()
        wait_for(lambda: (w.scopes.get("review") or {}).get("revision") == "review-foreign",
                 "delivered mismatched file scope")
        require(w.trial_review is None and not w.close_review.get_sensitive() and "did not match" in w.notice.get_text()
                and "src/other.py" not in text(w.review_text), "Mismatched receipt was treated as this trial")
        w.discard_review()
        require(w.operation is None, "Mismatched receipt allowed a close operation")
        w.open_task.clicked()
        wait_for(lambda: not w.host_busy() and w.try_button.get_sensitive(), "host cleared a foreign review")
        w.try_button.clicked()
        wait_for(lambda: "Cannot read the feature map" in w.notice.get_text(), "stale CLI result rejected")
        require(not w.chosen and w.guide is None and not w.try_button.get_sensitive(),
                "Grant survived a watched map revision change")
        require(w.operation is None and not w.host_busy() and w.reload_button.get_sensitive(),
                "Discarded trial left the project locked until the timeout")
        w.reload_button.clicked()
        wait_for(lambda: "Cannot read the feature map" in w.notice.get_text(), "reloaded stale fixture")
        methods = [json.loads(line)["method"] for line in (root / "host-calls").read_text().splitlines()]
        require(methods == ["openProject", "prepareTrial", "closeReview", "openTask",
                            "taskDiff", "taskDiff", "exportTaskDiff", "exportTaskDiff", "exportTaskDiff",
                            "taskDiff", "taskDiff", "exportTaskDiff", "exportTaskDiff", "openTask", "taskDiff",
                            "openTask", "openTask", "prepareTrial", "openTask", "prepareTrial", "openProject"], methods)
        require(m.read_text() == "{}\n" and (repo / "src/orders.py").read_text() == "# fixture\nx = 1\n",
                "Reading and preparing changed the map or source")
    finally:
        app.stop()
        if w.host:
            w.host.child.wait(timeout=8)


def first_map_callbacks(root):
    """Real GTK controls with an in-memory wire so event order is deterministic."""
    from unittest.mock import patch
    import coevon_desktop as ui

    class Wire:
        def __init__(self, *_):
            self.closed = False
            self.calls = []

        def send(self, request_id, method, params):
            self.calls.append((request_id, method, params))

        def close(self):
            self.closed = True

    repo = root / "source checkout"
    source = repo / "nested code"
    source.mkdir(parents=True)
    map_path = root / "kept map.json"
    kept_contents = b'{"fixture":"kept map"}\n'
    map_path.write_bytes(kept_contents)
    conventional = source / "docs" / "arch-map.json"
    outsider = root / "existing external map.json"
    outsider.write_bytes(b'{"fixture":"unchanged"}\n')
    snapshot = outsider.read_bytes()
    require(ui.Gtk.init_check(None)[0], "The first-map callback fixture requires an isolated display")
    app = ui.Gtk.Application()
    require(app.register() and not app.get_is_remote(), "Could not register the GTK callback fixture")
    config = SimpleNamespace(cli=root / "fake-cli", host=root / "fake-host", map=None, repo=None)
    context = ui.GLib.MainContext.default()
    cases = []

    def new_window():
        w = ui.Window(app, config)
        cases.append(w)
        w.receive({"event": "ready", "protocol": 1})
        require(w.open_source_button.get_visible() and w.open_source_button.get_sensitive(),
                "Cold GTK window did not offer the confirmed source workflow")
        return w

    def state(w, scope, data):
        w.receive({"event": "state", "scope": scope, "data": data})

    def answer(w, request, value):
        w.receive({"id": request, "result": value})

    def project(empty=False, target=map_path, checkout=repo):
        return {"repo": str(checkout), "map": str(target), "revision": PROJECTION["revision"],
                "mapState": {"empty": empty, "draft": {"unreviewed": ["A"]}}}

    def create_result(kind, asked=2):
        return {"asked": asked, "state": kind, "repo": str(repo), "source": str(source),
                "map": str(map_path), "opened": True, "aside": False}

    def confirm(w, allowed=True):
        checked = []
        def ask(title, detail, action):
            checked.append((title, detail, action))
            return allowed
        w.ask = ask
        w.open_source_folder(source)
        require(len(checked) == 1 and str(source) in checked[0][1]
                and checked[0][2] == "Create offline draft", "The source changed before confirmation")

    def guide(arguments, **_):
        require(arguments in (
            [str(config.cli), "--repo", str(repo), "--map", str(map_path), "guide"],
            [str(config.cli), "--repo", str(source), "--map", str(conventional), "guide"],
        ), "First-map projection did not use its matched binding")
        return SimpleNamespace(returncode=0, stdout=json.dumps(PROJECTION), stderr="")

    def wait_for_guide(w):
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            while context.pending():
                context.iteration(False)
            if w.guide is not None:
                return
            time.sleep(.01)
        raise AssertionError("The matched first-map projection did not render")

    with patch.object(ui, "Host", Wire), patch.object(ui.subprocess, "run", guide):
        try:
            w = new_window()
            confirm(w, allowed=False)
            require(w.host.calls == [] and w.first_map is None, "Declined draft made a Host call")
            state(w, "creating", {"asked": 1, "state": "cancelled"})
            confirm(w)
            require(w.host.calls == [(1, "createMap", {"repo": str(source), "aside": False})],
                    "First-map RPC named a task, destination, or wrong binding")
            intake = w.first_map
            require(not w.open_button.get_sensitive() and not w.reload_button.get_sensitive()
                    and not w.tasks.get_sensitive(), "Other project/task UI stayed active while drafting")
            require(w.request("openTask", {"id": "foreign"}) is False, "A task call escaped the intake gate")
            w.open_project(outsider, repo)
            w.first_map_watchdog(intake, "reply")
            require(w.first_map is intake and w.connected and w.close_first_map_button.get_visible()
                    and "may already have been saved" in w.first_map_status.get_text(),
                    "Timeout falsely completed a request or disabled late receipts")
            w.stop_first_map_button.clicked()
            require(len(w.host.calls) == 1, "Stop guessed the round before create acknowledgement")
            answer(w, 1, {"asked": 2, "repo": str(repo)})
            require(w.host.calls[-1] == (2, "cancelCreateMap", {"asked": 2}),
                    "Stop was not bound to the confirmed round")
            w.stop_first_map()
            answer(w, 2, None)
            state(w, "creating", {"asked": 1, "state": "cancelled"})
            w.first_map_watchdog(intake, "stop")
            require(w.first_map is intake and not w.open_button.get_sensitive() and len(w.host.calls) == 2,
                    "Cancel acknowledgement, older state or repeated click incorrectly finished the draft")
            state(w, "creating", {"asked": 2, "state": "cancelled"})
            require(w.first_map is None and w.project is None and w.open_source_button.get_sensitive()
                    and "stopped by the local service" in w.first_map_status.get_text()
                    and outsider.read_bytes() == snapshot, "Correct cancellation did not restore cold start")

            confirm(w)
            state(w, "project", project())
            state(w, "creating", create_result("done", asked=3))
            require(w.project is None and w.guide is None, "Fast terminal state bypassed the required ACK")
            answer(w, 3, {"asked": 3, "repo": str(repo)})
            wait_for_guide(w)
            require(w.project == Project(map_path, repo, PROJECTION["revision"]) and not w.chosen
                    and w.can_edit_map() and not w.try_button.get_sensitive()
                    and "not yet reviewed" in w.project_note.get_text()
                    and [c[1] for c in w.host.calls] == ["createMap", "cancelCreateMap", "createMap"],
                    "First map bypassed the explicit grant/review workflow")

            for kind, empty in (("empty", True), ("failed", False)):
                w = new_window()
                confirm(w)
                answer(w, 1, {"asked": 2, "repo": str(repo)})
                state(w, "creating", create_result(kind))
                state(w, "project", project(empty=empty, target=outsider))
                require(w.project is None, "Unmatched project state bound a different external JSON")
                state(w, "project", project(empty=empty))
                wait_for_guide(w)
                w.add_feature(w.guide, 2)
                require(w.project is not None and not w.can_edit_map() and not w.chosen
                        and all(not t.get_sensitive() for t in w.toggles.values())
                        and not w.try_button.get_sensitive() and len(w.host.calls) == 1,
                        "An empty or retained map exposed grant, trial, or add-to-map controls")
                if kind == "failed":
                    old_guide = w.guide
                    w.reload_map()
                    require(w.opening and w.guide is None and w.host.calls[1:] == [
                        (2, "openProject", {"map": str(map_path), "repo": str(repo)}),
                    ], "Reload did not send the exact retained binding or invalidate its old projection")
                    state(w, "project", project(empty=False))
                    answer(w, 2, None)
                    wait_for_guide(w)
                    require(w.guide is not old_guide and not w.can_edit_map() and not w.try_button.get_sensitive()
                            and map_path.read_bytes() == kept_contents,
                            "Reopening the retained map removed its inspection-only state")

            # Using the source entry on a checkout with conventional JSON
            # must retain the ordinary opener, but not trust its embedded repo.
            conventional.parent.mkdir()
            old_json = json.dumps({"repo": str(repo / "unrelated project"), "schema": 2}).encode()
            conventional.write_bytes(old_json)
            w = new_window()
            w.ask = lambda *_: require(False, "An existing map prompted to create another draft")
            w.open_source_folder(source)
            expected = {"map": str(conventional), "repo": str(source)}
            require(w.host.calls == [(1, "openProject", expected)], "Existing JSON did not bind the selected source")
            state(w, "project", project(target=conventional, checkout=repo / "unrelated project"))
            answer(w, 1, None)
            require(w.project is None and w.open_source_button.get_sensitive(),
                    "A legacy repo field redirected the selected source")
            w.open_source_folder(source)
            state(w, "project", project(target=conventional, checkout=source))
            answer(w, 2, None)
            wait_for_guide(w)
            require(w.project == Project(conventional, source, PROJECTION["revision"])
                    and w.host.calls == [(1, "openProject", expected), (2, "openProject", expected)]
                    and conventional.read_bytes() == old_json, "Opening existing JSON drafted or edited the map")
        finally:
            for w in cases:
                w.destroy()


def run_first_map_callbacks(root):
    # The two GTK application fixtures must never register objects on the same
    # D-Bus connection. Keep the job's display and bus, but start new Python.
    keys = ("DISPLAY", "XAUTHORITY", "WAYLAND_DISPLAY", "XDG_RUNTIME_DIR",
            "GDK_BACKEND", "DBUS_SESSION_BUS_ADDRESS", "LANG", "LC_ALL")
    env = {key: os.environ[key] for key in keys if key in os.environ}
    env["PATH"] = "/usr/bin:/bin"
    for key, dirname in (("HOME", "home"), ("TMPDIR", "tmp"), ("XDG_CONFIG_HOME", "config"),
                         ("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache")):
        path = root / dirname
        path.mkdir(parents=True)
        env[key] = str(path)
    run = subprocess.run(
        [sys.executable, "-I", "-B", str(Path(__file__).resolve()), "--first-map-callbacks-only"],
        cwd=root, env=env, stdin=subprocess.DEVNULL, text=True, encoding="utf-8",
        capture_output=True, timeout=45,
    )
    require(run.returncode == 0 and run.stdout.splitlines().count(FIRST_MAP_CALLBACKS_OK) == 1,
            f"First-map callback subprocess exited {run.returncode}:\n{run.stderr[-3500:]}\n{run.stdout[-1500:]}")
    print(FIRST_MAP_CALLBACKS_OK)


def package_smoke(root, desktop, fixture_script):
    # Keep provider keys, user settings, Git hooks and Git configuration out of the package smoke.
    sys.path.insert(0, str(fixture_script.parent))
    from feature_map_smoke import create_fixture, snapshot

    repo, map_path = create_fixture(root / "sample")
    keep = {"PATH", "DISPLAY", "XAUTHORITY", "LANG", "LC_ALL", "GDK_BACKEND", "LD_LIBRARY_PATH"}
    env = {key: value for key, value in os.environ.items() if key in keep}
    home = root / "fake home"
    home.mkdir()
    env.update(
        HOME=str(home), XDG_CONFIG_HOME=str(home / "config"), XDG_DATA_HOME=str(home / "data"),
        GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull, GIT_ATTR_NOSYSTEM="1",
        GIT_OPTIONAL_LOCKS="0", ARCHMAP_DATA_DIR=str(root / "data"),
        ARCHMAP_LEGACY_DATA_DIR=str(root / "legacy"), ARCHMAP_ACTIVITY_ROOT=str(root / "activity"),
        ARCHMAP_TASK_ROOT=str(root / "tasks"), GDK_BACKEND="x11",
    )
    before = snapshot(repo, map_path, env)
    with tempfile.TemporaryFile(mode="w+b") as log:
        child = subprocess.Popen([str(desktop), "--map", str(map_path), "--repo", str(repo)],
                                 env=env, stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 40
            loaded = False
            while time.monotonic() < deadline and child.poll() is None:
                result = subprocess.run(
                    ["xwininfo", "-root", "-tree"], env=env, capture_output=True,
                    text=True, timeout=4, check=True,
                )
                if re.search(r"Coevon Feature Map.{0,5}5 features", result.stdout):
                    loaded = True
                    break
                time.sleep(.12)
            if not loaded:
                log.seek(0)
                raise AssertionError(f"Installed launcher did not map the fixture UI: {log.read(4000)!r}")
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()
        require(child.returncode == 0, "The GTK launcher did not shut its host down cleanly")
    require(snapshot(repo, map_path, env) == before, "Opening the packaged UI changed the fixture")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    method = parser.add_mutually_exclusive_group()
    method.add_argument("--desktop", type=Path, help="Also exercise the actual installed GTK launcher in X11")
    method.add_argument("--model-only", action="store_true")
    method.add_argument("--first-map-callbacks-only", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--fixture-script", type=Path, help="Path to tests/feature_map_smoke.py for installed proof")
    args = parser.parse_args()
    if bool(args.desktop) != bool(args.fixture_script):
        parser.error("--desktop and --fixture-script are needed together")
    if args.first_map_callbacks_only:
        with tempfile.TemporaryDirectory(prefix="coevon-first-map-callbacks-") as temp:
            first_map_callbacks(Path(temp).resolve())
        print(FIRST_MAP_CALLBACKS_OK)
        return 0
    results = unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(ModelTest))
    if not results.wasSuccessful():
        return 1
    if args.model_only:
        return 0
    with tempfile.TemporaryDirectory(prefix="coevon-gtk-smoke-") as temp:
        root = Path(temp).resolve()
        fixture = root / "widgets"
        fixture.mkdir()
        fixture_app(fixture)
        run_first_map_callbacks(root / "first map callbacks")
        print("GTK widgets and fixture-only host protocol passed. No model or worktree started.")
        if args.desktop:
            package_smoke(root, args.desktop.resolve(strict=True), args.fixture_script.resolve(strict=True))
            print("GTK packaged launcher loaded five real Rust-projected fixture features without writing project files.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
