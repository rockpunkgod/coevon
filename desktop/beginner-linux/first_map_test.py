"""Protocol correlation tests for GTK first-map intake; no Host, display, or files."""
from pathlib import Path
import unittest

from first_map import FirstMapIntake, map_flags


ROOT = Path("/fixture/My checkout")
SOURCE = ROOT / "nested source"
MAP = Path("/state/kept map.json")


def project(repo=ROOT, target=MAP, empty=False):
    return {"repo": str(repo), "map": str(target), "revision": "fixture-r1",
            "mapState": {"empty": empty, "draft": {"unreviewed": ["A"]}}}


def result(state="done", asked=8, **overrides):
    fields = {"asked": asked, "state": state, "repo": str(ROOT), "source": str(SOURCE),
              "map": str(MAP), "opened": True, "aside": False}
    fields.update(overrides)
    return fields


class IntakeTests(unittest.TestCase):
    def test_fast_terminal_before_ack_and_no_old_round(self):
        intake = FirstMapIntake(SOURCE, 7)
        self.assertEqual(intake.params, {"repo": str(SOURCE), "aside": False})
        intake.observe({"asked": 7, "state": "cancelled"})
        intake.project_data = project()
        intake.observe(result())
        self.assertEqual(intake.outcome().kind, "waiting")
        self.assertIsNone(intake.take_stop())
        self.assertTrue(intake.acknowledge({"asked": 8, "repo": str(ROOT)}))
        self.assertEqual(intake.outcome().kind, "opened")
        self.assertEqual(intake.outcome().project.map, MAP)

    def test_normal_ack_progress_done_then_exact_project(self):
        intake = FirstMapIntake(SOURCE, 7)
        self.assertTrue(intake.acknowledge({"asked": 8, "repo": str(ROOT)}))
        intake.observe({"asked": 8, "state": "reading", "stage": "reading"})
        self.assertTrue(intake.can_stop)
        intake.observe(result())
        intake.observe({"asked": 8, "state": "reading"})
        self.assertTrue(intake.awaiting_project)
        self.assertFalse(intake.can_stop)
        for wrong in [project(target=Path("/state/wrong.json")), project(repo=ROOT / "wrong"),
                      {**project(), "revision": ""}]:
            intake.project_data = wrong
            self.assertEqual(intake.outcome().kind, "waiting")
        intake.project_data = project()
        self.assertEqual(intake.outcome().kind, "opened")

    def test_exact_source_repo_destination_and_explicit_open(self):
        wrong = [
            {"source": str(SOURCE) + " other"}, {"source": None}, {"repo": "/fixture"},
            {"map": "map.json"}, {"map": str(ROOT / "docs/arch-map.json")},
            {"map": "/state/../elsewhere/map.json"}, {"aside": True}, {"opened": 1},
        ]
        for override in wrong:
            with self.subTest(override=override):
                intake = FirstMapIntake(SOURCE, 7)
                self.assertTrue(intake.acknowledge({"asked": 8, "repo": str(ROOT)}))
                intake.project_data = project()
                intake.observe(result(**override))
                self.assertEqual(intake.outcome().kind, "closed")
                self.assertIsNone(intake.outcome().project)

    def test_receipt_validation_and_kept_map_require_fresh_binding(self):
        intake = FirstMapIntake(SOURCE, 7)
        for bad in [None, {}, {"asked": True}, {"asked": 7}, {"asked": "8"},
                    {"asked": 2**64}, {"asked": 8, "repo": "/fixture/My"},
                    {"asked": 8, "opened": True}, {"opened": 1}]:
            self.assertFalse(intake.acknowledge(bad), bad)
        self.assertTrue(intake.acknowledge({"opened": True, "repo": str(ROOT)}))
        self.assertEqual(intake.outcome().kind, "waiting")
        intake.project_data = project(target=ROOT / "docs/arch-map.json")
        self.assertEqual(intake.outcome().kind, "closed")
        intake.project_data = project()
        self.assertEqual(intake.outcome().kind, "opened")

    def test_stop_race_after_fast_host_success(self):
        intake = FirstMapIntake(SOURCE, 0)
        intake.stop_requested = True
        self.assertIsNone(intake.take_stop())
        intake.project_data = project()
        intake.observe(result())
        self.assertTrue(intake.acknowledge({"asked": 8, "repo": str(ROOT)}))
        self.assertEqual(intake.outcome().kind, "opened")
        self.assertIn("before the service confirmed a stop", intake.outcome().message)
        self.assertIsNone(intake.take_stop())

    def test_stop_issued_once_only_matching_terminal_closes(self):
        intake = FirstMapIntake(SOURCE, 7)
        intake.stop_requested = True
        self.assertTrue(intake.acknowledge({"asked": 8, "repo": str(ROOT)}))
        self.assertEqual(intake.take_stop(), 8)
        self.assertIsNone(intake.take_stop())
        intake.observe({"asked": 8, "state": "stopping"})
        intake.observe({"asked": 9, "state": "cancelled"})
        self.assertEqual(intake.outcome().kind, "waiting")
        self.assertTrue(intake.watchdog("stop"))
        self.assertEqual(intake.outcome().kind, "waiting")
        intake.observe({"asked": 8, "state": "cancelled"})
        self.assertEqual(intake.outcome().kind, "closed")
        self.assertIn("stopped by", intake.outcome().message)

    def test_watchdogs_never_synthesize_a_result_and_late_state_wins(self):
        intake = FirstMapIntake(SOURCE, 7)
        self.assertTrue(intake.watchdog("reply"))
        self.assertEqual(intake.outcome().kind, "waiting")
        self.assertTrue(intake.acknowledge({"asked": 8, "repo": str(ROOT)}))
        self.assertIsNone(intake.recovery)
        self.assertTrue(intake.watchdog("scan"))
        self.assertEqual(intake.outcome().kind, "waiting")
        intake.observe(result())
        self.assertTrue(intake.watchdog("binding"))
        self.assertFalse(intake.watchdog("scan"))
        intake.project_data = project()
        self.assertEqual(intake.outcome().kind, "opened")

    def test_empty_unknown_and_retained_are_only_inspection(self):
        for state, empty, expected in (("empty", True, "empty draft"),
                                       ("done", None, "not confirmed"),
                                       ("failed", False, "retained for inspection")):
            with self.subTest(state=state):
                intake = FirstMapIntake(SOURCE, 7)
                self.assertTrue(intake.acknowledge({"asked": 8, "repo": str(ROOT)}))
                intake.project_data = project(empty=empty)
                intake.observe(result(state, problem="Reader unavailable"))
                self.assertEqual(intake.outcome().kind, "readonly")
                self.assertIn(expected, intake.outcome().message)
                if state == "empty":
                    self.assertIn("Reader unavailable", intake.outcome().message)

    def test_failed_read_without_open_never_adopts_old_project(self):
        intake = FirstMapIntake(SOURCE, 7)
        self.assertTrue(intake.acknowledge({"asked": 8, "repo": str(ROOT)}))
        intake.project_data = project()
        intake.observe(result("failed", opened=False, problem="No usable reader"))
        self.assertEqual(intake.outcome().kind, "closed")
        self.assertEqual(intake.outcome().message, "No usable reader")
        self.assertIsNone(intake.outcome().project)

    def test_root_without_optional_source_and_host_map_flags(self):
        intake = FirstMapIntake(ROOT, 7)
        self.assertTrue(intake.acknowledge({"asked": 8}))
        r = result()
        r.pop("source")
        intake.observe(r)
        intake.project_data = project()
        self.assertEqual(intake.outcome().kind, "opened")
        self.assertEqual(map_flags(project()), (False, True))
        self.assertEqual(map_flags({"mapState": {"empty": 0, "draft": {"unreviewed": []}}}), (None, False))
        self.assertEqual(map_flags(None), (None, False))


if __name__ == "__main__":
    unittest.main()
