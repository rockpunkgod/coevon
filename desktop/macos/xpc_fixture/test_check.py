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

    def test_lifecycle_receipt_is_distinct_exact_and_sanitized(self):
        proof = {
            "running_before_stop_bytes": 16, "stopped_before_finish": True, "stopped_fd_closed": True,
            "duplicate_stop_rejected": True, "stopped_finish_rejected": True, "retry_running_bytes": 16,
            "stale_round_rejected": True, "retry_finished_bytes": 32, "retry_fd_closed": True,
            "retry_completions": 1, "duplicate_finish_rejected": True,
        }
        report = valid() | {"lifecycle": proof}
        seen = fixture.receipt_observations(report, TOKEN, lifecycle=True)
        self.assertEqual(seen["lifecycle"], proof)
        self.assertNotIn(TOKEN, json.dumps(seen))
        self.assertFalse({"nonce", "host_pid", "service_pid", "peer_pid"} & seen.keys())
        with self.assertRaises(fixture.Failed):
            fixture.receipt_observations(report, TOKEN)
        with self.assertRaises(fixture.Failed):
            fixture.receipt_observations(valid(), TOKEN, lifecycle=True)
        mutations = ({"stopped_fd_closed": 1}, {"stopped_fd_closed": False}, {"retry_completions": True},
                     {"retry_completions": 0}, {"retry_finished_bytes": 16}, {"stale_round_rejected": False},
                     {"duplicate_finish_rejected": False}, {"process_path": "not allowed"})
        for changes in mutations:
            with self.subTest(changes=changes), self.assertRaises(fixture.Failed):
                fixture.receipt_observations(valid() | {"lifecycle": proof | changes}, TOKEN, lifecycle=True)
        with self.assertRaises(fixture.Failed):
            fixture.receipt_observations(report | {"lifecycle": {"retry_completions": 1}}, TOKEN, lifecycle=True)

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
            path.write_bytes(b'{"lifecycle": {"stopped_fd_closed": false, "stopped_fd_closed": true}}')
            with self.assertRaisesRegex(fixture.Failed, "invalid fixture receipt"):
                fixture.read_receipt(path)

    def test_pin_is_exact_single_signed_slice_and_not_a_team_wildcard(self):
        service = "io.github.rockpunkgod.Coevon.SandboxFixture.f" + TOKEN + ".Probe"
        signature = f"Identifier={service}\nCDHash={'AB' * 20}\n".encode("ascii")
        correct, wrong = fixture.peer_requirements(signature, service)
        self.assertEqual(correct, f'identifier "{service}" and cdhash H"{"ab" * 20}"')
        self.assertEqual(wrong, f'identifier "{service}" and cdhash H"0b{"ab" * 19}"')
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

    def test_compile_reports_only_synthetic_locations_and_fixed_kinds(self):
        probe = Path("/fixture-secret/probe.m")
        header = Path("/fixture-secret/DF123/FixtureInput.h")
        raw = (
            b"In file included from /do-not-log/include.h:1:\n"
            b"/fixture-secret/probe.m:145:11: error: use of undeclared identifier 'private_value'\n"
            b"/fixture-secret/DF123/FixtureInput.h:4:9: fatal error: private-header file not found\n"
            b"/sdk-secret/header.h:1:2: error: 'private_name' is deprecated [-Werror,-Wdeprecated-declarations]\n"
            b"ld: library 'private-name' not found\n"
            b"clang: error: linker command failed with exit code 1\n"
        )
        data = fixture.compiler_diagnostics(raw, False, "compile XPC service", probe, header)
        self.assertEqual(data, {"stage": "service", "truncated": True, "items": [
            {"source": "probe", "line": 145, "column": 11, "kind": "undeclared-identifier"},
            {"source": "generated-input", "line": 4, "column": 9, "kind": "missing-input"},
            {"source": "toolchain", "line": 0, "column": 0, "kind": "deprecated-api"},
            {"source": "toolchain", "line": 0, "column": 0, "kind": "missing-library"},
        ]})
        self.assertNotIn("private", json.dumps(data))
        self.assertNotIn("secret", json.dumps(data))
        truncated = fixture.compiler_diagnostics(
            bytes(probe) + b":300:5: error: call to undeclared function 'never_printed'",
            True, "compile peer-pinning fixture host", probe, header,
        )
        self.assertEqual(truncated, {"stage": "host", "truncated": True, "items": []})

    @unittest.skipUnless(os.name == "posix", "compiler capture uses an ordinary POSIX pipe")
    def test_compile_capture_is_bounded_and_preserves_a_nonzero_exit(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            probe, header = root / "probe.m", root / "FixtureInput.h"
            first = bytes(probe) + b":21:6: error: private source is incompatible with private input\n"
            code = ("import os,sys;"
                    f"os.write(2, {first!r});os.write(2,b'SECRET\\n' * 20000);sys.exit(3)")
            with self.assertRaises(fixture.CompilerFailed) as failure:
                fixture.compile_fixture([sys.executable, "-I", "-B", "-c", code],
                                        "compile XPC service", {}, root, probe, header, timeout=6)
            self.assertEqual(str(failure.exception), "compile XPC service: exit 3")
            self.assertEqual(failure.exception.diagnostics,
                             {"stage": "service", "truncated": True, "items": [
                                 {"source": "probe", "line": 21, "column": 6, "kind": "incompatible-type"},
                             ]})
            fixture.compile_fixture([sys.executable, "-I", "-B", "-c", "import os;os.write(2,b'private')"],
                                    "compile XPC service", {}, root, probe, header, timeout=6)
            with self.assertRaisesRegex(fixture.Failed, "timed out"):
                fixture.compile_fixture([sys.executable, "-I", "-B", "-c", "import time;time.sleep(2)"],
                                        "compile XPC service", {}, root, probe, header, timeout=0.1)

    @unittest.skipUnless(shutil.which("cc"), "requires a local C compiler")
    def test_xpc_entry_matches_the_connection_function_pointer_contract(self):
        # Exercise the real entrypoint declaration/call as C with a minimal
        # stand-in for Apple's types. Native SDK validation remains in Clang's
        # compile of probe.m; this does not simulate XPC or its sandbox.
        service = SCRIPT.with_name("probe.m").read_text(encoding="utf-8").split(
            "#ifdef FIXTURE_SERVICE\n", 1
        )[1].split("\n#else\n\n#include <libproc.h>", 1)[0]
        _, marker, handler = service.partition("static void fixture_accept_peer(")
        self.assertTrue(marker)
        signature, opening, _ = (marker + handler).partition("{")
        self.assertTrue(opening)
        _, assertion, entrypoint = service.partition("_Static_assert(")
        self.assertTrue(assertion)
        definitions = """typedef struct probe_connection *xpc_connection_t;
typedef struct probe_queue *dispatch_queue_t;
typedef void (*xpc_connection_handler_t)(xpc_connection_t);
extern void xpc_main(xpc_connection_handler_t);
extern dispatch_queue_t dispatch_queue_create(const char *, dispatch_queue_t);
extern unsigned int alarm(unsigned int);
#define DISPATCH_QUEUE_SERIAL ((dispatch_queue_t)0)
static dispatch_queue_t fixture_serial;
"""
        program = definitions + signature + "{ (void)peer; }\n" + assertion + entrypoint
        args = [shutil.which("cc"), "-Wall", "-Wextra", "-Werror", "-std=gnu11",
                "-x", "c", "-fsyntax-only", "-"]
        good = subprocess.run(args, input=program.encode("ascii"), capture_output=True, timeout=15)
        self.assertEqual(good.returncode, 0, good.stderr)
        wrong = program.replace("(*xpc_connection_handler_t)(xpc_connection_t)",
                                "(*xpc_connection_handler_t)(int)")
        bad = subprocess.run(args, input=wrong.encode("ascii"), capture_output=True, timeout=15)
        self.assertNotEqual(bad.returncode, 0)
        self.assertIn(b"XPC listener must use the SDK connection handler type", bad.stderr)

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

    @unittest.skipUnless(os.name == "posix" and shutil.which("cc"), "requires a POSIX C compiler")
    def test_synthetic_stop_releases_real_fd_and_retries_independently(self):
        with tempfile.TemporaryDirectory() as name:
            binary = Path(name) / "lifecycle"
            source = SCRIPT.with_name("test_lifecycle.c")
            compiled = subprocess.run(
                [shutil.which("cc"), "-std=c11", "-D_POSIX_C_SOURCE=200809L", "-Wall", "-Wextra", "-Werror",
                 source, "-o", binary], capture_output=True, timeout=15,
            )
            self.assertEqual(compiled.returncode, 0, compiled.stderr)
            result = subprocess.run([binary], capture_output=True, timeout=3)
            self.assertEqual(result.returncode, 0, result.stderr)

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
        for options in ([], ["--lifecycle"]):
            with self.subTest(options=options):
                launch = subprocess.run([sys.executable, "-I", "-B", SCRIPT, "--disposable-mac", *options],
                                        check=False, capture_output=True, timeout=5)
                self.assertEqual(launch.returncode, 77)
                report = json.loads(launch.stdout)
                self.assertEqual(report["schema"], fixture.LIFECYCLE_SCHEMA if options
                                 else "coevon.macos.app-sandbox-xpc-fixture.v1")
                self.assertEqual(report["status"], "unsupported")
                self.assertEqual(report["gate"], fixture.GATE)
                self.assertFalse(report["provider_execution_verified"])
                self.assertEqual(report["model_requests"], 0)
                self.assertNotIn("observations", report)


if __name__ == "__main__":
    unittest.main()
