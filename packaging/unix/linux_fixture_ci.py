"""Two-boot runner for the preview-only, offline Linux confinement fixture.

No repository writes or provider starts. ARM stages only byte-pinned Fedora
release RPMs for a NIC-free bootstrap; the x64 provisioning stays unchanged.
Neither measurement boot has a NIC. Use an ephemeral public CI VM.
"""
import argparse
import base64
from concurrent.futures import ThreadPoolExecutor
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
BOOT_PREFIX = "COEVON-FEDORA-BOOTSTRAP "

# Exact release closure from successful ARM run 50460930857, independently checked against
# Fedora 45 Everything aarch64 primary metadata and the actual signed release RPMs.
ARM_RPM_REPOMD = "8c183f30973ea4ae5fda1f595a08341bb13cde7791ce4fc445dfccdf46da0d04"
ARM_RPM_KEY = "4F50A6114CD5C6976A7F1179655A4B02F577861E"
ARM_RPM_CDN = "https://dl.fedoraproject.org/pub/fedora/linux/releases/45/Everything/aarch64/os/"
ARM_RPM_PREFIX = "COEVON-FEDORA-ARM-RPMS "
ARM_MEASURE_PREFIX = "COEVON-LINUX-FIXTURE "
ARM_RPM_WITNESS_PATH = "/var/lib/coevon-arm-rpms.py"
ARM_RPM_LOCK = {
    'binutils-2.47-1.fc45.aarch64.rpm': ('binutils-0:2.47-1.fc45.aarch64', 6818470, 'd9b83923ee78bc1f096aa1d97ba4b9ad23631e8312a4d1a945dc5321865d1419', 'Packages/b/binutils-2.47-1.fc45.aarch64.rpm'),
    'bubblewrap-0.12.0-1.fc45.aarch64.rpm': ('bubblewrap-0:0.12.0-1.fc45.aarch64', 67137, 'e7eae83320311af879ffb3aa9b3e9f3f16e1bb29734490eff57c9e1c9b472dc5', 'Packages/b/bubblewrap-0.12.0-1.fc45.aarch64.rpm'),
    'cpp-16.2.1-2.fc45.1.aarch64.rpm': ('cpp-0:16.2.1-2.fc45.1.aarch64', 13954391, '423f8c2df12789fff67d980a5c075b3e10a741087b8ca28aa0ee35468aa55cfb', 'Packages/c/cpp-16.2.1-2.fc45.1.aarch64.rpm'),
    'gcc-16.2.1-2.fc45.1.aarch64.rpm': ('gcc-0:16.2.1-2.fc45.1.aarch64', 41806367, 'bb1561229acf4dd257165555c3824c90ef95ed0c0373065e135d35797a17f7f9', 'Packages/g/gcc-16.2.1-2.fc45.1.aarch64.rpm'),
    'glibc-devel-2.44-1.fc45.aarch64.rpm': ('glibc-devel-0:2.44-1.fc45.aarch64', 663556, '5c71651c312d17feb762cdefdd46eca17d95ad3d0799b97145d9f328876b9125', 'Packages/g/glibc-devel-2.44-1.fc45.aarch64.rpm'),
    'glibc-static-2.44-1.fc45.aarch64.rpm': ('glibc-static-0:2.44-1.fc45.aarch64', 6538081, '44c264352f865477346abedf5e9f67f689739abd921605939d04f96a385a7372', 'Packages/g/glibc-static-2.44-1.fc45.aarch64.rpm'),
    'kernel-headers-7.2.4-300.fc45.aarch64.rpm': ('kernel-headers-0:7.2.4-300.fc45.aarch64', 1801302, '81e22f6efe6f525bb2b1dcfb015b06d1b88dcd3763675d3e95f9379b8ad85b17', 'Packages/k/kernel-headers-7.2.4-300.fc45.aarch64.rpm'),
    'libasan-16.2.1-2.fc45.1.aarch64.rpm': ('libasan-0:16.2.1-2.fc45.1.aarch64', 528439, '3c527c5ae9c0816044088398f021cbdca20cb840d2edf20216402d75013aeb0d', 'Packages/l/libasan-16.2.1-2.fc45.1.aarch64.rpm'),
    'libatomic-16.2.1-2.fc45.1.aarch64.rpm': ('libatomic-0:16.2.1-2.fc45.1.aarch64', 56896, 'a8e867bb3d9433d312a68d980cd8fba2a9eac3a7b40a5becc0f91457300131a9', 'Packages/l/libatomic-16.2.1-2.fc45.1.aarch64.rpm'),
    'libmpc-1.4.1-2.fc45.aarch64.rpm': ('libmpc-0:1.4.1-2.fc45.aarch64', 75592, 'fd11905b2c2f3ab40eba76103afbe8d40be8d0b4a5eff8fdd6cfc7cb8d88b3c0', 'Packages/l/libmpc-1.4.1-2.fc45.aarch64.rpm'),
    'libubsan-16.2.1-2.fc45.1.aarch64.rpm': ('libubsan-0:16.2.1-2.fc45.1.aarch64', 233601, '324edd6a564d8b77c36209dbe9a71a9fb8fa8f6ddc49ee017f06a90ac2ce61c3', 'Packages/l/libubsan-16.2.1-2.fc45.1.aarch64.rpm'),
    'libxcrypt-devel-4.5.2-4.fc45.aarch64.rpm': ('libxcrypt-devel-0:4.5.2-4.fc45.aarch64', 31122, 'efe3dabf0656be65ddacec724b6b43e08e9dff8662096cb076bb938f558bfb6d', 'Packages/l/libxcrypt-devel-4.5.2-4.fc45.aarch64.rpm'),
    'libxcrypt-static-4.5.2-4.fc45.aarch64.rpm': ('libxcrypt-static-0:4.5.2-4.fc45.aarch64', 291209, '7ab6d5f4c1d426218d5c182aaff9fffb72cfb159663f086bfe7c7606658ba9d6', 'Packages/l/libxcrypt-static-4.5.2-4.fc45.aarch64.rpm'),
    'make-4.4.1-13.fc45.aarch64.rpm': ('make-1:4.4.1-13.fc45.aarch64', 597374, '1dc9fb40e9be73f1bd49153f072c03cff04e4dd63471ba9a99886d705ff07efe', 'Packages/m/make-4.4.1-13.fc45.aarch64.rpm'),
}
ARM_RPM_LOCK_SHA = hashlib.sha256(json.dumps(ARM_RPM_LOCK, sort_keys=True, separators=(",", ":"))
                              .encode("ascii")).hexdigest()
