"""Portable contracts for the independent, VM-isolated arms; these are not native proof."""
from contextlib import redirect_stdout
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch


HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("coevon_one_arm_tests", HERE / "appkit_arm.py")
arm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(arm)
PAIR = arm.pair
RESULT = {"outcome": "full-fixture-completed"}
COHORT = {"runner_image_version": "20261215.0925.1", "macos": "15.8.3", "os_build": "24H241"}


class ArmTests(unittest.TestCase):
    def call(self, choice, result):
        args = ["--disposable-mac", "--manual-proposal", "--arm", choice]
        with patch.object(arm.sys, "platform", "darwin"), patch.object(arm.platform, "machine", return_value="x86_64"), \
                patch.object(arm.platform, "mac_ver", return_value=("15.8.3", (), "")), \
                patch.object(PAIR, "measure", side_effect=lambda _: result() if callable(result) else result) as measurement, \
                patch.object(arm, "cohort", return_value=COHORT), redirect_stdout(io.StringIO()) as out:
            rc = arm.main(args)
        measurement.assert_called_once_with(choice == "background-appkit")
        return rc, json.loads(out.getvalue())

    def test_independent_arm_does_not_use_or_recover_sibling(self):
        changed = {"outcome": "failed", "phase": "launch-signed-host", "launch": {
            "case": "changed-original", "kind": "open-nonzero-exit", "bridge_receipt": "bound-bridge-receipt-observed"}}
        for failure in (changed, {"outcome": "failed", "phase": "manual-broker"}, {"outcome": "unsupported"}):
            rc_a, a = self.call("foundation", failure)
            rc_b, b = self.call("background-appkit", RESULT)
            self.assertEqual((rc_a, a["result"], a["status"]), (1, failure, "not-verified"))
            self.assertEqual((rc_b, b["result"], b["status"]), (0, RESULT, "arm-diagnostic-completed"))
            self.assertEqual((a["arm"], b["arm"]), arm.ARMS)
            for item in (a, b):
                self.assertFalse(item["ordinary_acceptance"])
                self.assertEqual(item["gate"], "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED")
                self.assertEqual(item["model_requests"], 0)
                self.assertEqual(item["cohort"], COHORT)
                with self.assertRaises(ValueError):
                    PAIR.native.diagnostic_schema.verify(json.dumps(item).encode(), 0, "x86_64", "15.8.3")

    def test_b_failure_and_any_partial_measurement_stay_red(self):
        for r in ({"outcome": "failed", "phase": "fixture-cleanup"}, {"outcome": "invalid-completion"}):
            rc, out = self.call("background-appkit", r)
            self.assertEqual((rc, out["result"], out["status"]), (1, r, "not-verified"))

    def test_unknown_results_and_exception_strings_are_never_exposed(self):
        def private_failure():
            raise RuntimeError("private native log")
        bad = (private_failure, {"outcome": "full-fixture-completed", "extra": "private native log"},
               {"outcome": "failed", "phase": "private native log"},
               {"outcome": "failed", "phase": "launch-signed-host", "launch": {
                "case": "changed-original", "kind": "open-timeout", "bridge_receipt": "bound-bridge-receipt-observed"}})
        for value in bad:
            rc, out = self.call("foundation", value)
            self.assertEqual((rc, out["result"]), (1, {"outcome": "invalid-measurement"}))
            self.assertNotIn("private", json.dumps(out))

    def test_non_intel_or_non_mac_never_calls_native_or_version_commands(self):
        for os_name, arch, version in (("linux", "x86_64", ""), ("darwin", "arm64", "15.8.3"),
                                       ("darwin", "x86_64", "26.0")):
            with patch.object(arm.sys, "platform", os_name), patch.object(arm.platform, "machine", return_value=arch), \
                    patch.object(arm.platform, "mac_ver", return_value=(version, (), "")), \
                    patch.object(PAIR, "measure") as measure, patch.object(arm, "cohort") as meta, \
                    redirect_stdout(io.StringIO()) as out:
                code = arm.main(["--disposable-mac", "--manual-proposal", "--arm", "background-appkit"])
                self.assertEqual((code, json.loads(out.getvalue())["status"]), (77, "unsupported"))
                measure.assert_not_called()
                meta.assert_not_called()
        with patch.object(PAIR, "measure") as measure:
            self.assertEqual(arm.run_arm("typo"), {"outcome": "invalid-measurement"})
            measure.assert_not_called()

    def test_cohort_is_fixed_labels_and_optional_never_echoed_or_assumed_equal(self):
        versions = {"/usr/bin/clang": b"Apple clang version 17.0.0 (clang-1700.6.3.2)\nTarget: x86_64\nInstalledDir: /private\n",
                    "/usr/bin/xcodebuild": b"Xcode 26.0.1\nBuild version 17A100\n",
                    "/usr/bin/xcrun": b"25A100\n", "/usr/bin/sw_vers": b"24H241\n"}
        def success(argv, **_):
            return subprocess.CompletedProcess(argv, 0, versions[argv[0]], None)
        with patch.object(arm.platform, "mac_ver", return_value=("15.8.3", (), "")), \
                patch.object(arm.subprocess, "run", side_effect=success):
            data = arm.cohort(COHORT["runner_image_version"])
            self.assertEqual((data["clang_build"], data["xcode_build"], data["sdk_build"]),
                             ("clang-1700.6.3.2", "17A100", "25A100"))
            self.assertNotIn("/private", json.dumps(data))
        for outcome in (subprocess.TimeoutExpired(["version"], 4), OSError("/private"),
                        subprocess.CompletedProcess([], 1, b"24H241", None),
                        subprocess.CompletedProcess([], 0, b"x" * 2049, None),
                        subprocess.CompletedProcess([], 0, b"/private", None)):
            with patch.object(arm.subprocess, "run", side_effect=outcome if isinstance(outcome, Exception) else None,
                              return_value=outcome):
                bad = arm.cohort("private\nmarker")
                self.assertEqual(bad["runner_image_version"], arm.UNKNOWN)
                self.assertEqual(bad["clang_build"], arm.UNKNOWN)
                self.assertNotIn("private", json.dumps(bad))

    def test_unsupported_cli_has_a_single_bounded_json_line(self):
        if sys.platform == "darwin":
            self.skipTest("portable CLI negative test must not run a native fixture")
        process = subprocess.run([sys.executable, "-I", "-B", str(HERE / "appkit_arm.py"), "--disposable-mac",
                                  "--manual-proposal", "--arm", "foundation"], capture_output=True, timeout=10)
        self.assertEqual(process.returncode, 77)
        self.assertEqual(len(process.stdout.splitlines()), 1)
        self.assertLess(len(process.stdout), 1024)
        self.assertEqual(json.loads(process.stdout)["arm"], "foundation")

    def test_workflow_neither_skips_sibling_nor_accepts_failure(self):
        path = HERE.parents[3] / ".github/workflows/macos-xpc-independent-intel-arms-preview.yml"
        source = path.read_text()
        for word in ("fail-fast: false", "arm: [foundation, background-appkit]", "runs-on: macos-15-intel",
                     "timeout-minutes: 10", "persist-credentials: false", "github.run_attempt == '1'",
                     "contents: read"):
            self.assertIn(word, source)
        self.assertRegex(source, r"(?m)^ +base=[0-9a-f]{40}$")
        for word in ("needs:", "continue-on-error:", "GITHUB_OUTPUT", "workflow_dispatch", "upload-artifact",
                     "download-artifact", "permissions: write", "secrets.", "|| true"):
            self.assertNotIn(word, source)


if __name__ == "__main__":
    unittest.main()
