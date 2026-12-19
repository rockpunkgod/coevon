"""Two-boot runner for the preview-only, offline Linux confinement fixture.

No downloads, repository writes, or provider starts. The first
boot has outbound networking only to provision stock signed Fedora dependencies;
the second has no NIC. Use an ephemeral standard CI VM without private material.
"""
import argparse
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


def boot_seed(nonce):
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
        pack_seed(out / "bootstrap", boot_seed(nonce))
        boot_rc = run(plans["bootstrap"], BOOT_SECONDS, evidence / "bootstrap.log", LOG_CAP)
        bootstrap = parse_boot(collect_serial(evidence / "bootstrap.log"), nonce, arch)
        write_json(evidence / "bootstrap.json", bootstrap)
        boundary = {"kernel": bootstrap["kernel"], "packages": bootstrap["packages"]}
        run_id, measurement = vm.seed_files(args.commit, arch, sources, image, nonce=nonce, bootstrap=boundary)
        write_json(evidence / "run.json", run_id)
        pack_seed(out / "measurement", measurement)
        vm_rc = run(plans["measurement"], MEASURE_SECONDS, evidence / "measurement.log", LOG_CAP)
        status, receipt, rc = vm.collect(run_id, collect_serial(evidence / "measurement.log"), sources)
        result = {"status": status, "fixture_only": True, "provider_execution_verified": False,
                  "bootstrap": bootstrap, "receipt": receipt,
                  "qemu_exits": {"bootstrap": boot_rc, "measurement": vm_rc}}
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