ARM_RPM_NEVRAS = {nevra.rsplit("-", 2)[0]: nevra for nevra, _, _, _ in ARM_RPM_LOCK.values()}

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

def locked_rpm_bytes(path, record):
    _, size, digest, _ = record
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as f:
        info = os.fstat(f.fileno())
        require(stat.S_ISREG(info.st_mode) and info.st_size == size, f"wrong RPM type/size: {path.name}")
        raw = f.read(size + 1)
    require(len(raw) == size and hashlib.sha256(raw).hexdigest() == digest,
            f"wrong RPM digest: {path.name}")
    return raw


def copy_arm_rpms(src, dst):
    require(src is not None and src.is_dir() and not src.is_symlink(), "fresh ARM RPM stage required")
    require({p.name for p in src.iterdir()} == set(ARM_RPM_LOCK), "incomplete or extra ARM RPM input")
    dst.mkdir(mode=0o700)
    for filename, record in ARM_RPM_LOCK.items():
        with (dst / filename).open("xb") as f:
            f.write(locked_rpm_bytes(src / filename, record))


def stage_arm_rpms(output):
    require(not output.exists(), "RPM stage must be fresh")
    output.mkdir(mode=0o700)
    deadline = time.monotonic() + 110

    def fetch(entry):
        filename, record = entry
        _, size, _, rel = record
        path = output / (filename + ".part")
        seconds = deadline - time.monotonic()
        require(seconds >= 1, "global ARM RPM download limit reached")
        p = subprocess.run(
            ["/usr/bin/curl", "-q", "--fail", "--silent", "--show-error", "--location",
             "--max-redirs", "3", "--proto", "=https", "--proto-redir", "=https", "--tlsv1.2",
             "--connect-timeout", "15", "--max-time", "40", "--retry", "1",
             "--retry-max-time", "20", "--max-filesize", str(size),
             "--output", path, ARM_RPM_CDN + rel],
            env=ENV, stdin=subprocess.DEVNULL, timeout=seconds, check=False)
        require(p.returncode == 0, f"stock ARM RPM fetch failed ({p.returncode}): {filename}")
        locked_rpm_bytes(path, record)
        path.chmod(0o400)
        path.rename(output / filename)

    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(fetch, ARM_RPM_LOCK.items()))


