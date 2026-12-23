"""Host-only coordinator for the single, separately requested ARM 4/3 pair.

Each leg still uses the unmodified two-boot launcher and its exact receipts.
No fallback runner, retries, or recovery from unknown child termination.
"""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys


ARCH = "aarch64"
FIXTURE = Path(__file__).with_name("linux_fixture_ci.py")
PAIR_NAME = re.compile(r"coevon-arm-pair\.[a-zA-Z0-9]{6,16}")
CONTROL, TRIAL = 4, 3
SMALL = 64 * 1024
MIN_FREE = 4 * 1024 ** 3
CI_KEYS = ("GITHUB_ACTIONS", "GITHUB_REPOSITORY", "GITHUB_EVENT_NAME", "GITHUB_REF", "GITHUB_SHA",
           "RUNNER_OS", "RUNNER_ARCH", "RUNNER_ENVIRONMENT")


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def unique(pairs):
    value = dict(pairs)
    require(len(pairs) == len(value), "duplicate object keys")
    return value


def decode(value):
    return json.loads(value, object_pairs_hook=unique)


def same(a, b):
    # Python bools compare equal to ints; evidence must also match wire types.
    return json.dumps(a, sort_keys=True) == json.dumps(b, sort_keys=True)


def record(path, value):
    with path.open("xb") as stream:
        stream.write((json.dumps(value, sort_keys=True) + "\n").encode("ascii"))


def bounded(path, limit):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as stream:
        require(stat.S_ISREG(os.fstat(stream.fileno()).st_mode), "non-regular evidence")
        value = stream.read(limit + 1)
    require(len(value) <= limit, "excess evidence")
    return value


def retained(root, limits):
    require(root.is_dir() and not root.is_symlink(), "missing regular retention directory")
    inventory = bounded(root / "inventory.json", SMALL)
    entries = decode(inventory)
    require(isinstance(entries, dict) and entries and entries.keys() <= limits.keys()
            and set(entries) | {"inventory.json"} == {path.name for path in root.iterdir()},
            "retention inventory is not the approved file set")
    data = {}
    for key, item in entries.items():
        value = bounded(root / key, limits[key])
        require(isinstance(item, dict) and type(item.get("size")) is int
                and item == {"size": len(value), "sha256": hashlib.sha256(value).hexdigest()},
                "retained content does not match inventory")
        data[key] = value
    return data, inventory


def copy_retained(destination, data, inventory):
    destination.mkdir(mode=0o700)
    for name, value in {**data, "inventory.json": inventory}.items():
        with (destination / name).open("xb") as stream:
            stream.write(value)


def outputs(out, ci, cpus):
    disk = out / "scratch.qcow2"
    return {"bootstrap": ci.qemu_args(ARCH, disk, out / "bootstrap.iso", bootstrap=True),
            "measurement": ci.qemu_args(ARCH, disk, out / "measurement.iso", bootstrap=False,
                                       arm_measurement_vcpu3=cpus == TRIAL)}


def check_plans(ci, root):
    require(ci.GUEST_CPUS[ARCH] == CONTROL and (ci.BOOT_SECONDS, ci.MEASURE_SECONDS) == (900, 300),
            "baseline resource or time boundary changed")
    control, trial = (outputs(root, ci, cpus) for cpus in (CONTROL, TRIAL))
    args = control["measurement"]
    at = args.index("-smp") + 1
    require(args[at] == "4" and control["bootstrap"] == trial["bootstrap"]
            and args[:at] + ["3"] + args[at + 1:] == trial["measurement"],
            "the proposed plans do not differ by exactly one measurement CPU value")
    for plan in (control, trial):
        for seq in plan.values():
            require(seq.count("-nic") == 1 and seq[seq.index("-nic") + 1] == "none",
                    "the ARM boots must not have a NIC")


def observe(ci, raw):
    prefix = ci.ARM_HOST_DIAGNOSTIC_PREFIX.encode("ascii")
    lines = [line for line in raw.splitlines() if line.startswith(prefix)]
    require(len(lines) == 1 and len(lines[0]) + 1 < ci.ARM_HOST_DIAGNOSTIC_CAP,
            "measurement child reap observation missing, duplicate or oversize")
    evidence = decode(lines[0][len(prefix):])
    check_observation(ci, evidence)
    return evidence


