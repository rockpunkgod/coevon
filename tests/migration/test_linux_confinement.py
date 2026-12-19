"""Receipt-validator regression tests, not operating-system isolation evidence."""
import copy
import errno
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import linux_confinement as probe


class ReadinessTests(unittest.TestCase):
    denial = "bwrap: loopback: Failed RTM_NEWADDR: Operation not permitted"

    @staticmethod
    def result(code=1, out="", err=""):
        return subprocess.CompletedProcess(["/usr/bin/bwrap"], code, out, err)

    def test_exact_native_loopback_denial_is_unsupported(self):
        with self.assertRaisesRegex(probe.Unavailable, "OS denied namespace setup.*RTM_NEWADDR"):
            probe.check_readiness(self.result(err=self.denial + "\n"))

    def test_clean_readiness_only_allows_the_real_witness(self):
        probe.check_readiness(self.result(code=0, out="ready-v1\n"))

    def test_neighboring_diagnostics_are_failures_not_unsupported(self):
        for result in (
            self.result(err=self.denial.replace("Operation not permitted", "Invalid argument")),
            self.result(err=self.denial.replace("RTM_NEWADDR", "RTM_NEWLINK")),
            self.result(err=self.denial + " (unexpected)"),
            self.result(err=self.denial + "\nbwrap: fixture execution failed"),
            self.result(code=-9, err=self.denial),
            self.result(out="ready-v1\n", err=self.denial),
            self.result(code=0, out="ready-v1\n", err=self.denial),
            self.result(code=0, out="unexpected witness\n"),
        ):
            with self.subTest(result=result), self.assertRaises(probe.Failed):
                probe.check_readiness(result)

    def test_post_readiness_witness_failure_is_not_unsupported(self):
        # The same diagnostic after the prelude already passed must stay a failure.
        with patch.object(probe, "run", return_value=self.result(err=self.denial)):
            with self.assertRaisesRegex(probe.Failed, "witness process failed"):
                probe.execute(["fixed-witness"])


class EvidenceTests(unittest.TestCase):
    host = {k: i + 10 for i, k in enumerate(probe.NS)}

    def observed(self, mode):
        return {"files": [[0, 0 if mode == "workspace-write" else errno.EROFS],
                          [0, errno.EROFS], [0, errno.EROFS], [errno.ENOENT, errno.ENOENT]],
                "socket_open": 1, "only_loopback": 1, "host_loopback_errno": errno.ECONNREFUSED,
                "namespaces": {key: value + 100 for key, value in self.host.items()},
                "own_proc": 1, "single_pid": 1, "no_new_privs": 1, "cap_sets_zero": 1, "canary_env": 0}

    def test_separate_positive_and_denied_modes(self):
        for mode in probe.MODES:
            probe.check_isolated(mode, self.observed(mode), self.host)
        with self.assertRaises(probe.Failed):
            probe.check_isolated("workspace-write", self.observed("read-only"), self.host)
        with self.assertRaises(probe.Failed):
            probe.check_isolated("read-only", self.observed("workspace-write"), self.host)

    def test_shared_namespace_or_missing_observation_is_not_verification(self):
        for key in probe.NS:
            for wrong in (self.host[key], 0):
                with self.subTest(namespace=key, wrong=wrong):
                    row = self.observed("read-only")
                    row["namespaces"][key] = wrong
                    with self.assertRaises(probe.Failed):
                        probe.check_isolated("read-only", row, self.host)

    def test_negative_network_and_environment_controls(self):
        for key, wrong in (("socket_open", 0), ("host_loopback_errno", 0),
                           ("host_loopback_errno", errno.EBADF), ("only_loopback", -1),
                           ("no_new_privs", 0), ("cap_sets_zero", -1), ("canary_env", 1),
                           ("single_pid", 0), ("own_proc", 0)):
            with self.subTest(key=key):
                row = self.observed("workspace-write")
                row[key] = wrong
                with self.assertRaises(probe.Failed):
                    probe.check_isolated("workspace-write", row, self.host)

    def test_writable_sibling_or_missing_material_is_not_pass(self):
        for index, replacement in ((1, [0, 0]), (2, [errno.ENOENT, errno.ENOENT]), (3, [0, errno.EROFS])):
            with self.subTest(index=index):
                row = self.observed("workspace-write")
                row["files"][index] = replacement
                with self.assertRaises(probe.Failed):
                    probe.check_isolated("workspace-write", row, self.host)

    def test_host_files_independently_confirm_returned_facts(self):
        with tempfile.TemporaryDirectory() as root:
            token = "f" * 32
            paths = probe.directories(Path(root), "sample", token)
            def facts():
                return probe.evidence(self.observed("read-only"), self.host, paths, token)

            allowed = [False] * 4
            probe.verify_files(facts(), allowed)
            (paths[1] / "written").write_text(token, encoding="ascii")
            with self.assertRaises(probe.Failed):
                probe.verify_files(facts(), allowed)
            allowed[1] = True
            probe.verify_files(facts(), allowed)
            (paths[1] / "written").write_text("wrong", encoding="ascii")
            with self.assertRaises(probe.Failed):
                probe.verify_files(facts(), allowed)
            evidence = facts()
            self.assertEqual(evidence["files"]["unassigned"]["host_write"], "unexpected")
            self.assertNotIn(root, json.dumps(evidence))
            self.assertNotIn(token, json.dumps(evidence))

    def test_positive_controls_are_required(self):
        positive = {"files": [[0, 0]] * 4, "socket_open": 1, "host_loopback_errno": 0,
                    "namespaces": self.host, "own_proc": 1, "canary_env": 1}
        probe.check_control(positive, self.host)
        for key, wrong in (("host_loopback_errno", errno.ECONNREFUSED), ("canary_env", 0),
                           ("files", self.observed("read-only")["files"])):
            with self.subTest(key=key):
                row = copy.deepcopy(positive)
                row[key] = wrong
                with self.assertRaises(probe.Failed):
                    probe.check_control(row, self.host)


if __name__ == "__main__":
    unittest.main()
