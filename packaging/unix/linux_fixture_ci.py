"""Two-boot runner for the preview-only, offline Linux confinement fixture.

No downloads, repository writes, or provider starts. The first
boot has outbound networking only to provision stock signed Fedora dependencies;
the second has no NIC. Use an ephemeral standard CI VM without private material.
"""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import secrets
import selectors
import signal
import stat
import subprocess
import sys
import time
import types

PACKAGES = ("bubblewrap", "python3", "gcc", "glibc-static")
ARCHES = {"x86_64": ("/usr/bin/qemu-system-x86_64", "q35", None),
          "aarch64": ("/usr/bin/qemu-system-aarch64", "virt", "/usr/share/qemu-efi-aarch64/QEMU_EFI.fd")}
ARM_BOOT_NIC_ROM = Path("/usr/lib/ipxe/qemu/efi-virtio.rom")
BOOT_PREFIX = "COEVON-FEDORA-BOOTSTRAP "

# These device identities belong only to the pinned aarch64 Fedora 45-1.4 image.
# A finite per-device job wait does not waive the mounts or change the host deadlines.
ARM_ROOT = "d751d330-1a8f-4e36-a511-d727edf3dbca"
ARM_EFI = "E9A8-37B4"
ARM_WAIT_UNITS = tuple(r"dev-disk-by\x2duuid-" + u.replace("-", r"\x2d") + ".device"
                       for u in (ARM_ROOT, ARM_EFI))
ARM_WAIT_SECONDS = 120
ARM_READY_PATH = "/var/lib/coevon-arm-device-readiness.py"
ARM_READY_PREFIX = "COEVON-FEDORA-ARM-DEVICES "
ARM_READY_PLAN = {
    "devices": {u: {"ActiveState": "active", "JobRunningTimeoutUSec": "2min"} for u in ARM_WAIT_UNITS},
    "mounts": {
        "/": {"uuid": ARM_ROOT, "fstype": "btrfs", "fsroot": "/root"},
        "/boot": {"uuid": ARM_ROOT, "fstype": "btrfs", "fsroot": "/boot"},
        "/home": {"uuid": ARM_ROOT, "fstype": "btrfs", "fsroot": "/home"},
        "/var": {"uuid": ARM_ROOT, "fstype": "btrfs", "fsroot": "/var"},
        "/boot/efi": {"uuid": ARM_EFI, "fstype": "vfat", "fsroot": "/"},
    },
    "job_running_timeout_seconds": ARM_WAIT_SECONDS,
}
BOOT_SECONDS, MEASURE_SECONDS = 900, 300
GUEST_CPUS = {"x86_64": 2, "aarch64": 4}
PREVIEW = "refs/heads/codex/coevon-native-max-20261218"
MAC = "52:54:00:13:45:01"
ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
HOST_VM = "packaging/unix/linux_fixture_vm.py"
LAUNCHER = "packaging/unix/linux_fixture_ci.py"
LOG_CAP = 4 * 1024 * 1024
SMALL_CAP = 64 * 1024
REPORT_CAP = 128 * 1024
RETENTION = {"plan.json": SMALL_CAP, "host.json": SMALL_CAP, "run.json": SMALL_CAP,
             "overlay.log": SMALL_CAP, "bootstrap.log": LOG_CAP, "measurement.log": LOG_CAP,
             "bootstrap.json": SMALL_CAP, "result.json": REPORT_CAP, "failure.json": SMALL_CAP}


# This runs only in the trusted signed-image bootstrap. DNF's repository and
# package signing checks remain enabled; no project files enter this boot.
BOOT_SETUP = [
    "/usr/bin/dnf", "--assumeyes", "--releasever=45", "--repo=fedora",
    "--setopt=fedora.pkg_gpgcheck=True", "--setopt=fedora.sslverify=True",
    "--setopt=install_weak_deps=False", "install", *PACKAGES,
]

