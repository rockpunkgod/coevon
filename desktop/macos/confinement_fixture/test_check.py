"""The portable tests check the harness, not macOS confinement."""
import errno
import importlib.util
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

SCRIPT = Path(__file__).resolve().parents[1] / "check_confinement.py"
spec = importlib.util.spec_from_file_location("mac_fixture", SCRIPT)
fixture = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fixture)


def fake_rows(work_write=None, sibling_read=None, connect=None):
    codes = [0, errno.EPERM if sibling_read is None else sibling_read,
             errno.EPERM if work_write is None else work_write, errno.EACCES,
             errno.EPERM if connect is None else connect]
    values = " ".join(map(str, codes))
    return f"parent 103 80 {values}\nchild 104 103 {values}\n"


class FixtureTests(unittest.TestCase):
    def test_observations_require_a_distinct_child(self):
        valid = fake_rows()
        self.assertEqual(set(fixture.parse_report(valid)), {"parent", "child"})
        for invalid in (valid.splitlines()[0], valid + valid, valid.replace("104 103", "103 103"),
                        valid.replace("104 103", "104 102"), valid.replace("parent", "other")):
            with self.subTest(invalid=invalid), self.assertRaises(fixture.Failed):
                fixture.parse_report(invalid)

    def check_rejected(self, mode, rows, reason, packet=False):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            with patch.object(fixture, "run", return_value=rows), \
                    patch.object(fixture, "delivered", return_value=[b"unexpected"] if packet else []):
                with self.assertRaisesRegex(fixture.Failed, reason):
                    fixture.mode_result(mode, root / "case", root / "worker",
                                        Mock(getsockname=lambda: ("127.0.0.1", 12345)), {})

    def test_no_false_proof_from_unreachable_listener_or_absent_file(self):
        self.check_rejected("read_only", fake_rows(connect=errno.ECONNREFUSED), "ipv4_loopback")
        self.check_rejected("read_only", fake_rows(sibling_read=errno.ENOENT), "sibling_read")

    def test_unexpected_allow_rejected(self):
        self.check_rejected("read_only", fake_rows(work_write=0), "worktree_create")
        self.check_rejected("read_only", fake_rows(connect=0), "ipv4_loopback")

    def test_independent_observers_override_report(self):
        self.check_rejected("workspace_write", fake_rows(work_write=0), "marker was not written")
        self.check_rejected("read_only", fake_rows(), "receiver disagrees", packet=True)

    @unittest.skipUnless(os.name == "posix" and shutil.which("cc"), "requires a POSIX C compiler")
    def test_real_control_parent_child_and_loopback(self):
        with tempfile.TemporaryDirectory(prefix="Coevon real control 空格 ") as name:
            root = Path(name).resolve()
            env = fixture.environment(root)
            worker = root / "worker"
            fixture.build(worker, shutil.which("cc"), root, env)
            with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listener:
                listener.bind(("127.0.0.1", 0))
                listener.listen(4)
                observed = fixture.mode_result("control", root / "case", worker, listener, env)
            self.assertEqual({value for row in observed.values() for value in row.values()}, {"ok"})

    @unittest.skipIf(sys.platform == "darwin", "bare invocation runs native fixture on macOS")
    def test_non_darwin_is_unsupported_not_green(self):
        child = subprocess.run([sys.executable, "-B", SCRIPT], capture_output=True, check=False)
        self.assertEqual(child.returncode, 77)
        report = json.loads(child.stdout)
        self.assertEqual(report["status"], "unsupported")
        self.assertEqual(report["model_requests"], 0)
        self.assertEqual(report["gate"], "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED")
        self.assertIs(report["fixture_only"], True)
        self.assertIs(report["provider_execution_verified"], False)
        self.assertEqual(report["observations"], {})


if __name__ == "__main__":
    unittest.main()
