"""Portable tests of the disposable worktree fixture gate, not AppKit evidence."""

import os
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from beginner_worktree_report_smoke import WorktreeOracle, bind_fixture_source


NONCE = "0123456789abcdef" * 2
STALE_NONCE = "fedcba9876543210" * 2
TASK = "run-fixture-a"
OLD = b"synthetic delivery: missing\n"
NEW = b"refreshed only in the disposable AppKit source fixture\n"
CASE = b"Test Case '-[WorkflowUITests.WorktreeReportTests testReadsAndRefreshesBoundDiff]' "
START = CASE + b"started.\n"
PASS = CASE + b"passed (1.23 seconds).\n"
ACTIVITY = b"    t = 1.0s    Start Activity: "


def marker(phase, nonce=NONCE):
    return f"COEVON_WORKTREE_REPORT {nonce} {phase}\n".encode("ascii")


class WorktreeOracleTests(unittest.TestCase):
    def setUp(self):
        self.edits = 0

        def edit():
            self.edits += 1

        self.oracle = WorktreeOracle(NONCE, edit)

    def drive_complete(self):
        self.oracle.line(START)
        self.oracle.line(ACTIVITY + marker("before-refresh"))
        # XCTest can render both the activity and the raw checkpoint line.
        self.oracle.line(marker("before-refresh"))
        self.oracle.line(ACTIVITY + marker("ui-stopped"))
        self.oracle.line(marker("ui-stopped"))

    def test_ordered_exact_current_run_accepts_once(self):
        self.drive_complete()
        self.oracle.line(PASS)
        self.oracle.verify(0)
        self.assertEqual(self.edits, 1)

    def test_previous_run_checkpoint_is_rejected_without_edit(self):
        self.oracle.line(START)
        with self.assertRaises(ValueError):
            self.oracle.line(marker("before-refresh", STALE_NONCE))
        self.assertEqual(self.edits, 0)

    def test_current_run_checkpoint_before_case_start_is_rejected(self):
        with self.assertRaises(ValueError):
            self.oracle.line(marker("before-refresh"))
        self.assertEqual(self.edits, 0)

    def test_ui_stop_before_refresh_is_rejected(self):
        self.oracle.line(START)
        with self.assertRaises(ValueError):
            self.oracle.line(marker("ui-stopped"))
        self.assertEqual(self.edits, 0)

    def test_unknown_phase_is_rejected(self):
        self.oracle.line(START)
        with self.assertRaises(ValueError):
            self.oracle.line(marker("refresh-elsewhere"))
        self.assertEqual(self.edits, 0)

    def test_eof_without_checkpoint_leaves_fixture_untouched(self):
        self.oracle.line(START)
        self.oracle.line(b"Unrelated diagnostic about before-refresh\n")
        with self.assertRaises(ValueError):
            self.oracle.verify(0)
        self.assertEqual(self.edits, 0)

    def test_only_exact_case_result_can_complete_run(self):
        self.drive_complete()
        self.oracle.line(
            b"Test Case '-[WorkflowUITests.WorktreeReportTests testUnrelated]' passed (0.02 seconds).\n"
        )
        with self.assertRaises(ValueError):
            self.oracle.verify(0)

    def test_nonzero_exit_cannot_be_reported_as_success(self):
        self.drive_complete()
        self.oracle.line(PASS)
        with self.assertRaises(ValueError):
            self.oracle.verify(1)


class BoundSourceTests(unittest.TestCase):
    def setUp(self):
        # Match the smoke runner's private TemporaryDirectory and resolve
        # the standard macOS /var -> /private/var alias before binding.
        temp = TemporaryDirectory(prefix="coevon-appkit-worktree-report-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.source = self.root / "ledger" / "tasks" / TASK / "work" / "missing.txt"
        self.source.parent.mkdir(parents=True)
        self.source.write_bytes(OLD)
        self.other = self.root / "ledger" / "tasks" / "run-fixture-b" / "work" / "missing.txt"
        self.other.parent.mkdir(parents=True)
        self.other.write_bytes(OLD)

    def test_valid_phase_edits_only_a_bound_file_and_duplicate_never_reapplies(self):
        with bind_fixture_source(self.root, TASK) as edit:
            oracle = WorktreeOracle(NONCE, edit)
            oracle.line(START)
            oracle.line(ACTIVITY + marker("before-refresh"))
            self.assertEqual(self.source.read_bytes(), NEW)
            self.assertEqual(self.other.read_bytes(), OLD)
            # Restoring OLD here is test-only. A repeat may not become a
            # second permitted edit even when the initial bytes match again.
            self.source.write_bytes(OLD)
            oracle.line(marker("before-refresh"))
            self.assertEqual(self.source.read_bytes(), OLD)
            self.assertEqual(self.other.read_bytes(), OLD)

    def test_bind_rejects_wrong_or_already_updated_initial_bytes(self):
        for content in (b"unexpected fixture text\n", NEW):
            with self.subTest(content=content):
                self.source.write_bytes(content)
                with self.assertRaises(ValueError):
                    with bind_fixture_source(self.root, TASK) as edit:
                        edit()
                self.assertEqual(self.source.read_bytes(), content)
                self.assertEqual(self.other.read_bytes(), OLD)

    def test_edit_rechecks_bytes_at_checkpoint(self):
        with bind_fixture_source(self.root, TASK) as edit:
            altered = b"changed after bind\n"
            self.source.write_bytes(altered)
            with self.assertRaises(ValueError):
                edit()
        self.assertEqual(self.source.read_bytes(), altered)
        self.assertEqual(self.other.read_bytes(), OLD)

    def test_bound_edit_stays_consumed_after_original_bytes_restored(self):
        with bind_fixture_source(self.root, TASK) as edit:
            edit()
            self.assertEqual(self.source.read_bytes(), NEW)
            self.source.write_bytes(OLD)
            with self.assertRaises(ValueError):
                edit()
        self.assertEqual(self.source.read_bytes(), OLD)
        self.assertEqual(self.other.read_bytes(), OLD)

    def test_binding_rejects_shared_hardlink(self):
        self.source.unlink()
        try:
            os.link(self.other, self.source)
        except (OSError, NotImplementedError):
            self.skipTest("test filesystem does not support hard links")
        with self.assertRaises((ValueError, OSError)):
            with bind_fixture_source(self.root, TASK) as edit:
                edit()
        self.assertEqual(self.other.read_bytes(), OLD)

    def test_edit_rejects_replaced_file_and_preserves_neighbor(self):
        with bind_fixture_source(self.root, TASK) as edit:
            self.source.unlink()
            try:
                self.source.symlink_to(self.other)
            except (OSError, NotImplementedError):
                self.skipTest("test filesystem does not support symbolic links")
            with self.assertRaises((ValueError, OSError)):
                edit()
        self.assertEqual(self.other.read_bytes(), OLD)
        self.assertTrue(self.source.is_symlink())


if __name__ == "__main__":
    unittest.main()