BOOT_WITNESS = """import json
from pathlib import Path
import platform
import subprocess
import sys
import time
import types
os_release = platform.freedesktop_os_release()
if (os_release.get("ID"), os_release.get("VERSION_ID")) != ("fedora", "45"):
    raise SystemExit("wrong Fedora release")
if Path("/sys/fs/selinux/enforce").read_text().strip() != "1":
    raise SystemExit("SELinux not enforcing")
packages = dict(
    (name, subprocess.check_output(["/usr/bin/rpm", "-q", "--qf", "%{NAME}-%{EPOCHNUM}:%{VERSION}-%{RELEASE}.%{ARCH}", name],
                                   text=True, timeout=10))
    for name in ("bubblewrap", "python3", "gcc", "glibc-static")
)
print("\\nCOEVON-FEDORA-BOOTSTRAP " + json.dumps(dict(run=sys.argv[1], arch=platform.machine(),
      distro=["fedora", "45"], kernel=platform.release(), packages=packages, selinux_enforcing=True)), flush=True)
"""


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def reviewed_host_module(repo, commit):
    require(re.fullmatch(r"[a-f0-9]{40}", commit), "full reviewed Git SHA required")
    env = {**ENV, "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
           "GIT_NO_REPLACE_OBJECTS": "1", "GIT_NO_LAZY_FETCH": "1"}

    def git(*args):
        return subprocess.run(["/usr/bin/git", "-C", repo, *args], env=env, stdin=subprocess.DEVNULL,
                              capture_output=True, timeout=12, check=True).stdout

    require(git("cat-file", "-t", commit) == b"commit\n", "reviewed reference must be a commit")
    by_path = {}
    for path in (LAUNCHER, HOST_VM):
        mode, kind, _ = git("ls-tree", commit, "--", path).split(b"\t", 1)[0].split()
        require(mode in (b"100644", b"100755") and kind == b"blob", "reviewed host tool must be a regular file")
        ref = f"{commit}:{path}"
        size = int(git("cat-file", "-s", ref))
        require(0 < size <= SMALL_CAP, "reviewed host tool exceeds size bound")
        by_path[path] = git("cat-file", "blob", ref)
        require(len(by_path[path]) == size, "unexpected reviewed blob size")
    with Path(__file__).open("rb") as current:
        require(current.read(SMALL_CAP + 1) == by_path[LAUNCHER], "launcher is not reviewed")
    vm = types.ModuleType("coevon_reviewed_linux_fixture")
    vm.__file__ = str(Path(__file__).with_name("linux_fixture_vm.py"))
    exec(compile(by_path[HOST_VM], HOST_VM, "exec"), vm.__dict__)
    return vm


def execution_scope(env, commit, arch):
    expected = {"GITHUB_ACTIONS": "true", "GITHUB_REPOSITORY": "rockpunkgod/coevon",
                "GITHUB_EVENT_NAME": "push", "GITHUB_REF": PREVIEW, "GITHUB_SHA": commit,
                "RUNNER_OS": "Linux", "RUNNER_ENVIRONMENT": "github-hosted",
                "RUNNER_ARCH": {"x86_64": "X64", "aarch64": "ARM64"}[arch]}
    require(all(env.get(k) == v for k, v in expected.items()),
               "execution restricted to the reviewed public GitHub preview push on a standard Linux runner")
    # This is a scope check, not provenance or privilege attestation.