def stage_cli(argv):
    parser = argparse.ArgumentParser(description="Stage only the pinned public Fedora ARM fixture RPMs.")
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args(argv)
    require(sys.platform == "linux" and os.geteuid() > 0 and platform.machine() == "aarch64",
            "stock RPM staging requires a non-root ARM runner")
    execution_scope(os.environ, args.commit, "aarch64")
    vm = reviewed_host_module(args.repo, args.commit)
    require(vm.KEY == ARM_RPM_KEY, "ARM RPM release key disagrees with Fedora image key")
    vm.read_git_sources(args.repo, args.commit)
    stage_arm_rpms(args.output)
    return 0


ARM_RPM_PREAMBLE = ("LOCK = " + repr(ARM_RPM_LOCK) + "\nPIN = " + repr(ARM_RPM_KEY) +
                    "\nLOCK_DIGEST = " + repr(ARM_RPM_LOCK_SHA) + "\nEXPECTED = " +
                    repr(ARM_RPM_NEVRAS) + "\nPREFIX = " + repr(ARM_RPM_PREFIX) + "\n" + r"""import hashlib
import json
import os
from pathlib import Path
import platform
import re
import stat
import subprocess
import sys
import tempfile

ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}

def require(ok, message):
    if not ok:
        raise ValueError(message)

def call(*args, timeout=12, capture=False):
    return subprocess.run(args, check=True, stdin=subprocess.DEVNULL, env=ENV, text=True,
                          stdout=subprocess.PIPE if capture else None, timeout=timeout).stdout

def guest_scope(root):
    distro = platform.freedesktop_os_release()
    require((platform.machine(), distro["ID"], distro["VERSION_ID"]) == ("aarch64", "fedora", "45")
            and Path("/sys/fs/selinux/enforce").read_text().strip() == "1"
            and (os.geteuid() == 0) == root
            and {p.name for p in Path("/sys/class/net").iterdir()} == {"lo"},
            "ARM RPM witness requires signed Fedora ARM, SELinux and no guest network interface")

def receipt(phase, signed):
    names = sorted(EXPECTED)
    observed = call("/usr/bin/rpm", "-q", "--qf", "%{NAME}-%{EPOCHNUM}:%{VERSION}-%{RELEASE}.%{ARCH}\n",
                    "--", *names, capture=True).splitlines()
    require(sorted(observed) == sorted(EXPECTED.values()), "installed ARM NEVRA set differs from pinned stock release")
    nonce, = sys.argv[1:]
    require(re.fullmatch(r"[a-f0-9]{32}", nonce), "invalid run identifier")
    print("\n" + PREFIX + json.dumps(dict(run=nonce, phase=phase, lock_sha256=LOCK_DIGEST,
              signer=PIN, signature_check=signed, installed=EXPECTED), sort_keys=True), flush=True)
""")


