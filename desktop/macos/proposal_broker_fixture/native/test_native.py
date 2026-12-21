"""Portable structural/defensive checks. A fake runner here is not native proof."""
from contextlib import redirect_stdout
import importlib.util
import io
import json
import os
import re
import plistlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch


HERE = Path(__file__).resolve().parent


def fixed(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    plugin = importlib.util.module_from_spec(spec)
    sys.modules[name] = plugin
    spec.loader.exec_module(plugin)
    return plugin


native = fixed("proposal_transport_test", HERE / "check.py")
validate = fixed("proposal_transport_validator", HERE / "check_evidence.py")
fx = native.fx


class TestReceipt(unittest.TestCase):
    def base(self, arch):
        return {"schema": native.SCHEMA, "fixture_only": True, "platform": "darwin", "arch": arch,
                "os_version": "15.8.3", "backend": "apple-app-sandbox-xpc", "status": "verified",
                "gate": fx.GATE, "model_requests": 0, "provider_execution_verified": False,
                "per_task_workspace_scope_verified": False, "outgoing_fd_confidentiality_verified": False,
                "consent": "test-pty-not-actual-human", "observations": dict(validate.OBSERVATIONS),
                "binary_sha256": {"host": "0" * 64, "service": "1" * 64}}

    def test_normalized_closed_both_native_architectures(self):
        for arch in ("arm64", "x86_64"):
            obj = self.base(arch)
            raw = fx.wire(obj)
            self.assertEqual(validate.verify(raw, 0, arch, "15.8.3"), obj)
            for bad_exit in (1, 77, False, "0"):
                with self.subTest(arch=arch, code=bad_exit), self.assertRaises(ValueError):
                    validate.verify(raw, bad_exit, arch, "15.8.3")
            for bad in (obj | {"per_task_workspace_scope_verified": True},
                        obj | {"provider_execution_verified": True},
                        obj | {"outgoing_fd_confidentiality_verified": True},
                        obj | {"observations": {"explicit_test_pty_apply": 1}},
                        obj | {"observations": dict(validate.OBSERVATIONS, explicit_test_pty_apply=True)},
                        obj | {"observations": dict(validate.OBSERVATIONS, ack_only_rejected=1)},
                        obj | {"observations": dict(validate.OBSERVATIONS, native_preview_expiry_no_write=False)},
                        obj | {"consent": "actual-human"},
                        obj | {"binary_sha256": {"host": "0" * 64, "service": "0" * 64}},
                        obj | {"run": "unlisted-private-value"},
                        obj | {"schema": "coevon.macos.app-sandbox-xpc-fixture.scoped-files.v1"}):
                with self.subTest(arch=arch, case=list(bad)), self.assertRaises(ValueError):
                    validate.verify(fx.wire(bad), 0, arch, "15.8.3")
            with self.assertRaises(ValueError):
                validate.verify(raw[:-1] + b',"status":"verified"}', 0, arch, "15.8.3")
            with self.assertRaises(ValueError):
                validate.verify(raw, 0, arch, "15.8.4")

    def test_failure_projection_is_closed_and_never_accepts(self):
        arch, version = "arm64", "15.8.3"
        base = validate.identity(arch, version) | {"status": "failed"}
        expected = {"schema": native.SCHEMA, "status": "not-verified"}
        for phase in validate.Phase:
            obj = base | {"phase": phase.value}
            with self.subTest(phase=phase):
                self.assertEqual(validate.failure(fx.wire(obj), 1, arch, version),
                                 expected | {"failure_phase": phase.value})
                with self.assertRaises(ValueError):
                    validate.verify(fx.wire(obj), 0, arch, version)
        info = base | {"phase": "service-compile", "compiler": {"stage": "service",
                       "truncated": False, "items": [{"source": "probe", "line": 1,
                                                     "column": 2, "kind": "syntax"}]}}
        self.assertEqual(validate.failure(fx.wire(info), 1, arch, version),
                         expected | {"failure_phase": "service-compile"})
        for invalid in (base, base | {"phase": "/private/path"}, info | {"phase": "host-compile"},
                        info | {"phase": {"kind": "service-compile"}},
                        info | {"status": "verified"}, info | {"status": "unsupported"},
                        info | {"provider_execution_verified": True}, info | {"arch": "x86_64"},
                        info | {"model_requests": False}, info | {"unknown": "any text"},
                        info | {"compiler": {"stage": "service", "truncated": False, "items": [0] * 5}}):
            with self.subTest(keys=list(invalid)), self.assertRaises(ValueError):
                validate.failure(fx.wire(invalid), 1, arch, version)
        raw = fx.wire(info)
        with self.assertRaises(ValueError):
            validate.failure(raw[:-1] + b',"phase":"host-compile"}', 1, arch, version)
        for code in (0, False, True, 77, 2, -6):
            with self.subTest(code=code), self.assertRaises(ValueError):
                validate.failure(raw, code, arch, version)

    def test_launch_projection_accepts_only_closed_fail_only_cases(self):
        arch, version = "arm64", "15.8.3"
        base = validate.identity(arch, version) | {"status": "failed", "phase": "launch-signed-host"}
        expected = {"schema": native.SCHEMA, "status": "not-verified", "failure_phase": "launch-signed-host"}
        for kind in validate.LaunchKind:
            for group in validate.LaunchCase:
                detail = {"kind": kind.value, "case": group.value}
                raw = fx.wire(base | {"launch": detail})
                self.assertEqual(validate.failure(raw, 1, arch, version), expected | {"launch": detail})
                for unrelated in (0, 77, -6):
                    with self.assertRaises(ValueError):
                        validate.failure(raw, unrelated, arch, version)
                with self.assertRaises(ValueError):
                    validate.verify(raw, 0, arch, version)
        correct = {"kind": "open-nonzero-exit", "case": "stop-and-independent-b"}
        for bad in (None, False, {}, correct | {"kind": 1}, correct | {"case": 1},
                    correct | {"case": "other/task"}, correct | {"kind": "output"},
                    correct | {"exit": 211}, correct | {"pid": 123}):
            with self.assertRaises(ValueError):
                validate.failure(fx.wire(base | {"launch": bad}), 1, arch, version)
        with self.assertRaises(ValueError):
            validate.failure(fx.wire(base | {"launch": correct, "phase": "xpc-descriptor-lifecycle"}),
                             1, arch, version)
        raw = fx.wire(base | {"launch": correct})
        with self.assertRaises(ValueError):
            validate.failure(raw.replace(b'"kind":', b'"kind":"open-timeout","kind":'), 1, arch, version)

    def test_main_entry_projection_is_specific_and_never_verifies(self):
        arch, version = "x86_64", "15.8.3"
        base = validate.identity(arch, version) | {"status": "failed", "phase": "launch-signed-host"}
        failed = {"schema": native.SCHEMA, "status": "not-verified", "failure_phase": "launch-signed-host"}
        launch = {"kind": "open-nonzero-exit", "case": "stale-selection"}
        for marker in validate.MainEntry:
            detail = launch | {"main_entry": marker.value}
            body = base | {"launch": detail}
            raw = fx.wire(body)
            self.assertEqual(validate.failure(raw, 1, arch, version), failed | {"launch": detail})
            with self.assertRaises(ValueError):
                validate.verify(raw, 0, arch, version)
            for invalid in (body | {"phase": "xpc-descriptor-lifecycle"},
                            body | {"launch": detail | {"case": "cancel"}},
                            body | {"launch": detail | {"kind": "open-timeout"}},
                            body | {"launch": detail | {"main_entry": False}},
                            body | {"launch": detail | {"main_entry": "did-not-enter"}},
                            body | {"launch": detail | {"nonce": RUN}}):
                with self.assertRaises(ValueError):
                    validate.failure(fx.wire(invalid), 1, arch, version)
            with self.assertRaises(ValueError):
                validate.failure(raw, 77, arch, version)

    def test_bound_bridge_field_is_optional_closed_and_failure_only(self):
        arch, version = "x86_64", "15.8.3"
        base = validate.identity(arch, version) | {"status": "failed", "phase": "launch-signed-host"}
        for case in validate.LaunchCase:
            for seen in validate.BridgeObservation:
                detail = {"kind": "open-nonzero-exit", "case": case.value, "bridge_receipt": seen.value}
                if case is validate.LaunchCase.STALE_SELECTION:
                    detail["main_entry"] = validate.MainEntry.UNOBSERVED.value
                raw = fx.wire(base | {"launch": detail})
                projected = validate.failure(raw, 1, arch, version)
                self.assertEqual(projected, {"schema": native.SCHEMA, "status": "not-verified",
                                             "failure_phase": base["phase"], "launch": detail})
                with self.assertRaises(ValueError):
                    validate.verify(raw, 0, arch, version)
                for invalid in (detail | {"kind": "open-timeout"}, detail | {"bridge_receipt": True},
                                detail | {"bridge_receipt": "unlisted"}, detail | {"witness": WITNESS}):
                    with self.assertRaises(ValueError):
                        validate.failure(fx.wire(base | {"launch": invalid}), 1, arch, version)

    def test_group3_atexit_projection_is_intel_cancel_matched_nonzero_only(self):
        arch, version = "x86_64", "15.8.3"
        ordinary = validate.identity(arch, version) | {"status": "failed", "phase": "launch-signed-host"}
        base = ordinary | {"diagnostic_variant": validate.ATEXIT_VARIANT}
        for state in validate.Group3AtexitObservation:
            detail = {"kind": "open-nonzero-exit", "case": "cancel",
                      "bridge_receipt": validate.BridgeObservation.MATCHED.value, "group3_atexit": state.value}
            raw = fx.wire(base | {"launch": detail})
            self.assertEqual(validate.failure(raw, 1, arch, version)["launch"], detail)
            for code in (0, 77):
                with self.assertRaises(ValueError):
                    validate.failure(raw, code, arch, version)
            with self.assertRaises(ValueError):
                validate.verify(raw, 0, arch, version)
            for invalid in (detail | {"kind": "open-signaled"}, detail | {"case": "stale-selection"},
                            detail | {"bridge_receipt": validate.BridgeObservation.UNOBSERVED.value},
                            detail | {"group3_atexit": True}, detail | {"group3_atexit": "/private/name"},
                            {k: v for k, v in detail.items() if k != "bridge_receipt"}):
                with self.assertRaises(ValueError):
                    validate.failure(fx.wire(base | {"launch": invalid}), 1, arch, version)
            other_arch = base | {"arch": "arm64", "launch": detail}
            for rejected in (ordinary | {"launch": detail},
                             base | {"launch": detail, "diagnostic_variant": None},
                             base | {"launch": detail, "diagnostic_variant": "unknown"}):
                with self.assertRaises(ValueError):
                    validate.failure(fx.wire(rejected), 1, arch, version)
            with self.assertRaises(ValueError):
                validate.failure(fx.wire(other_arch), 1, "arm64", version)

    def test_instrumented_success_keeps_native_code_but_cannot_verify_as_ordinary(self):
        arch, version = "x86_64", "15.8.3"
        argv = [str(HERE / "check.py"), "--disposable-mac", "--manual-proposal", "--observe-group3-atexit"]
        flags = dict(validate.OBSERVATIONS)
        hashes = {"host": "0" * 64, "service": "1" * 64}
        with patch.object(native.sys, "argv", argv), patch.object(native.sys, "platform", "darwin"), \
                patch.object(native.platform, "machine", return_value=arch), \
                patch.object(native.platform, "mac_ver", return_value=(version, (), "")), \
                patch.object(native, "run_native", return_value=(flags, hashes)), redirect_stdout(io.StringIO()) as output:
            self.assertEqual(native.main(), 0)
        raw = output.getvalue().encode()
        self.assertEqual(json.loads(raw)["diagnostic_variant"], validate.ATEXIT_VARIANT)
        self.assertEqual(json.loads(raw)["status"], "diagnostic-completed")
        with self.assertRaisesRegex(ValueError, "ordinary positive receipt"):
            validate.verify(raw, 0, arch, version)
        with tempfile.TemporaryDirectory() as tmp:
            report = Path(tmp) / "private-receipt"
            report.write_bytes(raw)
            cmd = [sys.executable, "-I", "-B", str(HERE / "check_evidence.py"), str(report), "0", arch, version]
            r = subprocess.run(cmd, capture_output=True, timeout=5)
            self.assertEqual(r.returncode, 1)
            self.assertEqual(r.stderr, b"")
            self.assertEqual(json.loads(r.stdout), {"schema": native.SCHEMA, "status": "not-verified"})

    def test_failure_validator_cli_always_stays_red(self):
        arch, version = "x86_64", "15.8.3"
        base = validate.identity(arch, version) | {"status": "failed", "phase": "launch-signed-host"}
        expected = {"schema": native.SCHEMA, "status": "not-verified"}
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "private-receipt"
            cmd = [sys.executable, "-I", "-B", str(HERE / "check_evidence.py"), str(path)]
            detail = {"kind": "open-signaled", "case": "preview-expiry"}
            declared = base | {"launch": detail}
            launch_projection = expected | {"failure_phase": "launch-signed-host", "launch": detail}
            stale = {"kind": "open-nonzero-exit", "case": "stale-selection",
                     "main_entry": "fixture-main-entry-observed"}
            stale_report = base | {"launch": stale}
            stale_projection = expected | {"failure_phase": "launch-signed-host", "launch": stale}
            matched = stale | {"bridge_receipt": validate.BridgeObservation.MATCHED.value}
            matched_report = base | {"launch": matched}
            matched_projection = expected | {"failure_phase": "launch-signed-host", "launch": matched}
            for exit_code, obj, projected in (("1", base, expected | {"failure_phase": "launch-signed-host"}),
                                              ("1", stale_report, stale_projection), ("0", stale_report, expected),
                                              ("77", stale_report, expected),
                                              ("1", matched_report, matched_projection), ("0", matched_report, expected),
                                              ("1", stale_report | {"phase": "xpc-descriptor-lifecycle"}, expected),
                                              ("1", declared, launch_projection), ("0", declared, expected),
                                              ("77", declared, expected),
                                              ("0", base, expected), ("77", base, expected),
                                              ("1", base | {"phase": "arbitrary /path"}, expected),
                                              ("1", self.base(arch), expected)):
                path.write_bytes(fx.wire(obj))
                r = subprocess.run(cmd + [exit_code, arch, version], capture_output=True, timeout=5)
                self.assertEqual(r.returncode, 1)
                self.assertEqual(r.stderr, b"")
                self.assertEqual(json.loads(r.stdout), projected)
            path.write_bytes(fx.wire(self.base(arch)))
            good = subprocess.run(cmd + ["0", arch, version], capture_output=True, timeout=5)
            self.assertEqual(good.returncode, 0)
            self.assertEqual(json.loads(good.stdout), self.base(arch))

    def test_private_readout_uses_exact_mode_single_link_not_alias(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / "receipt.json"
            path.write_bytes(b"data")
            path.chmod(0o600)
            self.assertEqual(native.safe_read(path, 0o600, 4)[0], b"data")
            path.chmod(0o644)
            with self.assertRaises(native.Refused):
                native.safe_read(path, 0o600, 4)
            path.chmod(0o600)
            alias = root / "alias"
            alias.symlink_to(path)
            with self.assertRaises(OSError):
                native.safe_read(alias, 0o600, 4)
            alias.unlink()
            alias.hardlink_to(path)
            with self.assertRaises(native.Refused):
                native.safe_read(path, 0o600, 4)

    def test_standalone_linux_unsupported_cannot_verify(self):
        if sys.platform == "darwin":
            self.skipTest("portable suite must not launch native fixture")
        r = subprocess.run([sys.executable, "-I", "-B", str(HERE / "check.py"),
                            "--disposable-mac", "--manual-proposal"], capture_output=True, timeout=5)
        self.assertEqual(r.returncode, 77)
        self.assertIn(b'"status": "unsupported"', r.stdout)
        with self.assertRaises(ValueError):
            validate.verify(r.stdout, 0, "arm64", "15.8.3")


RUN, SESSION, ATTEMPT, WITNESS = ("0123456789abcdef0123456789abcdef",) * 4


def sample(group, snapshot):
    slot = 2 if group == 1 else group
    source = "B" if slot == 2 else "A"
    after = f"reviewed synthetic proposal: {source}\n"
    return {"schema": native.PRIVATE_SCHEMA, "run": RUN, "group": group, "session": SESSION,
            "wrong_pin_no_fd": True, "pinned_peer_before_fd": True,
            "read_only_input_and_live_controls": True, "finish_closed_before_reply": True,
            "stopped_and_stale_controls": group == 1,
            "producer": {"slot": slot, "source": source, "witness": WITNESS, "attempt": ATTEMPT,
                         "proposal": {"schema": fx.SCHEMA, "file_id": fx.FILE_ID,
                                      "base_sha256": fx.digest(snapshot.target.data), "new_content": after}}}


class AdapterTest(unittest.TestCase):
    def test_native_git_uses_preflighted_literal_system_tool_not_path_lookup(self):
        with patch.object(fx.shutil, "which", side_effect=AssertionError("must not use inherited PATH")):
            with fx.Workspace(native_git=True) as w:
                self.assertEqual(Path(w.git_bin), native.checked.GIT)
                self.assertEqual(w.env["PATH"], "/usr/bin:/bin")
                self.assertEqual(w.git(w.repo, "worktree", "list", "--porcelain").count(b"worktree "), 3)

    def test_runner_build_entitlements_and_signing_contract_with_mocked_tools(self):
        trace = []
        calls = []
        diagnostic = native.Diagnostic()

        def compile_fake(args, phase, _env, _root, source, header):
            expected = {"compile XPC service": native.Phase.COMPILE_SERVICE,
                        "compile peer-pinning fixture host": native.Phase.COMPILE_HOST}
            self.assertIs(diagnostic.phase, expected[phase])
            self.assertEqual(source, native.FIXTURE_SOURCE)
            self.assertIn("-fobjc-arc", args)
            self.assertIn("-Werror", args)
            self.assertEqual(native.ATEXIT_DEFINE in args,
                             diagnostic.group3_atexit_enabled and phase == "compile peer-pinning fixture host")
            appkit_host = diagnostic.background_appkit and phase == "compile peer-pinning fixture host"
            self.assertEqual((native.APPKIT_DEFINE in args, "AppKit" in args), (appkit_host, appkit_host))
            self.assertIn(header, args)
            text = header.read_text()
            self.assertNotIn("synthetic source", text)
            self.assertNotIn("witness", text)
            trace.append((phase, text))
            Path(args[-1]).write_bytes(phase.encode("ascii"))  # No compilation or signing.

        def tool_fake(args, phase, _env, _root, *, capture_stderr=False, **_):
            path = Path(args[-1])
            calls.append((phase, path.name, tuple(args)))
            if args[1:2] == ["--sign"]:
                expect = native.Phase.SIGN_SERVICE if path.suffix == ".xpc" else native.Phase.SIGN_HOST
                self.assertIs(diagnostic.phase, expect)
            if args[1:2] == ["--sign"] and path.suffix == ".xpc":
                policy = Path(args[args.index("--entitlements") + 1])
                self.assertEqual(plistlib.loads(policy.read_bytes()), {"com.apple.security.app-sandbox": True})
            if "--entitlements" in args and args[1:2] == ["-d"]:
                return plistlib.dumps({"com.apple.security.app-sandbox": True}) if path.suffix == ".xpc" else b""
            if "--verbose=4" in args:
                self.assertTrue(capture_stderr)
                name = plistlib.loads((path / "Contents" / "Info.plist").read_bytes())["CFBundleIdentifier"]
                return ("Identifier=" + name + "\nCDHash=" + "a" * 40 + "\n").encode("ascii")
            return b""

        with tempfile.TemporaryDirectory() as d, patch.object(native.checked, "compile_fixture", compile_fake), \
                patch.object(native.checked, "tool", tool_fake):
            runner = native.Runner(Path(d), SimpleNamespace(getsockname=lambda: ("127.0.0.1", 43001)),
                                   {}, diagnostic)
            self.assertEqual([stage for stage, _ in trace],
                             ["compile XPC service", "compile peer-pinning fixture host"])
            self.assertNotIn("MP_REQUIREMENT", trace[0][1])
            self.assertIn("MP_REQUIREMENT", trace[1][1])
            self.assertIn("MP_WRONG_REQUIREMENT", trace[1][1])
            for marker in runner.witnesses:
                self.assertNotIn(marker, trace[1][1])
            signs = [(phase, target) for phase, target, _ in calls if phase.startswith("sign")]
            self.assertEqual(signs, [("sign fresh fixture service", "Probe.xpc"),
                                     ("sign fresh fixture host", "SandboxFixture.app")])
            self.assertTrue(any(phase == "verify final fixture service pin" and
                                "-R=" + runner.requirement in args for phase, _, args in calls))
            runner.unchanged_copies()
            trace.clear()
            calls.clear()
            for variant in ("group3_atexit_enabled", "background_appkit"):
                diagnostic = native.Diagnostic(**{variant: True})
                separate = Path(d) / variant
                separate.mkdir(mode=0o700)
                trace.clear()
                native.Runner(separate, SimpleNamespace(getsockname=lambda: ("127.0.0.1", 43001)),
                              {}, diagnostic)
                self.assertEqual([stage for stage, _ in trace],
                                 ["compile XPC service", "compile peer-pinning fixture host"])

    def test_native_main_does_not_forward_exception_text(self):
        argv = [str(HERE / "check.py"), "--disposable-mac", "--manual-proposal"]
        secret = "arbitrary error text /private/path or canary bytes"

        def fail(diagnostic):
            diagnostic.phase = native.Phase.COMPILE_HOST
            raise native.Refused(secret)

        with patch.object(native.sys, "argv", argv), patch.object(native.sys, "platform", "darwin"), \
                patch.object(native.platform, "machine", return_value="arm64"), \
                patch.object(native.platform, "mac_ver", return_value=("15.8.3", (), "")), \
                patch.object(native, "run_native", side_effect=fail), redirect_stdout(io.StringIO()) as output:
            self.assertEqual(native.main(), 1)
        raw = output.getvalue()
        self.assertNotIn(secret, raw)
        self.assertEqual(validate.failure(raw.encode(), 1, "arm64", "15.8.3")["failure_phase"], "host-compile")

    def test_native_launch_failure_marker_is_closed_and_never_succeeds(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(set(native.LAUNCH_CASES), set(native.GROUPS))
            failure_kind = native.LaunchKind
            cases = [
                (1, OSError("path text must not leak"), None, failure_kind.SPAWN),
                (3, subprocess.TimeoutExpired("private text", 45, stderr=b"private"), None, failure_kind.TIMEOUT),
                (4, -91, None, failure_kind.SIGNALED),
                (5, 211, b"?", failure_kind.NONZERO),
                (6, 211, b"5extra", failure_kind.NONZERO),
                (7, 211, b"5", None),
            ]
            for group, process, marker, expect in cases:
                runner = native.Runner.__new__(native.Runner)
                runner.diag = native.Diagnostic()
                runner.groups, runner.seeds = set(), {n: object() for n in range(1, native.SLOTS + 1)}
                runner.root, runner.env, runner.app = Path(tmp), {"LC_ALL": "C"}, Path(tmp) / "fixed-app"
                controls = []
                runner.independent_controls = lambda: controls.append("controls")
                runner.unchanged_copies = lambda: controls.append("copies")
                fault = Path(tmp) / f"failure-{group}"
                argv = [native.checked.OPEN, "-n", "-W", "-a", runner.app, "--args", "--group", str(group)]

                def expected_open(actual_argv, **options):
                    self.assertEqual(actual_argv, argv)
                    self.assertEqual(options, {"cwd": runner.root, "env": runner.env, "stdin": subprocess.DEVNULL,
                                               "stdout": subprocess.PIPE, "stderr": subprocess.PIPE, "timeout": 45})
                    if marker is not None:
                        fault.write_bytes(marker)
                        fault.chmod(0o600)
                    if isinstance(process, Exception):
                        raise process
                    return subprocess.CompletedProcess(argv, process, b"raw stdout", b"raw stderr")

                with self.subTest(group=group), patch.object(native.subprocess, "run",
                                                             side_effect=expected_open) as opened:
                    with self.assertRaisesRegex(native.checked.Failed, "did not pass") as error:
                        runner.execute(group)
                    self.assertNotRegex(str(error.exception), r"211|91|private|stdout|stderr")
                    opened.assert_called_once()
                    phase = native.Phase.DESCRIPTOR if expect is None else native.Phase.LAUNCH
                    self.assertIs(runner.diag.phase, phase)
                    expected_detail = None if expect is None else (expect, native.LAUNCH_CASES[group])
                    self.assertEqual(runner.diag.launch, expected_detail)
                    self.assertEqual(runner.groups, {group})
                    self.assertEqual(controls, ["copies", "controls"])
                    self.assertFalse((Path(tmp) / f"bridge-{group}.json").exists())

    def test_main_entry_uses_only_fresh_group_four_and_old_marker_wins(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            group = native.ENTRY_GROUP
            entry = root / native.ENTRY_NAME
            fault = root / f"failure-{group}"
            nostamp = native.MainEntry.UNOBSERVED
            seen = native.MainEntry.OBSERVED
            run, group_token = "a" * 32, "b" * 32
            stamp = f"{run}:{group_token}\n".encode("ascii")
            self.assertEqual(len(stamp), native.ENTRY_LENGTH)
            for kind, want in (("valid", seen), ("absent", nostamp), ("wrong", nostamp),
                               ("mode", nostamp), ("symlink", nostamp), ("hardlink", nostamp),
                               ("prefilled", nostamp), ("prefer-bridge", None), ("lstat-error", nostamp)):
                entry.unlink(missing_ok=True)
                fault.unlink(missing_ok=True)
                other = root / "other"
                other.unlink(missing_ok=True)
                runner = native.Runner.__new__(native.Runner)
                runner.root, runner.env, runner.app = root, {}, root / "fixed-app"
                runner.diag = native.Diagnostic()
                runner.groups, runner.seeds = set(), {group: object()}
                runner.nonce, runner.group_nonces = run, ["c" * 32] * (group - 1) + [group_token]
                runner.independent_controls = lambda: None
                runner.unchanged_copies = lambda: None
                if kind == "prefilled":
                    entry.write_bytes(stamp)
                    entry.chmod(0o600)

                def failed_open(args, **_):
                    if kind == "prefer-bridge":
                        fault.write_bytes(b"5")
                        fault.chmod(0o600)
                    if kind in ("valid", "wrong", "mode", "prefer-bridge", "lstat-error"):
                        entry.write_bytes(stamp if kind != "wrong" else f"{run}:{run}\n".encode("ascii"))
                        entry.chmod(0o644 if kind == "mode" else 0o600)
                    elif kind in ("symlink", "hardlink"):
                        other.write_bytes(stamp)
                        other.chmod(0o600)
                        if kind == "symlink":
                            entry.symlink_to(other)
                        else:
                            entry.hardlink_to(other)
                    return subprocess.CompletedProcess(args, 1)

                old_lstat = Path.lstat

                def guarded_lstat(path, *args, **kwargs):
                    if kind == "lstat-error" and path == entry:
                        raise PermissionError("fixed marker inspection failed")
                    return old_lstat(path, *args, **kwargs)

                with self.subTest(kind=kind), patch.object(native.subprocess, "run", side_effect=failed_open) as opened, \
                        patch.object(Path, "lstat", guarded_lstat):
                    with self.assertRaises(native.checked.Failed):
                        runner.execute(group)
                    opened.assert_called_once()
                    self.assertIs(runner.diag.main_entry, want)
                    if kind == "prefer-bridge":
                        self.assertIs(runner.diag.phase, native.Phase.DESCRIPTOR)
                        self.assertIsNone(runner.diag.launch)
                    else:
                        self.assertIs(runner.diag.phase, native.Phase.LAUNCH)
                        self.assertEqual(runner.diag.launch,
                                         (native.LaunchKind.NONZERO, native.LaunchCase.STALE_SELECTION))
                    self.assertFalse((root / f"bridge-{group}.json").exists())

    def test_entry_writer_is_bounded_and_never_overwrites(self):
        source = native.FIXTURE_SOURCE.read_text(encoding="utf-8")
        function = re.search(r"(?ms)^static void record_stale_group_entry\(unsigned group\) \{.*?^\}", source)
        self.assertIsNotNone(function)
        cc = shutil.which("cc")
        self.assertIsNotNone(cc)
        mode = "-D_DARWIN_C_SOURCE" if sys.platform == "darwin" else "-D_POSIX_C_SOURCE=200809L"
        run, group = "a" * 32, "b" * 32
        expected = f"{run}:{group}\n".encode("ascii")
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            binary, code = folder / "canary", folder / "canary.c"
            source = "\n".join(( "#include <fcntl.h>", "#include <stdio.h>", "#include <unistd.h>",
                "#define MP_ROOT " + json.dumps(str(folder)),
                "#define MP_RUN " + json.dumps(run),
                'static const char *group_tokens[] = {"", "", "", "' + group + '"};',
                function.group(),
                "int main(int argc, char **argv) {",
                "    if (argc != 2 || argv[1][0] < '3' || argv[1][0] > '4' || argv[1][1]) return 1;",
                "    record_stale_group_entry((unsigned)(argv[1][0] - '0')); return 0;",
                "}", ""))
            code.write_text(source, encoding="utf-8")
            subprocess.run([cc, "-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic", mode, str(code),
                            "-o", str(binary)], check=True, timeout=12)
            entry = folder / native.ENTRY_NAME
            subprocess.run([str(binary), "3"], check=True, timeout=5)
            self.assertFalse(entry.exists())
            subprocess.run([str(binary), "4"], check=True, timeout=5)
            self.assertEqual(native.safe_read(entry, 0o600, native.ENTRY_LENGTH)[0], expected)
            entry.write_bytes(b"already there")
            subprocess.run([str(binary), "4"], check=True, timeout=5)
            self.assertEqual(entry.read_bytes(), b"already there")
            replacement = folder / "decoy"
            replacement.write_bytes(b"untouched")
            entry.unlink()
            entry.symlink_to(replacement)
            subprocess.run([str(binary), "4"], check=True, timeout=5)
            self.assertTrue(entry.is_symlink())
            self.assertEqual(replacement.read_bytes(), b"untouched")

    def test_group_four_marker_failure_does_not_gate_a_valid_receipt(self):
        with fx.Workspace() as w, tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            group = native.ENTRY_GROUP
            snapshot = w.snapshot(fx.A)
            runner = native.Runner.__new__(native.Runner)
            runner.root, runner.env, runner.app = root, {}, root / "fixed-app"
            runner.diag = native.Diagnostic()
            runner.groups, runner.seeds = set(), {group: native.Seed(snapshot, b"", WITNESS)}
            runner.nonce = RUN
            runner.group_nonces = [SESSION] * native.SLOTS
            runner.slot_nonces = [ATTEMPT] * native.SLOTS
            runner.independent_controls = lambda: None
            runner.unchanged_copies = lambda: None
            runner.listener = object()
            sent = root / f"bridge-{group}.json"

            def exact_open(args, **_):
                sent.write_bytes(fx.wire(sample(group, snapshot)))
                sent.chmod(0o600)
                return subprocess.CompletedProcess(args, 0)

            old_lstat = Path.lstat

            def guarded_lstat(path, *args, **kwargs):
                if path == root / native.ENTRY_NAME:
                    raise PermissionError("fixed private marker inaccessible")
                return old_lstat(path, *args, **kwargs)

            with patch.object(native.subprocess, "run", side_effect=exact_open) as opened, \
                    patch.object(native.select, "select", return_value=([], [], [])), \
                    patch.object(Path, "lstat", guarded_lstat):
                reply = runner.execute(group)
                opened.assert_called_once()
            self.assertIn(b"reviewed synthetic proposal: A", reply.claim(group, snapshot))
            self.assertFalse(sent.exists())
            self.assertIsNone(runner.diag.main_entry)
            self.assertIsNone(runner.diag.launch)

    def test_nonzero_observes_only_its_bound_bridge_without_consuming_or_retrying(self):
        with fx.Workspace() as workspace:
            a, b = workspace.snapshot(fx.A), workspace.snapshot(fx.B)
            cases = [(g, "valid") for g in native.GROUPS] + [(3, k) for k in
                     ("missing", "wrong-run", "wrong-attempt", "truncated", "mode", "fault", "preexisting")]
            for group, case in cases:
                with self.subTest(group=group, case=case), tempfile.TemporaryDirectory() as tmp:
                    runner = native.Runner.__new__(native.Runner)
                    slot = 2 if group == 1 else group
                    snapshot = b if group == 1 else a
                    runner.root, runner.env, runner.app = Path(tmp), {}, Path(tmp) / "fixed-app"
                    runner.diag, runner.groups = native.Diagnostic(), set()
                    runner.seeds = {1: native.Seed(a, b"", WITNESS), slot: native.Seed(snapshot, b"", WITNESS)}
                    runner.nonce = "a" * 32
                    runner.group_nonces = [f"{i + 10:032x}" for i in range(native.SLOTS)]
                    runner.slot_nonces = [f"{i + 50:032x}" for i in range(native.SLOTS)]
                    runner.unchanged_copies = lambda: None
                    runner.independent_controls = lambda: None
                    sent = runner.root / f"bridge-{group}.json"
                    record = sample(group, snapshot)
                    record.update(run=RUN if case == "wrong-run" else runner.nonce,
                                  session=runner.group_nonces[group - 1])
                    record["producer"]["attempt"] = (ATTEMPT if case == "wrong-attempt"
                                                     else runner.slot_nonces[slot - 1])
                    raw = fx.wire(record)
                    if case == "preexisting":
                        sent.write_bytes(raw)
                        sent.chmod(0o600)

                    def failed_open(*_):
                        if case != "missing":
                            sent.write_bytes(raw[:-1] if case == "truncated" else raw)
                            sent.chmod(0o644 if case == "mode" else 0o600)
                        if case == "fault":
                            fault = runner.root / f"failure-{group}"
                            fault.write_bytes(b"5")
                            fault.chmod(0o600)
                        return native.LaunchKind.NONZERO

                    with patch.object(runner, "open_group", side_effect=failed_open) as opened, \
                            patch.object(native.VerifiedReply, "claim", side_effect=AssertionError("no apply")):
                        if case == "preexisting":
                            with self.assertRaisesRegex(native.Refused, "receipt_not_fresh"):
                                runner.execute(group)
                            opened.assert_not_called()
                        else:
                            with self.assertRaises(native.checked.Failed):
                                runner.execute(group)
                            opened.assert_called_once_with(group)
                    if case in ("fault", "preexisting"):
                        self.assertIsNone(runner.diag.bridge_receipt)
                        self.assertIsNone(runner.diag.launch)
                    else:
                        self.assertEqual(runner.diag.launch, (native.LaunchKind.NONZERO, native.LAUNCH_CASES[group]))
                        self.assertIs(runner.diag.bridge_receipt, native.BridgeObservation.MATCHED
                                      if case == "valid" else native.BridgeObservation.UNOBSERVED)
                    if case == "valid":
                        self.assertEqual(sent.read_bytes(), raw)

    def test_group3_atexit_private_read_is_optional_bound_and_never_promotes_failure(self):
        with fx.Workspace() as w:
            snapshot = w.snapshot(fx.A)
            for case in ("observed", "off", "wrong-group", "wrong-bridge", "no-file", "stale",
                         "wrong-run", "wrong-session", "wrong-attempt", "truncated",
                         "mode", "link", "symlink", "fault", "timeout"):
                with self.subTest(case=case), tempfile.TemporaryDirectory() as d:
                    group = 4 if case == "wrong-group" else 3
                    runner = native.Runner.__new__(native.Runner)
                    runner.root = Path(d)
                    runner.diag = native.Diagnostic(group3_atexit_enabled=case != "off")
                    session, attempt = "a" * 32, "b" * 32
                    runner.nonce = RUN
                    runner.group_nonces, runner.slot_nonces = [session] * native.SLOTS, [attempt] * native.SLOTS
                    runner.groups, runner.seeds = set(), {group: native.Seed(snapshot, b"", WITNESS)}
                    runner.independent_controls = lambda: None
                    runner.unchanged_copies = lambda: None
                    marker = runner.root / native.ATEXIT_NAME
                    sent = runner.root / f"bridge-{group}.json"
                    record = sample(group, snapshot)
                    record["session"], record["producer"]["attempt"] = session, attempt
                    raw = fx.wire(record)
                    stamp = f"coevon-group3-atexit-v1:3:{RUN}:{session}:3:{attempt}\n".encode("ascii")
                    if case == "stale":
                        marker.write_bytes(stamp)
                        marker.chmod(0o600)

                    def fail_open(_):
                        sent.write_bytes(b"wrong" if case == "wrong-bridge" else raw)
                        sent.chmod(0o600)
                        if case not in ("no-file", "stale"):
                            decoy = runner.root / "decoy"
                            if case == "wrong-run":
                                payload = stamp.replace(RUN.encode(), b"d" * 32)
                            elif case == "wrong-session":
                                payload = stamp.replace(session.encode(), b"d" * 32)
                            elif case == "wrong-attempt":
                                payload = stamp.replace(attempt.encode(), b"d" * 32)
                            else:
                                payload = stamp[:-1] if case == "truncated" else stamp
                            path = decoy if case in ("link", "symlink") else marker
                            path.write_bytes(payload)
                            path.chmod(0o644 if case == "mode" else 0o600)
                            if case == "link":
                                os.link(decoy, marker)
                            if case == "symlink":
                                marker.symlink_to(decoy)
                        if case == "fault":
                            fault = runner.root / f"failure-{group}"
                            fault.write_bytes(b"5")
                            fault.chmod(0o600)
                        return native.LaunchKind.TIMEOUT if case == "timeout" else native.LaunchKind.NONZERO

                    observed = native.Group3AtexitObservation
                    gated = case in ("off", "wrong-group", "wrong-bridge", "fault", "timeout")
                    expected = None if gated else observed.OBSERVED if case == "observed" else observed.UNOBSERVED
                    with patch.object(runner, "open_group", side_effect=fail_open) as opened, \
                            patch.object(runner, "observe_group3_atexit", wraps=runner.observe_group3_atexit) as read, \
                            patch.object(native.VerifiedReply, "claim", side_effect=AssertionError("no apply")):
                        with self.assertRaises(native.checked.Failed):
                            runner.execute(group)
                        opened.assert_called_once_with(group)
                        if gated:
                            read.assert_not_called()
                        else:
                            read.assert_called_once_with(case != "stale")
                    self.assertIs(runner.diag.group3_atexit, expected)
                    self.assertEqual(runner.diag.phase, native.Phase.DESCRIPTOR if case == "fault"
                                     else native.Phase.LAUNCH)
                    self.assertTrue(sent.is_file())

    def test_portable_group3_atexit_writer_runs_only_after_success_and_never_overwrites(self):
        source = native.FIXTURE_SOURCE.read_text(encoding="utf-8")
        function = re.search(r"(?ms)^static void diagnostic_group3_atexit\(void\) \{.*?^\}", source)
        hook = re.search(r"(?m)^        if \(group == 3 && result == 0\)\n"
                         r"            \(void\)atexit\(diagnostic_group3_atexit\);$", source)
        self.assertIsNotNone(function)
        self.assertIsNotNone(hook)
        cc = shutil.which("cc")
        self.assertIsNotNone(cc)
        mode = "-D_DARWIN_C_SOURCE" if sys.platform == "darwin" else "-D_POSIX_C_SOURCE=200809L"
        session, attempt = "a" * 32, "b" * 32
        expected = f"coevon-group3-atexit-v1:3:{RUN}:{session}:3:{attempt}\n".encode("ascii")
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            binary, code = folder / "canary", folder / "canary.c"
            c = "\n".join(("#include <fcntl.h>", "#include <stdbool.h>", "#include <stdio.h>",
                           "#include <stdlib.h>", "#include <unistd.h>",
                           "#define MP_ROOT " + json.dumps(str(folder)), "#define MP_RUN " + json.dumps(RUN),
                           "static const char *group_tokens[] = {\"\", \"\", " + json.dumps(session) + "};",
                           "static const char *slot_tokens[] = {\"\", \"\", " + json.dumps(attempt) + "};",
                           function.group(), "int main(int argc, char **argv) {",
                           "    if (argc != 3) return 42;",
                           "    unsigned group = (unsigned)(argv[1][0] - '0');",
                           "    int result = argv[2][0] - '0';", hook.group(), "    return result;", "}", ""))
            code.write_text(c, encoding="utf-8")
            subprocess.run([cc, "-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic", mode, str(code),
                            "-o", str(binary)], check=True, timeout=12)
            marker = folder / native.ATEXIT_NAME
            for group, result in (("4", "0"), ("3", "1"), ("3", "0")):
                run = subprocess.run([str(binary), group, result], check=False, timeout=5)
                self.assertEqual(run.returncode, int(result))
                if (group, result) != ("3", "0"):
                    self.assertFalse(marker.exists())
            self.assertEqual(native.safe_read(marker, 0o600, len(expected))[0], expected)
            marker.write_bytes(b"previous protected bytes")
            subprocess.run([str(binary), "3", "0"], check=True, timeout=5)
            self.assertEqual(marker.read_bytes(), b"previous protected bytes")
            marker.unlink()
            decoy = folder / "decoy"
            decoy.write_bytes(b"unchanged")
            marker.symlink_to(decoy)
            subprocess.run([str(binary), "3", "0"], check=True, timeout=5)
            self.assertTrue(marker.is_symlink())
            self.assertEqual(decoy.read_bytes(), b"unchanged")

    def test_zero_opener_exit_still_requires_the_private_receipt(self):
        with tempfile.TemporaryDirectory() as tmp:
            runner = native.Runner.__new__(native.Runner)
            runner.diag = native.Diagnostic()
            runner.groups, runner.seeds = set(), {3: object()}
            runner.root, runner.env, runner.app = Path(tmp), {}, Path(tmp) / "fixed-app"
            runner.listener = object()
            controls = []
            runner.independent_controls = lambda: controls.append("controls")
            runner.unchanged_copies = lambda: controls.append("copies")
            with patch.object(native.subprocess, "run", return_value=subprocess.CompletedProcess([], 0)) as opened, \
                    patch.object(native.select, "select", return_value=([], [], [])):
                with self.assertRaises(FileNotFoundError):
                    runner.execute(3)
                opened.assert_called_once()
            self.assertEqual(controls, ["copies", "controls", "controls", "copies"])
            self.assertIs(runner.diag.phase, native.Phase.BRIDGE)
            self.assertIsNone(runner.diag.launch)
            self.assertEqual(runner.groups, {3})

    def test_native_main_projects_launch_code_as_enum_only(self):
        argv = [str(HERE / "check.py"), "--disposable-mac", "--manual-proposal"]
        secret = "private path, PID 31121 and numeric process result 211"

        def fail(diagnostic):
            diagnostic.phase = native.Phase.LAUNCH
            diagnostic.launch = (native.LaunchKind.NONZERO, native.LaunchCase.STOP_AND_B)
            raise native.checked.Failed(secret)

        with patch.object(native.sys, "argv", argv), patch.object(native.sys, "platform", "darwin"), \
                patch.object(native.platform, "machine", return_value="x86_64"), \
                patch.object(native.platform, "mac_ver", return_value=("15.8.3", (), "")), \
                patch.object(native, "run_native", side_effect=fail), redirect_stdout(io.StringIO()) as output:
            self.assertEqual(native.main(), 1)
        raw = output.getvalue()
        self.assertNotIn(secret, raw)
        projected = validate.failure(raw.encode(), 1, "x86_64", "15.8.3")
        self.assertEqual(projected, {"schema": native.SCHEMA, "status": "not-verified",
                                     "failure_phase": "launch-signed-host",
                                     "launch": {"kind": "open-nonzero-exit", "case": "stop-and-independent-b"}})

    def test_native_main_callback_flag_is_opt_in_and_never_changes_failure_code(self):
        prefix = [str(HERE / "check.py"), "--disposable-mac", "--manual-proposal"]
        for enabled in (False, True):
            def fail(diagnostic):
                self.assertIs(diagnostic.group3_atexit_enabled, enabled)
                diagnostic.phase = native.Phase.LAUNCH
                diagnostic.launch = (native.LaunchKind.NONZERO, native.LaunchCase.CANCEL)
                diagnostic.bridge_receipt = native.BridgeObservation.MATCHED
                if enabled:
                    diagnostic.group3_atexit = native.Group3AtexitObservation.OBSERVED
                raise native.checked.Failed("raw private exception")

            argv = prefix + (["--observe-group3-atexit"] if enabled else [])
            with patch.object(native.sys, "argv", argv), patch.object(native.sys, "platform", "darwin"), \
                    patch.object(native.platform, "machine", return_value="x86_64"), \
                    patch.object(native.platform, "mac_ver", return_value=("15.8.3", (), "")), \
                    patch.object(native, "run_native", side_effect=fail), redirect_stdout(io.StringIO()) as output:
                self.assertEqual(native.main(), 1)
            receipt = output.getvalue().encode()
            self.assertNotIn(b"raw private exception", receipt)
            self.assertEqual("diagnostic_variant" in json.loads(receipt), enabled)
            projected = validate.failure(receipt, 1, "x86_64", "15.8.3")
            self.assertEqual(projected["status"], "not-verified")
            self.assertEqual("group3_atexit" in projected["launch"], enabled)

    def test_bounded_terminal_timeout_is_not_consent(self):
        import os
        import pty

        with fx.Workspace() as w:
            broker = fx.Broker(w)
            broker.select(fx.A)
            preview = broker.prepare()
            before = native.independent.oracle(w)
            master, slave = pty.openpty()
            try:
                with os.fdopen(os.dup(slave), "r", encoding="ascii") as inp, \
                        os.fdopen(os.dup(slave), "w", encoding="ascii") as out:
                    self.assertEqual(fx.terminal_decision(broker, preview, inp, out, wait_seconds=0),
                                     fx.Result("rejected", "terminal_input_timeout"))
            finally:
                os.close(master)
                os.close(slave)
            self.assertEqual(broker.confirm(fx.ManualApproval(preview.session, preview.token,
                                                              "APPLY " + preview.token)).status, "rejected")
            self.assertEqual(native.independent.oracle(w), before)

    def test_malformed_or_cross_slot_private_receipts(self):
        with fx.Workspace() as w:
            a, b = w.snapshot(fx.A), w.snapshot(fx.B)
            seed = native.Seed(b, b"", WITNESS)
            obj = sample(1, b)
            p = obj["producer"]
            raw = fx.wire(obj)
            parsed = native.decode_bridge(raw, 1, RUN, SESSION, ATTEMPT, seed)
            with self.assertRaises(native.Refused):
                parsed.claim(3, a)
            with self.assertRaises(native.Refused):
                parsed.claim(2, a)
            self.assertIn(b"reviewed synthetic proposal: B", parsed.claim(2, b))
            with self.assertRaises(native.Refused):
                parsed.claim(2, b)
            bad = (obj | {"session": "wrong"}, obj | {"group": True}, obj | {"run": "wrong"},
                   obj | {"stopped_and_stale_controls": 1}, obj | {"finish_closed_before_reply": False},
                   obj | {"producer": {}}, obj | {"producer": p | {"attempt": "late"}},
                   obj | {"producer": p | {"witness": "precompiled"}},
                   obj | {"producer": p | {"source": "A"}},
                   obj | {"producer": p | {"proposal": p["proposal"] | {"path": "not data"}}},
                   obj | {"producer": p | {"proposal": p["proposal"] | {"base_sha256": "1" * 64}}})
            for item in bad:
                with self.assertRaises(native.Refused):
                    native.decode_bridge(fx.wire(item), 1, RUN, SESSION, ATTEMPT, seed)
            with self.assertRaises(native.Refused):
                native.decode_bridge(raw[:-1] + b',"group":1}', 1, RUN, SESSION, ATTEMPT, seed)

    def test_same_admission_and_pty_independent_actual_git_with_mock_transport(self):
        class FakeNative:
            def __init__(self):
                self.seeds, self.groups = {}, []

            def add(self, slot, snapshot):
                self.seeds[slot] = native.Seed(snapshot, b"", WITNESS)

            def execute(self, group):
                self.groups.append(group)
                x = self.seeds[2 if group == 1 else group]
                return native.decode_bridge(fx.wire(sample(group, x.snapshot)), group,
                                            RUN, SESSION, ATTEMPT, x)

            def producer(self, slot):
                def actual(frozen, _):
                    self.add(slot, frozen)
                    return self.execute(slot).claim(slot, frozen)
                return actual

        with fx.Workspace() as w:
            stub = FakeNative()
            out = native.compose(w, stub)
            self.assertEqual(stub.groups, list(native.GROUPS))
            self.assertEqual(out, validate.OBSERVATIONS)
            self.assertEqual((w.a / fx.RELATIVE).read_bytes(), b"reviewed synthetic proposal: A\n")
            self.assertEqual((w.b / fx.RELATIVE).read_bytes(), fx.BASE_CONTENT)

    def test_portable_real_descriptor_lifecycle(self):
        cc = shutil.which("cc")
        self.assertIsNotNone(cc)
        mode = "-D_DARWIN_C_SOURCE" if sys.platform == "darwin" else "-D_POSIX_C_SOURCE=200809L"
        with tempfile.TemporaryDirectory() as tmp:
            test = Path(tmp) / "test-wire"
            subprocess.run([cc, "-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic", mode,
                            str(HERE / "test_wire.c"), "-o", str(test)], check=True, timeout=10)
            subprocess.run([str(test), tmp], check=True, timeout=5)


if __name__ == "__main__":
    unittest.main()