# The checked-in launcher builds this fixed, read-only witness. Bootstrap carries
# only readiness/provisioning witnesses, never the worktree or probe material.
ARM_READY_WITNESS = ("PLAN = " + repr(ARM_READY_PLAN) + "\nPREFIX = " + repr(ARM_READY_PREFIX) + "\n"
                     + r"""import json
from pathlib import Path
import platform
import stat
import subprocess
import sys

def capture(*argv):
    return subprocess.check_output(argv, stdin=subprocess.DEVNULL, timeout=6, text=True,
                                   env={"PATH": "/usr/bin:/bin", "LC_ALL": "C"})

def verify():
    for unit, properties in PLAN["devices"].items():
        result = capture("/usr/bin/systemctl", "show", "--property=ActiveState",
                         "--property=JobRunningTimeoutUSec", "--", unit)
        if sorted(result.splitlines()) != sorted(f"{key}={value}" for key, value in properties.items()):
            raise ValueError("required device is inactive or the finite wait was not applied: " + unit)
    for target, wanted in PLAN["mounts"].items():
        rows = json.loads(capture("/usr/bin/findmnt", "--kernel", "--json", "--list", "--nofsroot",
                                  "--mountpoint", target, "--output", "TARGET,SOURCE,FSTYPE,FSROOT"))["filesystems"]
        if len(rows) != 1:
            raise ValueError("missing or ambiguous mount: " + target)
        row = rows[0]
        source = row.get("source")
        if (row.get("target") != target or row.get("fstype") != wanted["fstype"]
                or row.get("fsroot") != wanted["fsroot"]
                or not isinstance(source, str) or not source.startswith("/dev/")):
            raise ValueError("mount does not match the signed fixture layout: " + target)
        observed = Path(source).stat()
        pinned = (Path("/dev/disk/by-uuid") / wanted["uuid"]).stat()
        if (not stat.S_ISBLK(observed.st_mode) or not stat.S_ISBLK(pinned.st_mode)
                or observed.st_rdev != pinned.st_rdev):
            raise ValueError("mounted device does not match the expected UUID: " + target)

if __name__ == "__main__":
    try:
        if platform.machine() != "aarch64":
            raise ValueError("ARM readiness witness ran on another architecture")
        verify()
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
        sys.exit("ARM fixture readiness failed: " + str(exc)[:250])
    nonce, phase = sys.argv[1:]
    sys.stdout.write("\n" + PREFIX + json.dumps(dict(PLAN, run=nonce, phase=phase), sort_keys=True) + "\n")
    sys.stdout.flush()
""")


def arm_wait_options():
    payload = base64.b64encode(
        f"[Unit]\nJobRunningTimeoutSec={ARM_WAIT_SECONDS}s\n".encode("ascii")).decode("ascii")
    # SMBIOS is only a channel for these two public, reviewed configuration strings.
    return [value for unit in ARM_WAIT_UNITS for value in (
        "-smbios", f"type=11,value=io.systemd.credential.binary:systemd.unit-dropin."
                   f"{unit}~99-coevon-fixture-device={payload}")]


def arm_ready_file():
    return {"path": ARM_READY_PATH, "owner": "root:root", "permissions": "0444",
            "content": ARM_READY_WITNESS}


def arm_ready_command(nonce, phase):
    require(re.fullmatch("[0-9a-f]{32}", nonce) and phase in ("bootstrap", "measurement"),
            "invalid ARM readiness witness identifier")
    runuser = "/usr/sbin/runuser --user coevon-fixture -- " if phase == "measurement" else ""
    return (f"{runuser}/usr/bin/python3 -I -B {ARM_READY_PATH} {nonce} {phase} "
            ">/dev/console 2>&1")


def arm_measurement_seed(seed, nonce):
    config = json.loads(seed["user-data"].split("\n", 1)[1])
    launch, = config["runcmd"]
    require(launch[:2] == ["/bin/sh", "-c"] and len(launch) == 3,
            "unexpected measurement seed launch")
    stop, sep, guest = launch[2].partition(" && exec ")
    require(sep and guest.startswith("/usr/sbin/runuser --user coevon-fixture -- ")
            and stop == "/usr/bin/systemctl stop serial-getty@ttyAMA0.service",
            "expected the unprivileged measurement launch after stopping the fixture login prompt")
    launch[2] = stop + " && " + arm_ready_command(nonce, "measurement") + " && exec " + guest
    config["write_files"].append(arm_ready_file())
    return {**seed, "user-data": "#cloud-config\n" + json.dumps(config, sort_keys=True) + "\n"}