ARM_RPM_INSTALL = ARM_RPM_PREAMBLE + r"""
def install():
    guest_scope(True)
    certificate = "/usr/share/pki/rpm-gpg/RPM-GPG-KEY-fedora-45-aarch64"
    with tempfile.TemporaryDirectory(prefix="coevon-arm-rpms-", dir="/run") as tmp:
        mountpoint, db = Path(tmp) / "media", Path(tmp) / "keydb"
        mountpoint.mkdir()
        db.mkdir()
        call("/usr/bin/mount", "-t", "iso9660", "-o", "ro,nodev,nosuid,noexec",
             "/dev/disk/by-label/cidata", mountpoint)
        try:
            payload = mountpoint / "rpms"
            require({p.name for p in payload.iterdir()} == set(LOCK), "incomplete or extra ARM RPM input")
            paths = []
            for filename, (_, size, digest, _) in LOCK.items():
                path = payload / filename
                fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
                with os.fdopen(fd, "rb") as f:
                    info = os.fstat(f.fileno())
                    require(stat.S_ISREG(info.st_mode) and info.st_size == size and
                            hashlib.file_digest(f, "sha256").hexdigest() == digest, "unlocked RPM: " + filename)
                paths.append(path)
            keycheck = ("/usr/bin/rpmkeys", "--dbpath", db, "--define", "_keyring rpmdb",
                        "--define", "_pkgverify_level all")
            call(*keycheck, "--import", certificate)
            keys = call(*keycheck, "--list", capture=True).splitlines()
            require(len(keys) == 1 and keys[0].split()[0].lower() == PIN.lower(),
                    "unexpected Fedora certificate in isolated RPM keyring")
            verified = call(*keycheck, "--checksig", *paths, timeout=90, capture=True).splitlines()
            require(verified == [f"{path}: digests signatures OK" for path in paths],
                    "each ARM RPM must carry a valid pinned-key signature and valid digests")
            call("/usr/bin/rpmkeys", "--import", certificate)
            call("/usr/bin/dnf", "--assumeyes", "--releasever=45", "--disable-repo=*",
                 "--disable-plugin=*", "--setopt=localpkg_gpgcheck=True",
                 "--setopt=install_weak_deps=False", "install", *paths, timeout=210)
        finally:
            call("/usr/bin/umount", mountpoint)
    receipt("bootstrap", "verified_with_pinned_key")

install()
"""


ARM_RPM_MEASURE = ARM_RPM_PREAMBLE + r"""
guest_scope(False)
receipt("measurement", "installed_nevra_recheck")
"""


def arm_rpm_witness_file(phase):
    code = {"bootstrap": ARM_RPM_INSTALL, "measurement": ARM_RPM_MEASURE}[phase]
    return {"path": ARM_RPM_WITNESS_PATH, "owner": "root:root", "permissions": "0444", "content": code}


def arm_rpm_command(nonce, phase):
    require(re.fullmatch("[0-9a-f]{32}", nonce) and phase in ("bootstrap", "measurement"),
            "invalid ARM RPM witness identifier")
    runuser = "/usr/sbin/runuser --user coevon-fixture -- " if phase == "measurement" else ""
    return f"{runuser}/usr/bin/python3 -I -B {ARM_RPM_WITNESS_PATH} {nonce} >/dev/console 2>&1"


