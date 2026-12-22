"""Opt-in seed preparation and evidence collection for an offline Linux VM.

Never downloads, installs, boots or configures a VM; never launches Coevon or a provider.
The operator boots a signed, independently prepared image with no virtual NIC or shares.
"""
import argparse
import base64
import hashlib
import types
import json
from pathlib import Path
import re
import secrets
import subprocess
import sys
import tempfile

SCHEMA = "coevon.linux-offline-vm-fixture/v2"
PREFIX = "COEVON-LINUX-FIXTURE "
LIFECYCLE_SCHEMA = "coevon.linux.owned-fixture-lifecycle/v1"
LIFECYCLE_FACTS = {
    "both_leases_live", "stale_start_rejected", "both_heartbeats_advance_after_refusal",
    "owned_wrapper_reaped_after_signal", "both_original_leases_released", "original_files_quiet",
}
GUEST_DIR = "/var/lib/coevon-linux-fixture"
GUEST_TTYS = {"x86_64": "ttyS0", "aarch64": "ttyAMA0"}
GUEST = Path(__file__).with_name("linux_fixture_guest.py")
GUEST_SOURCE = "packaging/unix/linux_fixture_guest.py"
CHECKER_SOURCE = "packaging/unix/check_confinement_result.py"
VM_SOURCE = "packaging/unix/linux_fixture_vm.py"
CI_SOURCE = "packaging/unix/linux_fixture_ci.py"
KEY = "4F50A6114CD5C6976A7F1179655A4B02F577861E"
# Fedora Cloud Base 45 GA, not the UKI, Vagrant or raw image. See Cloud download and security pages.
IMAGES = {
    "x86_64": "50bdc5e70f6a24f540932d15411c1c6ae9fcfa40fb990d876d83c5cc823b2ad0",
    "aarch64": "1632acc8bc14d45b6c9596a0acc71b070d3748d1abdcf1a519be5c983bb0286c",
}
SOURCES = ("tests/migration/linux_confinement.py", "tests/migration/linux_confinement_fixture.c")
GUEST_SOURCES = (*SOURCES, GUEST_SOURCE)
REVIEWED = (CI_SOURCE, VM_SOURCE, CHECKER_SOURCE, GUEST_SOURCE, *SOURCES)
ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def read_small(path, limit):
    with path.open("rb") as f:
        data = f.read(limit + 1)
    require(len(data) <= limit, f"{path.name}: input exceeds size limit")
    return data


def signature_payload(signed, keyring):
    # gpg verifies the signature and returns the actual plaintext, not a second parse of
    # the unverified file. Ignore caller GNUPGHOME/config; never retrieve or import keys.
    require(signed.is_file() and keyring.is_file(), "local signed checksum and binary keyring required")
    with tempfile.TemporaryDirectory(prefix="coevon-signature-") as home:
        p = subprocess.run(["/usr/bin/gpg", "--no-options", "--homedir", home, "--batch", "--no-tty",
                            "--no-default-keyring", "--keyring", keyring.resolve(), "--no-auto-key-retrieve",
                            "--no-auto-key-import", "--no-autostart", "--status-fd", "2", "--output", "-", "--decrypt"],
                           input=read_small(signed, 64 * 1024), capture_output=True, env=ENV, timeout=25)
    valid = [line.split() for line in p.stderr.decode("ascii", errors="replace").splitlines()
             if line.startswith("[GNUPG:] VALIDSIG ")]
    # VALIDSIG final field is the key's primary fingerprint (also for a signing subkey).
    require(p.returncode == 0 and len(valid) == 1 and len(valid[0]) == 12
            and valid[0][-1] == KEY, "checksum signature does not match the pinned release key")
    return p.stdout


def pinned_image(arch):
    return {"name": f"Fedora-Cloud-Base-Generic-45-1.4.{arch}.qcow2",
            "sha256": IMAGES[arch], "signer": KEY}


def image_identity(arch, image, signed, keyring):
    pinned = pinned_image(arch)
    name, expected = pinned["name"], pinned["sha256"]
    require(image.is_file() and image.name == name, f"expected local {name}")
    require(signed.name == f"Fedora-Cloud-45-1.4-{arch}-CHECKSUM", "wrong checksum manifest name")
    payload = signature_payload(signed, keyring).decode("ascii")
    # Fedora publishes tagged SHA256 lines. Reject absent/duplicate exact-name entries.
    matches = re.findall(rf"^SHA256 \({re.escape(name)}\) = ([0-9a-f]{{64}})$", payload, re.MULTILINE)
    require(matches == [expected], "signed checksum disagrees with the pinned image")
    with image.open("rb") as f:
        require(f.read(4) == b"QFI\xfb", "expected a QCOW2 image")
        f.seek(0)
        require(hashlib.file_digest(f, "sha256").hexdigest() == expected, "image digest mismatch")
    return pinned