def parse_arm_readiness(serial, nonce, phase):
    rows = [x[len(ARM_READY_PREFIX):] for x in serial.splitlines() if x.startswith(ARM_READY_PREFIX)]
    require(len(rows) == 1 and len(rows[0]) <= SMALL_CAP, "missing, duplicate or oversize ARM readiness report")
    received = json.loads(rows[0])
    require(received == dict(ARM_READY_PLAN, run=nonce, phase=phase),
            "ARM readiness did not verify the two device waits and required mounts")
    return received


def boot_seed(nonce, arch="x86_64"):
    require(re.fullmatch("[0-9a-f]{32}", nonce), "invalid bootstrap instance identifier")
    witness = "/var/lib/coevon-fixture-bootstrap.py"
    user = {
        "users": [], "disable_root": True, "ssh_pwauth": False,
        "write_files": [{"owner": "root:root", "permissions": "0444", "path": witness, "content": BOOT_WITNESS}],
        "runcmd": [["/bin/sh", "-c",
                    " ".join(BOOT_SETUP) + " && "
                    f"/usr/bin/python3 -I -B {witness} {nonce} >/dev/console"]],
        "power_state": {"mode": "poweroff", "timeout": 120},
    }
    if arch == "aarch64":
        user["write_files"].append(arm_ready_file())
        user["runcmd"][0][2] = arm_ready_command(nonce, "bootstrap") + " && " + user["runcmd"][0][2]
    network = {"version": 2, "ethernets": {"bootstrap": {"match": {"macaddress": MAC}, "dhcp4": True}}}
    return {"user-data": "#cloud-config\n" + json.dumps(user, sort_keys=True) + "\n",
            "meta-data": f"instance-id: coevon-bootstrap-{nonce}\n",
            "network-config": json.dumps(network, sort_keys=True) + "\n"}


def check_runner_cpu_capacity(arch, available):
    if arch == "aarch64":
        require(available >= GUEST_CPUS[arch],
                f"ARM fixture comparison requires {GUEST_CPUS[arch]} available runner CPUs, found {available}")


def qemu_args(arch, overlay, seed, *, bootstrap):
    qemu, machine, bios = ARCHES[arch]
    # JSON blockdev options protect exact paths even when a path contains spaces or commas.
    def block(name, driver, path, readonly):
        return json.dumps({"driver": driver, "node-name": name, "read-only": readonly,
                           "file": {"driver": "file", "filename": str(path), "read-only": readonly}})
    accel = "tcg,thread=multi" if arch == "aarch64" else "tcg"
    # A single ARM capacity comparison: same emulator, image and time bounds.
    args = [qemu, "-machine", machine, "-accel", accel, "-cpu", "max", "-m", "2560",
             "-smp", str(GUEST_CPUS[arch]),
            "-nodefaults", "-no-user-config", "-no-reboot", "-display", "none", "-monitor", "none",
            "-serial", "stdio",
            "-blockdev", block("guest", "qcow2", overlay, False),
            "-device", "virtio-blk-pci,drive=guest,bootindex=1",
            "-blockdev", block("seed", "raw", seed, True),
            "-device", "virtio-blk-pci,drive=seed"]
    if bios:
        args.extend(("-bios", bios))
    if arch == "aarch64":
        args.extend(arm_wait_options())
    if not bootstrap:
        args.extend(("-nic", "none"))
    elif arch == "aarch64":
        # Ubuntu's stock ipxe-qemu ROM is not installed by --no-install-recommends.
        # Only the provisioning boot has a network device or consumes this firmware.
        args.extend(("-netdev", "user,id=fixture_bootstrap", "-device",
                     f"virtio-net-pci,netdev=fixture_bootstrap,mac={MAC},romfile={ARM_BOOT_NIC_ROM}"))
    else:
        args.extend(("-nic", f"user,model=virtio-net-pci,mac={MAC}"))
    return args


