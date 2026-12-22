"""Portable checks, not a substitute for the signed Intel native run."""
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
SPEC = importlib.util.spec_from_file_location("native_paired_harness", HERE / "appkit_ab.py")
pair = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(pair)
native = pair.native
FLAGS = dict(native.diagnostic_schema.OBSERVATIONS)
HASHES = {"host": "a" * 64, "service": "b" * 64}


class PairTests(unittest.TestCase):
    def run_pair(self, measure):
        with patch.object(pair.sys, "argv", ["pair", "--disposable-mac", "--manual-proposal"]), \
                patch.object(pair.sys, "platform", "darwin"), patch.object(pair.platform, "machine", return_value="x86_64"), \
                patch.object(pair.platform, "mac_ver", return_value=("15.8.3", (), "")), \
                patch.object(native, "run_native", side_effect=measure), redirect_stdout(io.StringIO()) as stream:
            code = pair.main()
            return code, json.loads(stream.getvalue())

    def test_fixed_order_without_reuse_or_crossing_receipts(self):
        seen = []
        def complete(diag):
            self.assertFalse(diag.group3_atexit_enabled)
            self.assertIs(diag.phase, native.Phase.PREFLIGHT)
            seen.append(diag)
            diag.phase = native.Phase.CLEANUP
            return FLAGS, HASHES
        rc, out = self.run_pair(complete)
        self.assertEqual(rc, 0)
        self.assertEqual([d.background_appkit for d in seen], [False, True])
        self.assertIsNot(seen[0], seen[1])
        self.assertIs(out["ordinary_acceptance"], False)
        self.assertEqual(out["status"], "diagnostic-completed")
        self.assertEqual(out["gate"], "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED")
        with self.assertRaises(ValueError):
            native.diagnostic_schema.verify(json.dumps(out).encode(), 0, "x86_64", "15.8.3")

    def test_second_arm_runs_without_retry_and_cannot_cancel_first_failure(self):
        for fail_mode in (False, True):
            calls = []
            def exercise(diag):
                calls.append(diag.background_appkit)
                if diag.background_appkit is fail_mode:
                    diag.phase = native.Phase.LAUNCH
                    diag.launch = (native.LaunchKind.NONZERO, native.LaunchCase.CANCEL)
                    diag.bridge_receipt = native.BridgeObservation.MATCHED
                    raise RuntimeError("private stdout, path and raw bytes must not be printed")
                diag.phase = native.Phase.CLEANUP
                return FLAGS, HASHES
            rc, out = self.run_pair(exercise)
            self.assertEqual(calls, [False, True])
            self.assertEqual((rc, out["status"]), (1, "not-verified"))
            failed = out["arms"]["background-appkit" if fail_mode else "foundation"]
            self.assertEqual(failed, {"outcome": "failed", "phase": "launch-signed-host", "launch": {
                "kind": "open-nonzero-exit", "case": "cancel", "bridge_receipt": "bound-bridge-receipt-observed"}})
            self.assertNotIn("private stdout", json.dumps(out))

    def test_partial_unsupported_or_wrong_arch_never_green(self):
        def partial(diag):
            if diag.background_appkit:
                raise native.checked.Unavailable("not a native proof")
            diag.phase = native.Phase.CLEANUP
            # bool True cannot replace the integer explicit-apply count.
            return FLAGS | {"explicit_test_pty_apply": True}, HASHES
        rc, out = self.run_pair(partial)
        self.assertEqual(rc, 1)
        self.assertEqual(out["arms"]["foundation"]["outcome"], "invalid-completion")
        self.assertEqual(out["arms"]["background-appkit"]["outcome"], "not-run-baseline-ineligible")
        def unsupported_b(diag):
            if diag.background_appkit:
                raise native.checked.Unavailable("not a native proof")
            diag.phase = native.Phase.CLEANUP
            return FLAGS, HASHES
        rc, out = self.run_pair(unsupported_b)
        self.assertEqual(rc, 1)
        self.assertEqual(out["arms"]["background-appkit"]["outcome"], "unsupported")
        with patch.object(pair.sys, "argv", ["pair", "--disposable-mac", "--manual-proposal"]), \
                patch.object(pair.sys, "platform", "darwin"), patch.object(pair.platform, "machine", return_value="arm64"), \
                patch.object(native, "run_native") as run, redirect_stdout(io.StringIO()) as stream:
            self.assertEqual(pair.main(), 77)
            self.assertEqual(json.loads(stream.getvalue())["status"], "unsupported")
            run.assert_not_called()

    def test_post_pty_or_nonmatching_baseline_failure_cannot_start_b(self):
        for phase, launch, observation in (
                (native.Phase.BROKER, None, None),
                (native.Phase.LAUNCH, (native.LaunchKind.NONZERO, native.LaunchCase.STALE_SELECTION),
                 native.BridgeObservation.MATCHED),
                (native.Phase.LAUNCH, (native.LaunchKind.NONZERO, native.LaunchCase.CANCEL), None),
                (native.Phase.LAUNCH, (native.LaunchKind.TIMEOUT, native.LaunchCase.CANCEL), None)):
            seen = []
            def stopped(diag):
                seen.append(diag.background_appkit)
                diag.phase, diag.launch, diag.bridge_receipt = phase, launch, observation
                raise RuntimeError("do not retry")
            rc, out = self.run_pair(stopped)
            self.assertEqual(seen, [False])
            self.assertEqual((rc, out["status"]), (1, "not-verified"))
            self.assertEqual(out["arms"]["background-appkit"], {"outcome": "not-run-baseline-ineligible"})

    def test_mixed_or_arm_variant_is_refused_before_open_or_setup(self):
        for arch, observe in (("arm64", False), ("x86_64", True)):
            diag = native.Diagnostic(background_appkit=True, group3_atexit_enabled=observe)
            with patch.object(native.sys, "platform", "darwin"), patch.object(native.platform, "machine", return_value=arch), \
                    patch.object(native.platform, "mac_ver", return_value=("15.8.3", (), "")), \
                    patch.object(native, "Runner") as create:
                with self.assertRaises(native.checked.Unavailable):
                    native.run_native(diag)
                create.assert_not_called()

    def test_ordinary_cli_has_no_new_variant_switch(self):
        call = subprocess.run([sys.executable, "-I", "-B", str(HERE / "check.py"), "--help"],
                              check=True, capture_output=True, timeout=5)
        self.assertNotIn(b"background-appkit", call.stdout)
        self.assertIn(b"--observe-group3-atexit", call.stdout)

    def test_branches_use_identical_launch_contract_and_original_deadline(self):
        source = (HERE / "bridge.m").read_text()
        needle = "int main(int argc, char **argv) {"
        body = source[source.rindex(needle):]
        self.assertEqual(body.count("alarm(35);"), 1)
        self.assertLess(body.index("alarm(35);"), body.index("run_background_lifecycle("))
        self.assertEqual(body.count("exercise(group);"), 1)
        self.assertIn("if (status != 0) exit(status);", source)
        self.assertNotIn("[NSApp stop:", source)
        self.assertIn("applicationDidFinishLaunching:", source)
        self.assertIn("self.completed ? NSTerminateNow : NSTerminateCancel", source)
        self.assertIn("LSBackgroundOnly", source)


if __name__ == "__main__":
    unittest.main()