def parse_arm_rpms(serial, nonce, phase):
    mode = {"bootstrap": "verified_with_pinned_key", "measurement": "installed_nevra_recheck"}[phase]
    anchor = BOOT_PREFIX if phase == "bootstrap" else ARM_MEASURE_PREFIX
    lines = serial.splitlines()
    entries = [(i, s[len(ARM_RPM_PREFIX):]) for i, s in enumerate(lines) if s.startswith(ARM_RPM_PREFIX)]
    anchors = [i for i, s in enumerate(lines) if s.startswith(anchor)]
    require(len(entries) == len(anchors) == 1 and entries[0][0] < anchors[0] and
            len(entries[0][1]) < SMALL_CAP, "out-of-order, absent or duplicated ARM RPM receipt")
    def unique(pairs):
        row = dict(pairs)
        require(len(row) == len(pairs), "duplicate ARM RPM proof key")
        return row
    received = json.loads(entries[0][1], object_pairs_hook=unique)
    require(received == dict(run=nonce, phase=phase, lock_sha256=ARM_RPM_LOCK_SHA, signer=ARM_RPM_KEY,
                            signature_check=mode, installed=ARM_RPM_NEVRAS), "ARM RPM provenance mismatch")
    return received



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
    launch[2] = " && ".join((stop, arm_ready_command(nonce, "measurement"),
                              arm_rpm_command(nonce, "measurement"), "exec " + guest))
    config["write_files"].extend((arm_ready_file(), arm_rpm_witness_file("measurement")))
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
        user["write_files"].extend((arm_rpm_witness_file("bootstrap"), arm_ready_file()))
        user["runcmd"][0][2] = " && ".join((arm_ready_command(nonce, "bootstrap"),
                                         arm_rpm_command(nonce, "bootstrap"),
                                         f"/usr/bin/python3 -I -B {witness} {nonce} >/dev/console"))
        return {"user-data": "#cloud-config\n" + json.dumps(user, sort_keys=True) + "\n",
                "meta-data": f"instance-id: coevon-bootstrap-{nonce}\n"}
    network = {"version": 2, "ethernets": {"bootstrap": {"match": {"macaddress": MAC}, "dhcp4": True}}}
    return {"user-data": "#cloud-config\n" + json.dumps(user, sort_keys=True) + "\n",
            "meta-data": f"instance-id: coevon-bootstrap-{nonce}\n",
            "network-config": json.dumps(network, sort_keys=True) + "\n"}


def check_runner_cpu_capacity(arch, available):
    if arch == "aarch64":
        require(available >= GUEST_CPUS[arch],
                f"ARM fixture comparison requires {GUEST_CPUS[arch]} available runner CPUs, found {available}")


