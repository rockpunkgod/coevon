"""Dry-run/CLI validation for a two-boot CI draft. Never boots a guest."""
import base64
import importlib.util
import json
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "packaging/unix/linux_fixture_ci.py"
SPEC = importlib.util.spec_from_file_location("ci_linux_fixture", SCRIPT)
ci = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ci)
SHA = "a" * 40


class TwoBootContract(unittest.TestCase):
    def test_arm_wait_data_changes_only_two_exact_device_jobs(self):
        payloads = []
        for phase in (False, True):
            args = ci.qemu_args("aarch64", Path("guest.qcow2"), Path("seed.iso"), bootstrap=phase)
            options = [args[i + 1] for i, flag in enumerate(args) if flag == "-smbios"]
            self.assertEqual(len(options), 2)
            rows = {}
            for value in options:
                prefix = "type=11,value=io.systemd.credential.binary:systemd.unit-dropin."
                self.assertTrue(value.startswith(prefix))
                label, _, encoded = value[len(prefix):].partition("=")
                self.assertTrue(label.endswith("~99-coevon-fixture-device"))
                rows[label.split("~")[0]] = base64.b64decode(encoded, validate=True)
            self.assertEqual(rows, {
                r"dev-disk-by\x2duuid-E9A8\x2d37B4.device": b"[Unit]\nJobRunningTimeoutSec=120s\n",
                r"dev-disk-by\x2duuid-d751d330\x2d1a8f\x2d4e36\x2da511\x2dd727edf3dbca.device":
                    b"[Unit]\nJobRunningTimeoutSec=120s\n",
            })
            payloads.append(options)
        self.assertEqual(*payloads)
        self.assertNotIn("-smbios", ci.qemu_args("x86_64", Path("d"), Path("s"), bootstrap=False))
        self.assertEqual((ci.BOOT_SECONDS, ci.MEASURE_SECONDS), (900, 300))

    def test_arm_readiness_seed_preserves_provisioning_and_unprivileged_fixture(self):
        nonce = "b" * 32
        boot = json.loads(ci.boot_seed(nonce, "aarch64")["user-data"].split("\n", 1)[1])
        command = boot["runcmd"][0][2]
        self.assertLess(command.index(ci.ARM_READY_PATH), command.index("/usr/bin/dnf"))
        self.assertEqual(boot["write_files"][-1], ci.arm_ready_file())
        self.assertNotIn(ci.ARM_READY_PATH, ci.boot_seed(nonce, "x86_64")["user-data"])
        seed_cfg = {"write_files": [], "runcmd": [["/bin/sh", "-c",
                    "/usr/bin/systemctl stop serial-getty@ttyAMA0.service && "
                    "exec /usr/sbin/runuser --user coevon-fixture -- /usr/bin/python3 original-probe"]]}
        seed = {"user-data": "#cloud-config\n" + json.dumps(seed_cfg), "meta-data": "unchanged"}
        updated = ci.arm_measurement_seed(seed, nonce)
        actual = json.loads(updated["user-data"].split("\n", 1)[1])
        expected = ("stop serial-getty@ttyAMA0.service && /usr/sbin/runuser --user coevon-fixture -- "
                    f"/usr/bin/python3 -I -B {ci.ARM_READY_PATH}")
        self.assertIn(expected, actual["runcmd"][0][2])
        self.assertTrue(actual["runcmd"][0][2].endswith("&& exec " + seed_cfg["runcmd"][0][2].split("&& exec ")[1]))
        self.assertEqual(actual["write_files"], [ci.arm_ready_file()])
        self.assertEqual(updated["meta-data"], seed["meta-data"])
        self.assertIn("--repo=fedora", command)
        bad_seed = dict(seed, **{"user-data": seed["user-data"].replace("ttyAMA0", "tty0")})
        with self.assertRaises(ValueError):
            ci.arm_measurement_seed(bad_seed, nonce)

    def test_arm_witness_rejects_mount_and_device_mismatches(self):
        ns = {"__name__": "readiness_contract_only"}
        exec(compile(ci.ARM_READY_WITNESS, "readiness_witness", "exec"), ns)
        real_dev = {"/dev/vda1": 25301, "/dev/vda2": 25302,
                    "/dev/disk/by-uuid/" + ci.ARM_EFI: 25301,
                    "/dev/disk/by-uuid/" + ci.ARM_ROOT: 25302}

        class Device:
            def __init__(self, value):
                self.value = value
            def __truediv__(self, name):
                return Device(f"{self.value}/{name}")
            def stat(self):
                return SimpleNamespace(st_mode=stat.S_IFBLK, st_rdev=real_dev[self.value])

        def capture(*args):
            if args[0] == "/usr/bin/systemctl":
                self.assertIn(args[-1], ci.ARM_WAIT_UNITS)
                return "ActiveState=active\nJobRunningTimeoutUSec=2min\n"
            self.assertEqual(args[0], "/usr/bin/findmnt")
            target = args[args.index("--mountpoint") + 1]
            want = ci.ARM_READY_PLAN["mounts"][target]
            row = {"target": target, "fstype": want["fstype"], "fsroot": want["fsroot"],
                   "source": "/dev/vda1" if want["uuid"] == ci.ARM_EFI else "/dev/vda2"}
            return json.dumps({"filesystems": [row]})

        ns.update(Path=Device, capture=capture)
        ns["verify"]()
        for old, new in (("=2min", "=45s"), ("=active", "=inactive"),
                         ('"source": "/dev/vda1"', '"source": "/dev/vda2"'),
                         ('"fsroot": "/home"', '"fsroot": "/root"'),
                         ('"filesystems": [', '"filesystems": [], "ignored": [')):
            with self.subTest(old=old, new=new):
                ns["capture"] = lambda *args: capture(*args).replace(old, new)
                with self.assertRaises(ValueError):
                    ns["verify"]()
        ns["capture"] = capture
        real_dev["/dev/disk/by-uuid/" + ci.ARM_EFI] = 999
        with self.assertRaisesRegex(ValueError, "expected UUID"):
            ns["verify"]()

    def test_arm_readiness_reports_are_complete_phase_bound_and_exact(self):
        nonce = "c" * 32
        good = dict(ci.ARM_READY_PLAN, run=nonce, phase="bootstrap")
        def framed(value):
            return ci.ARM_READY_PREFIX + json.dumps(value) + "\n"
        self.assertEqual(ci.parse_arm_readiness(framed(good), nonce, "bootstrap"), good)
        for bad in (dict(good, phase="measurement"), dict(good, run="9" * 32),
                    dict(good, mounts={}), dict(good, devices={}),
                    dict(good, job_running_timeout_seconds=999)):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                ci.parse_arm_readiness(framed(bad), nonce, "bootstrap")
        for serial in ("", framed(good) * 2, "prefix " + framed(good)):
            with self.assertRaises(ValueError):
                ci.parse_arm_readiness(serial, nonce, "bootstrap")

    def test_only_reviewed_public_push_with_exact_arch_and_sha_can_execute(self):
        env = {"GITHUB_ACTIONS": "true", "GITHUB_REPOSITORY": "rockpunkgod/coevon",
               "GITHUB_EVENT_NAME": "push", "GITHUB_REF": ci.PREVIEW, "GITHUB_SHA": SHA,
               "RUNNER_OS": "Linux", "RUNNER_ENVIRONMENT": "github-hosted", "RUNNER_ARCH": "ARM64"}
        ci.execution_scope(env, SHA, "aarch64")
        for key, value in (("GITHUB_EVENT_NAME", "pull_request_target"), ("GITHUB_REF", "refs/heads/main"),
                           ("GITHUB_SHA", "b" * 40), ("GITHUB_REPOSITORY", "fork/coevon"),
                           ("RUNNER_ENVIRONMENT", "self-hosted"), ("RUNNER_ARCH", "X64")):
            with self.subTest(key=key), self.assertRaises(ValueError):
                ci.execution_scope(dict(env, **{key: value}), SHA, "aarch64")

    def test_measurement_has_no_nic_monitor_forward_or_host_share(self):
        for arch in ci.ARCHES:
            with self.subTest(arch=arch):
                for bootstrap in (False, True):
                    args = ci.qemu_args(arch, Path("guest file,1.qcow2"), Path("seed.json"), bootstrap=bootstrap)
                    self.assertEqual(args[args.index("-serial") + 1], "stdio")
                    self.assertEqual(args[args.index("-accel") + 1],
                                     "tcg,thread=multi" if arch == "aarch64" else "tcg")
                    self.assertEqual(args[args.index("-smp") + 1], "4" if arch == "aarch64" else "2")
                    self.assertEqual(args[args.index("-m") + 1], "2560")
                    self.assertEqual(args[args.index("-monitor") + 1], "none")
                    self.assertFalse(any(x in args for x in ("-enable-kvm", "-virtfs", "-fsdev")))
                    self.assertFalse(any("hostfwd" in x or "guestfwd" in x or "vsock" in x for x in args))
                    seed = json.loads(args[args.index("-blockdev", args.index("-blockdev") + 1) + 1])
                    self.assertTrue(seed["read-only"] and seed["file"]["read-only"])
                    if bootstrap and arch == "aarch64":
                        self.assertEqual(args[args.index("-netdev") + 1], "user,id=fixture_bootstrap")
                        self.assertIn("virtio-net-pci,netdev=fixture_bootstrap,mac=52:54:00:13:45:01,"
                                      "romfile=/usr/lib/ipxe/qemu/efi-virtio.rom", args)
                        self.assertNotIn("-nic", args)
                    else:
                        self.assertNotIn("-netdev", args)
                        nic = args[args.index("-nic") + 1]
                        self.assertTrue(nic.startswith("user,") if bootstrap else nic == "none")
                        self.assertFalse(any("romfile=" in x for x in args))

    def test_arm_capacity_must_be_available_before_the_bounded_comparison(self):
        for available in (0, 2, 3):
            with self.subTest(available=available), self.assertRaisesRegex(ValueError, "requires 4 available"):
                ci.check_runner_cpu_capacity("aarch64", available)
        ci.check_runner_cpu_capacity("aarch64", 4)
        ci.check_runner_cpu_capacity("x86_64", 2)

    def test_bootstrap_seed_never_contains_fixture_and_keeps_signatures(self):
        seed = ci.boot_seed("f" * 32)
        user = json.loads(seed["user-data"].split("\n", 1)[1])
        self.assertEqual(user["users"], [])
        self.assertFalse(user["ssh_pwauth"])
        cmd = user["runcmd"][0][2]
        self.assertIn("--repo=fedora", cmd)
        self.assertIn("fedora.pkg_gpgcheck=True", cmd)
        self.assertIn("fedora.sslverify=True", cmd)
        self.assertNotIn("linux_confinement", seed["user-data"])
        self.assertNotIn("ssh_authorized_keys", seed["user-data"])

    def test_package_proof_requires_fresh_nonce_arch_and_all_four_packages(self):
        nonce = "f" * 32
        sample = {"run": nonce, "arch": "aarch64", "distro": ["fedora", "45"],
                  "selinux_enforcing": True, "kernel": "kernel",
                  "packages": {name: f"{name}-0:1.0-1.fc45.aarch64" for name in ci.PACKAGES}}
        def line(state):
            return ci.BOOT_PREFIX + json.dumps(state) + "\n"
        self.assertEqual(ci.parse_boot("system log\n" + line(sample), nonce, "aarch64"), sample)
        for key, bad in (("run", "different"), ("arch", "x86_64"), ("selinux_enforcing", False),
                         ("packages", {"bubblewrap": "bubblewrap-0:1.0-1.fc45.aarch64"})):
            with self.subTest(key=key), self.assertRaises(ValueError):
                ci.parse_boot(line(dict(sample, **{key: bad})), nonce, "aarch64")
        with self.assertRaises(ValueError):
            ci.parse_boot(line(sample) * 2, nonce, "aarch64")

    def test_witness_logs_are_bounded_while_producer_is_running(self):
        with tempfile.TemporaryDirectory() as root:
            here = Path(root)
            path = here / "measurement.log"
            with self.assertRaisesRegex(ValueError, "capture limit"):
                ci.run([sys.executable, "-c", "import os; os.write(1, b'X' * 32768)"],
                       5, path, limit=1024)
            self.assertEqual(path.stat().st_size, 1024)
            with self.assertRaises(subprocess.TimeoutExpired):
                ci.run([sys.executable, "-c", "import time; time.sleep(10)"],
                       0.1, here / "timeout.log", limit=1024)

    def test_retention_uses_explicit_allowlist_and_refuses_large_or_linked_logs(self):
        with tempfile.TemporaryDirectory() as root:
            here = Path(root)
            evidence, retained = here / "evidence", here / "retained"
            evidence.mkdir()
            (evidence / "plan.json").write_bytes(b"{}")
            (evidence / "private-or-unreviewed").write_bytes(b"must never ship")
            ci.retain_bounded(evidence, retained)
            self.assertEqual({p.name for p in retained.iterdir()}, {"inventory.json", "plan.json"})
            with (evidence / "measurement.log").open("wb") as f:
                f.truncate(ci.LOG_CAP + 1)
            with self.assertRaisesRegex(ValueError, "oversize retention"):
                ci.retain_bounded(evidence, here / "refused")
            self.assertFalse((here / "refused").exists())
            (evidence / "measurement.log").unlink()
            (evidence / "measurement.log").symlink_to(evidence / "private-or-unreviewed")
            with self.assertRaises(OSError):
                ci.retain_bounded(evidence, here / "linked")
            self.assertFalse((here / "linked").exists())

    def test_exact_host_module_does_not_import_modified_worktree_bytes(self):
        with tempfile.TemporaryDirectory() as root:
            here = Path(root)
            source_root = SCRIPT.parents[2]
            for path in (ci.LAUNCHER, ci.HOST_VM):
                dst = here / path
                dst.parent.mkdir(parents=True, exist_ok=True)
                dst.write_bytes((source_root / path).read_bytes())
            def git(*args):
                return subprocess.run(["/usr/bin/git", "-C", root, *args], env=ci.ENV,
                                      capture_output=True, check=True).stdout.decode().strip()
            git("init", "-q")
            git("add", ".")
            git("-c", "user.name=Fixture", "-c", "user.email=fixture@coevon.invalid", "commit", "-qm", "fixture")
            sha = git("rev-parse", "HEAD")
            (here / ci.HOST_VM).write_bytes(b"raise AssertionError('unreviewed local helper')\n")
            self.assertEqual(ci.reviewed_host_module(here, sha).SCHEMA, "coevon.linux-offline-vm-fixture/v2")
            (here / ci.LAUNCHER).write_bytes(b"raise AssertionError('wrong launcher')\n")
            git("add", ".")
            git("-c", "user.name=Fixture", "-c", "user.email=fixture@coevon.invalid", "commit", "-qm", "other fixture")
            with self.assertRaisesRegex(ValueError, "launcher is not reviewed"):
                ci.reviewed_host_module(here, git("rev-parse", "HEAD"))

    def test_default_cli_is_pure_plan_even_without_qemu_or_image(self):
        with tempfile.TemporaryDirectory() as root:
            output = Path(root) / "future"
            args = [sys.executable, "-I", "-B", SCRIPT, "--arch", "x86_64", "--commit", SHA,
                    "--repo", "/nonexistent", "--image", "/nonexistent", "--checksum", "/nonexistent",
                    "--keyring", "/nonexistent", "--output", output]
            p = subprocess.run(args, capture_output=True, check=True, timeout=10, env=ci.ENV)
            plan = json.loads(p.stdout)
            self.assertEqual(plan["status"], "plan_only")
            self.assertEqual(plan["model_requests"], 0)
            self.assertFalse(plan["provider_execution_verified"])
            self.assertFalse(output.exists())


if __name__ == "__main__":
    unittest.main()
