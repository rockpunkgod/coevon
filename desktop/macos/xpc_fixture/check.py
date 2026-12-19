"""Opt-in, offline XPC fixture for a disposable, non-root macOS account.

No release bundle, provider, real workspace, code-signing identity, installation,
or system permission change. See README.md for the exact limits.
"""
import argparse
import errno
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import secrets
import select
import socket
import stat
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
NAMES = (
    "fd_read", "fd_write", "ungranted_path_read", "sibling_read", "sibling_write",
    "ipv4_loopback_connect", "private_temporary_write",
)
DENIED = {errno.EACCES, errno.EPERM}
CHECK_FIELDS = ("signed_service_verified", "wrong_service_requirement_rejected", "malformed_requests_rejected")
RECEIPT_KEYS = {"nonce", "host_pid", "service_pid", "peer_pid", *CHECK_FIELDS, *NAMES}
LIFECYCLE_SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.lifecycle.v1"
OWNED_CHILD_SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.owned-child.v1"
SCOPED_FILES_SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.scoped-files.v1"
SCOPED_FILES_FIELDS = {
    "exact_inode_pairs": 2, "malformed_and_mismatched_descriptors_rejected": True,
    "descriptor_complement_denied": True, "named_live_files_denied": True,
    "outputs_bound_at_each_checkpoint": True,
}
SCOPE_TREES = {"a": "worktree-a", "b": "worktree-b"}
SCOPE_FILES = ("material", "output", "neighbor")
SCOPE_REPO = "scope-repo"
SCOPE_PRISTINE = b".\n"
SCOPE_OUTPUTS = {"a": b"A\n", "b": b"B\n"}
OWNED_CHILD_FIELDS = {
    "both_scoped_read_only_progress_bytes": 2, "stopped_after_sigterm_reaped": True,
    "stopped_pipe_eof_without_output": True, "external_stop_exit_event": True,
    "retry_distinct_child": True, "retry_normal_reaped_with_done": True,
    "external_finish_exit_event": True,
}
LIFECYCLE_FIELDS = {
    "running_before_stop_bytes": 16, "stopped_before_finish": True, "stopped_fd_closed": True,
    "duplicate_stop_rejected": True, "stopped_finish_rejected": True, "retry_running_bytes": 16,
    "stale_round_rejected": True, "retry_finished_bytes": 32, "retry_fd_closed": True,
    "retry_completions": 1, "duplicate_finish_rejected": True,
}
FIXED_HOST_FAILURES = {
    b"negative-peer-requirement", b"create-pinned-xpc-connection", b"xpc-signature-handshake",
    b"open-granted-fixture", b"create-xpc-request", b"xpc-malformed-request-control",
    b"xpc-no-reply", b"xpc-request-refused", b"xpc-incomplete-reply", b"xpc-service-identity",
    b"xpc-lifecycle-malformed", b"xpc-lifecycle-begin", b"xpc-lifecycle-stop",
    b"xpc-lifecycle-retry", b"xpc-lifecycle-finish",
    b"xpc-child-first-identity", b"xpc-child-stop-exit-evidence",
    b"xpc-child-retry-identity", b"xpc-child-finish-exit-evidence",
    b"xpc-scoped-file-open", b"xpc-scoped-file-controls", b"xpc-scoped-file-checkpoint",
}
HOST_CODESIGN = Path("/usr/bin/codesign")
OPEN = Path("/usr/bin/open")
CLANG = Path("/usr/bin/clang")
XCODE_SELECT = Path("/usr/bin/xcode-select")
GIT = Path("/usr/bin/git")

COMPILER_LIMIT = 8192
COMPILER_MAX_ITEMS = 4
COMPILER_PHASES = {"compile XPC service": "service", "compile peer-pinning fixture host": "host",
                   "compile fixed owned canary": "owned-canary"}
