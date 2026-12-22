"""Offline owned-child checks; no Apple signatures, IPC or sandbox are simulated."""
import errno
import importlib.util
import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
LOADER = importlib.util.spec_from_file_location("owned_child_check", HERE / "check.py")
FIXTURE = importlib.util.module_from_spec(LOADER)
LOADER.loader.exec_module(FIXTURE)
TOKEN = "0123456789abcdef" * 2
SERVICE = f"io.github.rockpunkgod.Coevon.SandboxFixture.f{TOKEN}.Probe"
CANARY_ID = SERVICE + ".OwnedCanary"


def raw_receipt():
    return {
        "nonce": TOKEN, "host_pid": 100, "service_pid": 101, "peer_pid": 100,
        "signed_service_verified": True, "wrong_service_requirement_rejected": True,
        "malformed_requests_rejected": True,
        "fd_read": 0, "fd_write": errno.EBADF, "ungranted_path_read": errno.EACCES,
        "sibling_read": errno.EPERM, "sibling_write": errno.EACCES,
        "ipv4_loopback_connect": errno.EPERM, "private_temporary_write": 0,
        "lifecycle": dict(FIXTURE.LIFECYCLE_FIELDS),
        "owned_child": {
            "both_scoped_read_only_progress_bytes": 2, "stopped_after_sigterm_reaped": True,
            "stopped_pipe_eof_without_output": True, "external_stop_exit_event": True,
            "retry_distinct_child": True, "retry_normal_reaped_with_done": True,
            "external_finish_exit_event": True,
        },
    }


class OwnedChildTests(unittest.TestCase):
    def test_requires_independent_exit_and_complete_evidence_not_only_ack(self):
        report = raw_receipt()
        seen = FIXTURE.receipt_observations(report, TOKEN, owned_child=True)
        self.assertEqual(seen["owned_child"], report["owned_child"])
        self.assertNotIn(TOKEN, json.dumps(seen))
        self.assertFalse({"pid", "host_pid", "service_pid", "peer_pid", "path"} & seen.keys())
        with self.assertRaises(FIXTURE.Failed):
            FIXTURE.receipt_observations(report, TOKEN, lifecycle=True)
        without = dict(report)
        del without["owned_child"]
        with self.assertRaises(FIXTURE.Failed):
            FIXTURE.receipt_observations(without, TOKEN, owned_child=True)
        for key, value in report["owned_child"].items():
            for wrong in ((1, False) if type(value) is bool else (True, 1, 2.0)):
                with self.subTest(key=key, wrong=wrong), self.assertRaises(FIXTURE.Failed):
                    changed = report["owned_child"] | {key: wrong}
                    FIXTURE.receipt_observations(report | {"owned_child": changed}, TOKEN, owned_child=True)
        with self.assertRaises(FIXTURE.Failed):
            FIXTURE.receipt_observations(
                report | {"owned_child": report["owned_child"] | {"pid": 200}}, TOKEN, owned_child=True)

    def test_fixed_canary_build_has_exact_nested_path_identifier_and_profile(self):
        metadata = f"Identifier={CANARY_ID}\nCDHash={'AB' * 20}\n".encode()
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            worker = root / "SandboxFixture.app/Contents/XPCServices/Probe.xpc/Contents/MacOS/Probe"
            with patch.object(FIXTURE, "compile_fixture") as compile_step, \
                    patch.object(FIXTURE, "tool", side_effect=[b"", metadata]) as tool, \
                    patch.object(FIXTURE, "verify_entitlements") as verify:
                canary, entitlements, requirement = FIXTURE.fixed_owned_canary(worker, SERVICE, root, {}, root / "FixtureInput.h")
            self.assertEqual(canary, worker.with_name("OwnedCanary"))
            self.assertEqual(compile_step.call_args.args[0][-3:], [HERE / "owned_canary.c", "-o", canary])
            self.assertEqual(tool.call_args_list[0].args[0][-3], "--entitlements")
            self.assertEqual(tool.call_args_list[0].args[0][-1], canary)
            self.assertEqual(entitlements, {"com.apple.security.app-sandbox": True, "com.apple.security.inherit": True})
            verify.assert_called_once_with(canary, entitlements, root, {})
            self.assertEqual(plistlib.loads((root / "owned-canary-entitlements.plist").read_bytes()), entitlements)
            self.assertEqual(requirement, f'identifier "{CANARY_ID}" and cdhash H"{"ab" * 20}"')
        with self.assertRaises(FIXTURE.Failed):
            FIXTURE.peer_requirements(metadata, CANARY_ID)
        with self.assertRaises(FIXTURE.Failed):
            FIXTURE.single_signed_digest(metadata + b"CDHash=foreign\n", CANARY_ID,
                                         ".Probe.OwnedCanary", "invalid")

    @unittest.skipUnless(os.name == "posix" and shutil.which("cc"), "requires a POSIX C compiler")
    def test_actual_owned_posix_child_stop_reap_and_negative_controls(self):
        cc = shutil.which("cc")
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            binary = root / "test-owned-child"
            flags = ["-std=c11", "-D_POSIX_C_SOURCE=200809L", "-Wall", "-Wextra", "-Werror", "-pedantic"]
            step = subprocess.run([cc, *flags, HERE / "test_owned_child.c", "-o", binary],
                                  capture_output=True, timeout=15)
            self.assertEqual(step.returncode, 0, step.stderr)
            step = subprocess.run([binary], capture_output=True, timeout=5)
            self.assertEqual(step.returncode, 0, step.stderr)
            header = root / "FixtureInput.h"
            header.write_text(f'#define FIXTURE_ROOT {FIXTURE.fixed_c_string(root)}\n'
                              f'#define FIXTURE_NONCE "{TOKEN}"\n'
                              '#define FIXTURE_PORT 1\n#define FIXTURE_DEV 1ULL\n#define FIXTURE_INO 1ULL\n',
                              encoding="ascii")
            # Darwin exposes O_NOFOLLOW in the same namespace as the real canary build.
            feature = "-D_DARWIN_C_SOURCE" if sys.platform == "darwin" else "-D_POSIX_C_SOURCE=200809L"
            canary_flags = [feature if flag == "-D_POSIX_C_SOURCE=200809L" else flag for flag in flags]
            step = subprocess.run([cc, *canary_flags, "-fsyntax-only", "-include", header, HERE / "owned_canary.c"],
                                  capture_output=True, timeout=15)
            self.assertEqual(step.returncode, 0, step.stderr)

    @unittest.skipIf(sys.platform == "darwin", "portable negative check only")
    def test_nonnative_is_non_green_even_with_owned_child_opt_in(self):
        args = [sys.executable, "-I", "-B", HERE / "check.py", "--disposable-mac", "--owned-child"]
        result = subprocess.run(args, capture_output=True, timeout=5)
        self.assertEqual(result.returncode, 77)
        receipt = json.loads(result.stdout)
        self.assertEqual(receipt["schema"], FIXTURE.OWNED_CHILD_SCHEMA)
        self.assertEqual(receipt["status"], "unsupported")
        self.assertEqual(receipt["model_requests"], 0)
        self.assertEqual(receipt["gate"], FIXTURE.GATE)
        self.assertIs(receipt["provider_execution_verified"], False)
        self.assertIs(receipt["per_task_workspace_scope_verified"], False)
        self.assertNotIn("observations", receipt)
        refused = subprocess.run([*args, "--lifecycle"], capture_output=True, timeout=5)
        self.assertEqual(refused.returncode, 2)
        self.assertEqual(refused.stdout, b"")


if __name__ == "__main__":
    unittest.main()