def check_observation(ci, evidence):
    fields = {"schema", "phase", "host_elapsed_s", "milestones_host_s", "child_cpu_ms",
              "child_block_input_ops", "child_block_output_ops"}
    require(isinstance(evidence, dict) and set(evidence) == fields
            and type(evidence["schema"]) is int and evidence["schema"] == 1
            and evidence["phase"] == "measurement", "wrong measurement observation shape")
    elapsed = evidence["host_elapsed_s"]
    require(type(elapsed) is int and 0 <= elapsed <= 330, "invalid bounded measurement time")
    milestones = evidence["milestones_host_s"]
    require(isinstance(milestones, dict) and set(milestones) == set(ci.ARM_HOST_MARKERS)
            and all(x is None or type(x) is int and 0 <= x <= min(elapsed, ci.MEASURE_SECONDS)
                    for x in milestones.values()), "invalid measurement milestones")
    for key in ("child_cpu_ms", "child_block_input_ops", "child_block_output_ops"):
        x = evidence[key]
        require(x is None or type(x) is int and 0 <= x <= 2 ** 53, "invalid optional host counter")


def serial_object(serial, prefix):
    rows = [line[len(prefix):] for line in serial.splitlines() if line.startswith(prefix)]
    require(len(rows) == 1, "missing or duplicate serial receipt")
    require(isinstance(decode(rows[0]), dict), "receipt must be a unique JSON object")


def bootstrap_local(serial):
    terminal = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
    pattern = re.compile(r"^\[\s*(\d{1,4})(?:\.\d+)?\].*running 'init-local'")
    hits = [match[1] for row in serial.splitlines()
            if (match := pattern.match(terminal.sub("", row[:2048]).strip()))]
    return int(hits[0]) if len(hits) == 1 else None


