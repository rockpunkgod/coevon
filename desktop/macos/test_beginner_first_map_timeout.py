"""Portable checks of timeout triage only, not native AppKit evidence."""

import importlib.util
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("first_map", Path(__file__).with_name("beginner_first_map_smoke.py"))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


class TimeoutEvidence(unittest.TestCase):
    root, app = Path("/private/var/mock/fixture"), Path("/mock/test Coevon.app")

    def report(self, output=None):
        return runner.timeout_evidence(subprocess.TimeoutExpired(["xcodebuild"], 300, output=output), self.root, self.app)

    def test_byte_output_and_last_progress_survive_timeout(self):
        result = self.report(b"\xff\x1b[36mCOEVON_FIRST_MAP_PHASE runner-started\x1b[0m\n"
                             b"COEVON_FIRST_MAP_PHASE runner-started\n"
                             b"COEVON_FIRST_MAP_PHASE cancel-picker-visible\n")
        self.assertIn("checkpoints: runner-started, cancel-picker-visible", result)
        self.assertIn("no native pass was recorded", result)
        self.assertNotIn("\x1b", result)

    def test_missing_output_is_not_diagnosed_as_a_picker_failure(self):
        self.assertIn("No XCTest case or native checkpoint", self.report())
        self.assertIn("No partial Xcode output", self.report())

    def test_tail_is_bounded_and_local_paths_are_redacted(self):
        result = self.report("unused\n" * 80000 + f"::error:: {self.root}/runner\n{self.app}/Contents")
        self.assertLess(len(result), 5500)
        self.assertIn("  | : :error: : <fixture-root>/runner", result)
        self.assertIn("<staged-app>/Contents", result)
        self.assertNotIn(str(self.root), result)
        self.assertNotIn(str(self.app), result)

    def test_action_commands_remain_inert_after_control_filtering(self):
        result = self.report("xcode: ##[warning]text\n#\x00#[set-output]name=x\n:\x00:error:: text")
        self.assertNotIn("##[", result)
        self.assertNotIn("::", result)
        self.assertIn("xcode: # #[warning]text", result)

    def test_subprocess_timeout_never_returns_a_pass(self):
        fault = subprocess.TimeoutExpired(["xcodebuild"], 300,
                                         output=b"Test Case '-[WorkflowUITests.FirstMapTests testCancelThenCreateRealOfflineDraft]' started.")
        with patch.object(runner.subprocess, "run", side_effect=fault) as command:
            with self.assertRaisesRegex(ValueError, "no native pass was recorded"):
                runner.run_xcode(["xcodebuild"], self.root, {}, self.root, self.app)
        self.assertEqual(command.call_args.kwargs["timeout"], runner.XCTEST_TIMEOUT)


if __name__ == "__main__":
    unittest.main()