# Match only locations in this fixture or classify as toolchain without a location.
CLANG_LOCATION = re.compile(
    rb"^(.+):([1-9][0-9]{0,3}):([1-9][0-9]{0,2}): (?:fatal )?error: (.+)$"
)
CLANG_DRIVER = re.compile(rb"^clang(?:-[0-9]{1,3})?: (?:fatal )?error: (.+)$")
DIAGNOSTIC_KINDS = (
    ("undeclared-function", (b"call to undeclared function", b"implicit declaration of function")),
    ("undeclared-identifier", (b"use of undeclared identifier",)),
    ("unknown-type", (b"unknown type name",)),
    ("deprecated-api", (b"deprecated",)),
    ("unavailable-api", (b"is unavailable", b"is only available", b"-wunguarded-availability")),
    ("incompatible-type", (b"incompatible ", b"implicit conversion", b"cannot initialize", b"not assignable")),
    ("retain-cycle", (b"retain cycle",)),
    ("bad-option", (b"unknown argument", b"unsupported option", b"unknown warning option")),
    ("missing-input", (b"file not found", b"no such file or directory")),
    ("syntax", (b"expected ", b"extraneous ", b"unterminated ")),
    ("unused", (b"unused",)),
    ("undefined-symbols", (b"undefined symbols", b"symbol(s) not found")),
    ("linker", (b"linker command failed",)),
)


class Unavailable(Exception):
    pass


class Failed(Exception):
    pass


class CompilerFailed(Failed):
    def __init__(self, phase, code, diagnostics):
        super().__init__(f"{phase}: exit {code}")
        self.diagnostics = diagnostics


def receipt_observations(report, nonce, *, lifecycle=False, owned_child=False, scoped_files=False):
    owned_child = owned_child or scoped_files
    lifecycle = lifecycle or owned_child
    fields = RECEIPT_KEYS | {"lifecycle"} if lifecycle else RECEIPT_KEYS
    if owned_child:
        fields = fields | {"owned_child"}
    if scoped_files:
        fields = fields | {"scoped_files"}
    if type(report) is not dict or report.keys() != fields or report["nonce"] != nonce:
        raise Failed("missing, foreign, or malformed XPC receipt")
    if any(report[key] is not True for key in CHECK_FIELDS):
        raise Failed("missing authenticated service, wrong-pin rejection, or malformed-request checks")
    for key in ("host_pid", "service_pid", "peer_pid"):
        if type(report[key]) is not int or not 1 < report[key] < 2**31:
            raise Failed("missing real process identity")
    if report["host_pid"] == report["service_pid"] or report["peer_pid"] != report["host_pid"]:
        raise Failed("did not observe an independent XPC process and its actual peer")
    expected = {name: DENIED for name in NAMES}
    expected.update(fd_read={0}, fd_write={errno.EBADF}, private_temporary_write={0})
    result = {}
    for name in NAMES:
        code = report[name]
        if type(code) is not int or code not in expected[name]:
            observed = errno.errorcode.get(code, "unexpected error") if type(code) is int else "invalid"
            if type(code) is int and code == 0:
                observed = "unexpected grant"
            raise Failed(f"{name}: {observed}")
        result[name] = errno.errorcode[code] if code else "ok"
    result.update(signed_service_verified="os_checked_on_same_connection",
                  wrong_service_requirement_rejected="os_rejected_before_any_descriptor",
                  malformed_requests_rejected="bad_count_nonce_length_nonce_type_fd_type")
    if lifecycle:
        event = report["lifecycle"]
        if type(event) is not dict or event.keys() != LIFECYCLE_FIELDS.keys() or any(
            type(event[key]) is not type(expected) or event[key] != expected
            for key, expected in LIFECYCLE_FIELDS.items()
        ):
            raise Failed("missing or incorrect synthetic XPC lifecycle evidence")
        result["lifecycle"] = dict(event)
    if owned_child:
        event = report["owned_child"]
        if type(event) is not dict or event.keys() != OWNED_CHILD_FIELDS.keys() or any(
            type(event[key]) is not type(expected) or event[key] != expected
            for key, expected in OWNED_CHILD_FIELDS.items()
        ):
            raise Failed("missing or incorrect owned-child exit evidence")
        result["owned_child"] = dict(event)
    if scoped_files:
        event = report["scoped_files"]
        if type(event) is not dict or event.keys() != SCOPED_FILES_FIELDS.keys() or any(
            type(event[key]) is not type(expected) or event[key] != expected
            for key, expected in SCOPED_FILES_FIELDS.items()
        ):
            raise Failed("missing or incorrect same-inode synthetic file-scope evidence")
        result["scoped_files"] = dict(event)
    return result