def verify_leg(ci, vm, sources, commit, out, cpus, rc, data, observation):
    require(type(cpus) is int and cpus in (CONTROL, TRIAL), "invalid fixed leg")
    require(type(rc) is int and rc in (0, 1, 77), "this launcher outcome cannot prove a pair leg")
    check_observation(ci, observation)
    image = vm.pinned_image(ARCH)
    plan = decode(data["plan.json"])
    expected_plan = {
        "arch": ARCH, "commit": commit, "image": image, "reviewed": vm.source_hashes(sources),
        "argv": outputs(out, ci, cpus), "fixture_lifecycle": True, "model_requests": 0,
        "provider_execution_verified": False,
        "timeouts": {"bootstrap_seconds": 900, "measurement_seconds": 300},
        "stock_rpms": {"lock_sha256": ci.ARM_RPM_LOCK_SHA, "release_repo": ci.ARM_RPM_REPOMD,
                       "signer": ci.ARM_RPM_KEY, "count": len(ci.ARM_RPM_LOCK)},
    }
    require(same(plan, expected_plan), "retained qemu plan does not match this leg")
    host = decode(data["host.json"])
    require(isinstance(host, dict)
            and set(host) == {"machine", "kernel", "qemu", "firmware", "runner_cpu_affinity_count"}
            and host["machine"] == ARCH and all(isinstance(host[x], str) and host[x] for x in ("kernel", "qemu"))
            and type(host["runner_cpu_affinity_count"]) is int, "wrong retained runner scope")
    firmware = host["firmware"]
    require(isinstance(firmware, dict) and firmware.get("package") == "qemu-efi-aarch64"
            and firmware.get("filename") == Path(ci.ARCHES[ARCH][2]).name
            and isinstance(firmware.get("version"), str) and firmware["version"]
            and isinstance(firmware.get("sha256"), str) and re.fullmatch(r"[a-f0-9]{64}", firmware["sha256"]),
            "wrong retained firmware scope")
    ci.check_runner_cpu_capacity(ARCH, host["runner_cpu_affinity_count"])
    run = decode(data["run.json"])
    nonce = run["run"]
    require(isinstance(nonce, str) and re.fullmatch(r"[a-f0-9]{32}", nonce), "invalid leg nonce")
    boot = data["bootstrap.log"].decode("utf-8", "replace")
    serial = data["measurement.log"].decode("utf-8", "replace")
    for prefix in (ci.BOOT_PREFIX, ci.ARM_READY_PREFIX, ci.ARM_RPM_PREFIX):
        serial_object(boot, prefix)
    raw_boot = ci.parse_boot(boot, nonce, ARCH)
    bootstrap = dict(raw_boot, arm_readiness=ci.parse_arm_readiness(boot, nonce, "bootstrap"),
                     arm_stock_rpms=ci.parse_arm_rpms(boot, nonce, "bootstrap"))
    require(same(decode(data["bootstrap.json"]), bootstrap), "stored bootstrap disagrees with receipts")
    boundary = {key: raw_boot[key] for key in ("kernel", "packages")}
    expected_run, _ = vm.seed_files(commit, ARCH, sources, image, nonce=nonce, bootstrap=boundary,
                                   fixture_lifecycle=True)
    require(same(run, expected_run), "leg record does not match exact run, sources and bootstrap")
    if rc in (0, 77):
        require("failure.json" not in data, "completed leg also retained a failure")
        for prefix in (vm.PREFIX, ci.ARM_READY_PREFIX, ci.ARM_RPM_PREFIX):
            serial_object(serial, prefix)
        status, receipt, code = vm.collect(run, serial, sources)
        require(status == ("verified" if rc == 0 else "unsupported") and type(code) is int and code == rc,
                "measurement exit does not match independently checked evidence")
        result = decode(data["result.json"])
        expected = {"status": status, "fixture_only": True, "provider_execution_verified": False,
                    "bootstrap": raw_boot, "receipt": receipt, "qemu_exits": {"bootstrap": 0, "measurement": 0},
                    "arm_readiness": {phase: ci.parse_arm_readiness(raw, nonce, phase)
                                      for phase, raw in (("bootstrap", boot), ("measurement", serial))},
                    "arm_stock_rpms": {phase: ci.parse_arm_rpms(raw, nonce, phase)
                                       for phase, raw in (("bootstrap", boot), ("measurement", serial))}}
        require(same(result, expected), "stored measurement does not match independently checked evidence")
        outcome = status
    else:
        reason = str(subprocess.TimeoutExpired(ci.ARCHES[ARCH][0], ci.MEASURE_SECONDS))
        failure = decode(data["failure.json"])
        final_markers = ("cloud_final", "device_output", "rpm_output", "fixture_output")
        final_serial = (ci.ARM_HOST_MARKERS["cloud_final"].decode("ascii"),
                        ci.ARM_READY_PREFIX, ci.ARM_RPM_PREFIX, vm.PREFIX)
        require(same(failure, {"status": "failed", "provider_execution_verified": False,
                               "error": "TimeoutExpired", "reason": reason})
                and observation["host_elapsed_s"] >= ci.MEASURE_SECONDS
                and "result.json" not in data
                and all(observation["milestones_host_s"][key] is None for key in final_markers)
                # A serial-getty prompt can prefix a receipt on the same line.
                and not any(marker in serial for marker in final_serial),
                "failure is not a confirmed inner measurement timeout before a receipt")
        outcome = "measurement_timeout"
    return {"commit": commit, "cpus": cpus, "nonce": nonce, "launcher_rc": rc, "outcome": outcome,
            "host_digest": hashlib.sha256(json.dumps(host, sort_keys=True).encode("ascii")).hexdigest(),
            "bootstrap_guest_init_local_s": bootstrap_local(boot), "measurement": observation}


