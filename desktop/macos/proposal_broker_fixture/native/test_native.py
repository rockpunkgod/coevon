"""Portable structural/defensive checks. A fake runner here is not native proof."""
import importlib.util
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

        def compile_fake(args, phase, _env, _root, source, header):
            self.assertEqual(source, native.FIXTURE_SOURCE)
            self.assertIn("-fobjc-arc", args)
            self.assertIn("-Werror", args)
            self.assertIn(header, args)
            text = header.read_text()
            self.assertNotIn("synthetic source", text)
            self.assertNotIn("witness", text)
            trace.append((phase, text))
            Path(args[-1]).write_bytes(phase.encode("ascii"))  # No compilation or signing.

        def tool_fake(args, phase, _env, _root, *, capture_stderr=False, **_):
            path = Path(args[-1])
            calls.append((phase, path.name, tuple(args)))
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
            runner = native.Runner(Path(d), SimpleNamespace(getsockname=lambda: ("127.0.0.1", 43001)), {})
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
