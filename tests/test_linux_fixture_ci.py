"""Dry-run/CLI validation for a two-boot CI draft. Never boots a guest."""
import base64
from contextlib import redirect_stderr
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, call, patch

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
        self.assertLess(command.index(ci.ARM_READY_PATH), command.index(ci.ARM_RPM_WITNESS_PATH))
        self.assertEqual(boot["write_files"][-1], ci.arm_ready_file())
        self.assertEqual(boot["write_files"][-2], ci.arm_rpm_witness_file("bootstrap"))
        self.assertNotIn("network-config", ci.boot_seed(nonce, "aarch64"))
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
        self.assertEqual(actual["write_files"], [ci.arm_ready_file(), ci.arm_rpm_witness_file("measurement")])
        self.assertEqual(updated["meta-data"], seed["meta-data"])
        self.assertIn("--disable-repo=*", ci.ARM_RPM_INSTALL)
        self.assertIn("--setopt=localpkg_gpgcheck=True", ci.ARM_RPM_INSTALL)
        self.assertNotIn("/usr/bin/dnf", ci.ARM_RPM_MEASURE)
        self.assertNotIn("/usr/bin/mount", ci.ARM_RPM_MEASURE)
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
                    self.assertNotIn("-netdev", args)
                    nic = args[args.index("-nic") + 1]
                    self.assertTrue(nic.startswith("user,") if bootstrap and arch == "x86_64" else nic == "none")
                    self.assertFalse(any("romfile=" in x for x in args))

    def test_arm_rpm_bytes_are_locked_and_never_follow_symlinks(self):
        with tempfile.TemporaryDirectory() as root:
            here = Path(root)
            path = here / "package.rpm"
            raw = b"checked artifact"
            record = ("example-0:1-2.aarch64", len(raw), hashlib.sha256(raw).hexdigest(), "exact")
            path.write_bytes(raw)
            self.assertEqual(ci.locked_rpm_bytes(path, record), raw)
            path.write_bytes(b"." * len(raw))
            with self.assertRaisesRegex(ValueError, "wrong RPM digest"):
                ci.locked_rpm_bytes(path, record)
            path.write_bytes(b"too short")
            with self.assertRaisesRegex(ValueError, "wrong RPM type/size"):
                ci.locked_rpm_bytes(path, record)
            path.unlink()
            target = here / "target"
            target.write_bytes(raw)
            path.symlink_to(target)
            with self.assertRaises(OSError):
                ci.locked_rpm_bytes(path, record)

    def test_arm_lock_contains_the_complete_release_transaction(self):
        self.assertEqual(len(ci.ARM_RPM_LOCK), 14)
        self.assertEqual(sum(r[1] for r in ci.ARM_RPM_LOCK.values()), 73463537)
        self.assertEqual(ci.ARM_RPM_NEVRAS["make"], "make-1:4.4.1-13.fc45.aarch64")
        self.assertEqual(ci.ARM_RPM_NEVRAS["bubblewrap"], "bubblewrap-0:0.12.0-1.fc45.aarch64")
        self.assertEqual(ci.ARM_RPM_KEY, "4F50A6114CD5C6976A7F1179655A4B02F577861E")
        compile(ci.ARM_RPM_INSTALL, "bootstrap-install", "exec")
        compile(ci.ARM_RPM_MEASURE, "rpm-measurement", "exec")
        self.assertIn('"--define", "_pkgverify_level all"', ci.ARM_RPM_INSTALL)
        self.assertIn("digests signatures OK", ci.ARM_RPM_INSTALL)
        self.assertNotIn("--nogpgcheck", ci.ARM_RPM_INSTALL)
        self.assertNotIn("rpmkeys", ci.ARM_RPM_MEASURE)

    def test_arm_rpm_receipt_binds_nonce_phase_signing_and_all_installed_versions(self):
        nonce = "a" * 32
        def encode(row):
            return ci.ARM_RPM_PREFIX + json.dumps(row) + "\n"
        for phase, mode, anchor in (("bootstrap", "verified_with_pinned_key", ci.BOOT_PREFIX),
                                    ("measurement", "installed_nevra_recheck", ci.ARM_MEASURE_PREFIX)):
            proof = dict(run=nonce, phase=phase, lock_sha256=ci.ARM_RPM_LOCK_SHA, signer=ci.ARM_RPM_KEY,
                         signature_check=mode, installed=ci.ARM_RPM_NEVRAS)
            line = encode(proof)
            final = anchor + "{}\n"
            self.assertEqual(ci.parse_arm_rpms(line + final, nonce, phase), proof)
            for serial in (final, final + line, line * 2 + final, "localhost login: " + line + final,
                           encode(dict(proof, installed={})) + final, encode(dict(proof, signer="dead")) + final,
                           encode(dict(proof, lock_sha256="0" * 64)) + final,
                           encode(dict(proof, signature_check="unverified")) + final,
                           encode(dict(proof, run="b" * 32)) + final):
                with self.subTest(phase=phase, serial=serial), self.assertRaises(ValueError):
                    ci.parse_arm_rpms(serial, nonce, phase)

    def test_arm_bootstrap_requires_signature_and_exact_key_before_install(self):
        sample = b"synthetic stock RPM bytes"
        record = ("example-0:1-2.aarch64", len(sample), hashlib.sha256(sample).hexdigest(), "fixed")
        code, ending = ci.ARM_RPM_INSTALL.rsplit("\ninstall()", 1)
        self.assertFalse(ending.strip())
        for bad in (None, "wrong_key", "digest_only", "corrupt_rpm"):
            with self.subTest(bad=bad), tempfile.TemporaryDirectory() as root:
                trace = []
                ns = {}
                exec(compile(code, "guest-contract-only", "exec"), ns)
                def call(*args, timeout=12, capture=False):
                    trace.append(args)
                    if args[0] == "/usr/bin/mount":
                        mountpoint = args[-1]
                        (mountpoint / "rpms").mkdir()
                        (mountpoint / "rpms" / "example.rpm").write_bytes(
                            b"." * len(sample) if bad == "corrupt_rpm" else sample)
                    elif "--list" in args:
                        pin = "0" * 40 if bad == "wrong_key" else ci.ARM_RPM_KEY
                        return pin.lower() + " Fedora public key\n"
                    elif "--checksig" in args:
                        label = "digests OK" if bad == "digest_only" else "digests signatures OK"
                        return f"{args[-1]}: {label}\n"
                ns.update(LOCK={"example.rpm": record}, call=call, guest_scope=lambda root: self.assertTrue(root),
                          receipt=lambda phase, signature: trace.append(("receipt", phase, signature)),
                          tempfile=SimpleNamespace(TemporaryDirectory=lambda **kw: tempfile.TemporaryDirectory(dir=root)))
                if bad:
                    with self.assertRaises(ValueError):
                        ns["install"]()
                    self.assertFalse(any(args[0] == "/usr/bin/dnf" for args in trace))
                    self.assertEqual(trace[-1][0], "/usr/bin/umount")
                else:
                    ns["install"]()
                    signer = next(i for i, args in enumerate(trace) if "--checksig" in args)
                    idx = next(i for i, args in enumerate(trace) if args[0] == "/usr/bin/dnf")
                    self.assertLess(signer, idx)
                    self.assertIn("--disable-repo=*", trace[idx])
                    self.assertIn("--setopt=localpkg_gpgcheck=True", trace[idx])
                    self.assertEqual(trace[-1], ("receipt", "bootstrap", "verified_with_pinned_key"))

    def test_only_bootstrap_seed_can_receive_stock_rpm_inputs(self):
        with tempfile.TemporaryDirectory() as root:
            here = Path(root)
            with self.assertRaisesRegex(ValueError, "only the private offline provisioning seed"):
                ci.pack_seed(here / "measurement", {"user-data": "test"}, arm_rpms=here)
            with self.assertRaisesRegex(ValueError, "only the private offline provisioning seed"):
                ci.pack_seed(here / "bootstrap", {"network-config": "test"}, arm_rpms=here)
            with self.assertRaisesRegex(ValueError, "incomplete or extra"):
                ci.copy_arm_rpms(here, here / "second")
            self.assertFalse((here / "second").exists())

    def test_arm_capacity_must_be_available_before_the_bounded_comparison(self):
        for available in (0, 2, 3):
            with self.subTest(available=available), self.assertRaisesRegex(ValueError, "requires 4 available"):
                ci.check_runner_cpu_capacity("aarch64", available)
        ci.check_runner_cpu_capacity("aarch64", 4)
        ci.check_runner_cpu_capacity("x86_64", 2)

    def test_three_vcpu_trial_changes_only_the_arm_measurement_smp_value(self):
        disk, seed = Path("fixture space,with comma/guest.qcow2"), Path("read-only seed.iso")
        baseline = ci.qemu_args("aarch64", disk, seed, bootstrap=False)
        expected = baseline.copy()
        smp = expected.index("-smp") + 1
        self.assertEqual(expected[smp], "4")
        expected[smp] = "3"
        self.assertEqual(ci.qemu_args("aarch64", disk, seed, bootstrap=False, arm_measurement_vcpu3=True),
                         expected)
        self.assertEqual(ci.qemu_args("aarch64", disk, seed, bootstrap=True)[smp], "4")
        ci.check_runner_cpu_capacity("aarch64", 4)
        with self.assertRaisesRegex(ValueError, "requires 4 available runner CPUs"):
            ci.check_runner_cpu_capacity("aarch64", 3)

    def test_three_vcpu_trial_rejects_other_phases_architectures_and_nonboolean_values(self):
        disk, seed = Path("guest.qcow2"), Path("seed.iso")
        for arch, bootstrap in (("aarch64", True), ("x86_64", True), ("x86_64", False)):
            with self.subTest(arch=arch, bootstrap=bootstrap), self.assertRaisesRegex(ValueError, "ARM measurement only"):
                ci.qemu_args(arch, disk, seed, bootstrap=bootstrap, arm_measurement_vcpu3=True)
        for bad in (3, "true", None):
            with self.subTest(value=bad), self.assertRaisesRegex(ValueError, "exact boolean"):
                ci.qemu_args("aarch64", disk, seed, bootstrap=False, arm_measurement_vcpu3=bad)

    def test_three_vcpu_trial_cli_is_plan_only_unless_execution_is_independently_requested(self):
        with tempfile.TemporaryDirectory() as root:
            output = Path(root) / "not-created"
            def plan_args(arch):
                return [sys.executable, "-I", "-B", SCRIPT, "--arch", arch, "--commit", SHA,
                        "--repo", "/nonexistent", "--image", "/nonexistent", "--checksum", "/nonexistent",
                        "--keyring", "/nonexistent", "--output", output]
            args = plan_args("aarch64")
            before = subprocess.run(args, capture_output=True, check=True, timeout=10, env=ci.ENV)
            trial = subprocess.run([*args, "--arm-measurement-vcpu3"], capture_output=True, check=True,
                                   timeout=10, env=ci.ENV)
            expected = json.loads(before.stdout)
            self.assertEqual(expected["status"], "plan_only")
            self.assertEqual(expected["timeouts"], {"bootstrap_seconds": 900, "measurement_seconds": 300})
            measurement = expected["argv"]["measurement"]
            measurement[measurement.index("-smp") + 1] = "3"
            self.assertEqual(json.loads(trial.stdout), expected)
            self.assertEqual(trial.stderr, b"")
            bad_cases = [
                [*plan_args("x86_64"), "--arm-measurement-vcpu3", "--execute-fixture-boots"],
                [*args, "--arm-measurement-vcpu3=2"],
                [*args, "--arm-measurement-vcpu"],
            ]
            for bad_args in bad_cases:
                with self.subTest(flag=bad_args[-1]):
                    rejected = subprocess.run(bad_args, capture_output=True, timeout=10, env=ci.ENV)
                    self.assertEqual(rejected.returncode, 2)
                    self.assertEqual(rejected.stdout, b"")
            self.assertFalse(output.exists())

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

    def test_arm_host_diagnostic_has_only_fixed_counters_and_serial_sightings(self):
        argv, timeout, log, limit = ["/private/example/qemu", "-no-user-config"], 300, Path("hidden.log"), 1024
        def scripted_run(actual_argv, actual_timeout, actual_log, actual_limit, *, observe, reaped):
            self.assertEqual((actual_argv, actual_timeout, actual_log, actual_limit), (argv, timeout, log, limit))
            observe(b"Linux version private-hostname\r\ncloud-init reporting running 'init-", 110)
            observe(b"local' with private path /scratch/nowhere\n", 111)
            observe(b"running 'init-local' repeated\nsecret=private-output\n", 112)
            reaped[0] = True
            return 0
        output = io.StringIO()
        with (patch.object(ci, "run", side_effect=scripted_run), redirect_stderr(output),
              patch.object(ci, "child_usage", side_effect=[(1.25, 7, 8), (1.5, 9, 13)])):
            self.assertEqual(ci.run_arm_measurement_diagnostic(argv, timeout, log, limit), 0)
        line = output.getvalue()
        self.assertLess(len(line.encode("ascii")), 4096)
        self.assertEqual(line.count("\n"), 1)
        self.assertTrue(line.startswith(ci.ARM_HOST_DIAGNOSTIC_PREFIX))
        self.assertNotRegex(line, r"private|scratch|hidden\.log")
        report = json.loads(line.removeprefix(ci.ARM_HOST_DIAGNOSTIC_PREFIX))
        self.assertEqual(set(report), {"schema", "phase", "host_elapsed_s", "milestones_host_s",
                                       "child_cpu_ms", "child_block_input_ops", "child_block_output_ops"})
        self.assertEqual((report["schema"], report["phase"]), (1, "measurement"))
        self.assertEqual((report["child_cpu_ms"], report["child_block_input_ops"],
                          report["child_block_output_ops"]), (250, 2, 5))
        self.assertEqual(set(report["milestones_host_s"]), set(ci.ARM_HOST_MARKERS))
        self.assertEqual(report["milestones_host_s"]["kernel_banner"], 110)
        self.assertEqual(report["milestones_host_s"]["cloud_init_local"], 111)
        self.assertIsNone(report["milestones_host_s"]["fixture_output"])

    def test_arm_host_diagnostic_keeps_timeout_and_still_reports_missing_counters(self):
        output = io.StringIO()
        with tempfile.TemporaryDirectory() as root, redirect_stderr(output):
            argv = [sys.executable, "-c", "import time; time.sleep(10)"]
            with (patch.object(ci, "child_usage", side_effect=OSError("do not disclose diagnostics exception")),
                  self.assertRaises(subprocess.TimeoutExpired) as stopped):
                ci.run_arm_measurement_diagnostic(argv, 0.1, Path(root) / "timeout.log", 1024)
        self.assertEqual((stopped.exception.cmd, stopped.exception.timeout), (argv[0], 0.1))
        line = output.getvalue()
        self.assertNotIn("do not disclose", line)
        report = json.loads(line.removeprefix(ci.ARM_HOST_DIAGNOSTIC_PREFIX))
        self.assertIsNone(report["child_cpu_ms"])

    def test_failed_observer_or_sink_does_not_change_original_capture(self):
        with tempfile.TemporaryDirectory() as root:
            argv = [sys.executable, "-c", "print('capture remains exact')"]
            target = Path(root) / "observation.log"
            with patch.object(ci.ArmHostMilestones, "observe", side_effect=RuntimeError("optional observer failed")), \
                    patch("builtins.print", side_effect=BrokenPipeError):
                self.assertEqual(ci.run_arm_measurement_diagnostic(argv, 5, target, 1024), 0)
            self.assertEqual(target.read_bytes(), b"capture remains exact\n")

    def test_arm_host_diagnostic_init_failure_runs_baseline_exactly_once(self):
        argv, timeout, log, limit = ["/disposable/qemu"], 300, Path("measurement.log"), 1024
        for target, name in ((ci, "ArmHostMilestones"), (ci.time, "monotonic")):
            with self.subTest(name=name):
                output = io.StringIO()
                with (patch.object(target, name, side_effect=RuntimeError("optional init failed")),
                      patch.object(ci, "run", return_value=0) as baseline, redirect_stderr(output)):
                    self.assertEqual(ci.run_arm_measurement_diagnostic(argv, timeout, log, limit), 0)
                baseline.assert_called_once_with(argv, timeout, log, limit)
                self.assertEqual(output.getvalue(), "")
                # Failing fallback is not caught or retried either.
                failure = subprocess.TimeoutExpired(argv[0], timeout)
                with (patch.object(target, name, side_effect=RuntimeError("optional init failed")),
                      patch.object(ci, "run", side_effect=failure) as baseline,
                      self.assertRaises(subprocess.TimeoutExpired) as raised):
                    ci.run_arm_measurement_diagnostic(argv, timeout, log, limit)
                self.assertIs(raised.exception, failure)
                baseline.assert_called_once_with(argv, timeout, log, limit)

    def test_arm_host_diagnostic_omits_output_if_launch_or_reap_unknown(self):
        argv = ["/disposable/qemu"]
        with tempfile.TemporaryDirectory() as root:
            launch_error = OSError("fixture launch failed")
            out = io.StringIO()
            with (redirect_stderr(out), patch.object(ci.subprocess, "Popen", side_effect=launch_error) as launch,
                  self.assertRaises(OSError) as raised):
                ci.run_arm_measurement_diagnostic(argv, 300, Path(root) / "launch.log", 1024)
            self.assertIs(raised.exception, launch_error)
            self.assertEqual(launch.call_count, 1)
            self.assertEqual(out.getvalue(), "")

            cleanup_error = OSError("fixture wait could not establish child exit")
            child = SimpleNamespace(pid=123, stdout=io.BytesIO(), wait=Mock(side_effect=cleanup_error))
            out = io.StringIO()
            with (redirect_stderr(out), patch.object(ci.subprocess, "Popen", return_value=child) as launch,
                  patch.object(ci.os, "killpg") as kill, patch.object(ci.selectors, "DefaultSelector") as selector,
                  self.assertRaises(OSError) as raised):
                selector.return_value.__enter__.return_value.select.return_value = []
                ci.run_arm_measurement_diagnostic(argv, 300, Path(root) / "wait.log", 1024)
            self.assertIs(raised.exception, cleanup_error)
            self.assertEqual(launch.call_count, 1)
            kill.assert_called_once_with(child.pid, ci.signal.SIGKILL)
            child.wait.assert_called_once_with()
            self.assertEqual(out.getvalue(), "")

    def test_arm_host_diagnostic_observation_clock_failure_keeps_deadline(self):
        child = SimpleNamespace(pid=123, stdout=io.BytesIO(), wait=Mock(return_value=0))
        argv = ["/disposable/qemu", "-nic", "none"]
        out = io.StringIO()
        times = [10, 20, 21, RuntimeError("optional capture clock failed"), 22, 23, 24]
        with tempfile.TemporaryDirectory() as root:
            target = Path(root) / "clock.log"
            with (redirect_stderr(out), patch.object(ci.time, "monotonic", side_effect=times),
                  patch.object(ci.subprocess, "Popen", return_value=child) as launch,
                  patch.object(ci.selectors, "DefaultSelector") as selector,
                  patch.object(ci.os, "read", side_effect=[b"existing capture\n", b""]),
                  patch.object(ci.os, "killpg") as kill,
                  patch.object(child.stdout, "fileno", return_value=4)):
                select = selector.return_value.__enter__.return_value.select
                select.return_value = [object()]
                self.assertEqual(ci.run_arm_measurement_diagnostic(argv, 5, target, 1024), 0)
            self.assertEqual(target.read_bytes(), b"existing capture\n")
        self.assertEqual(select.call_args_list, [call(4), call(3)])
        child.wait.assert_called_once_with(timeout=2)
        kill.assert_not_called()
        launch.assert_called_once_with(argv, stdin=ci.subprocess.DEVNULL, stdout=ci.subprocess.PIPE,
                                       stderr=ci.subprocess.STDOUT, env=ci.ENV, start_new_session=True)
        self.assertTrue(out.getvalue().startswith(ci.ARM_HOST_DIAGNOSTIC_PREFIX))
        self.assertNotIn("optional capture clock failed", out.getvalue())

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
            self.assertNotIn("fixture_lifecycle", plan)
            opted = subprocess.run([*args, "--fixture-lifecycle"], capture_output=True, check=True,
                                   timeout=10, env=ci.ENV)
            self.assertEqual(json.loads(opted.stdout), {**plan, "fixture_lifecycle": True})
            for arch in ("x86_64", "aarch64"):
                args[5] = arch
                plain = subprocess.run(args, capture_output=True, check=True, timeout=10, env=ci.ENV)
                diagnostics = subprocess.run([*args, "--arm-host-boot-diagnostics"], capture_output=True,
                                             check=True, timeout=10, env=ci.ENV)
                self.assertEqual((diagnostics.stdout, diagnostics.stderr), (plain.stdout, plain.stderr))
            self.assertFalse(output.exists())
            self.assertFalse(output.exists())


if __name__ == "__main__":
    unittest.main()