def remove_known_disks(out, image):
    # Only called after the launcher returned and its own diagnostic confirmed
    # the measurement wait. This is not arbitrary descendant-tree attestation.
    names = (image["name"], "scratch.qcow2", "bootstrap.iso", "measurement.iso")
    require(len(set(names)) == 4 and all(Path(name).name == name for name in names), "invalid disk file set")
    fd = os.open(out, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        for name in names:
            info = os.stat(name, dir_fd=fd, follow_symlinks=False)
            require(stat.S_ISREG(info.st_mode) and info.st_uid == os.geteuid() and info.st_nlink == 1,
                    "disk cleanup scope not proven")
        for name in names:
            os.unlink(name, dir_fd=fd)
    finally:
        os.close(fd)


def launcher(argv, env):
    # Do not echo raw stderr, and never accumulate an unbounded diagnostic.
    raw = bytearray()
    too_much = False
    with subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                          stderr=subprocess.PIPE, env=env) as child:
        while chunk := child.stderr.read(16384):
            if len(raw) + len(chunk) > SMALL:
                too_much = True
            if not too_much:
                raw.extend(chunk)
        rc = child.wait()
    require(not too_much, "launcher stderr exceeds the bounded observation envelope")
    return rc, bytes(raw)


def old_leg(ci, vm, sources, sha, root):
    record_path = root / "arm4-proof.json"
    proof = decode(bounded(record_path, SMALL))
    files, _ = retained(root / "checked" / "arm4", ci.RETENTION)
    verified = verify_leg(ci, vm, sources, sha, root / "arm4", CONTROL, proof["launcher_rc"],
                          files, proof["measurement"])
    require(same(proof, verified) and proof["outcome"] in ("verified", "measurement_timeout"),
            "baseline proof changed or cannot authorize continuation")
    for name in (vm.pinned_image(ARCH)["name"], "scratch.qcow2", "bootstrap.iso", "measurement.iso"):
        require(not os.path.lexists(root / "arm4" / name), "baseline disk still present")
    return verified


def pair_summary(a, b):
    require(a["commit"] == b["commit"] and a["nonce"] != b["nonce"]
            and (a["cpus"], b["cpus"]) == (CONTROL, TRIAL), "not two independent variants")
    x, y = (p["bootstrap_guest_init_local_s"] for p in (a, b))
    start = ("kernel_banner", "systemd_started", "cloud_init_local")
    progress = [[p["measurement"]["milestones_host_s"][key] for key in start] for p in (a, b)]
    local_seen = all(all(type(t) is int for t in times) and times == sorted(times) for times in progress)
    comparable = (a["host_digest"] == b["host_digest"] and x is not None and y is not None
                  and min(x, y) >= 200 and abs(x - y) * 100 <= 15 * max(x, y)
                  and local_seen and progress[0][-1] >= 200)
    t0, t1 = (p["measurement"]["host_elapsed_s"] for p in (a, b))
    delta = (300 if a["outcome"] == "measurement_timeout" else t0) - t1
    improvement = comparable and b["outcome"] == "verified" and t1 <= 270 and delta >= 30
    return {"control": a["outcome"], "trial": b["outcome"], "control_bootstrap_guest_s": x,
            "trial_bootstrap_guest_s": y, "control_measurement_host_s": t0, "trial_measurement_host_s": t1,
            "control_init_local_host_s": progress[0][-1], "trial_init_local_host_s": progress[1][-1],
            "matched_slow_comparison": comparable, "trial_verified_with_margin": improvement,
            "provider_execution_verified": False}


def path_inputs(temp):
    source = temp / "coevon-fedora-input"
    rpm = temp / "coevon-fedora-arm-rpms"
    return source, rpm


def readonly(path):
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode) and info.st_uid == os.geteuid() and not info.st_mode & 0o222,
            "signed source input is not an owned read-only file")


def readonly_directory(path):
    info = path.lstat()
    require(stat.S_ISDIR(info.st_mode) and info.st_uid == os.geteuid() and not info.st_mode & 0o222,
            "signed source directory is not owned and read-only")


