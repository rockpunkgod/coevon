"""Status/exit agreement for the native preview diagnostic, not proof of confinement."""
import copy
from contextlib import redirect_stdout, redirect_stderr
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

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


    def test_public_mac_silent_abort_keeps_fixed_launch_and_control_facts(self):
        secret = "/private/home/synthetic-secret.dmp"
        report = dict(self.mac_report(), status="failed", reason=secret, os_version="15.8.3")
        report["unexpected"] = {"body": secret}
        del report["observations"]["workspace_write"]
        del report["observations"]["control_after"]
        report["launch_failure"] = {
            "phase": "read_only", "tool": "sandbox-exec", "returncode": -6, "signal": "SIGABRT",
            "pid": 123456789, "stderr_bytes": 0, "stdout_bytes": 0, "stderr": secret,
            "worker_markers": ["parent-main", secret, "parent-main", "child-files"], "stdout_roles": ["parent"],
            "native_crash": {
                "status": "matched", "exception": "EXC_CRASH", "signal": "SIGABRT",
                "startup_context_unavailable": {"termination": "unrecognized_namespace",
                                                "frames": "no_recognized_marker"},
                "stack": [secret], "namespace": secret, "code": 123456789,
            },
            "stock_launcher_control": {"bare": {"status": "returned_zero"},
                                       "sandboxed": {"status": "returned_zero", "error": secret}},
            "strict_startup_controls": {
                "stock": {"status": "failed", "launch_failure": {"phase": "strict_startup_stock",
                                                                 "returncode": -6, "signal": "SIGABRT"}},
                "worker": {"status": "failed", "launch_failure": {"phase": "strict_startup_worker",
                                                                  "returncode": -6, "signal": "SIGABRT"}},
                "stock_worktree_tmpdir": {"status": "returned_zero", "path": secret},
                "unrecognized": {"status": secret},
            },
        }
        status = classify(report, 1, "macos-arm64")
        public = module.public_receipt(report, status, "macos-arm64")
        self.assertEqual(classify(public, 1, "macos-arm64"), "failed")
        launch = public["launch_failure"]
        self.assertEqual((launch["phase"], launch["signal"], launch["returncode"],
                          launch["stdout_bytes"], launch["stderr_bytes"]),
                         ("read_only", "SIGABRT", -6, 0, 0))
        self.assertEqual(launch["native_crash"]["startup_context_unavailable"],
                         {"termination": "unrecognized_namespace", "frames": "no_recognized_marker"})
        self.assertEqual(launch["worker_markers"], ["parent-main", "child-files"])
        self.assertEqual(launch["stdout_roles"], ["parent"])
        self.assertEqual(launch["stock_launcher_control"]["sandboxed"], {"status": "returned_zero"})
        controls = launch["strict_startup_controls"]
        self.assertEqual(set(controls), {"stock", "worker", "stock_worktree_tmpdir"})
        self.assertEqual(controls["stock"]["launch_failure"]["signal"], "SIGABRT")
        self.assertEqual(controls["stock_worktree_tmpdir"], {"status": "returned_zero"})
        self.assertNotIn("workspace_write", public["observations"])
        self.assertNotIn(secret, json.dumps(public))
        self.assertNotIn("123456789", json.dumps(public))
        self.assertNotIn("pid", launch)
        self.assertNotIn("stack", launch["native_crash"])

    def test_public_mac_exec_witness_is_fixed_and_not_a_success(self):
        marker = {"category": "exec_reported", "basis": "termination_namespace"}
        crash = {"status": "matched", "exception": "EXC_CRASH", "signal": "SIGABRT"}
        secret = "/private/synthetic-exec-indicator"
        for arch in ("x86_64", "arm64"):
            for basis in ("termination_namespace", "faulting_startup_frame", None):
                with self.subTest(arch=arch, basis=basis):
                    label = "macos-" + arch
                    context = {"category": "exec_reported", "detail": secret}
                    if basis is not None:
                        context["basis"] = basis
                    private = crash | {"namespace": "EXEC", "code": 123456789,
                                       "indicator": secret, "startup_context": context}
                    failure = {"phase": "read_only", "tool": "sandbox-exec", "returncode": -6,
                               "signal": "SIGABRT", "native_crash": private}
                    report = dict(self.mac_report(), arch=arch, status="failed", reason=secret, launch_failure=failure)
                    public = module.public_receipt(report, classify(report, 1, label), label)
                    self.assertEqual(classify(public, 1, label), "failed")
                    self.assertFalse(public["provider_execution_verified"])
                    expected = crash | {"startup_context": marker} if basis == "termination_namespace" else crash
                    self.assertEqual(public["launch_failure"]["native_crash"], expected)
                    self.assertNotIn(secret, json.dumps(public))

    def test_stock_reported_role_only_on_matched_failed_stock_controls(self):
        for name, role in (("sandbox-exec", "launcher"), ("true", "stock_target")):
            with self.subTest(name=name):
                private = {"status": "matched", "exception": "EXC_CRASH", "signal": "SIGABRT",
                           "process": name, "reported_image_role": role, "procPath": "/private/never-publish"}
                common = {"tool": "sandbox-exec", "returncode": -6, "signal": "SIGABRT",
                          "stdout_bytes": 0, "stderr_bytes": 0, "native_crash": private}
                controls = {slot: {"status": "failed", "launch_failure": dict(
                    common, phase="strict_startup_" + slot)} for slot in ("stock", "stock_worktree_tmpdir", "worker")}
                report = dict(self.mac_report(), status="failed", reason="private",
                              launch_failure=dict(common, phase="read_only", strict_startup_controls=controls))

                def public():
                    self.assertEqual(classify(report, 1, "macos-arm64"), "failed")
                    out = module.public_receipt(report, "failed", "macos-arm64")
                    self.assertEqual(classify(out, 1, "macos-arm64"), "failed")
                    self.assertNotIn("/private/never-publish", json.dumps(out))
                    self.assertNotIn("process", json.dumps(out))
                    self.assertNotIn("reported_image_role", out["launch_failure"]["native_crash"])
                    return out["launch_failure"]["strict_startup_controls"]

                def receipt(slot, shown):
                    return shown[slot]["launch_failure"]["native_crash"]

                for marker in ("not_observed", "unavailable", "file_read", "file_write", "executable_map",
                               "service_lookup", "execution", "outbound", "other_denial", "/private/never-publish"):
                    with patch.dict(private, {"sandbox_report": marker}):
                        seen = public()
                        if role == "stock_target" and marker != "/private/never-publish":
                            self.assertEqual(receipt("stock", seen)["sandbox_report"], marker)
                        else:
                            self.assertNotIn("sandbox_report", receipt("stock", seen))
                        for slot in ("worker", "stock_worktree_tmpdir"):
                            self.assertNotIn("sandbox_report", receipt(slot, seen))
                shown = public()
                for slot in ("stock", "stock_worktree_tmpdir"):
                    self.assertEqual(receipt(slot, shown)["reported_image_role"], role)
                self.assertNotIn("reported_image_role", receipt("worker", shown))
                item = controls["stock"]
                failure = item["launch_failure"]
                for obj, field, value in ((item, "status", "returned_zero"), (failure, "phase", "strict_startup_worker"),
                                          (failure, "returncode", 1), (failure, "tool", "true"),
                                          (failure, "stdout_bytes", False), (private, "signal", "SIGSEGV"),
                                          (private, "exception", "EXC_GUARD"), (private, "status", "not_observed"),
                                          (private, "process", "not-the-reported-executable"),
                                          (private, "reported_image_role", "/private/never-publish"),
                                          (private, "startup_context_unavailable", {"record": "duplicate_fields"})):
                    with self.subTest(field=field, value=value), patch.dict(obj, {field: value}):
                        self.assertNotIn("reported_image_role", receipt("stock", public()))

    def test_public_verified_projections_keep_the_actual_shape_of_both_witnesses(self):
        candidates = (("macos-arm64", self.mac_report()),
                      ("macos-x86_64", dict(self.mac_report(), arch="x86_64")),
                      ("linux-x86_64", self.report),
                      ("linux-arm64", dict(self.report, machine="aarch64")))
        for label, report in candidates:
            with self.subTest(label=label):
                report = dict(report, secret_note="synthetic-credential")
                result = module.public_receipt(report, classify(report, 0, label), label)
                self.assertEqual(classify(result, 0, label), "verified")
                self.assertNotIn("synthetic-credential", json.dumps(result))

    def test_public_unsupported_does_not_promote_unrun_linux_boundaries(self):
        report = dict(self.report, status="unsupported", reason=(
            "OS denied namespace setup: bwrap: loopback: Failed RTM_NEWADDR: Operation not permitted"),
            modes={"read-only": {"status": "not_run"}, "workspace-write": {"status": "not_run"}})
        result = module.public_receipt(report, classify(report, 77, "linux-x86_64"), "linux-x86_64")
        self.assertEqual(classify(result, 77, "linux-x86_64"), "unsupported")
        self.assertEqual(result["prerequisite"], "linux_namespace_loopback_denied")
        self.assertEqual(result["modes"], report["modes"])
        self.assertNotIn("RTM_NEWADDR", json.dumps(result))

    def test_cli_public_invalid_and_io_errors_do_not_publish_raw_details(self):
        secret = "synthetic-private-sentinel"
        with tempfile.TemporaryDirectory(prefix=secret) as tmp:
            raw = Path(tmp, "fixture.json")
            command = [sys.executable, "-I", "-B", str(path), str(raw)]
            env = dict(os.environ, GITHUB_STEP_SUMMARY=tmp)  # open() will fail; don't expose this path.

            def validate(*args):
                result = subprocess.run([*command, *args, "--public-json"], capture_output=True,
                                        text=True, timeout=10, env=env)
                self.assertNotIn(secret, result.stdout + result.stderr)
                return result

            # Missing path, malformed/deep values and a well-formed status mismatch all fail closed.
            for content in (None, '{' + secret, "[" * 1200 + "]" * 1200,
                            json.dumps(dict(self.report, status=secret, reason=secret))):
                with self.subTest(content_is_present=content is not None):
                    if content is not None:
                        raw.write_text(content, encoding="utf-8")
                    checked = validate("77", "linux-x86_64")
                    self.assertEqual(checked.returncode, 1)
                    self.assertEqual(json.loads(checked.stdout)["status"], "invalid")
                    self.assertIn("Invalid confinement diagnostic", checked.stderr)

            self.assertEqual(validate(secret, "linux-x86_64").returncode, 2)
            raw.write_text(json.dumps(dict(self.report, status="unsupported", reason=secret)), encoding="utf-8")
            validated = validate("77", "linux-x86_64")
            self.assertEqual(validated.returncode, 0)
            self.assertEqual(json.loads(validated.stdout)["status"], "unsupported")
            self.assertIn("summary could not be written", validated.stderr)


    def test_negative_projection_distinguishes_observed_mismatch_from_missing(self):
        sentinel = "/private/should-never-be-logged"
        mac = dict(self.mac_report(), status="failed",
                   reason="read_only/parent/sibling_read: expected permission denial, observed allowed")
        mac_parent = mac["observations"]["read_only"]["parent"]
        mac_parent.update(sibling_read="ok", ipv4_loopback=sentinel, worktree_create=None)
        del mac_parent["sibling_create"]
        public = module.public_receipt(mac, classify(mac, 1, "macos-arm64"), "macos-arm64")
        self.assertEqual(public["observations"]["read_only"]["parent"],
                         {"worktree_read": "ok", "sibling_read": "ok",
                          "ipv4_loopback": "unexpected", "worktree_create": "unexpected"})
        self.assertEqual(public["boundary_failure"], {"mode": "read_only", "role": "parent",
                                                       "field": "sibling_read", "observed": "ok",
                                                       "expected": "permission_denied"})
        self.assertNotIn(sentinel, json.dumps(public))
        mac["reason"] += f" {sentinel}"
        self.assertNotIn("boundary_failure", module.public_receipt(mac, "failed", "macos-arm64"))

        linux = copy.deepcopy(self.report)
        linux.update(status="failed", reason=sentinel)
        mode = linux["modes"]["read-only"]
        mode["status"] = "observed_not_verified"
        facts = mode["observations"]
        facts["only_loopback"] = 0
        facts["no_new_privs"] = True  # malformed, not the int 1
        facts["distinct_namespaces"]["net"] = False
        facts["host_loopback_errno"] = 0  # contrary but known outcome
        facts["files"]["unassigned"]["host_write"] = "exact"
        facts["files"]["unassigned"]["read_errno"] = 9876543
        del facts["files"]["unassigned"]["create_errno"]
        public = module.public_receipt(linux, classify(linux, 1, "linux-x86_64"), "linux-x86_64")
        mode = public["modes"]["read-only"]
        self.assertEqual(mode["status"], "observed_not_verified")
        facts = mode["observations"]
        self.assertIs(facts["distinct_namespaces"]["net"], False)
        self.assertEqual(facts["only_loopback"], 0)
        self.assertEqual(facts["host_loopback_errno"], 0)
        self.assertEqual(facts["no_new_privs"], "unexpected")
        self.assertEqual(facts["files"]["unassigned"]["host_write"], "exact")
        self.assertEqual(facts["files"]["unassigned"]["read_errno"], "unexpected")
        self.assertNotIn("create_errno", facts["files"]["unassigned"])
        self.assertNotIn("9876543", json.dumps(public))
        self.assertNotIn(sentinel, json.dumps(public))

    def test_public_generation_failure_keeps_verdict_label_and_blocks_success(self):
        secret = "synthetic secret must not escape"
        for code, status, expected_exit, expected_message in (
                (0, "verified", 74, "fixture processes only"),
                (77, "unsupported", 74, "NOT VERIFIED"),
                (1, "failed", 1, "FAILED")):
            with self.subTest(status=status):
                report = json.dumps(dict(self.report, status=status))
                stdout, stderr = io.StringIO(), io.StringIO()
                with patch.object(Path, "read_text", return_value=report), \
                     patch.object(module, "public_receipt", side_effect=ValueError(secret)), \
                     patch.object(sys, "argv", ["probe", "receipt", str(code), "linux-x86_64", "--public-json"]), \
                     patch.dict(os.environ, {}, clear=True), redirect_stdout(stdout), redirect_stderr(stderr):
                    self.assertEqual(module.main(), expected_exit)
                self.assertEqual(stdout.getvalue(), "")
                self.assertIn(expected_message, stderr.getvalue())
                self.assertIn("Public evidence generation failed; preview package blocked.", stderr.getvalue())
                self.assertNotIn(secret, stderr.getvalue())

    @unittest.skipUnless(sys.platform in ("linux", "darwin"), "native preview uses POSIX Bash")
    def test_shell_publication_must_complete_before_success(self):
        workflow = path.parents[2] / ".github/workflows/desktop-native-preview.yml"
        lines = workflow.read_text(encoding="utf-8").splitlines()
        begin = lines.index("          # BEGIN public confinement evidence publication") + 1
        end = lines.index("          # END public confinement evidence publication")
        publication = "\n".join(line[10:] for line in lines[begin:end])
        cases = (
            (0, 0, '{"status":"verified"}', "none", 0, None),
            (77, 0, '{"status":"unsupported"}', "none", 0, None),
            (1, 1, '{"status":"failed"}', "none", 1, None),
            (0, 0, None, "none", 74, "fixture verified on this runner only"),
            (77, 0, "not-json", "none", 74, "fixture unsupported, not verified"),
            (0, 0, '{"status":"verified"}', "stale", 74, "fixture verified on this runner only"),
            (0, 0, '{"status":"verified"}', "output", 74, "fixture verified on this runner only"),
            (1, 1, None, "none", 1, "fixture failed or receipt invalid"),
        )
        cohorts = (
            ("Linux", "ubuntu-24.04", True),
            ("Linux", "ubuntu-24.04-arm", True),
            ("Linux", "ubuntu-26.04", False),
            ("Linux", "ubuntu-26.04-arm", False),
            ("macOS", "macos-15", False),
            ("macOS", "macos-15-intel", False),
            # Future images remain strict, and a permitted image name alone is not enough.
            ("Linux", "ubuntu-24.04-future", False),
            ("macOS", "ubuntu-24.04", False),
        )
        matrix = [(cohort, case) for cohort in cohorts for case in cases]
        for cohort, case in matrix:
            runner_os, image, allows_unsupported = cohort
            rc, verdict, evidence, obstruct, expected_code, expected_note = case
            strict_unsupported = not allows_unsupported and rc == 77 and expected_code == 0
            if strict_unsupported:
                expected_code = 1
            with self.subTest(runner_os=runner_os, image=image, rc=rc, evidence=evidence is not None,
                              obstruct=obstruct), \
                 tempfile.TemporaryDirectory(prefix="private-synthetic-sentinel") as tmp:
                root = Path(tmp)
                private = root / "private"
                private.mkdir()
                report, output, summary = (root / name for name in ("report.json", "outputs", "summary"))
                if evidence is not None:
                    (private / "public.json").write_text(evidence, encoding="utf-8")
                if obstruct == "stale":
                    report.write_text("not the current receipt", encoding="utf-8")
                elif obstruct == "output":
                    output.mkdir()
                env = dict(os.environ, private=str(private), report=str(report), rc=str(rc),
                           verdict=str(verdict), RUNNER_OS=runner_os, NATIVE_RUNNER_IMAGE=image,
                           GITHUB_OUTPUT=str(output), GITHUB_STEP_SUMMARY=str(summary))
                child = subprocess.run(["bash", "-e", "-c", publication], env=env, capture_output=True,
                                       text=True, timeout=10)
                self.assertEqual(child.returncode, expected_code)
                self.assertNotIn("private-synthetic-sentinel", child.stdout + child.stderr)
                if expected_note is None:
                    self.assertEqual(report.read_text(encoding="utf-8"), evidence)
                    self.assertIn("public_report=", output.read_text(encoding="utf-8"))
                    if strict_unsupported:
                        self.assertIn("Strict fixture not verified", summary.read_text(encoding="utf-8"))
                else:
                    self.assertIn(expected_note, child.stdout)
                    self.assertIn("Preview package blocked", summary.read_text(encoding="utf-8"))
                    if obstruct != "output":
                        self.assertFalse(output.exists())

    @unittest.skipUnless(sys.platform in ("linux", "darwin"), "native preview uses POSIX Bash")
    def test_native_upload_requires_the_exact_three_files(self):
        workflow = (path.parents[2] / ".github/workflows/desktop-native-preview.yml").read_text(encoding="utf-8")
        block = workflow.split("# BEGIN native preview upload inputs\n", 1)[1].split(
            "          # END native preview upload inputs", 1)[0]
        upload = workflow.split("      - name: Upload the desktop preview package\n", 1)[1].split("\n      - ", 1)[0]
        self.assertEqual(upload.partition("          path: |\n")[2].splitlines(), [
            "            ${{ steps.package.outputs.archive }}",
            "            ${{ steps.package.outputs.archive }}.sha256",
            "            ${{ steps.confinement.outputs.public_report }}",
        ])
        self.assertIn("        if: ${{ success() }}", upload)
        for label in ("macos-arm64", "macos-x86_64", "linux-arm64", "linux-x86_64"):
            with self.subTest(label=label), tempfile.TemporaryDirectory(prefix="native upload ") as tmp:
                dist = Path(tmp) / "native-dist"
                dist.mkdir()
                archive = dist / f"Coevon-DesktopPreview-1.1.0-{label}.tar.gz"
                report = dist / f"confinement-{label}.json"
                files = [archive, Path(str(archive) + ".sha256"), report]
                # An unrelated match must not rescue a missing required input.
                (dist / "Coevon-DesktopPreview-other.tar.gz").write_text("other", encoding="utf-8")
                for file in files:
                    file.write_text("fixture", encoding="utf-8")
                env = dict(os.environ, RUNNER_TEMP=tmp, NATIVE_LABEL=label, ARCHIVE=str(archive),
                           PUBLIC_REPORT=str(report))

                def run(**overrides):
                    return subprocess.run(["bash", "-e", "-c", block], env={**env, **overrides},
                                          capture_output=True, timeout=10).returncode

                self.assertEqual(run(), 0)
                self.assertNotEqual(run(PUBLIC_REPORT=str(archive)), 0)
                self.assertNotEqual(run(ARCHIVE=str(dist / "Coevon-DesktopPreview-other.tar.gz")), 0)
                for file in files:
                    with self.subTest(file=file.name):
                        file.unlink()
                        self.assertNotEqual(run(), 0)
                        file.touch()
                        self.assertNotEqual(run(), 0)
                        file.unlink()
                        file.symlink_to(dist / "Coevon-DesktopPreview-other.tar.gz")
                        self.assertNotEqual(run(), 0)
                        file.unlink()
                        file.write_text("fixture", encoding="utf-8")


if __name__ == "__main__":
    unittest.main()
