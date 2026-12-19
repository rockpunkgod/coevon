"""Portable tests for the oracle, not for Apple's sandbox."""
import errno
import importlib.util
import json
import os
from pathlib import Path
import plistlib
import shutil
import socket
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).with_name("check.py")
loader = importlib.util.spec_from_file_location("coevon_xpc_fixture_check", SCRIPT)
fixture = importlib.util.module_from_spec(loader)
loader.loader.exec_module(fixture)
TOKEN = "0123456789abcdef" * 2


def valid():
    return {
        "nonce": TOKEN, "host_pid": 100, "service_pid": 101, "peer_pid": 100,
        "signed_service_verified": True, "wrong_service_requirement_rejected": True,
        "malformed_requests_rejected": True,
        "fd_read": 0, "fd_write": errno.EBADF, "ungranted_path_read": errno.EACCES,
        "sibling_read": errno.EPERM, "sibling_write": errno.EACCES,
        "ipv4_loopback_connect": errno.EPERM, "private_temporary_write": 0,
    }


class Results(unittest.TestCase):
    def test_positive_only_with_exact_failure_modes(self):
        report = fixture.receipt_observations(valid(), TOKEN)
        self.assertEqual(report["fd_read"], "ok")
        self.assertEqual(report["fd_write"], "EBADF")
        self.assertEqual(report["ipv4_loopback_connect"], "EPERM")
        self.assertEqual(set(report), set(fixture.NAMES + fixture.CHECK_FIELDS))

    def test_reject_corrupt_and_out_of_scope_receipts(self):
        mutations = (
            {"nonce": "other"}, {"service_pid": 100}, {"peer_pid": 105},
            {"service_pid": True}, {"private_temporary_write": 1}, {"fd_read": True},
            {"fd_write": 0}, {"fd_write": errno.EACCES}, {"ungranted_path_read": 0},
            {"sibling_read": errno.ENOENT}, {"sibling_write": 0},
            {"ipv4_loopback_connect": errno.ECONNREFUSED}, {"ipv4_loopback_connect": 0},
            {"signed_service_verified": False}, {"signed_service_verified": 1},
            {"wrong_service_requirement_rejected": False}, {"malformed_requests_rejected": False},
            {"untrusted_extra": "not part of the fixed receipt"},
        )
        for changes in mutations:
            with self.subTest(changes=changes), self.assertRaises(fixture.Failed):
                fixture.receipt_observations(valid() | changes, TOKEN)
        missing = valid()
        del missing["fd_read"]
        with self.assertRaises(fixture.Failed):
            fixture.receipt_observations(missing, TOKEN)

    @unittest.skipUnless(os.name == "posix", "fixture uses POSIX owned files")
    def test_bounded_fixed_failure_metadata_only(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            path = root / "xpc-result.json"
            failure = root / "host-failure"
            with self.assertRaisesRegex(fixture.Failed, "did not return"):
                fixture.read_receipt(path)
            failure.write_text("sensitive string not allowed", encoding="utf-8")
            with self.assertRaisesRegex(fixture.Failed, "did not return"):
                fixture.read_receipt(path)
            failure.write_text("xpc-service-identity", encoding="utf-8")
            with self.assertRaisesRegex(fixture.Failed, "stopped at xpc-service-identity"):
                fixture.read_receipt(path)
            path.write_bytes(b"x" * 4097)
            with self.assertRaisesRegex(fixture.Failed, "unexpected fixture receipt"):
                fixture.read_receipt(path)
            path.unlink()
            target = root / "elsewhere"
            target.write_text(json.dumps(valid()), encoding="utf-8")
            path.symlink_to(target)
            with self.assertRaisesRegex(fixture.Failed, "safely"):
                fixture.read_receipt(path)
            path.unlink()
            path.write_text(json.dumps(valid()), encoding="utf-8")
            self.assertEqual(fixture.read_receipt(path), valid())

    def test_pin_is_exact_single_signed_slice_and_not_a_team_wildcard(self):
        service = "io.github.rockpunkgod.Coevon.SandboxFixture.f" + TOKEN + ".Probe"
        signature = f"Identifier={service}\nCDHash={'AB' * 20}\n".encode("ascii")
        correct, wrong = fixture.peer_requirements(signature, service)
        self.assertEqual(correct, f'identifier "{service}" and cdhash H\'{"ab" * 20}\'')
        self.assertEqual(wrong, f'identifier "{service}" and cdhash H\'0b{"ab" * 19}\'')
        for output, name in (
            (signature + b"CDHash=unexpected\n", service),
            (signature + f"CDHash={'a' * 40}\n".encode("ascii"), service),
            (signature.replace(b"CDHash=", b"CandidateCDHash="), service),
            (signature.replace(b"Identifier=", b"SomeIdentifier="), service),
            (signature.replace(b"AB", b"ZZ"), service),
            (signature, service + '" or true'),
            (signature.replace(service.encode(), b"other"), service),
            (signature + (b"x" * 16384), service),
        ):
            with self.subTest(name=name, size=len(output)), self.assertRaises(fixture.Failed):
                fixture.peer_requirements(output, name)

    def test_signed_profile_must_be_exact(self):
        expected = {"com.apple.security.app-sandbox": True}
        bundle = Path("synthetic.xpc")
        with patch.object(fixture, "tool", side_effect=[b"", plistlib.dumps(expected)]):
            fixture.verify_entitlements(bundle, expected, Path("."), {})
        for granted in (expected | {"com.apple.security.network.client": True},
                        {"com.apple.security.app-sandbox": 1}, {}):
            with self.subTest(granted=granted), \
                    patch.object(fixture, "tool", side_effect=[b"", plistlib.dumps(granted)]), \
                    self.assertRaisesRegex(fixture.Failed, "entitlement mismatch"):
                fixture.verify_entitlements(bundle, expected, Path("."), {})

    @unittest.skipUnless(shutil.which("cc"), "requires a local C compiler")
    def test_compiled_synthetic_path_roundtrips(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            value = str(root / '验收 folder "with quotes"')
            source, binary = root / "literal.c", root / "literal"
            source.write_text(
                "#include <stdio.h>\nint main(void) { return puts(" +
                fixture.fixed_c_string(value) + ") < 0; }\n", encoding="ascii")
            subprocess.run([shutil.which("cc"), "-Wall", "-Werror", source, "-o", binary],
                           check=True, capture_output=True, timeout=15)
            self.assertEqual(subprocess.check_output([binary], timeout=3), os.fsencode(value) + b"\n")

    def test_control_really_reaches_same_private_listener(self):
        with tempfile.TemporaryDirectory() as name, \
                socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listener:
            root = Path(name)
            (root / "allowed").write_bytes(TOKEN.encode("ascii"))
            (root / "sibling").write_bytes(TOKEN.encode("ascii"))
            listener.bind(("127.0.0.1", 0))
            listener.listen(4)
            listener.settimeout(2)
            fixture.control(root, listener, TOKEN.encode("ascii"), "before")
            fixture.control(root, listener, TOKEN.encode("ascii"), "after")
            self.assertEqual({p.name for p in root.iterdir()}, {"allowed", "sibling"})

    @unittest.skipIf(sys.platform == "darwin", "native fixture is not exercised by the portable suite")
    def test_nonnative_never_reported_as_verified(self):
        launch = subprocess.run([sys.executable, "-I", "-B", SCRIPT, "--disposable-mac"],
                                check=False, capture_output=True, timeout=5)
        self.assertEqual(launch.returncode, 77)
        report = json.loads(launch.stdout)
        self.assertEqual(report["status"], "unsupported")
        self.assertEqual(report["gate"], fixture.GATE)
        self.assertFalse(report["provider_execution_verified"])


if __name__ == "__main__":
    unittest.main()
