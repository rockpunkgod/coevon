"""Run only the signed-image Linux fixture; executed as an unprivileged guest user."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

HERE = Path(__file__).parent
PREFIX = "COEVON-LINUX-FIXTURE "
LIFECYCLE_SCHEMA = "coevon.linux.owned-fixture-lifecycle/v1"


def emit_receipt(receipt):
    # Start a fresh line even if a boot message left the serial console midway
    # through a line. The host still requires exactly one strict receipt line.
    sys.stdout.write("\n" + PREFIX + json.dumps(receipt, sort_keys=True) + "\n")
    sys.stdout.flush()


def probe_command(expected):
    # Only the reviewed, root-owned NoCloud input can request this synthetic extra.
    # This does not accept a CLI flag or an environment toggle from the guest.
    command = ["/usr/bin/python3", "-I", "-B", HERE / "linux_confinement.py"]
    if "fixture_lifecycle" in expected:
        nonce = expected.get("run")
        if (expected["fixture_lifecycle"] != LIFECYCLE_SCHEMA or not isinstance(nonce, str)
                or not re.fullmatch(r"[a-f0-9]{32}", nonce)):
            raise ValueError("unknown or invalid host lifecycle selection")
        command.extend(("--fixture-lifecycle", nonce))
    return command


def unique_object(pairs):
    row = dict(pairs)
    if len(row) != len(pairs):
        raise ValueError("duplicate fields in host/guest fixture evidence")
    return row


def main():
    expected = json.loads((HERE / "run.json").read_text(encoding="ascii"), object_pairs_hook=unique_object)
    receipt = {"run": expected["run"], "schema": expected["schema"]}
    try:
        os_release = platform.freedesktop_os_release()
        actual = {
            "machine": platform.machine(),
            "kernel": platform.release(),
            "distro": [os_release.get("ID"), os_release.get("VERSION_ID")],
            "image": expected["image"],
            "selinux_enforcing": Path("/sys/fs/selinux/enforce").read_text().strip() == "1",
            "interfaces": sorted(p.name for p in Path("/sys/class/net").iterdir()),
            "uid": os.geteuid(),
        }
        receipt.update(actual)
        if (actual["machine"] != expected["arch"] or actual["distro"] != ["fedora", "45"]
                or not actual["uid"] or not actual["selinux_enforcing"]
                or actual["interfaces"] != ["lo"]):
            raise ValueError("guest architecture, stock enforcing Fedora, non-root user and loopback-only required")
        sources = {name: hashlib.sha256((HERE / name).read_bytes()).hexdigest()
                   for name in ("linux_confinement.py", "linux_confinement_fixture.c", Path(__file__).name)}
        if sources != expected["sources"]:
            raise ValueError("guest fixture sources differ from the reviewed input")
        receipt.update(commit=expected["commit"], sources=sources, reviewed=expected["reviewed"])
        if expected["bootstrap"] is not None:
            packages = {
                pkg: subprocess.check_output(["/usr/bin/rpm", "-q", "--qf",
                                              "%{NAME}-%{EPOCHNUM}:%{VERSION}-%{RELEASE}.%{ARCH}", pkg],
                                             stdin=subprocess.DEVNULL, text=True, timeout=10)
                for pkg in ("bubblewrap", "python3", "gcc", "glibc-static")
            }
            if {"kernel": actual["kernel"], "packages": packages} != expected["bootstrap"]:
                raise ValueError("guest kernel or installed RPMs differ from the bootstrap")
            receipt["packages"] = packages
        env = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
        version = subprocess.run(["/usr/bin/bwrap", "--version"], env=env,
                                 stdin=subprocess.DEVNULL, capture_output=True, text=True,
                                 timeout=10, check=True).stdout.strip()
        p = subprocess.run(probe_command(expected), stdin=subprocess.DEVNULL, capture_output=True,
                           env=env, timeout=100)
        probe = json.loads(p.stdout, object_pairs_hook=unique_object if "fixture_lifecycle" in expected else None)
        receipt.update(bubblewrap=version, probe_exit=p.returncode, probe=probe)
    except (KeyError, OSError, ValueError, subprocess.SubprocessError) as exc:
        receipt["error"] = str(exc)[:250]
    emit_receipt(receipt)
    return 1 if "error" in receipt else receipt["probe_exit"]


if __name__ == "__main__":
    raise SystemExit(main())
