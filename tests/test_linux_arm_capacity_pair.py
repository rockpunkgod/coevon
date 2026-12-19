"""Synthetic same-worker pair contracts. No VM, network, or provider."""
import copy
import hashlib
import json
from pathlib import Path
import os
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "packaging/unix"))
import linux_arm_capacity_pair as pair
import linux_fixture_ci as ci
import linux_fixture_vm as vm

COMMIT = "a" * 40
SOURCES = {path: (ROOT / path).read_bytes() for path in vm.REVIEWED}
ARCH = "aarch64"
IMAGE = vm.pinned_image(ARCH)


def jsonbytes(value):
    return json.dumps(value, sort_keys=True).encode("ascii")


def observation(elapsed):
    milestones = dict.fromkeys(ci.ARM_HOST_MARKERS)
    milestones.update(kernel_banner=10, systemd_started=33, cloud_init_local=min(242, elapsed - 10))
    return {"schema": 1, "phase": "measurement", "host_elapsed_s": elapsed,
            "milestones_host_s": milestones,
            "child_cpu_ms": 600000, "child_block_input_ops": 0, "child_block_output_ops": 90000}


def evidence(root, cpus, rc, nonce=None, guest_local=234):
    n = nonce or ("4" if cpus == 4 else "3") * 32
    out = root / f"arm{cpus}"
    plan = {"arch": ARCH, "commit": COMMIT, "image": IMAGE, "reviewed": vm.source_hashes(SOURCES),
            "argv": pair.outputs(out, ci, cpus), "fixture_lifecycle": True, "model_requests": 0,
            "provider_execution_verified": False, "timeouts": {"bootstrap_seconds": 900, "measurement_seconds": 300},
            "stock_rpms": {"lock_sha256": ci.ARM_RPM_LOCK_SHA, "release_repo": ci.ARM_RPM_REPOMD,
                           "signer": ci.ARM_RPM_KEY, "count": len(ci.ARM_RPM_LOCK)}}
    host = {"machine": ARCH, "kernel": "fixture-host", "qemu": "fixture-qemu", "runner_cpu_affinity_count": 4,
            "firmware": {"package": "qemu-efi-aarch64", "version": "fixture-release",
                         "sha256": "f" * 64, "filename": Path(ci.ARCHES[ARCH][2]).name}}
    ready = {stage: dict(ci.ARM_READY_PLAN, run=n, phase=stage) for stage in ("bootstrap", "measurement")}
    rpms = {stage: dict(run=n, phase=stage, lock_sha256=ci.ARM_RPM_LOCK_SHA, signer=ci.ARM_RPM_KEY,
                        signature_check=mode, installed=ci.ARM_RPM_NEVRAS)
            for stage, mode in (("bootstrap", "verified_with_pinned_key"), ("measurement", "installed_nevra_recheck"))}
    boundary = {"kernel": "fixture-guest",
                "packages": {name: ci.ARM_RPM_NEVRAS.get(name, f"{name}-0:1.0-1.fc45.aarch64")
                             for name in ci.PACKAGES}}
    boot = dict(boundary, run=n, arch=ARCH, distro=["fedora", "45"], selinux_enforcing=True)
    run, _ = vm.seed_files(COMMIT, ARCH, SOURCES, IMAGE, nonce=n, bootstrap=boundary, fixture_lifecycle=True)
    line = lambda prefix, value: prefix.encode("ascii") + jsonbytes(value) + b"\n"
    boot_log = (f"[ {guest_local}.123] reporting running 'init-local'\n".encode("ascii")
                + line(ci.ARM_READY_PREFIX, ready["bootstrap"]) + line(ci.ARM_RPM_PREFIX, rpms["bootstrap"])
                + line(ci.BOOT_PREFIX, boot))
    data = {"plan.json": jsonbytes(plan), "host.json": jsonbytes(host), "run.json": jsonbytes(run),
            "bootstrap.json": jsonbytes(dict(boot, arm_readiness=ready["bootstrap"], arm_stock_rpms=rpms["bootstrap"])),
            "bootstrap.log": boot_log}
    if rc == 1:
        failure = {"status": "failed", "provider_execution_verified": False, "error": "TimeoutExpired",
                   "reason": str(subprocess.TimeoutExpired(ci.ARCHES[ARCH][0], 300))}
        data.update({"failure.json": jsonbytes(failure), "measurement.log": b"known early boot only\n"})
    else:
        status = "verified" if rc == 0 else "unsupported"
        probe = {"schema": "coevon.linux.confinement-probe/v1", "fixture_only": True,
                 "gate": "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED", "machine": ARCH, "model_requests": 0,
                 "status": status, "reason": "future test placeholder", "host_control": "passed",
                 "control_observations": {"loopback_nonce_received": True},
                 "modes": {name: {"status": "verified", "observations": {"ok": 1}}
                           for name in ("read-only", "workspace-write")},
                 "lifecycle": {"schema": vm.LIFECYCLE_SCHEMA, "run": n, "status": status,
                               "facts": dict.fromkeys(vm.LIFECYCLE_FACTS, True)}}
        if rc == 77:
            probe["lifecycle"] = {"schema": vm.LIFECYCLE_SCHEMA, "run": n, "status": "not_run"}
        receipt = dict(run, machine=ARCH, distro=["fedora", "45"], uid=1000, kernel=boundary["kernel"],
                       packages=boundary["packages"], interfaces=["lo"], selinux_enforcing=True,
                       bubblewrap="bubblewrap 0.12.0", probe_exit=rc, probe=probe)
        log = (line(ci.ARM_READY_PREFIX, ready["measurement"]) + line(ci.ARM_RPM_PREFIX, rpms["measurement"])
               + line(vm.PREFIX, receipt))
        result = dict(status=status, fixture_only=True, provider_execution_verified=False, bootstrap=boot,
                      receipt=receipt, qemu_exits={"bootstrap": 0, "measurement": 0},
                      arm_readiness=ready, arm_stock_rpms=rpms)
        data.update({"result.json": jsonbytes(result), "measurement.log": log})
    return data