def write_json(path, data):
    path.write_text(json.dumps(data, sort_keys=True) + "\n", encoding="ascii")


def run(argv, timeout, log, limit=SMALL_CAP):
    # One stream includes QEMU messages and the serial console; no child writes to an artifact path.
    deadline = time.monotonic() + timeout
    with log.open("xb") as stream:
        p = subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT, env=ENV, start_new_session=True)
        try:
            written = 0
            with selectors.DefaultSelector() as wait:
                wait.register(p.stdout, selectors.EVENT_READ)
                while True:
                    seconds = deadline - time.monotonic()
                    if seconds <= 0 or not wait.select(seconds):
                        raise subprocess.TimeoutExpired(argv[0], timeout)
                    chunk = os.read(p.stdout.fileno(), min(64 * 1024, limit - written + 1))
                    if not chunk:
                        break
                    room = limit - written
                    stream.write(chunk[:room])
                    written += min(len(chunk), room)
                    require(len(chunk) <= room, f"{log.name} exceeded capture limit {limit}")
            code = p.wait(timeout=max(0, deadline - time.monotonic()))
        except BaseException:
            # The child PID is still ours (not reaped); stop its isolated group before returning.
            try:
                os.killpg(p.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            p.wait()
            raise
        finally:
            p.stdout.close()
    require(code == 0, f"{Path(argv[0]).name} failed ({code}); see bounded retained log")
    return code


def retain_bounded(evidence, retained):
    # Only reviewed filenames, regular files, and bounded bytes survive. Never follow symlinks.
    samples = {}
    for name, limit in RETENTION.items():
        path = evidence / name
        try:
            fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        except FileNotFoundError:
            continue
        with os.fdopen(fd, "rb") as f:
            require(stat.S_ISREG(os.fstat(f.fileno()).st_mode), f"{name}: not regular evidence")
            contents = f.read(limit + 1)
        require(len(contents) <= limit, f"{name}: refusing oversize retention")
        samples[name] = contents
    require(bool(samples), "no bounded evidence to retain")
    staged = retained.with_name("." + retained.name + "-staging")
    staged.mkdir(mode=0o700)
    for name, contents in samples.items():
        (staged / name).write_bytes(contents)
    write_json(staged / "inventory.json", {name: {"size": len(v), "sha256": hashlib.sha256(v).hexdigest()}
                                         for name, v in samples.items()})
    staged.rename(retained)


def pack_seed(path, files):
    path.mkdir()
    for name, content in files.items():
        (path / name).write_text(content, encoding="ascii")
    args = ["/usr/bin/cloud-localds", "--filesystem", "iso"]
    if "network-config" in files:
        args.extend(("--network-config", path / "network-config"))
    iso = path.with_suffix(".iso")
    run([*args, iso, path / "user-data", path / "meta-data"], 30, path.with_suffix(".log"))
    return iso


def parse_boot(serial, nonce, arch):
    lines = [s[len(BOOT_PREFIX):] for s in serial.splitlines() if s.startswith(BOOT_PREFIX)]
    require(len(lines) == 1 and len(lines[0]) <= SMALL_CAP, "missing, duplicate or oversize bootstrap report")
    proof = json.loads(lines[0])
    require(isinstance(proof, dict) and proof.get("run") == nonce and proof.get("arch") == arch
               and proof.get("distro") == ["fedora", "45"] and proof.get("selinux_enforcing") is True
               and isinstance(proof.get("kernel"), str) and proof["kernel"], "invalid bootstrap metadata")
    versions = proof.get("packages")
    require(isinstance(versions, dict) and set(versions) == set(PACKAGES)
               and all(isinstance(v, str)
                       and re.fullmatch(rf"{re.escape(name)}-[0-9]+:[^\s]+-[^\s]+\.(?:{arch}|noarch)", v)
                       for name, v in versions.items()),
               "incomplete Fedora package bootstrap")
    return proof


def collect_serial(path):
    with path.open("rb") as f:
        data = f.read(LOG_CAP + 1)
    require(len(data) <= LOG_CAP, "oversize live capture is not evidence")
    return data.decode("utf-8", errors="replace")


def host_provenance(qemu, arch, bios):
    def query(*argv):
        return subprocess.run(argv, stdin=subprocess.DEVNULL, env=ENV, capture_output=True,
                              text=True, timeout=10, check=True).stdout.strip()
    firmware_package = "qemu-efi-aarch64" if arch == "aarch64" else "seabios"
    firmware = {"package": firmware_package, "version": query("/usr/bin/dpkg-query", "-W",
                                                              "-f=${Version}", firmware_package)}
    if bios:
        with Path(bios).open("rb") as f:
            firmware["sha256"] = hashlib.file_digest(f, "sha256").hexdigest()
        firmware["filename"] = Path(bios).name
    if arch == "aarch64":
        require(ARM_BOOT_NIC_ROM.is_file(), "missing stock Ubuntu ipxe-qemu efi-virtio.rom")
        with ARM_BOOT_NIC_ROM.open("rb") as f:
            rom_digest = hashlib.file_digest(f, "sha256").hexdigest()
        firmware["bootstrap_nic_rom"] = {
            "filename": ARM_BOOT_NIC_ROM.name, "sha256": rom_digest, "package": "ipxe-qemu",
            "version": query("/usr/bin/dpkg-query", "-W", "-f=${Version}", "ipxe-qemu"),
        }
    return {"qemu": query(qemu, "--version").splitlines()[0], "firmware": firmware,
            "machine": platform.machine(), "kernel": platform.release(),
            "runner_cpu_affinity_count": len(os.sched_getaffinity(0))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--arch", required=True, choices=tuple(ARCHES))
    parser.add_argument("--commit", required=True)
    for key in ("repo", "image", "checksum", "keyring", "output"):
        parser.add_argument("--" + key, type=Path, required=True)
    parser.add_argument("--execute-fixture-boots", action="store_true",
                        help="actually boot twice; default prints the bounded proposal and changes no files")
    args = parser.parse_args()
    arch = args.arch
    out = args.output.resolve()
    evidence = out / "evidence"
    base, disk = out / f"Fedora-Cloud-Base-Generic-45-1.4.{arch}.qcow2", out / "scratch.qcow2"
    owns_evidence = False
    rc = 1
    plans = {"bootstrap": qemu_args(arch, disk, out / "bootstrap.iso", bootstrap=True),
             "measurement": qemu_args(arch, disk, out / "measurement.iso", bootstrap=False)}
    try:
        require(re.fullmatch(r"[a-f0-9]{40}", args.commit), "full reviewed Git SHA required")
        plan = {"commit": args.commit, "arch": arch, "image": {"name": base.name, "signature_required": True}, "argv": plans,
                "timeouts": {"bootstrap_seconds": BOOT_SECONDS, "measurement_seconds": MEASURE_SECONDS},
                "model_requests": 0, "provider_execution_verified": False}
        if not args.execute_fixture_boots:
            print(json.dumps({"status": "plan_only", **plan}, sort_keys=True))
            return 0
        require(sys.platform == "linux" and os.geteuid() > 0 and platform.machine() == arch,
                   "matching non-root Linux runner required")
        require(not out.exists(), "output directory must not already exist")
        execution_scope(os.environ, args.commit, arch)
        qemu, _, bios = ARCHES[arch]
        for program in (qemu, "/usr/bin/qemu-img", "/usr/bin/cloud-localds", "/usr/bin/genisoimage",
                        "/usr/bin/gpg", "/usr/bin/git"):
            require(os.access(program, os.X_OK), f"missing approved system tool {program}")
        require(bios is None or Path(bios).is_file(), "missing distro ARM firmware")
        vm = reviewed_host_module(args.repo, args.commit)
        sources = vm.read_git_sources(args.repo, args.commit)
        plan["image"] = vm.pinned_image(arch)
        plan["reviewed"] = vm.source_hashes(sources)
        require(args.image.name == base.name and args.image.is_file(), "wrong local Fedora base")
        out.mkdir(mode=0o700)
        evidence.mkdir()
        owns_evidence = True
        write_json(evidence / "plan.json", plan)
        host = host_provenance(qemu, arch, bios)
        write_json(evidence / "host.json", host)
        check_runner_cpu_capacity(arch, host["runner_cpu_affinity_count"])
        with args.image.open("rb") as stream, base.open("xb") as local:
            # A pinned vendor image is under 650 MiB; bound disk use on the runner.
            remaining = 700 * 1024 * 1024
            while chunk := stream.read(min(remaining + 1, 1024 * 1024)):
                require(len(chunk) <= remaining, "Fedora image exceeds size bound")
                local.write(chunk)
                remaining -= len(chunk)
        base.chmod(0o444)
        image = vm.image_identity(arch, base, args.checksum, args.keyring)
        nonce = secrets.token_hex(16)
        run(["/usr/bin/qemu-img", "create", "-f", "qcow2", "-F", "qcow2", "-b", base, disk],
            30, evidence / "overlay.log")
        pack_seed(out / "bootstrap", boot_seed(nonce, arch))
        boot_rc = run(plans["bootstrap"], BOOT_SECONDS, evidence / "bootstrap.log", LOG_CAP)
        boot_serial = collect_serial(evidence / "bootstrap.log")
        arm_ready = {}
        if arch == "aarch64":
            arm_ready["bootstrap"] = parse_arm_readiness(boot_serial, nonce, "bootstrap")
        bootstrap = parse_boot(boot_serial, nonce, arch)
        write_json(evidence / "bootstrap.json", dict(bootstrap, arm_readiness=arm_ready["bootstrap"])
                   if arm_ready else bootstrap)
        boundary = {"kernel": bootstrap["kernel"], "packages": bootstrap["packages"]}
        run_id, measurement = vm.seed_files(args.commit, arch, sources, image, nonce=nonce, bootstrap=boundary)
        write_json(evidence / "run.json", run_id)
        if arch == "aarch64":
            measurement = arm_measurement_seed(measurement, nonce)
        pack_seed(out / "measurement", measurement)
        vm_rc = run(plans["measurement"], MEASURE_SECONDS, evidence / "measurement.log", LOG_CAP)
        measured_serial = collect_serial(evidence / "measurement.log")
        if arch == "aarch64":
            arm_ready["measurement"] = parse_arm_readiness(measured_serial, nonce, "measurement")
        status, receipt, rc = vm.collect(run_id, measured_serial, sources)
        result = {"status": status, "fixture_only": True, "provider_execution_verified": False,
                  "bootstrap": bootstrap, "receipt": receipt,
                  "qemu_exits": {"bootstrap": boot_rc, "measurement": vm_rc}}
        if arm_ready:
            result["arm_readiness"] = arm_ready
        write_json(evidence / "result.json", result)
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as exc:
        print(f"Linux fixture evidence: {exc}", file=sys.stderr)
        rc = 1
        if owns_evidence:
            write_json(evidence / "failure.json", {"status": "failed", "provider_execution_verified": False,
                                                   "error": type(exc).__name__, "reason": str(exc)[:512]})
    if owns_evidence:
        try:
            retain_bounded(evidence, out / "retained")
        except (OSError, ValueError) as exc:
            print(f"Bounded fixture retention refused: {exc}", file=sys.stderr)
            return 1
        summary = out / "retained/result.json"
        if summary.exists():
            print(summary.read_text(encoding="ascii").rstrip())
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