def read_git_sources(repo, commit, paths=REVIEWED):
    require(re.fullmatch(r"[a-f0-9]{40}", commit), "a full, lowercase Coevon Git SHA is required")

    def git(*args):
        p = subprocess.run(["/usr/bin/git", "-C", repo, *args], stdin=subprocess.DEVNULL,
                           capture_output=True, env={**ENV, "GIT_CONFIG_NOSYSTEM": "1",
                                                    "GIT_CONFIG_GLOBAL": "/dev/null",
                                                    "GIT_NO_REPLACE_OBJECTS": "1", "GIT_NO_LAZY_FETCH": "1"},
                           timeout=15)
        require(p.returncode == 0, "reviewed commit or its blobs are not present locally")
        return p.stdout

    require(git("cat-file", "-t", commit) == b"commit\n", "SHA must identify a commit")
    result = {}
    for path in paths:
        mode, kind, _ = git("ls-tree", commit, "--", path).split(b"\t", 1)[0].split()
        require(mode in (b"100644", b"100755") and kind == b"blob", f"{path}: expected a tracked regular file")
        ref = f"{commit}:{path}"
        size = int(git("cat-file", "-s", ref))
        require(0 < size <= 64 * 1024, f"{path}: fixture exceeds size bound or is empty")
        data = git("cat-file", "blob", ref)
        require(len(data) == size, f"{path}: unexpected blob size")
        result[path] = data
    return result


def source_hashes(reviewed):
    require(set(reviewed) == set(REVIEWED), "incomplete exact Git source set")
    return {name: hashlib.sha256(data).hexdigest() for name, data in reviewed.items()}


def guest_source_hashes(reviewed_hashes):
    return {Path(path).name: reviewed_hashes[path] for path in GUEST_SOURCES}


def seed_files(commit, arch, reviewed, image, *, nonce=None, bootstrap=None, fixture_lifecycle=False):
    require(type(fixture_lifecycle) is bool, "invalid lifecycle opt-in")
    if fixture_lifecycle:
        # A live fixture run must use the host's existing nonce, never one selected by the guest.
        require(isinstance(nonce, str) and re.fullmatch(r"[a-f0-9]{32}", nonce),
                "an explicit host-selected run nonce is required for lifecycle evidence")
    hashes = source_hashes(reviewed)
    sources = {Path(path).name: reviewed[path] for path in GUEST_SOURCES}
    run = {"schema": SCHEMA, "run": nonce or secrets.token_hex(16), "commit": commit,
           "arch": arch, "image": image, "sources": guest_source_hashes(hashes),
           "reviewed": hashes, "bootstrap": bootstrap}
    if fixture_lifecycle:
        run["fixture_lifecycle"] = LIFECYCLE_SCHEMA
    payload = {**sources, "run.json": json.dumps(run, sort_keys=True).encode("ascii")}
    user = {"users": [{"name": "coevon-fixture", "lock_passwd": True, "shell": "/usr/sbin/nologin"}],
            "disable_root": True, "ssh_pwauth": False,
            "write_files": [
                {"path": f"{GUEST_DIR}/{name}", "owner": "root:root", "permissions": "0444",
                 "encoding": "b64", "content": base64.b64encode(data).decode("ascii")}
                for name, data in payload.items()],
            # Quiesce the disposable guest's login prompt on the capture console.
            # Keep the witness unprivileged and let any setup failure fail closed.
            "runcmd": [["/bin/sh", "-c",
                        f"/usr/bin/systemctl stop serial-getty@{GUEST_TTYS[arch]}.service && "
                        f"exec /usr/sbin/runuser --user coevon-fixture -- /usr/bin/python3 -I -B "
                        f"{GUEST_DIR}/{GUEST.name} >/dev/console 2>&1"]],
            "power_state": {"mode": "poweroff", "timeout": 120}}
    return run, {"user-data": "#cloud-config\n" + json.dumps(user, sort_keys=True) + "\n",
                 "meta-data": f"instance-id: coevon-fixture-{run['run']}\n"}


def unique_object(pairs):
    row = dict(pairs)
    require(len(row) == len(pairs), "duplicate fields in fixture evidence")
    return row


def check_lifecycle(run, probe, code):
    require(isinstance(probe, dict), "malformed fixture probe")
    if "fixture_lifecycle" not in run:
        require("lifecycle" not in probe, "fixture lifecycle was not selected by the host")
        return
    row = probe.get("lifecycle")
    require(isinstance(row, dict) and row.get("schema") == LIFECYCLE_SCHEMA
            and row.get("run") == run["run"], "missing, malformed or stale lifecycle evidence")
    expected = {"schema", "run", "status"}
    if code == 0:
        facts = row.get("facts")
        require(set(row) == expected | {"facts"} and row.get("status") == "verified"
                and isinstance(facts, dict) and set(facts) == LIFECYCLE_FACTS
                and all(value is True for value in facts.values()),
                "missing, malformed or incomplete lifecycle observations")
    else:
        allowed = {77: ("not_run",), 1: ("not_run", "failed")}.get(code, ())
        require(set(row) == expected and row.get("status") in allowed,
                "unverified fixture did not report truthful lifecycle state")