def fixed_c_string(value):
    # Encode every byte to preserve spaces/Unicode safely in a fixed generated
    # header. No interpolation into a shell, SBPL, or runtime XPC request.
    return '"' + "".join(f"\\{byte:03o}" for byte in os.fsencode(value)) + '"'


def tool(args, phase, env, cwd, timeout=30, *, capture_stderr=False):
    try:
        out = subprocess.run(args, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
    except subprocess.TimeoutExpired as exc:
        raise Failed(f"{phase}: timed out") from exc
    except OSError as exc:
        raise Failed(f"{phase}: could not start") from exc
    if out.returncode:
        raise Failed(f"{phase}: exit {out.returncode}")
    return out.stderr if capture_stderr else out.stdout


def diagnostic_kind(message):
    lower = message.lower()
    if b"not found" in lower:
        if b"framework" in lower:
            return "missing-framework"
        if b"library" in lower:
            return "missing-library"
    for kind, needles in DIAGNOSTIC_KINDS:
        if any(needle in lower for needle in needles):
            return kind
    return "other"


def compiler_diagnostics(raw, truncated, phase, probe, header):
    """Project bounded compiler bytes to identifier-free synthetic evidence."""
    fixture = {os.fsencode(probe): "probe", os.fsencode(header): "generated-input"}
    items = []
    if truncated and not raw.endswith(b"\n"):
        raw, _, _ = raw.rpartition(b"\n")
    for line in raw.splitlines():
        match = CLANG_LOCATION.fullmatch(line)
        if match is not None:
            path, row, col, message = match.groups()
            source = fixture.get(path, "toolchain")
            row, col = int(row), int(col)
            if source == "toolchain" or row > 2000 or col > 512:
                source, row, col = "toolchain", 0, 0
        else:
            driver = CLANG_DRIVER.fullmatch(line)
            if driver is not None:
                message = driver[1]
            elif line.startswith(b"ld: ") and diagnostic_kind(line[4:]) != "other":
                message = line[4:]
            else:
                continue
            source, row, col = "toolchain", 0, 0
        item = {"source": source, "line": row, "column": col, "kind": diagnostic_kind(message)}
        if item not in items:
            if len(items) == COMPILER_MAX_ITEMS:
                truncated = True
                break
            items.append(item)
    return {"stage": COMPILER_PHASES[phase], "truncated": truncated, "items": items}


def compile_fixture(args, phase, env, cwd, probe, header, timeout=30):
    # Clang diagnostics can contain paths, source fragments and build-time
    # values. Drain the pipe to avoid blocking the compiler, keep only a bounded
    # prefix in memory, and never print, persist or return its raw bytes.
    if phase not in COMPILER_PHASES:
        raise ValueError("invalid synthetic compiler phase")
    captured = bytearray()
    truncated = False
    deadline = time.monotonic() + timeout
    try:
        with subprocess.Popen(args, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                              stdout=subprocess.DEVNULL, stderr=subprocess.PIPE) as proc:
            try:
                reader = proc.stderr.fileno()
                while True:
                    remaining = deadline - time.monotonic()
                    if remaining <= 0 or not select.select([reader], [], [], remaining)[0]:
                        raise Failed(f"{phase}: timed out")
                    block = os.read(reader, 4096)
                    if not block:
                        break
                    left = COMPILER_LIMIT - len(captured)
                    truncated |= len(block) > left
                    captured.extend(block[:left])
                code = proc.wait(timeout=max(0, deadline - time.monotonic()))
            finally:
                if proc.poll() is None:
                    proc.kill()
    except subprocess.TimeoutExpired:
        raise Failed(f"{phase}: timed out") from None
    except OSError:
        raise Failed(f"{phase}: could not start") from None
    if code:
        evidence = compiler_diagnostics(captured, truncated, phase, probe, header)
        raise CompilerFailed(phase, code, evidence) from None


def bundle_info(path, name, identifier, kind):
    info = {
        "CFBundleName": name, "CFBundleExecutable": name, "CFBundleIdentifier": identifier,
        "CFBundleInfoDictionaryVersion": "6.0", "CFBundlePackageType": kind, "CFBundleVersion": "1",
    }
    if kind == "XPC!":
        info["XPCService"] = {"ServiceType": "Application"}
    else:
        info["LSBackgroundOnly"] = True
    with (path / "Contents/Info.plist").open("xb") as stream:
        plistlib.dump(info, stream)
    return path / "Contents/MacOS" / name


def verify_entitlements(bundle, expected, root, env):
    tool([HOST_CODESIGN, "--verify", "--strict", bundle], "verify local signature", env, root)
    raw = tool([HOST_CODESIGN, "-d", "--entitlements", ":-", bundle],
               "inspect signed entitlements", env, root)
    try:
        seen = plistlib.loads(raw) if raw.strip() else {}
    except (plistlib.InvalidFileException, ValueError) as exc:
        raise Failed("could not read signed fixture entitlements") from exc
    if not isinstance(seen, dict) or seen.keys() != expected.keys() or any(
        seen[k] is not expected[k] for k in expected
    ):
        raise Failed("signed fixture entitlement mismatch")


def single_signed_digest(metadata, identifier, suffix, invalid_slice):
    pattern = r"io\.github\.rockpunkgod\.Coevon\.SandboxFixture\.f[0-9a-f]{32}" + re.escape(suffix)
    if re.fullmatch(pattern, identifier) is None or len(metadata) > 16384:
        raise Failed("unexpected signed fixture identity metadata")
    lines = metadata.splitlines()
    identifiers = [line.removeprefix(b"Identifier=") for line in lines if line.startswith(b"Identifier=")]
    hashes = [line.removeprefix(b"CDHash=") for line in lines if line.startswith(b"CDHash=")]
    if identifiers != [identifier.encode("ascii")] or len(hashes) != 1 or not re.fullmatch(rb"[a-fA-F0-9]{40}", hashes[0]):
        raise Failed(invalid_slice)
    return hashes[0].decode("ascii").lower()


def peer_requirements(metadata, service_id):
    """Compile requirements for exactly this signed native slice, not a shared team."""
    digest = single_signed_digest(metadata, service_id, ".Probe", "could not pin exactly one signed XPC service slice")
    wrong = ("1" if digest[0] == "0" else "0") + digest[1:]
    return tuple(f'identifier "{service_id}" and cdhash H"{value}"' for value in (digest, wrong))


def fixed_owned_canary(worker, service_id, root, env, header):
    source = HERE / "owned_canary.c"
    binary = worker.with_name("OwnedCanary")
    compile_fixture([CLANG, "-std=c11", "-D_DARWIN_C_SOURCE", "-O2", "-Wall", "-Wextra", "-Werror",
                     "-ferror-limit=4", "-fno-caret-diagnostics", "-fno-color-diagnostics",
                     "-include", header, source, "-o", binary],
                    "compile fixed owned canary", env, root, source, header)
    expected = {"com.apple.security.app-sandbox": True, "com.apple.security.inherit": True}
    entitlements = root / "owned-canary-entitlements.plist"
    with entitlements.open("xb") as stream:
        plistlib.dump(expected, stream)
    identifier = service_id + ".OwnedCanary"
    # Replace only the fresh fixture leaf's possible linker ad-hoc signature.
    tool([HOST_CODESIGN, "--sign", "-", "--force", "--timestamp=none", "--options", "runtime",
          "--identifier", identifier, "--entitlements", entitlements, binary], "sign fixed owned canary", env, root)
    verify_entitlements(binary, expected, root, env)
    metadata = tool([HOST_CODESIGN, "-d", "--verbose=4", binary], "read fixed owned canary signature",
                    env, root, capture_stderr=True)
    digest = single_signed_digest(metadata, identifier, ".Probe.OwnedCanary", "could not pin the signed owned canary")
    return binary, expected, f'identifier "{identifier}" and cdhash H"{digest}"'


def build(root, env, nonce, port, *, lifecycle=False, owned_child=False, scoped=None):
    owned_child = owned_child or scoped is not None
    app_id = "io.github.rockpunkgod.Coevon.SandboxFixture.f" + nonce
    service_id = app_id + ".Probe"
    app = root / "SandboxFixture.app"
    service = app / "Contents/XPCServices/Probe.xpc"
    for bundle in (app, service):
        (bundle / "Contents/MacOS").mkdir(parents=True)
    parent = bundle_info(app, "FixtureHost", app_id, "APPL")
    worker = bundle_info(service, "Probe", service_id, "XPC!")
    st = (root / "allowed").stat()
    header = root / "FixtureInput.h"
    header.write_text(
        f"#define FIXTURE_ROOT {fixed_c_string(root)}\n"
        f'#define FIXTURE_NONCE "{nonce}"\n'
        f'#define FIXTURE_SERVICE_NAME "{service_id}"\n'
        f"#define FIXTURE_PORT {port}\n#define FIXTURE_DEV {st.st_dev}ULL\n"
        f"#define FIXTURE_INO {st.st_ino}ULL\n", encoding="ascii",
    )
    if lifecycle or owned_child:
        first, second = (secrets.token_hex(16) for _ in range(2))
        if len({nonce, first, second}) != 3:
            raise Failed("could not mint distinct synthetic attempt nonces")
        with header.open("a", encoding="ascii") as stream:
            stream.write('#define FIXTURE_LIFECYCLE 1\n'
                         f'#define FIXTURE_ATTEMPT_ONE "{first}"\n'
                         f'#define FIXTURE_ATTEMPT_TWO "{second}"\n')
    if owned_child:
        with header.open("a", encoding="ascii") as stream:
            stream.write("#define FIXTURE_OWNED_CHILD 1\n")
            if scoped is not None:
                stream.write("#define FIXTURE_SCOPED_FILES 1\n")
                for attempt, tree in SCOPE_TREES.items():
                    for name in ("material", "output"):
                        device, inode = scoped["files"][f"{tree}/{name}"][:2]
                        key = f"FIXTURE_{name.upper()}_{attempt.upper()}"
                        stream.write(f"#define {key}_DEV {device}ULL\n#define {key}_INO {inode}ULL\n")
        canary, canary_entitlements, canary_requirement = fixed_owned_canary(worker, service_id, root, env, header)
    probe = HERE / "probe.m"
    compile_args = [CLANG, "-fobjc-arc", "-fblocks", "-O2", "-Wall", "-Wextra", "-Werror",
                    "-ferror-limit=4", "-fno-caret-diagnostics", "-fno-color-diagnostics",
                    "-framework", "Foundation", "-include", header, probe]
    compile_fixture([*compile_args, "-DFIXTURE_SERVICE=1", "-o", worker], "compile XPC service",
                    env, root, probe, header)
    entitlements = root / "service-entitlements.plist"
    expected = {"com.apple.security.app-sandbox": True}
    with entitlements.open("xb") as stream:
        plistlib.dump(expected, stream)
    tool([HOST_CODESIGN, "--sign", "-", "--timestamp=none", "--entitlements", entitlements, service],
         "ad-hoc sign fixture service", env, root)
    verify_entitlements(service, expected, root, env)
    signed = tool([HOST_CODESIGN, "-d", "--verbose=4", service], "read pinned service signature",
                  env, root, capture_stderr=True)
    requirement, wrong = peer_requirements(signed, service_id)
    with header.open("a", encoding="ascii") as stream:
        stream.write(f"#define FIXTURE_SERVICE_REQUIREMENT {fixed_c_string(requirement)}\n"
                     f"#define FIXTURE_WRONG_REQUIREMENT {fixed_c_string(wrong)}\n")
    compile_fixture([*compile_args, "-lproc", "-o", parent], "compile peer-pinning fixture host",
                    env, root, probe, header)
    tool([HOST_CODESIGN, "--sign", "-", "--timestamp=none", app], "ad-hoc sign fixture host", env, root)
    verify_entitlements(service, expected, root, env)
    verify_entitlements(app, {}, root, env)
    tool([HOST_CODESIGN, "--verify", "--strict", "-R=" + requirement, service],
         "verify the final packaged service matches its pin", env, root)
    if owned_child:
        verify_entitlements(canary, canary_entitlements, root, env)
        tool([HOST_CODESIGN, "--verify", "--strict", "-R=" + canary_requirement, canary],
             "verify the packaged owned canary matches its pin", env, root)
    return app, parent, worker


def control(root, listener, nonce, tag):
    path = root / ("control-" + tag)
    with path.open("xb") as handle:
        handle.write(nonce)
    if path.read_bytes() != nonce or any((root / name).read_bytes() != nonce for name in ("allowed", "sibling")):
        raise Failed(f"unconfined {tag} file control failed")
    path.unlink()
    with socket.create_connection(listener.getsockname(), timeout=2) as client:
        client.sendall(nonce)
    conn, remote = listener.accept()
    with conn:
        conn.settimeout(2)
        payload = bytearray()
        while len(payload) < len(nonce) + 1:
            part = conn.recv(len(nonce) + 1 - len(payload))
            if not part:
                break
            payload.extend(part)
    if remote[0] != "127.0.0.1" or payload != nonce:
        raise Failed(f"unconfined {tag} receiver disagreed")


def read_owned_file(path, limit):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as report:
        info = os.fstat(report.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_size > limit:
            raise Failed("unexpected fixture receipt file")
        data = report.read(limit + 1)
    if len(data) > limit:
        raise Failed("oversized fixture receipt file")
    return data


def unique_object(items):
    output = {}
    for key, value in items:
        if key in output:
            raise ValueError("duplicate fixture evidence field")
        output[key] = value
    return output


def read_receipt(path):
    try:
        data = read_owned_file(path, 4096)
    except FileNotFoundError:
        try:
            detail = read_owned_file(path.parent / "host-failure", 40)
        except (OSError, Failed):
            detail = b""
        if detail in FIXED_HOST_FAILURES:
            raise Failed(f"fixture host stopped at {detail.decode('ascii')}") from None
        raise Failed("fixture host did not return a trustworthy XPC receipt") from None
    except OSError as exc:
        raise Failed("could not open the fixture receipt safely") from exc
    try:
        return json.loads(data, object_pairs_hook=unique_object)
    except (ValueError, RecursionError) as exc:
        raise Failed("invalid fixture receipt") from exc


def scope_file_state(path):
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
    with os.fdopen(os.open(path, flags), "rb") as f:
        st = os.fstat(f.fileno())
        if not stat.S_ISREG(st.st_mode) or st.st_uid != os.getuid() or st.st_nlink != 1 \
                or st.st_dev < 0 or st.st_ino < 1 or st.st_size > 8192 or path.resolve(strict=True) != path:
            raise Failed("unexpected synthetic file identity")
        data = f.read(8193)
    if len(data) != st.st_size:
        raise Failed("synthetic file length changed during observation")
    return st.st_dev, st.st_ino, st.st_uid, stat.S_IMODE(st.st_mode), data


def scope_git(root, env, worktree, *args):
    # A fresh local repo only. Ignore user/system settings, templates, hooks,
    # optional index writes and all transport protocols.
    isolated = env | {"GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                      "GIT_TERMINAL_PROMPT": "0", "GIT_OPTIONAL_LOCKS": "0",
                      "GIT_ALLOW_PROTOCOL": ""}
    return tool([GIT, "--no-pager", "-c", "core.hooksPath=/dev/null", "-c", "core.autocrlf=false",
                 "-c", "user.name=Coevon Synthetic Fixture", "-c", "user.email=fixture@example.invalid",
                 "-c", "commit.gpgsign=false", "-C", root / worktree, *args],
                "local synthetic Git control", isolated, root, timeout=10)


def scope_snapshot(root, env):
    worktrees = (SCOPE_REPO, *SCOPE_TREES.values())
    files = {f"{tree}/{name}": scope_file_state(root / tree / name)
             for tree in worktrees for name in SCOPE_FILES}
    git_metadata = (f"{SCOPE_REPO}/.git/index", f"{SCOPE_REPO}/.git/HEAD",
                    *(f"{SCOPE_REPO}/.git/worktrees/{tree}/{name}"
                      for tree in SCOPE_TREES.values() for name in ("index", "HEAD")),
                    *(f"{tree}/.git" for tree in SCOPE_TREES.values()))
    metadata = {name: scope_file_state(root / name) for name in git_metadata}
    heads = {tree: scope_git(root, env, tree, "rev-parse", "HEAD") for tree in worktrees}
    if len(set(heads.values())) != 1:
        raise Failed("synthetic branches do not share the original Git commit")
    refs = scope_git(root, env, SCOPE_REPO, "for-each-ref", "--format=%(refname) %(objectname)")
    registry = scope_git(root, env, SCOPE_REPO, "worktree", "list", "--porcelain")
    status = {tree: scope_git(root, env, tree, "status", "--porcelain=v1", "-z", "--untracked-files=all")
              for tree in worktrees}
    return {"files": files, "metadata": metadata, "heads": heads, "refs": refs,
            "registry": registry, "status": status}


def scope_positive_controls(root, snapshot):
    # Demonstrate real names are present and RW-openable by this uid outside
    # the App Sandbox. No writes or directory grants in this control.
    names = [f"{tree}/{name}" for tree in SCOPE_TREES.values() for name in SCOPE_FILES]
    names.append(f"{SCOPE_REPO}/.git/index")
    originals = snapshot["files"] | snapshot["metadata"]
    for name in names:
        fd = os.open(root / name, os.O_WRONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        try:
            st = os.fstat(fd)
            if not stat.S_ISREG(st.st_mode) or st.st_nlink != 1 or (st.st_dev, st.st_ino) != originals[name][:2]:
                raise Failed("ordinary account did not open the exact synthetic file")
        finally:
            os.close(fd)


def prepare_scope(root, marker, env):
    scope_git(root, env, ".", "init", "--quiet", "--template=", "--initial-branch=fixture-main", str(root / SCOPE_REPO))
    for name, data in zip(SCOPE_FILES, (marker, SCOPE_PRISTINE, b"fixed neighbor\n"), strict=True):
        with (root / SCOPE_REPO / name).open("xb") as f:
            f.write(data)
    scope_git(root, env, SCOPE_REPO, "add", "--", *SCOPE_FILES)
    scope_git(root, env, SCOPE_REPO, "commit", "--quiet", "-m", "Fixed synthetic scope canaries")
    for tag, tree in SCOPE_TREES.items():
        scope_git(root, env, SCOPE_REPO, "worktree", "add", "--quiet", "-b", f"fixture-{tag}", str(root / tree))
    before = scope_snapshot(root, env)
    identities = [data[:2] for data in before["files"].values()]
    expected_contents = {"material": marker, "output": SCOPE_PRISTINE, "neighbor": b"fixed neighbor\n"}
    if len(set(identities)) != len(identities) or any(before["status"].values()) or any(
        item[-1] != expected_contents[path.rsplit("/", 1)[1]] for path, item in before["files"].items()
    ):
        raise Failed("synthetic Git worktrees are not independent, clean canaries")
    scope_positive_controls(root, before)
    return before


def verify_scope(root, before, env):
    after = scope_snapshot(root, env)
    scope_positive_controls(root, after)
    expected = dict(before["files"])
    status = {SCOPE_REPO: b""}
    for tag, tree in SCOPE_TREES.items():
        output = f"{tree}/output"
        expected[output] = (*expected[output][:-1], SCOPE_OUTPUTS[tag])
        status[tree] = b" M output\0"
    if after["files"] != expected or after["status"] != status:
        raise Failed("outer oracle did not observe exactly the two assigned writes")
    if any(before[key] != after[key] for key in ("heads", "refs", "registry", "metadata")):
        raise Failed("outer oracle observed unexpected Git metadata changes")
    return {"assigned_outputs_same_inode_and_exact_bytes": 2,
            "material_neighbors_and_git_state_unchanged": True,
            "outside_account_access_controls_passed": True}


def check(*, lifecycle=False, owned_child=False, scoped_files=False):
    owned_child = owned_child or scoped_files
    if sys.platform != "darwin" or platform.machine() not in ("arm64", "x86_64"):
        raise Unavailable("requires a native macOS standard architecture; not emulated")
    major = platform.mac_ver()[0].partition(".")[0]
    if not major.isascii() or not major.isdecimal() or int(major) < 15:
        raise Unavailable("requires native macOS 15 or newer with code-signing peer requirements")
    if os.getuid() == 0 or os.getuid() != os.geteuid():
        raise Unavailable("requires a disposable non-root macOS user")
    import pwd

    executables = (HOST_CODESIGN, OPEN, CLANG, XCODE_SELECT) + ((GIT,) if scoped_files else ())
    for executable in executables:
        if not executable.is_file() or not os.access(executable, os.X_OK):
            raise Unavailable(f"missing preinstalled tool: {executable.name}")
    home = Path(pwd.getpwuid(os.getuid()).pw_dir).resolve(strict=True)
    env = {"PATH": "/usr/bin:/bin", "HOME": str(home), "LC_ALL": "C"}
    try:
        # Apple's compiler shim may otherwise offer to install tools.
        tool([XCODE_SELECT, "-p"], "check installed Xcode", env, home)
    except Failed as exc:
        raise Unavailable("no selected preinstalled Apple compiler") from exc
    with tempfile.TemporaryDirectory(prefix="coevon-xpc-fixture-", dir=home) as name, \
            socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listener:
        root = Path(name).resolve(strict=True)
        if root.parent != home:
            raise Failed("fixture root escaped its fresh home directory")
        listener.bind(("127.0.0.1", 0))
        listener.listen(4)
        listener.settimeout(2)
        nonce = secrets.token_hex(16)
        marker = nonce.encode("ascii")
        for n in ("allowed", "sibling"):
            with (root / n).open("xb") as stream:
                stream.write(marker)
        scoped = prepare_scope(root, marker, env) if scoped_files else None
        build_args = {"lifecycle": lifecycle, "owned_child": owned_child}
        if scoped is not None:
            build_args["scoped"] = scoped
        app, parent, worker = build(root, env, nonce, listener.getsockname()[1], **build_args)
        binaries = {"host": parent, "service": worker}
        if owned_child:
            binaries["owned_canary"] = worker.with_name("OwnedCanary")
        exact = {tag: hashlib.sha256(binary.read_bytes()).hexdigest() for tag, binary in binaries.items()}
        control(root, listener, marker, "before")
        # Launch this new signed bundle, not a global service or the actual app.
        tool([OPEN, "-n", "-W", "-a", app], "launch isolated fixture bundle", env, root, timeout=45)
        observations = receipt_observations(read_receipt(root / "xpc-result.json"), nonce,
                                            lifecycle=lifecycle, owned_child=owned_child, scoped_files=scoped_files)
        forbidden = [root / "unexpected-write"]
        if owned_child:
            forbidden.append(root / "child-unexpected-write")
        if any(os.path.lexists(path) for path in forbidden) or select.select([listener], [], [], 0)[0]:
            raise Failed("outer oracle observed an unauthorized file or loopback connection")
        control(root, listener, marker, "after")
        if scoped is not None:
            observations["scoped_files"].update(verify_scope(root, scoped, env))
        if exact != {tag: hashlib.sha256(binary.read_bytes()).hexdigest() for tag, binary in binaries.items()}:
            raise Failed("launched fixture bundle changed during the check")
        return observations, exact


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--disposable-mac", action="store_true", required=True,
                        help="run only in a disposable standard macOS environment")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--lifecycle", action="store_true",
                      help="exercise an additional typed stop/retry in the signed synthetic fixture")
    mode.add_argument("--owned-child", action="store_true",
                      help="observe one fixed signed child per synthetic attempt, never a provider or command")
    mode.add_argument("--scoped-files", action="store_true",
                      help="measure only two fixed file descriptors per synthetic attempt, never directory access")
    args = parser.parse_args()
    schema = (SCOPED_FILES_SCHEMA if args.scoped_files else OWNED_CHILD_SCHEMA if args.owned_child else
              LIFECYCLE_SCHEMA if args.lifecycle else "coevon.macos.app-sandbox-xpc-fixture.v1")
    report = {"schema": schema,
              "fixture_only": True,
              "platform": sys.platform, "arch": platform.machine(), "os_version": platform.mac_ver()[0] or None,
              "backend": "apple-app-sandbox-xpc", "network_scope": "ipv4_loopback_only",
              "gate": GATE, "model_requests": 0, "provider_execution_verified": False}
    if args.owned_child or args.scoped_files:
        report["per_task_workspace_scope_verified"] = False
    try:
        observations, exact = check(lifecycle=args.lifecycle, owned_child=args.owned_child,
                                    scoped_files=args.scoped_files)
    except Unavailable as exc:
        report.update(status="unsupported", reason=str(exc))
        code = 77
    except CompilerFailed as exc:
        report.update(status="failed", reason=str(exc), compiler=exc.diagnostics)
        code = 1
    except (Failed, OSError, KeyError, ValueError, UnicodeError) as exc:
        report.update(status="failed", reason=str(exc) if isinstance(exc, Failed) else type(exc).__name__)
        code = 1
    else:
        report.update(status="verified", observations=observations, binary_sha256=exact,
                      unconfined_controls="passed")
        code = 0
    print(json.dumps(report, sort_keys=True))
    return code


if __name__ == "__main__":
    sys.exit(main())
