"""Offline accepts exact receipts only; mocked data never counts as Mac proof."""
import copy
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
LOADER = importlib.util.spec_from_file_location("scoped_preview", HERE / "check_scoped_files_evidence.py")
CHECK = importlib.util.module_from_spec(LOADER)
LOADER.loader.exec_module(CHECK)
BASE = CHECK.owned_verifier()
VERSION = "15.8.3"


def success(machine="arm64"):
    return {"schema": CHECK.SCHEMA, "fixture_only": True, "platform": "darwin", "arch": machine,
            "os_version": VERSION, "backend": "apple-app-sandbox-xpc", "network_scope": "ipv4_loopback_only",
            "gate": BASE.GATE, "model_requests": 0, "provider_execution_verified": False,
            "per_task_workspace_scope_verified": False, "status": "verified",
            "unconfined_controls": "passed",
            "binary_sha256": {"host": "1" * 64, "service": "2" * 64, "owned_canary": "3" * 64},
            "observations": {**{key: values[0] for key, values in BASE.CONTROLS.items()},
                             "lifecycle": dict(BASE.LIFECYCLE), "owned_child": dict(BASE.OWNED),
                             "scoped_files": dict(CHECK.EXPECTED)}}


def failure(code, reason):
    return {key: value for key, value in success().items() if key in CHECK.BASE_KEYS} | {
        "status": "unsupported" if code == 77 else "failed", "reason": reason,
    }


def raw(report):
    return json.dumps(report, separators=(",", ":")).encode()


class GateTests(unittest.TestCase):
    def test_requires_exact_scope_and_old_activity_on_both_expected_native_architectures(self):
        for machine in ("arm64", "x86_64"):
            with self.subTest(machine=machine):
                report = success(machine)
                self.assertEqual(CHECK.validate(raw(report), 0, VERSION, machine), report)
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(raw(success("arm64")), 0, VERSION, "x86_64")
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(raw(success()), 0, "26.1", "arm64")
        for key in ("lifecycle", "owned_child", "private_temporary_write"):
            with self.subTest(missing=key), self.assertRaises(CHECK.Invalid):
                report = success()
                del report["observations"][key]
                CHECK.validate(raw(report), 0, VERSION, "arm64")

    def test_no_ack_old_receipt_or_missing_scope_observation(self):
        for key in CHECK.EXPECTED:
            with self.subTest(key=key), self.assertRaises(CHECK.Invalid):
                report = success()
                del report["observations"]["scoped_files"][key]
                CHECK.validate(raw(report), 0, VERSION, "arm64")
        old = success()
        old["schema"] = CHECK.LEGACY_SCHEMA
        del old["observations"]["scoped_files"]
        self.assertEqual(BASE.validate(raw(old), 0, VERSION, "arm64"), old)
        for report in (old, {"schema": CHECK.SCHEMA, "status": "verified"},
                       success() | {"model_requests": 1}, success() | {"provider_execution_verified": True},
                       success() | {"per_task_workspace_scope_verified": True}):
            with self.assertRaises(CHECK.Invalid):
                CHECK.validate(raw(report), 0, VERSION, "arm64")

    def test_refuses_wrong_numeric_types_duplicate_keys_and_raw_private_fields(self):
        for key, value in CHECK.EXPECTED.items():
            variants = (1, True, 2.0) if type(value) is int else (False, 1, "true")
            for changed in variants:
                with self.subTest(key=key, value=changed), self.assertRaises(CHECK.Invalid):
                    report = success()
                    report["observations"]["scoped_files"][key] = changed
                    CHECK.validate(raw(report), 0, VERSION, "arm64")
        report = success()
        report["observations"]["scoped_files"]["pid"] = 42
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(raw(report), 0, VERSION, "arm64")
        clean = raw(success())
        duplicate = clean.replace(b'"exact_inode_pairs":2', b'"exact_inode_pairs":2,"exact_inode_pairs":2', 1)
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(duplicate, 0, VERSION, "arm64")
        report = success()
        report["binary_sha256"]["service"] = report["binary_sha256"]["host"]
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(raw(report), 0, VERSION, "arm64")

    def test_failure_never_replayed_as_success_and_diagnostics_are_bounded(self):
        blocked = failure(77, "missing preinstalled tool: git")
        self.assertEqual(CHECK.validate(raw(blocked), 77, VERSION, "arm64"), blocked)
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(raw(blocked), 0, VERSION, "arm64")
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(raw(success()), 77, VERSION, "arm64")
        named = failure(1, "fixture host stopped at xpc-scoped-file-open")
        self.assertEqual(CHECK.validate(raw(named), 1, VERSION, "arm64"), named)
        raw_failure = failure(1, "/sensitive/not-printed")
        observed = CHECK.validate(raw(raw_failure), 1, VERSION, "arm64")
        self.assertNotIn("/sensitive", json.dumps(observed))
        leaked = raw_failure | {"secret": "do_not_emit"}
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(raw(leaked), 1, VERSION, "arm64")
        compiled = failure(1, "compile fixed owned canary: exit 1") | {
            "compiler": {"stage": "owned-canary", "truncated": False,
                         "items": [{"source": "toolchain", "line": 0, "column": 0, "kind": "undeclared-identifier"}]}}
        self.assertEqual(CHECK.validate(raw(compiled), 1, VERSION, "arm64"), compiled)
        unsafe = copy.deepcopy(compiled)
        unsafe["compiler"]["items"][0]["source"] = "/sensitive"
        with self.assertRaises(CHECK.Invalid):
            CHECK.validate(raw(unsafe), 1, VERSION, "arm64")

    def test_isolated_literal_cli_never_treats_77_as_green(self):
        with tempfile.TemporaryDirectory() as tmp:
            receipt = Path(tmp) / "receipt"
            args = [sys.executable, "-I", "-B", HERE / "check_scoped_files_evidence.py", receipt]
            for status in (0, 1, 77):
                report = success() if status == 0 else failure(status, "missing preinstalled tool: git")
                receipt.write_bytes(raw(report))
                ret = subprocess.run([*args, str(status), VERSION, "arm64"], capture_output=True, timeout=5)
                self.assertEqual(ret.returncode, status, ret.stderr)
                self.assertEqual(json.loads(ret.stdout), report)
            receipt.write_bytes(b" " * (CHECK.LIMIT + 1))
            ret = subprocess.run([*args, "0", VERSION, "arm64"], capture_output=True, timeout=5)
            self.assertEqual(ret.returncode, 1)
            self.assertEqual(ret.stdout, b"")
            target = receipt.with_name("target")
            target.write_bytes(raw(success()))
            receipt.unlink()
            receipt.symlink_to(target)
            ret = subprocess.run([*args, "0", VERSION, "arm64"], capture_output=True, timeout=5)
            self.assertEqual(ret.returncode, 1)
            self.assertEqual(ret.stdout, b"")


if __name__ == "__main__":
    unittest.main()