def collect(run, serial, reviewed):
    hashes = source_hashes(reviewed)
    require(isinstance(run, dict) and run.get("schema") == SCHEMA
            and re.fullmatch(r"[a-f0-9]{32}", run.get("run", ""))
            and re.fullmatch(r"[a-f0-9]{40}", run.get("commit", ""))
            and run.get("image") == pinned_image(run.get("arch"))
            and run.get("reviewed") == hashes, "invalid host-side run record")
    requested = "fixture_lifecycle" in run
    require(not requested or run["fixture_lifecycle"] == LIFECYCLE_SCHEMA, "unknown host lifecycle schema")
    # A matching console receipt cannot make substituted host-record hashes trusted.
    require(run.get("sources") == guest_source_hashes(hashes),
            "guest source hashes disagree with reviewed Git blobs")
    lines = [line[len(PREFIX):] for line in serial.splitlines() if line.startswith(PREFIX)]
    require(len(lines) == 1 and len(lines[0]) < 64 * 1024, "missing, duplicate or oversize fixture report")
    receipt = json.loads(lines[0], object_pairs_hook=unique_object if requested else None)
    require(isinstance(receipt, dict), "malformed fixture serial report")
    for key in ("schema", "run", "commit", "image", "sources", "reviewed"):
        require(key in run and receipt.get(key) == run[key], f"guest report mismatch: {key}")
    require(run["schema"] == SCHEMA and receipt.get("machine") == run.get("arch")
            and receipt.get("distro") == ["fedora", "45"]
            and receipt.get("interfaces") == ["lo"] and receipt.get("selinux_enforcing") is True
            and type(receipt.get("uid")) is int and receipt["uid"] > 0
            and isinstance(receipt.get("kernel"), str) and receipt["kernel"]
            and isinstance(receipt.get("bubblewrap"), str) and receipt["bubblewrap"].startswith("bubblewrap ")
            and "error" not in receipt, "missing required non-root offline Fedora evidence")
    if run["bootstrap"] is not None:
        require(run["bootstrap"] == {"kernel": receipt.get("kernel"), "packages": receipt.get("packages")},
                "running guest kernel or RPMs differ from the bootstrap")
    label = {"x86_64": "linux-x86_64", "aarch64": "linux-arm64"}[run["arch"]]
    code = receipt["probe_exit"]
    require(type(code) is int, "invalid probe exit")
    checker = types.ModuleType("coevon_reviewed_confinement_checker")
    exec(compile(reviewed[CHECKER_SOURCE], CHECKER_SOURCE, "exec"), checker.__dict__)
    status = checker.classify(receipt["probe"], code, label)
    check_lifecycle(run, receipt["probe"], code)
    return status, receipt, code


def main():
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="action", required=True)
    prepare = sub.add_parser("prepare", help="verify local image, then write a new seed directory")
    for key in ("repo", "image", "checksum", "keyring", "output"):
        prepare.add_argument("--" + key, type=Path, required=True)
    prepare.add_argument("--arch", choices=tuple(IMAGES), required=True)
    prepare.add_argument("--commit", required=True)
    cp = sub.add_parser("collect", help="check one fixture's serial result; preserves 0/77/1")
    cp.add_argument("--repo", type=Path, required=True)
    cp.add_argument("--run", type=Path, required=True)
    cp.add_argument("--serial", type=Path, required=True)
    args = p.parse_args()
    try:
        if args.action == "prepare":
            sources = read_git_sources(args.repo, args.commit)
            require(read_small(Path(__file__), 64 * 1024) == sources[VM_SOURCE], "launcher is not reviewed")
            image = image_identity(args.arch, args.image, args.checksum, args.keyring)
            run, data = seed_files(args.commit, args.arch, sources, image)
            args.output.mkdir(mode=0o700)
            seed = args.output / "cidata"
            seed.mkdir()
            for name, content in data.items():
                (seed / name).write_text(content, encoding="ascii")
            (args.output / "run.json").write_text(json.dumps(run, sort_keys=True) + "\n", encoding="ascii")
            print(f"Prepared offline-only fixture seed at {seed}")
            return 0
        saved = json.loads(read_small(args.run, 64 * 1024), object_pairs_hook=unique_object)
        reviewed = read_git_sources(args.repo, saved["commit"])
        require(read_small(Path(__file__), 64 * 1024) == reviewed[VM_SOURCE], "collector is not reviewed")
        status, receipt, code = collect(saved,
                                        read_small(args.serial, 8 * 1024 * 1024).decode("utf-8", errors="replace"),
                                        reviewed)
        print(json.dumps({"status": status, "receipt": receipt, "provider_execution_verified": False}, sort_keys=True))
        return code
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as exc:
        print(f"Linux offline fixture evidence unavailable: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
