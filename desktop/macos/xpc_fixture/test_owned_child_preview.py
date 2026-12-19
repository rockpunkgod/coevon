"""Offline verification of the exact preview receipt validator."""
import errno
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
VERIFIER = HERE / "check_owned_child_evidence.py"
CHECK = runpy.run_path(str(VERIFIER))
FIXTURE = runpy.run_path(str(HERE / "test_owned_child.py"))
TOKEN = FIXTURE["TOKEN"]
VERSION = "15.6.1"


def record(status="verified", machine="arm64"):
    result = {
        "schema": "coevon.macos.app-sandbox-xpc-fixture.owned-child.v1",
        "fixture_only": True, "platform": "darwin", "arch": machine, "os_version": VERSION,
        "backend": "apple-app-sandbox-xpc", "network_scope": "ipv4_loopback_only",
        "gate": "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED", "model_requests": 0, "provider_execution_verified": False,
        "per_task_workspace_scope_verified": False, "status": status,
    }
    if status == "verified":
        proof = FIXTURE["FIXTURE"].receipt_observations(FIXTURE["raw_receipt"](), TOKEN, owned_child=True)
        result.update(observations=proof, unconfined_controls="passed",
                      binary_sha256={"host": "a" * 64, "service": "b" * 64, "owned_canary": "c" * 64})
    return result


class PreviewEvidence(unittest.TestCase):
    def check(self, packet, status=0, machine="arm64"):
        raw = json.dumps(packet).encode("ascii") if type(packet) is dict else packet
        return CHECK["validate"](raw, status, VERSION, machine)

    def rejects(self, packet, status=0, machine="arm64"):
        with self.assertRaisesRegex(CHECK["Invalid"], "No valid bounded owned-child fixture evidence"):
            self.check(packet, status, machine)

    def test_arm_and_intel_exact_fixture_shapes(self):
        for machine in ("arm64", "x86_64"):
            with self.subTest(machine=machine):
                packet = record(machine=machine)
                self.assertEqual(self.check(packet, machine=machine), packet)
                self.assertNotIn(TOKEN, json.dumps(packet))

    def test_refuse_legacy_status_only_permissions_and_false_attestation(self):
        packet = record()
        for changed in (
            {"schema": "coevon.macos.app-sandbox-xpc-fixture.v1"},
            {"schema": "coevon.macos.app-sandbox-xpc-fixture.lifecycle.v1"},
            {"per_task_workspace_scope_verified": True}, {"per_task_workspace_scope_verified": 0},
            {"provider_execution_verified": True}, {"model_requests": False}, {"fixture_only": False},
            {"platform": "linux"}, {"arch": "x86_64"}, {"os_version": "26.0"},
            {"raw_pid": 234}, {"unconfined_controls": None},
            {"binary_sha256": {"host": "a" * 64, "service": "b" * 64}},
            {"binary_sha256": {"host": "a" * 64, "service": "a" * 64, "owned_canary": "c" * 64}},
            {"binary_sha256": packet["binary_sha256"] | {"owned_canary": "not a digest"}},
        ):
            with self.subTest(changed=changed):
                self.rejects(packet | changed)
        for field in packet:
            self.rejects({k: v for k, v in packet.items() if k != field})
        self.rejects(packet, status=77)
        self.rejects(packet, status=1)
        self.rejects(packet, status=2)

    def test_every_typed_lifecycle_and_child_field_including_independent_exit_required(self):
        packet = record()
        observations = packet["observations"]
        for group in ("lifecycle", "owned_child"):
            for key, expected in observations[group].items():
                wrong_type = 1 if type(expected) is bool else float(expected)
                wrong_value = False if type(expected) is bool else expected + 1
                for negative in (wrong_type, wrong_value):
                    with self.subTest(group=group, key=key, negative=negative):
                        changed = observations | {group: observations[group] | {key: negative}}
                        self.rejects(packet | {"observations": changed})
                missing = {k: v for k, v in observations[group].items() if k != key}
                self.rejects(packet | {"observations": observations | {group: missing}})
        self.rejects(packet | {"observations": observations | {"owned_child": {"stopped_after_sigterm_reaped": True}}})
        self.rejects(packet | {"observations": observations | {"owned_child": observations["owned_child"] | {"pid": 200}}})
        self.rejects(packet | {"observations": observations | {"ipv4_loopback_connect": "ECONNREFUSED"}})

    def test_malformed_bounded_and_duplicate_inputs_are_refused(self):
        raw = json.dumps(record()).encode("ascii")
        self.rejects(raw + b" " * 8193)
        self.rejects(b"")
        self.rejects(b"null")
        self.rejects(b'{"fixture_only": false, ' + raw[1:])
        self.rejects(raw.replace(b'"external_stop_exit_event": true',
                                 b'"external_stop_exit_event": false, "external_stop_exit_event": true'))

    def test_failure_receipts_sanitize_paths_and_never_upgrade(self):
        unsupported = record("unsupported")
        failed = record("failed")
        with tempfile.TemporaryDirectory() as name:
            report = Path(name) / "report.json"
            report.write_text(json.dumps(unsupported | {"reason": "/private/machine/path", "pid": 999}))
            result = subprocess.run([sys.executable, "-I", "-B", VERIFIER, report, "77", VERSION, "arm64"],
                                    capture_output=True, check=False, timeout=3)
            self.assertEqual(result.returncode, 77)
            self.assertEqual(json.loads(result.stdout), unsupported | {
                "reason": "native owned-child fixture failed or unavailable (details withheld)"})
            link = report.with_name("link")
            link.symlink_to(report)
            result = subprocess.run([sys.executable, "-I", "-B", VERIFIER, link, "77", VERSION, "arm64"],
                                    capture_output=True, check=False, timeout=3)
            self.assertEqual(result.returncode, 1)
            self.assertFalse(result.stdout)
        exact = failed | {"reason": "fixture host stopped at xpc-child-stop-exit-evidence"}
        self.assertEqual(self.check(exact, status=1), exact)
        row = {"source": "probe", "line": 39, "column": 12, "kind": "incompatible-type"}
        compiler = {"stage": "owned-canary", "truncated": False, "items": [row]}
        signed_error = failed | {"reason": "compile fixed owned canary: exit 1", "compiler": compiler}
        self.assertEqual(self.check(signed_error, status=1), signed_error)
        self.rejects(signed_error | {"compiler": compiler | {"items": [row | {"line": True}]}}, status=1)
        self.rejects(signed_error | {"compiler": compiler | {"items": [row | {"path": "private"}]}}, status=1)


if __name__ == "__main__":
    unittest.main()