def run_leg(ci, vm, sources, args, root, temp):
    cpus, sha = args.leg, args.commit
    out = root / f"arm{cpus}"
    attempt = root / f"arm{cpus}-started.json"
    proof_path = root / f"arm{cpus}-proof.json"
    require(all(not os.path.lexists(path) for path in (out, attempt, proof_path)), "pair leg cannot be repeated")
    previous = old_leg(ci, vm, sources, sha, root) if cpus == TRIAL else None
    source, rpm = path_inputs(temp)
    image = vm.pinned_image(ARCH)
    base, checksum, keyring = (source / name for name in
                              (image["name"], "Fedora-Cloud-45-1.4-aarch64-CHECKSUM", "fedora.gpg"))
    for directory in (source, rpm):
        readonly_directory(directory)
    for p in (base, checksum, keyring, *(rpm / name for name in ci.ARM_RPM_LOCK)):
        readonly(p)
    free = os.statvfs(root)
    require(free.f_bavail * free.f_frsize >= MIN_FREE, "insufficient scratch space for an independent leg")
    argv = [sys.executable, "-I", "-B", str(FIXTURE), "--repo", str(args.repo), "--commit", sha,
            "--arch", ARCH, "--image", str(base), "--checksum", str(checksum), "--keyring", str(keyring),
            "--output", str(out), "--execute-fixture-boots", "--fixture-lifecycle", "--arm-host-boot-diagnostics",
            "--arm-rpm-inputs", str(rpm)]
    if cpus == TRIAL:
        argv.append("--arm-measurement-vcpu3")
    # Claim once before launch, even if a failed launch never creates out.
    record(attempt, {"commit": sha, "cpus": cpus})
    rc, raw = launcher(argv, {**ci.ENV, **{key: os.environ[key] for key in CI_KEYS}})
    files, inventory = retained(out / "retained", ci.RETENTION)
    copy_retained(root / "checked" / f"arm{cpus}", files, inventory)
    evidence = verify_leg(ci, vm, sources, sha, out, cpus, rc, files, observe(ci, raw))
    if rc == 77:
        return 77
    summary = pair_summary(previous, evidence) if previous is not None else None
    remove_known_disks(out, image)
    record(proof_path, evidence)
    record(root / "checked" / f"arm{cpus}-timing.json",
           {key: evidence[key] for key in ("cpus", "outcome", "launcher_rc", "bootstrap_guest_init_local_s",
                                          "measurement")})
    if cpus == CONTROL:
        with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="ascii") as stream:
            stream.write("pair_continue=true\n")
    elif summary is not None:
        record(root / "checked" / "pair-summary.json", summary)
        print(json.dumps(summary, sort_keys=True))
    return rc


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--leg", type=int, choices=(CONTROL, TRIAL), required=True)
    args = parser.parse_args()
    try:
        os.umask(0o077)
        require(os.environ.get("GITHUB_RUN_ATTEMPT") == "1", "pair retries are not allowed")
        temp = Path(os.environ["RUNNER_TEMP"]).resolve(strict=True)
        root = Path(os.environ["COEVON_ARM_PAIR_ROOT"])
        info = root.lstat()
        require(stat.S_ISDIR(info.st_mode) and info.st_uid == os.geteuid() and not info.st_mode & 0o077
                and root.parent.resolve(strict=True) == temp and PAIR_NAME.fullmatch(root.name),
                "invalid private pair workspace")
        root = root.resolve(strict=True)
        spec = importlib.util.spec_from_file_location("reviewed_pair_launcher", FIXTURE)
        ci = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(ci)
        ci.execution_scope(os.environ, args.commit, ARCH)
        workflow = f"rockpunkgod/coevon/.github/workflows/linux-arm-vcpu-pair-preview.yml@{ci.PREVIEW}"
        require(os.environ.get("GITHUB_WORKFLOW_REF") == workflow and os.environ.get("GITHUB_JOB") == "pair",
                "pair runner is not the dedicated preview job")
        vm = ci.reviewed_host_module(args.repo, args.commit)
        sources = vm.read_git_sources(args.repo, args.commit)
        check_plans(ci, root)
        return run_leg(ci, vm, sources, args, root, temp)
    except (AttributeError, IndexError, KeyError, OSError, TypeError, ValueError, subprocess.SubprocessError):
        # No stderr, nonce, paths, serial or malformed JSON echoed here.
        print("ARM pair leg could not be independently validated; no unconfirmed continuation.", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