class PairContracts(unittest.TestCase):
    def verify(self, root, cpus, rc, data=None, timing=None):
        return pair.verify_leg(ci, vm, SOURCES, COMMIT, root / f"arm{cpus}", cpus, rc,
                               data if data is not None else evidence(root, cpus, rc),
                               timing if timing is not None else observation(300 if rc == 1 else 262))

    def test_control_timeout_and_trial_true_receipt_are_two_distinct_outcomes(self):
        root = Path("/fixture-pair")
        pair.check_plans(ci, root)
        a, b = self.verify(root, 4, 1), self.verify(root, 3, 0)
        self.assertEqual((a["launcher_rc"], b["launcher_rc"]), (1, 0))
        summary = pair.pair_summary(a, b)
        self.assertTrue(summary["trial_verified_with_margin"])
        self.assertEqual(summary["control"], "measurement_timeout")
        self.assertFalse(summary["provider_execution_verified"])
        fast = self.verify(root, 3, 0, evidence(root, 3, 0, guest_local=136))
        self.assertFalse(pair.pair_summary(a, fast)["trial_verified_with_margin"])
        for marker, clock in (("kernel_banner", None), ("cloud_init_local", None),
                              ("cloud_init_local", 160), ("systemd_started", 255)):
            silent = observation(300)
            silent["milestones_host_s"][marker] = clock
            control = self.verify(root, 4, 1, timing=silent)
            report = pair.pair_summary(control, b)
            self.assertFalse(report["matched_slow_comparison"])
            self.assertFalse(report["trial_verified_with_margin"])
        silent_trial = observation(262)
        silent_trial["milestones_host_s"]["cloud_init_local"] = None
        self.assertFalse(pair.pair_summary(a, self.verify(root, 3, 0, timing=silent_trial))
                         ["matched_slow_comparison"])
        reused = self.verify(root, 3, 0, evidence(root, 3, 0, nonce=a["nonce"]))
        with self.assertRaisesRegex(ValueError, "two independent"):
            pair.pair_summary(a, reused)

    def test_no_wrong_commit_nonce_or_boolean_exit_alias(self):
        root = Path("/fixture-pair")
        base = evidence(root, 3, 0)
        for item, field, value in (("plan.json", "commit", "b" * 40), ("run.json", "arch", "x86_64"),
                                   ("run.json", "run", "c" * 32),
                                   ("result.json", "qemu_exits", {"bootstrap": False, "measurement": 0})):
            with self.subTest(item=item, field=field), self.assertRaises(ValueError):
                bad = {**base, item: jsonbytes(dict(json.loads(base[item]), **{field: value}))}
                self.verify(root, 3, 0, bad)
        with self.assertRaises(ValueError):
            self.verify(root, 3, False, base)
        for change in (base["measurement.log"] * 2, b""):
            with self.assertRaises(ValueError):
                self.verify(root, 3, 0, {**base, "measurement.log": change})
        unsupported = self.verify(root, 3, 77)
        self.assertEqual(unsupported["outcome"], "unsupported")

    def test_outer_timeout_unknown_reap_and_after_receipt_are_ineligible(self):
        root = Path("/fixture-pair")
        base = evidence(root, 4, 1)
        for rc in (124, 130, 137):
            with self.assertRaises(ValueError):
                self.verify(root, 4, rc, base)
        for prefix in (vm.PREFIX, ci.ARM_READY_PREFIX, ci.ARM_RPM_PREFIX):
            late = base["measurement.log"] + b"localhost login: " + prefix.encode("ascii") + b"{}\n"
            with self.assertRaises(ValueError):
                self.verify(root, 4, 1, {**base, "measurement.log": late})
        for marker in ("cloud_final", "fixture_output", "device_output", "rpm_output"):
            seen = observation(300)
            seen["milestones_host_s"][marker] = 296
            with self.assertRaises(ValueError):
                self.verify(root, 4, 1, base, seen)
        with self.assertRaises(ValueError):
            self.verify(root, 4, 1, base, observation(298))
        diag = ci.ARM_HOST_DIAGNOSTIC_PREFIX.encode() + jsonbytes(observation(300)) + b"\n"
        for data in (b"", diag * 2, diag.replace(b"measurement", b"bootstrap")):
            with self.assertRaises(ValueError):
                pair.observe(ci, data)

    def test_inventory_and_disk_cleanup_never_follow_links_or_delete_unlisted_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            evidence_root = root / "retained"
            proof = b"known bounded log"
            index = jsonbytes({"bootstrap.log": {"size": len(proof), "sha256": hashlib.sha256(proof).hexdigest()}})
            pair.copy_retained(evidence_root, {"bootstrap.log": proof}, index)
            self.assertEqual(pair.retained(evidence_root, ci.RETENTION)[0], {"bootstrap.log": proof})
            (evidence_root / "bootstrap.log").write_bytes(b"mutated")
            with self.assertRaises(ValueError):
                pair.retained(evidence_root, ci.RETENTION)
            disks = (IMAGE["name"], "scratch.qcow2", "bootstrap.iso", "measurement.iso")
            sentinel = root / "untouched"
            sentinel.write_bytes(b"not a disk")
            for name in disks[:-1]:
                (root / name).write_bytes(b"leg-owned")
            (root / disks[-1]).symlink_to(sentinel)
            with self.assertRaises(ValueError):
                pair.remove_known_disks(root, IMAGE)
            self.assertTrue(all(os.path.lexists(root / name) for name in disks))
            (root / disks[-1]).unlink()
            (root / disks[-1]).write_bytes(b"leg-owned")
            pair.remove_known_disks(root, IMAGE)
            self.assertEqual(sentinel.read_bytes(), b"not a disk")
            self.assertTrue(evidence_root.is_dir())
            self.assertTrue(all(not os.path.lexists(root / name) for name in disks))

    def test_continuation_output_requires_cleanup_and_preserves_timeout_exit(self):
        for invalid in (True, False):
            self.control_with_cleanup(invalid)

    def control_with_cleanup(self, invalid):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            data = evidence(root, 4, 1)
            diag = ci.ARM_HOST_DIAGNOSTIC_PREFIX.encode() + jsonbytes(observation(300)) + b"\n"
            args = SimpleNamespace(repo=root, commit=COMMIT, leg=4)
            (root / "checked").mkdir()
            for p in pair.path_inputs(root):
                p.mkdir(mode=0o500)
            env = {**dict.fromkeys(pair.CI_KEYS, "fixture"), "GITHUB_OUTPUT": str(root / "step-output")}
            with (patch.dict(os.environ, env), patch.object(pair, "launcher", return_value=(1, diag)) as launch,
                  patch.object(pair, "readonly"), patch.object(pair.os, "statvfs",
                        return_value=SimpleNamespace(f_bavail=2 ** 23, f_frsize=4096)),
                  patch.object(pair, "retained", return_value=(data, b"{}")), patch.object(pair, "copy_retained"),
                  patch.object(pair, "remove_known_disks", side_effect=OSError("unknown cleanup") if invalid else None)):
                if invalid:
                    with self.assertRaises(OSError):
                        pair.run_leg(ci, vm, SOURCES, args, root, root)
                    self.assertFalse((root / "step-output").exists())
                    self.assertFalse((root / "arm4-proof.json").exists())
                else:
                    self.assertEqual(pair.run_leg(ci, vm, SOURCES, args, root, root), 1)
                    self.assertEqual((root / "step-output").read_text(), "pair_continue=true\n")
                    self.assertEqual(pair.decode((root / "arm4-proof.json").read_bytes())["launcher_rc"], 1)
                with self.assertRaisesRegex(ValueError, "cannot be repeated"):
                    pair.run_leg(ci, vm, SOURCES, args, root, root)
                self.assertEqual(launch.call_count, 1)
                self.assertNotIn("--arm-measurement-vcpu3", launch.call_args.args[0])

    def test_both_steps_use_fresh_bound_fixtures_and_compare_validated_retention(self):
        for tamper in (False, True):
            with self.subTest(tamper=tamper), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                (root / "checked").mkdir()
                for p in pair.path_inputs(root):
                    p.mkdir(mode=0o500)
                def synthetic_launcher(argv, _env):
                    trial = "--arm-measurement-vcpu3" in argv
                    cpus, rc = (3, 0) if trial else (4, 1)
                    out = Path(argv[argv.index("--output") + 1])
                    self.assertEqual(out, root / f"arm{cpus}")
                    out.mkdir()
                    for name in (IMAGE["name"], "scratch.qcow2", "bootstrap.iso", "measurement.iso"):
                        (out / name).write_bytes(b"not a real disk")
                    data = evidence(root, cpus, rc)
                    index = jsonbytes({k: {"size": len(v), "sha256": hashlib.sha256(v).hexdigest()}
                                      for k, v in data.items()})
                    pair.copy_retained(out / "retained", data, index)
                    timing = ci.ARM_HOST_DIAGNOSTIC_PREFIX.encode() + jsonbytes(observation(262 if trial else 300))
                    return rc, timing + b"\n"
                env = {**dict.fromkeys(pair.CI_KEYS, "fixture"), "GITHUB_OUTPUT": str(root / "step-output")}
                with (patch.dict(os.environ, env), patch.object(pair, "launcher", side_effect=synthetic_launcher) as run,
                      patch.object(pair, "readonly"), patch.object(pair.os, "statvfs",
                            return_value=SimpleNamespace(f_bavail=2 ** 23, f_frsize=4096)),
                      patch("builtins.print")):
                    self.assertEqual(pair.run_leg(ci, vm, SOURCES, SimpleNamespace(repo=root, commit=COMMIT, leg=4),
                                                  root, root), 1)
                    if tamper:
                        (root / "checked" / "arm4" / "run.json").write_text("{}")
                        with self.assertRaises(ValueError):
                            pair.run_leg(ci, vm, SOURCES, SimpleNamespace(repo=root, commit=COMMIT, leg=3), root, root)
                        self.assertEqual(run.call_count, 1)
                        self.assertFalse((root / "checked" / "pair-summary.json").exists())
                    else:
                        self.assertEqual(pair.run_leg(ci, vm, SOURCES, SimpleNamespace(repo=root, commit=COMMIT, leg=3),
                                                      root, root), 0)
                        self.assertEqual(run.call_count, 2)
                        self.assertTrue(pair.decode((root / "checked" / "pair-summary.json").read_bytes())
                                        ["trial_verified_with_margin"])


if __name__ == "__main__":
    unittest.main()
