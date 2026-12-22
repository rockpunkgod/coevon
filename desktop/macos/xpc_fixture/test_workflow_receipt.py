"""Exercise the exact bounded lifecycle receipt gate in the opt-in workflow."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import textwrap
import unittest

WORKFLOW = Path(__file__).resolve().parents[3] / ".github/workflows/macos-xpc-fixture-preview.yml"
VERSION = "15.6.1"
SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.lifecycle.v1"
GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
EXPECTED = {
    "running_before_stop_bytes": 16, "stopped_before_finish": True, "stopped_fd_closed": True,
    "duplicate_stop_rejected": True, "stopped_finish_rejected": True, "retry_running_bytes": 16,
    "stale_round_rejected": True, "retry_finished_bytes": 32, "retry_fd_closed": True,
    "retry_completions": 1, "duplicate_finish_rejected": True,
}
BASE_OBSERVATIONS = {
    "fd_read": "ok", "fd_write": "EBADF", "ungranted_path_read": "EACCES",
    "sibling_read": "EPERM", "sibling_write": "EACCES", "ipv4_loopback_connect": "EPERM",
    "private_temporary_write": "ok", "signed_service_verified": "os_checked_on_same_connection",
    "wrong_service_requirement_rejected": "os_rejected_before_any_descriptor",
    "malformed_requests_rejected": "bad_count_nonce_length_nonce_type_fd_type",
}


def workflow_script():
    source = WORKFLOW.read_text(encoding="utf-8")
    matches = re.findall(r"(?m)^        run: \|\n((?: {10}[^\n]*\n|\n)+)", source)
    if len(matches) != 1:
        raise AssertionError("Expected the single checked shell block")
    return textwrap.dedent(matches[0])


def verifier_script():
    shell = workflow_script()
    matches = re.findall(r"(?ms)<<'PY'\n(.*?)^PY$", shell)
    if len(matches) != 1:
        raise AssertionError("Expected the exact workflow verifier heredoc")
    return matches[0]


def envelope(status="verified", machine="arm64"):
    return {"schema": SCHEMA, "fixture_only": True, "platform": "darwin", "arch": machine, "os_version": VERSION,
            "backend": "apple-app-sandbox-xpc", "network_scope": "ipv4_loopback_only", "gate": GATE,
            "model_requests": 0, "provider_execution_verified": False, "status": status}


def positive(machine="arm64"):
    return envelope(machine=machine) | {
        "observations": BASE_OBSERVATIONS | {"lifecycle": dict(EXPECTED)},
        "binary_sha256": {"host": "0" * 64, "service": "a" * 64},
        "unconfined_controls": "passed",
    }


class WorkflowEvidence(unittest.TestCase):
    def evaluate(self, receipt, code=0, machine="arm64"):
        raw = json.dumps(receipt).encode("utf-8") if type(receipt) is dict else receipt
        with tempfile.TemporaryDirectory() as directory:
            report = Path(directory) / "receipt.json"
            report.write_bytes(raw)
            return subprocess.run([sys.executable, "-I", "-B", "-c", verifier_script(),
                                   str(report), str(code), VERSION, machine],
                                  capture_output=True, text=True, check=False, timeout=5)

    def denied(self, receipt, code=0, machine="arm64"):
        result = self.evaluate(receipt, code, machine)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("No valid bounded XPC fixture evidence.", result.stderr)
        self.assertEqual(result.stdout, "")

    def test_literal_fixture_scope_and_explicit_head_opt_in(self):
        script = workflow_script()
        self.assertEqual(script.count("check.py --disposable-mac --lifecycle"), 1)
        self.assertIn('git diff --quiet --no-ext-diff HEAD^ HEAD -- "$path"', script)
        self.assertIn("if (( changed != 1 ));", script)
        self.assertIn('test "$(git rev-parse HEAD)" = "$GITHUB_SHA"', script)
        self.assertIn('RUNNER_ENVIRONMENT:-}" = github-hosted', script)
        self.assertIn('test "$(uname -m)" = "$EXPECTED_MACHINE"', script)
        source = WORKFLOW.read_text(encoding="utf-8")
        self.assertIn("macos-15-intel, machine: x86_64", source)
        self.assertIn("macos-15, machine: arm64", source)
        self.assertIn("persist-credentials: false", source)
        self.assertNotIn("upload-artifact", source)

    def test_exact_receipts_both_architectures(self):
        for machine in ("arm64", "x86_64"):
            with self.subTest(machine=machine):
                receipt = positive(machine)
                result = self.evaluate(receipt, machine=machine)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(json.loads(result.stdout), receipt)

    def test_legacy_zero_no_evidence_and_mismatched_platform_fail(self):
        legacy = positive() | {"schema": "coevon.macos.app-sandbox-xpc-fixture.v1",
                               "observations": dict(BASE_OBSERVATIONS)}
        for receipt in (legacy, envelope(), b"", b"[]", b"null",
                        positive() | {"model_requests": False},
                        positive() | {"provider_execution_verified": True},
                        positive() | {"source_path": "not allowed"},
                        positive() | {"unconfined_controls": "timeout"},
                        positive() | {"binary_sha256": {"host": "a" * 64}},
                        positive() | {"observations": BASE_OBSERVATIONS | {"lifecycle": EXPECTED,
                                      "extra_path": "private"}}):
            with self.subTest(receipt=receipt):
                self.denied(receipt)
        self.denied(positive(), machine="x86_64")
        self.denied(positive(), code=1)
        self.denied(positive(), code=77)
        self.denied(positive(), code=2)

    def test_all_lifecycle_values_are_mandatory_and_strictly_typed(self):
        for key, value in EXPECTED.items():
            for case, observation in (
                ("missing", {k: v for k, v in EXPECTED.items() if k != key}),
                ("type", EXPECTED | {key: 1 if type(value) is bool else float(value)}),
                ("value", EXPECTED | {key: False if type(value) is bool else value + 1}),
            ):
                with self.subTest(key=key, probe=case):
                    self.denied(positive() | {"observations": BASE_OBSERVATIONS | {"lifecycle": observation}})
        self.denied(positive() | {"observations": BASE_OBSERVATIONS | {"lifecycle": EXPECTED | {"extra": True}}})

    def test_unbounded_and_duplicate_receipts_fail(self):
        raw = json.dumps(positive()).encode("utf-8")
        self.denied(raw + (b" " * 8193))
        self.denied(raw.replace(b'"stopped_fd_closed": true',
                                b'"stopped_fd_closed": false, "stopped_fd_closed": true'))
        self.denied(b'{"status": "failed", ' + raw[1:])

    def test_failure_and_unsupported_remain_red_with_bounded_diagnostics(self):
        fail = envelope("failed") | {"reason": "fixture host stopped at xpc-lifecycle-stop"}
        result = self.evaluate(fail, code=1)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(json.loads(result.stdout), fail)
        unsupported = envelope("unsupported")
        result = self.evaluate(unsupported | {"reason": "/arbitrary/private/log", "path": "/do/not/emit"}, code=77)
        self.assertEqual(result.returncode, 77)
        self.assertEqual(json.loads(result.stdout), unsupported | {
            "reason": "native fixture refused or unavailable (details withheld)"})
        row = {"source": "toolchain", "line": 0, "column": 0, "kind": "incompatible-type"}
        compiler = {"stage": "service", "truncated": True, "items": [row]}
        failed_compile = envelope("failed") | {"reason": "compile XPC service: exit 1", "compiler": compiler}
        result = self.evaluate(failed_compile, code=1)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(json.loads(result.stdout), failed_compile)
        self.denied(failed_compile | {"compiler": compiler | {"items": [row | {"path": "private"}]}}, code=1)


if __name__ == "__main__":
    unittest.main()
