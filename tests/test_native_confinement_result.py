"""Status/exit agreement for the native preview diagnostic, not proof of confinement."""
import copy
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

# "packaging" is also an installed third-party Python distribution.
path = Path(__file__).resolve().parents[1] / "packaging/unix/check_confinement_result.py"
spec = importlib.util.spec_from_file_location("coevon_confinement_report", path)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
classify = module.classify


class DiagnosticContract(unittest.TestCase):
    def setUp(self):
        self.report = {
            "status": "verified",
            "fixture_only": True,
            "gate": "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED",
            "model_requests": 0, "schema": "coevon.linux.confinement-probe/v1",
            "machine": "x86_64", "reason": "fixture reason",
            **json.loads((Path(__file__).with_name("fixtures") / "linux-confinement-observations.json")
                         .read_text(encoding="utf-8")),
        }

    def test_status_must_agree_with_process_exit(self):
        for code, status in ((0, "verified"), (1, "failed"), (77, "unsupported")):
            with self.subTest(code=code):
                report = dict(self.report, status=status)
                self.assertEqual(classify(report, code, "linux-x86_64"), status)
                for other in {0, 1, 77, 2, 124, -9} - {code}:
                    with self.assertRaises(ValueError):
                        classify(report, other, "linux-x86_64")

    def test_no_expansion_of_scope_even_for_an_unsupported_runner(self):
        for code, status in ((0, "verified"), (1, "failed"), (77, "unsupported")):
            for field, bad in (("fixture_only", False), ("fixture_only", 1),
                               ("gate", "enabled"), ("model_requests", 1),
                               ("model_requests", False)):
                with self.subTest(code=code, field=field, value=bad):
                    report = dict(self.report, status=status)
                    report[field] = bad
                    with self.assertRaises(ValueError):
                        classify(report, code, "linux-x86_64")
            for key in ("status", "fixture_only", "gate", "model_requests", "schema", "machine"):
                report = dict(self.report, status=status)
                del report[key]
                with self.assertRaises(ValueError):
                    classify(report, code, "linux-x86_64")
        for report in (None, [], "unsupported", True):
            with self.subTest(report=report):
                with self.assertRaises(ValueError):
                    classify(report, 77, "linux-x86_64")


    def test_runner_and_evidence_cannot_be_substituted(self):
        with self.assertRaises(ValueError):
            classify(self.report, 0, "linux-arm64")
        with self.assertRaises(ValueError):
            classify(dict(self.report, modes={}), 0, "linux-x86_64")
        with self.assertRaises(ValueError):
            classify(dict(self.report, control_observations={}), 0, "linux-x86_64")
        mac = self.mac_report()
        self.assertEqual(classify(mac, 0, "macos-arm64"), "verified")
        for mode in mac["observations"]:
            incomplete = copy.deepcopy(mac)
            del incomplete["observations"][mode]["child"]
            with self.assertRaises(ValueError):
                classify(incomplete, 0, "macos-arm64")
        for change in ({"arch": "x86_64"}, {"platform": "linux"},
                       {"provider_execution_verified": True}):
            with self.assertRaises(ValueError):
                classify(dict(mac, **change), 0, "macos-arm64")
        with self.assertRaises(ValueError):
            classify(dict(self.report, status="unsupported", reason=" "), 77, "linux-x86_64")

    @staticmethod
    def mac_report():
        # Synthetic examples, independent of the production validator.
        baseline = dict.fromkeys(("worktree_read", "sibling_read", "worktree_create", "sibling_create",
                                  "ipv4_loopback"), "ok")
        read_only = {"worktree_read": "ok", "sibling_read": "EACCES", "worktree_create": "EPERM",
                     "sibling_create": "EPERM", "ipv4_loopback": "EACCES"}
        by_mode = {"control_before": baseline, "read_only": read_only,
                   "workspace_write": dict(read_only, worktree_create="ok"), "control_after": baseline}
        return {"schema": "coevon.macos.confinement-fixture.v1", "arch": "arm64", "platform": "darwin",
                "fixture_only": True, "provider_execution_verified": False, "model_requests": 0,
                "gate": "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED", "status": "verified",
                "observations": {mode: {role: fields.copy() for role in ("parent", "child")}
                                 for mode, fields in by_mode.items()}}

    def test_each_mac_phase_requires_the_expected_direct_and_child_results(self):
        valid = self.mac_report()
        for arch, label in (("arm64", "macos-arm64"), ("x86_64", "macos-x86_64")):
            self.assertEqual(classify(dict(valid, arch=arch), 0, label), "verified")
        for phase, roles in valid["observations"].items():
            for role, fields in roles.items():
                for field, result in fields.items():
                    for operation in ("delete", "invert"):
                        with self.subTest(phase=phase, role=role, field=field, operation=operation):
                            candidate = copy.deepcopy(valid)
                            observation = candidate["observations"][phase][role]
                            if operation == "delete":
                                del observation[field]
                            else:
                                observation[field] = "EPERM" if result == "ok" else "ok"
                            with self.assertRaisesRegex(ValueError, field):
                                classify(candidate, 0, "macos-arm64")

    def test_linux_control_and_both_modes_need_real_facts_and_correct_types(self):
        # The static fixture is the observations-only subset of the successful Fedora ARM64
        # R19 native witness (job 155700121210); it contains no host identifiers or nonces.
        self.assertEqual(classify(dict(self.report, machine="aarch64"), 0, "linux-arm64"), "verified")
        for mode in ("read-only", "workspace-write"):
            for errno_value in (101, 111, 113):
                candidate = copy.deepcopy(self.report)
                candidate["modes"][mode]["observations"]["host_loopback_errno"] = errno_value
                self.assertEqual(classify(candidate, 0, "linux-x86_64"), "verified")
        for path, bad in (
                ("control_observations.socket_open", False),
                ("control_observations.loopback_nonce_received", 1),
                ("control_observations.files.material.host_write", "absent"),
                ("control_observations.distinct_namespaces.net", True),
                ("modes.read-only.observations", {"example": 1}),
                ("modes.read-only.observations.host_loopback_errno", 0),
                ("modes.read-only.observations.synthetic_env_present", False),
                ("modes.read-only.observations.no_new_privs", 0),
                ("modes.read-only.observations.host_listener_still_reachable", 1),
                ("modes.read-only.observations.files.assigned.create_errno", 0),
                ("modes.workspace-write.observations.distinct_namespaces.user", False),
                ("modes.workspace-write.observations.files.assigned.host_write", "absent"),
                ("modes.workspace-write.observations.files.unmounted.read_errno", 0),
                ("modes.workspace-write.observations.files.material.marker_intact", False)):
            for operation in ("delete", "replace"):
                with self.subTest(path=path, operation=operation):
                    candidate = copy.deepcopy(self.report)
                    keys = path.split(".")
                    dest = candidate
                    for name in keys[:-1]:
                        dest = dest[name]
                    if operation == "delete":
                        del dest[keys[-1]]
                    else:
                        dest[keys[-1]] = bad
                    with self.assertRaisesRegex(ValueError, keys[-1]):
                        classify(candidate, 0, "linux-x86_64")

    def test_partial_nonpositive_receipts_still_report_a_nonpositive_result(self):
        for code, status in ((1, "failed"), (77, "unsupported")):
            linux = dict(self.report, status=status, host_control="not_run", modes={})
            del linux["control_observations"]
            self.assertEqual(classify(linux, code, "linux-x86_64"), status)
            mac = dict(self.mac_report(), status=status, reason="fixture not completed", observations={})
            self.assertEqual(classify(mac, code, "macos-arm64"), status)

    def test_cli_summary_and_gate_exit(self):
        with tempfile.TemporaryDirectory() as tmp:
            raw, summary = Path(tmp, "fixture.json"), Path(tmp, "summary.md")
            env = dict(os.environ, GITHUB_STEP_SUMMARY=str(summary))
            cases = ((0, "verified", 0, "fixture processes only"),
                     (77, "unsupported", 0, "NOT VERIFIED"),
                     (1, "failed", 1, "FAILED"))
            for code, status, gate_code, expected in cases:
                with self.subTest(code=code):
                    raw.write_text(json.dumps(dict(self.report, status=status)), encoding="utf-8")
                    summary.write_text("", encoding="utf-8")
                    check = subprocess.run([sys.executable, "-I", "-B", str(path),
                                            str(raw), str(code), "linux-x86_64"], env=env, capture_output=True,
                                           text=True, timeout=10)
                    self.assertEqual(check.returncode, gate_code, check.stderr)
                    self.assertIn(expected, check.stdout)
                    self.assertEqual(summary.read_text(encoding="utf-8"), check.stdout)
            raw.write_text("{", encoding="utf-8")
            malformed = subprocess.run([sys.executable, "-I", "-B", str(path), str(raw), "77", "linux-x86_64"],
                                       env=env, capture_output=True, text=True, timeout=10)
            self.assertEqual(malformed.returncode, 1)
            self.assertIn("Invalid confinement diagnostic", malformed.stderr)


if __name__ == "__main__":
    unittest.main()
