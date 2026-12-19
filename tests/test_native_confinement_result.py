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
            "machine": "x86_64", "reason": "fixture reason", "host_control": "passed",
            "control_observations": {"loopback_nonce_received": True},
            "modes": {mode: {"status": "verified", "observations": {"example": 1}}
                      for mode in ("read-only", "workspace-write")},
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
        mac = dict(self.report, schema="coevon.macos.confinement-fixture.v1", arch="arm64",
                   platform="darwin", provider_execution_verified=False,
                   observations={mode: {"parent": {"test": 1}, "child": {"test": 1}}
                                 for mode in ("control_before", "read_only", "workspace_write",
                                              "control_after")})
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