def qemu_args(arch, overlay, seed, *, bootstrap, arm_measurement_vcpu3=False):
    require(type(arm_measurement_vcpu3) is bool, "ARM measurement vCPU experiment requires an exact boolean")
    require(not arm_measurement_vcpu3 or (arch == "aarch64" and bootstrap is False),
            "three-vCPU experiment is for ARM measurement only")
    qemu, machine, bios = ARCHES[arch]
    # JSON blockdev options protect exact paths even when a path contains spaces or commas.
    def block(name, driver, path, readonly):
        return json.dumps({"driver": driver, "node-name": name, "read-only": readonly,
                           "file": {"driver": "file", "filename": str(path), "read-only": readonly}})
    accel = "tcg,thread=multi" if arch == "aarch64" else "tcg"
    # A single ARM capacity comparison: same emulator, image, host eligibility
    # and time bounds. Provisioning uses the baseline count even in the trial.
    vcpus = 3 if arm_measurement_vcpu3 else GUEST_CPUS[arch]
    args = [qemu, "-machine", machine, "-accel", accel, "-cpu", "max", "-m", "2560",
             "-smp", str(vcpus),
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
    if not bootstrap or arch == "aarch64":
        args.extend(("-nic", "none"))
    else:
        args.extend(("-nic", f"user,model=virtio-net-pci,mac={MAC}"))
    return args


def write_json(path, data):
    path.write_text(json.dumps(data, sort_keys=True) + "\n", encoding="ascii")


ARM_HOST_DIAGNOSTIC_PREFIX = "COEVON-ARM-HOST-BOOT "
ARM_HOST_DIAGNOSTIC_CAP = 4 * 1024
ARM_HOST_MARKERS = {
    "kernel_banner": b"Linux version ",
    "systemd_started": b"running in system mode",
    "cloud_init_local": b"running 'init-local'",
    "cloud_init": b"running 'init'",
    "cloud_config": b"running 'modules:config'",
    "cloud_final": b"running 'modules:final'",
    "device_output": ARM_READY_PREFIX.encode("ascii"),
    "rpm_output": ARM_RPM_PREFIX.encode("ascii"),
    "fixture_output": ARM_MEASURE_PREFIX.encode("ascii"),
    "power_down": b"reboot: Power down",
}
ARM_HOST_CARRY = max(map(len, ARM_HOST_MARKERS.values())) - 1


class ArmHostMilestones:
    """Only the first host-monotonic sighting of fixed serial markers."""
    def __init__(self):
        self.seconds = dict.fromkeys(ARM_HOST_MARKERS)
        self.tail = b""

    def observe(self, chunk, seconds):
        span = self.tail + chunk
        for key, marker in ARM_HOST_MARKERS.items():
            if self.seconds[key] is None and marker in span:
                self.seconds[key] = seconds
        self.tail = span[-ARM_HOST_CARRY:]


def child_usage():
    # Linux supplies waited-child accounting; plan-only may run on other OSes.
    try:
        import resource
        usage = resource.getrusage(resource.RUSAGE_CHILDREN)
        return (usage.ru_utime + usage.ru_stime, usage.ru_inblock, usage.ru_oublock)
    except (ImportError, OSError, ValueError):
        return None


def run_arm_measurement_diagnostic(argv, timeout, log, limit):
    """Profile one owned, synchronous command without changing its outcome."""
    try:
        milestones = ArmHostMilestones()
        observe = milestones.observe
        start = time.monotonic()
        reaped = [False]
    except Exception:
        # Optional setup has not entered the original launcher. Use it once,
        # uninstrumented; never retry after it might have started the child.
        return run(argv, timeout, log, limit)
    try:
        before = child_usage()
    except Exception:
        before = None
    try:
        return run(argv, timeout, log, limit, observe=observe, reaped=reaped)
    finally:
        # Only the existing wait calls can confirm a child was reaped. A
        # launch failure or an unsuccessful cleanup isn't a measurement.
        if reaped[0]:
            # Nothing else in this synchronous interval waits for a child.
            # Do not read procfs or cgroup paths on the deadline path.
            try:
                usage = [None, None, None]
                try:
                    after = child_usage()
                    if before is not None and after is not None:
                        for i, scale in enumerate((1000, 1, 1)):
                            if after[i] >= before[i]:
                                usage[i] = int((after[i] - before[i]) * scale)
                except Exception:
                    # Keep serial milestones even if host counters are unavailable.
                    usage = [None, None, None]
                report = {"schema": 1, "phase": "measurement", "host_elapsed_s": int(time.monotonic() - start),
                          "milestones_host_s": milestones.seconds, "child_cpu_ms": usage[0],
                          "child_block_input_ops": usage[1], "child_block_output_ops": usage[2]}
                line = ARM_HOST_DIAGNOSTIC_PREFIX + json.dumps(report, sort_keys=True, separators=(",", ":"))
                if len(line) + 1 < ARM_HOST_DIAGNOSTIC_CAP:
                    print(line, file=sys.stderr)
            except Exception:
                # Reporting must not obscure a capture failure, QEMU status,
                # or timeout, or enter the verified artifact inventory.
                pass


def run(argv, timeout, log, limit=SMALL_CAP, *, observe=None, reaped=None):
    # One stream includes QEMU messages and the serial console; no child writes to an artifact path.
    start = time.monotonic()
    deadline = start + timeout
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
                    if observe is not None:
                        try:
                            now = time.monotonic()
                            # No new wakeups or reads. Do not analyze a chunk
                            # near the deadline; the monitor stays in charge.
                            if deadline - now >= 0.25:
                                observe(chunk, int(now - start))
                        except Exception:
                            observe = None
            code = p.wait(timeout=max(0, deadline - time.monotonic()))
            if reaped is not None:
                reaped[0] = True
        except BaseException:
            # The child PID is still ours (not reaped); stop its isolated group before returning.
            try:
                os.killpg(p.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            p.wait()
            if reaped is not None:
                reaped[0] = True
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


def pack_seed(path, files, *, arm_rpms=None):
    path.mkdir()
    for name, content in files.items():
        (path / name).write_text(content, encoding="ascii")
    iso = path.with_suffix(".iso")
    if arm_rpms is not None:
        require(path.name == "bootstrap" and "network-config" not in files,
                "stock RPMs may enter only the private offline provisioning seed")
        copy_arm_rpms(arm_rpms, path / "rpms")
        args = ["/usr/bin/genisoimage", "-quiet", "-volid", "cidata", "-joliet", "-rock", "-output", iso, path]
    else:
        args = ["/usr/bin/cloud-localds", "--filesystem", "iso"]
        if "network-config" in files:
            args.extend(("--network-config", path / "network-config"))
        args.extend((iso, path / "user-data", path / "meta-data"))
    run(args, 30, path.with_suffix(".log"))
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
    return {"qemu": query(qemu, "--version").splitlines()[0], "firmware": firmware,
            "machine": platform.machine(), "kernel": platform.release(),
            "runner_cpu_affinity_count": len(os.sched_getaffinity(0))}


def main():
    if sys.argv[1:2] == ["stage-arm-rpms"]:
        try:
            return stage_cli(sys.argv[2:])
        except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as exc:
            print(f"ARM stock RPM stage failed: {exc}", file=sys.stderr)
            return 1
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--arch", required=True, choices=tuple(ARCHES))
    parser.add_argument("--commit", required=True)
    for key in ("repo", "image", "checksum", "keyring", "output"):
        parser.add_argument("--" + key, type=Path, required=True)
    parser.add_argument("--arm-rpm-inputs", type=Path,
                        help="fresh byte-pinned stock ARM stage; forbidden during x64 execution")
    parser.add_argument("--fixture-lifecycle", action="store_true",
                        help="explicitly require the owned-process lifecycle receipt in the existing offline measurement")
    parser.add_argument("--arm-host-boot-diagnostics", action="store_true",
                        help="optionally report bounded host timing for the executed ARM measurement only")
    parser.add_argument("--arm-measurement-vcpu3", action="store_true",
                        help="experiment with three instead of four vCPUs in ARM measurement only")
    parser.add_argument("--execute-fixture-boots", action="store_true",
                        help="actually boot twice; default prints the bounded proposal and changes no files")
    args = parser.parse_args()
    arch = args.arch
    if args.arm_measurement_vcpu3 and arch != "aarch64":
        parser.error("--arm-measurement-vcpu3 requires --arch aarch64")
    out = args.output.resolve()
    evidence = out / "evidence"
    base, disk = out / f"Fedora-Cloud-Base-Generic-45-1.4.{arch}.qcow2", out / "scratch.qcow2"
    owns_evidence = False
    rc = 1
    plans = {"bootstrap": qemu_args(arch, disk, out / "bootstrap.iso", bootstrap=True),
             "measurement": qemu_args(arch, disk, out / "measurement.iso", bootstrap=False,
                                      arm_measurement_vcpu3=args.arm_measurement_vcpu3)}
    try:
        require(re.fullmatch(r"[a-f0-9]{40}", args.commit), "full reviewed Git SHA required")
        plan = {"commit": args.commit, "arch": arch, "image": {"name": base.name, "signature_required": True}, "argv": plans,
                "timeouts": {"bootstrap_seconds": BOOT_SECONDS, "measurement_seconds": MEASURE_SECONDS},
                "model_requests": 0, "provider_execution_verified": False}
        if arch == "aarch64":
            plan["stock_rpms"] = {"lock_sha256": ARM_RPM_LOCK_SHA, "release_repo": ARM_RPM_REPOMD,
                                  "signer": ARM_RPM_KEY, "count": len(ARM_RPM_LOCK)}
        if args.fixture_lifecycle:
            plan["fixture_lifecycle"] = True
        if not args.execute_fixture_boots:
            print(json.dumps({"status": "plan_only", **plan}, sort_keys=True))
            return 0
        require(sys.platform == "linux" and os.geteuid() > 0 and platform.machine() == arch,
                   "matching non-root Linux runner required")
        require(not out.exists(), "output directory must not already exist")
        execution_scope(os.environ, args.commit, arch)
        require((args.arm_rpm_inputs is not None) == (arch == "aarch64"),
                "only ARM provisioning consumes the explicit stock RPM input")
        qemu, _, bios = ARCHES[arch]
        for program in (qemu, "/usr/bin/qemu-img", "/usr/bin/cloud-localds", "/usr/bin/genisoimage",
                        "/usr/bin/gpg", "/usr/bin/git"):
            require(os.access(program, os.X_OK), f"missing approved system tool {program}")
        require(bios is None or Path(bios).is_file(), "missing distro ARM firmware")
        vm = reviewed_host_module(args.repo, args.commit)
        sources = vm.read_git_sources(args.repo, args.commit)
        plan["image"] = vm.pinned_image(arch)
        plan["reviewed"] = vm.source_hashes(sources)
        if arch == "aarch64":
            require(vm.KEY == ARM_RPM_KEY and vm.PREFIX == ARM_MEASURE_PREFIX, "reviewed Fedora binding changed")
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
        pack_seed(out / "bootstrap", boot_seed(nonce, arch), arm_rpms=args.arm_rpm_inputs)
        boot_rc = run(plans["bootstrap"], BOOT_SECONDS, evidence / "bootstrap.log", LOG_CAP)
        boot_serial = collect_serial(evidence / "bootstrap.log")
        arm_ready, arm_rpms = {}, {}
        if arch == "aarch64":
            arm_ready["bootstrap"] = parse_arm_readiness(boot_serial, nonce, "bootstrap")
            arm_rpms["bootstrap"] = parse_arm_rpms(boot_serial, nonce, "bootstrap")
        bootstrap = parse_boot(boot_serial, nonce, arch)
        write_json(evidence / "bootstrap.json", dict(bootstrap, arm_readiness=arm_ready["bootstrap"],
                                                    arm_stock_rpms=arm_rpms["bootstrap"])
                   if arm_ready else bootstrap)
        boundary = {"kernel": bootstrap["kernel"], "packages": bootstrap["packages"]}
        run_id, measurement = vm.seed_files(args.commit, arch, sources, image, nonce=nonce, bootstrap=boundary,
                                            fixture_lifecycle=args.fixture_lifecycle)
        write_json(evidence / "run.json", run_id)
        if arch == "aarch64":
            measurement = arm_measurement_seed(measurement, nonce)
        pack_seed(out / "measurement", measurement)
        measurement_runner = (run_arm_measurement_diagnostic
                              if arch == "aarch64" and args.arm_host_boot_diagnostics else run)
        vm_rc = measurement_runner(plans["measurement"], MEASURE_SECONDS, evidence / "measurement.log", LOG_CAP)
        measured_serial = collect_serial(evidence / "measurement.log")
        if arch == "aarch64":
            arm_ready["measurement"] = parse_arm_readiness(measured_serial, nonce, "measurement")
            arm_rpms["measurement"] = parse_arm_rpms(measured_serial, nonce, "measurement")
        status, receipt, rc = vm.collect(run_id, measured_serial, sources)
        result = {"status": status, "fixture_only": True, "provider_execution_verified": False,
                  "bootstrap": bootstrap, "receipt": receipt,
                  "qemu_exits": {"bootstrap": boot_rc, "measurement": vm_rc}}
        if arm_ready:
            result["arm_readiness"] = arm_ready
            result["arm_stock_rpms"] = arm_rpms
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
