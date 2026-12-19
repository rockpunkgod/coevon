"""Opt-in guest packaging contracts only; no Fedora guest, image download, or provider."""
import base64
import copy
from contextlib import redirect_stdout
import io
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SRC = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SRC / "packaging/unix"))
import linux_fixture_guest as guest
import linux_fixture_vm as vm


def reviewed_sources():
    return {p: (SRC / p).read_bytes() for p in vm.REVIEWED}


def commit_files(root, files):
    for name, data in files.items():
        p = root / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(data)

    def git(*args):
        return subprocess.run(["/usr/bin/git", "-C", root, *args], capture_output=True,
                              check=True, env=vm.ENV).stdout.decode().strip()

    git("init", "-q")
    git("add", ".")
    git("-c", "user.name=Fixture", "-c", "user.email=fixture@coevon.invalid", "commit", "-qm", "fixture")
    return git("rev-parse", "HEAD")


class OfflineFixtureTests(unittest.TestCase):
    def test_only_exact_git_blobs_go_to_guest(self):
        with tempfile.TemporaryDirectory() as root:
            base = Path(root)

            sha = commit_files(base, {p: p.encode() for p in (*vm.SOURCES, "not-a-fixture")})
            (base / vm.SOURCES[0]).write_text("dirty replacement", encoding="ascii")
            exact = vm.read_git_sources(base, sha, vm.SOURCES)
            self.assertEqual(set(exact), set(vm.SOURCES))
            self.assertEqual(exact[vm.SOURCES[0]], vm.SOURCES[0].encode())
            with self.assertRaises(ValueError):
                vm.read_git_sources(base, sha[:7])

    def test_seed_sends_only_root_owned_read_only_sources_and_runs_as_fixture(self):
        sha = "c" * 40
        run, seed = vm.seed_files(sha, "aarch64", reviewed_sources(),
                                  vm.pinned_image("aarch64"))
        config = json.loads(seed["user-data"].split("\n", 1)[1])
        self.assertEqual(config["users"], [
            {"name": "coevon-fixture", "lock_passwd": True, "shell": "/usr/sbin/nologin"}])
        self.assertFalse(config["ssh_pwauth"])
        rows = config["write_files"]
        self.assertEqual({row["path"] for row in rows},
                         {f"{vm.GUEST_DIR}/{name}" for name in set(run["sources"]) | {"run.json"}})
        self.assertTrue(all(row["owner"] == "root:root" and row["permissions"] == "0444" for row in rows))
        embedded_run = next(row for row in rows if row["path"].endswith("/run.json"))
        self.assertEqual(json.loads(base64.b64decode(embedded_run["content"])), run)
        launch = config["runcmd"][0][2]
        self.assertIn("systemctl stop serial-getty@ttyAMA0.service && exec ", launch)
        self.assertIn("runuser --user coevon-fixture", launch)
        x64_run, x64_seed = vm.seed_files(sha, "x86_64", reviewed_sources(), vm.pinned_image("x86_64"))
        self.assertEqual(x64_run["arch"], "x86_64")
        x64_config = json.loads(x64_seed["user-data"].split("\n", 1)[1])
        self.assertIn("systemctl stop serial-getty@ttyS0.service && exec ", x64_config["runcmd"][0][2])
        self.assertNotIn("packages", config)
        self.assertNotIn("ssh_authorized_keys", seed["user-data"])

    def valid_receipt(self, commit="a" * 40):
        run, _ = vm.seed_files(commit, "x86_64", reviewed_sources(),
                               vm.pinned_image("x86_64"))
        probe = {"schema": "coevon.linux.confinement-probe/v1", "fixture_only": True,
                 "gate": "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED", "model_requests": 0, "machine": "x86_64",
                 "status": "unsupported", "reason": "known environment refusal"}
        receipt = dict(run, distro=["fedora", "45"], uid=1000, machine="x86_64", kernel="test-kernel",
                       selinux_enforcing=True, interfaces=["lo"], bubblewrap="bubblewrap 0.12.0",
                       probe_exit=77, probe=probe)
        return run, receipt

    @staticmethod
    def line(receipt):
        return vm.PREFIX + json.dumps(receipt) + "\n"

    def test_unsupported_does_not_turn_green_and_serial_must_match_run(self):
        run, receipt = self.valid_receipt()
        self.assertEqual(vm.collect(run, "boot log\n" + self.line(receipt), reviewed_sources())[::2], ("unsupported", 77))
        cases = (("run", "different"), ("commit", "b" * 40), ("sources", {}), ("machine", "aarch64"),
                 ("uid", 0), ("uid", True), ("distro", ["ubuntu", "24.04"]), ("probe_exit", 0),
                 ("selinux_enforcing", False), ("interfaces", ["lo", "eth0"]))
        for key, wrong in cases:
            with self.subTest(key=key), self.assertRaises(ValueError):
                vm.collect(run, self.line(dict(receipt, **{key: wrong})), reviewed_sources())
        with self.assertRaises(ValueError):
            vm.collect(run, self.line(receipt) * 2, reviewed_sources())
        changed = copy.deepcopy(run)
        changed["image"]["sha256"] = "f" * 64
        with self.assertRaises(ValueError):
            vm.collect(changed, self.line(dict(receipt, image=changed["image"])), reviewed_sources())

    def test_guest_framing_keeps_strict_collector_after_console_prompt(self):
        run, receipt = self.valid_receipt()
        # The observed guest receipt was larger than 4 KiB, but within the unchanged cap.
        receipt["fixture_test_padding"] = "x" * 4300
        console = io.StringIO()
        console.write("localhost login: ")
        with redirect_stdout(console):
            guest.emit_receipt(receipt)
        serial = console.getvalue()
        self.assertEqual(len(serial.splitlines()), 2)
        self.assertTrue(serial.endswith("\n"))
        self.assertTrue(serial.startswith("localhost login: \n" + vm.PREFIX))
        self.assertEqual(vm.collect(run, serial, reviewed_sources())[::2], ("unsupported", 77))
        for fragment in ("localhost login: ", "arbitrary log prefix ", " "):
            with self.subTest(fragment=fragment), self.assertRaisesRegex(ValueError, "fixture report"):
                vm.collect(run, fragment + self.line(receipt), reviewed_sources())

    def test_dirty_reviewed_source_and_running_rpm_change_are_refused(self):
        run, receipt = self.valid_receipt()
        sources = reviewed_sources()
        for name in vm.REVIEWED:
            with self.subTest(name=name), self.assertRaises(ValueError):
                vm.collect(run, self.line(receipt), dict(sources, **{name: b"changed"}))
        run["bootstrap"] = {"kernel": "test-kernel", "packages": {"gcc": "expected-1:2"}}
        with self.assertRaisesRegex(ValueError, "differ from the bootstrap"):
            vm.collect(run, self.line(dict(receipt, packages={"gcc": "unexpected-1:2"})), sources)

    def test_collect_cli_preserves_unverified_and_rejects_replayed_record(self):
        with tempfile.TemporaryDirectory() as root:
            here = Path(root)
            sha = commit_files(here, reviewed_sources())
            run, receipt = self.valid_receipt(sha)
            record, serial = here / "run.json", here / "serial.log"
            record.write_text(json.dumps(run), encoding="ascii")
            serial.write_text(self.line(receipt), encoding="ascii")
            command = [sys.executable, "-I", "-B", str(SRC / "packaging/unix/linux_fixture_vm.py"), "collect",
                       "--repo", str(here), "--run", str(record), "--serial", str(serial)]
            p = subprocess.run(command, capture_output=True, timeout=10, env=vm.ENV)
            self.assertEqual(p.returncode, 77, p.stderr)
            self.assertFalse(json.loads(p.stdout)["provider_execution_verified"])
            serial.write_text(self.line(dict(receipt, run="2" * 32)), encoding="ascii")
            p = subprocess.run(command, capture_output=True, timeout=10, env=vm.ENV)
            self.assertEqual(p.returncode, 1, p.stderr)
            self.assertFalse(p.stdout)

    def test_collect_cli_requires_each_guest_digest_from_reviewed_git(self):
        sources = reviewed_sources()
        with tempfile.TemporaryDirectory() as root:
            here = Path(root)
            sha = commit_files(here, sources)
            run, receipt = self.valid_receipt(sha)
            record, serial = here / "run.json", here / "serial.log"
            command = [sys.executable, "-I", "-B", str(SRC / vm.VM_SOURCE), "collect",
                       "--repo", str(here), "--run", str(record), "--serial", str(serial)]
            for source in (*vm.SOURCES, vm.GUEST_SOURCE):
                with self.subTest(source=source):
                    name = Path(source).name
                    self.assertEqual(run["sources"][name], hashlib.sha256(sources[source]).hexdigest())
                    replacement = hashlib.sha256(b"not the reviewed source").hexdigest()
                    self.assertNotEqual(run["sources"][name], replacement)
                    # Both records agree, and the complete reviewed set stays correct.
                    changed = {**run["sources"], name: replacement}
                    record.write_text(json.dumps(dict(run, sources=changed)), encoding="ascii")
                    serial.write_text(self.line(dict(receipt, sources=changed)), encoding="ascii")
                    p = subprocess.run(command, capture_output=True, timeout=10, env=vm.ENV)
                    self.assertEqual(p.returncode, 1, p.stderr)
                    self.assertFalse(p.stdout)
                    self.assertIn(b"guest source hashes disagree with reviewed Git blobs", p.stderr)

    def test_pinned_manifest_matches_exact_image_bytes_and_name(self):
        arch = "x86_64"
        with tempfile.TemporaryDirectory() as root:
            here = Path(root)
            image = here / vm.pinned_image(arch)["name"]
            checksum = here / f"Fedora-Cloud-45-1.4-{arch}-CHECKSUM"
            sample = b"QFI\xfb\x00fixed test"
            image.write_bytes(sample)
            digest = hashlib.sha256(sample).hexdigest()
            tag = f"SHA256 ({image.name}) = {digest}\n".encode()
            with patch.dict(vm.IMAGES, {arch: digest}), patch.object(vm, "signature_payload", return_value=tag) as verify:
                self.assertEqual(vm.image_identity(arch, image, checksum, here / "keyring")["sha256"], digest)
                verify.assert_called_once()
                image.write_bytes(sample + b"!")
                with self.assertRaisesRegex(ValueError, "image digest mismatch"):
                    vm.image_identity(arch, image, checksum, here / "keyring")
                for invalid in (tag + tag, tag.replace(digest.encode(), b"f" * 64), b"unrelated"):
                    verify.return_value = invalid
                    with self.assertRaisesRegex(ValueError, "signed checksum"):
                        vm.image_identity(arch, image, checksum, here / "keyring")

    def test_only_successful_gpg_result_from_pinned_release_is_accepted(self):
        with tempfile.TemporaryDirectory() as root:
            tmp = Path(root)
            signed, keyring = tmp / "sample", tmp / "sample.gpg"
            signed.touch()
            keyring.touch()
            line = f"[GNUPG:] VALIDSIG subkey 2026-11-03 1 0 4 0 1 8 01 {vm.KEY}\n".encode()

            with patch.object(vm.subprocess, "run") as call:
                call.return_value = subprocess.CompletedProcess([], 0, b"authenticated manifest", line)
                self.assertEqual(vm.signature_payload(signed, keyring), b"authenticated manifest")
                for rc, statuses in ((1, line), (0, line + line), (0, line.replace(vm.KEY.encode(), b"A" * 40)),
                                     (0, b"[GNUPG:] GOODSIG fake\n")):
                    call.return_value = subprocess.CompletedProcess([], rc, b"manifest", statuses)
                    with self.assertRaises(ValueError):
                        vm.signature_payload(signed, keyring)

    @unittest.skipUnless(Path("/usr/bin/gpg").is_file(), "local GnuPG is not available")
    def test_unsigned_manifest_refused_by_actual_gnupg(self):
        with tempfile.TemporaryDirectory() as root:
            tmp = Path(root)
            keyring, signed = tmp / "test.gpg", tmp / "unsigned"
            keyring.touch()
            signed.write_bytes(b"SHA256 (test) = not-a-signature\n")
            with self.assertRaisesRegex(ValueError, "checksum signature"):
                vm.signature_payload(signed, keyring)


if __name__ == "__main__":
    unittest.main()
