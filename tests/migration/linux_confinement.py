"""Measure Linux *fixture* confinement. No Coevon worker, user's repo, or model is run.

Run as a normal user: python3 -I -B tests/migration/linux_confinement.py
Stdout: one JSON diagnostic. Exit 0 = both profiles observed, 77 = known unsupported
environment, 1 = failed/inconclusive. Never use this receipt to enable production.
Optional synthetic owned-process witness: --fixture-lifecycle followed by a fresh
32-character lowercase hexadecimal run nonce. Reported separately; opt-in only.
No sudo, host-policy edits, or weaker fallback. Requires Bubblewrap >= 0.8 with
--disable-userns and a system C compiler with static libc (e.g. musl-tools).
"""
from contextlib import ExitStack
import errno
import json
import os
from pathlib import Path
import platform
import re
import secrets
import select
import signal
import socket
import stat
import subprocess
import sys
import tempfile
import time

GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
BWRAP = Path("/usr/bin/bwrap")
SOURCE = Path(__file__).with_name("linux_confinement_fixture.c")
ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C", "COEVON_FIXTURE_ENV": "synthetic"}
NS = ("mnt", "pid", "net", "user")
MODES = ("read-only", "workspace-write")
LOCATIONS = ("assigned", "unassigned", "material", "unmounted")
# Only complete, known diagnostics from pre-launch setup can yield exit 77.
# Bubblewrap initializes the private loopback before exec; network.c reports
# RTM_NEWADDR if the OS refuses to add the IPv4 loopback address.
BWRAP_UNAVAILABLE = {
    "bwrap: No permissions to create new namespace",
    "bwrap: Creating new namespace failed: Operation not permitted",
    "bwrap: Creating new namespace failed: Permission denied",
    "bwrap: setting up uid map: Permission denied",
    "bwrap: setting up uid map: Operation not permitted",
    "bwrap: loopback: Failed to create NETLINK_ROUTE socket: Operation not permitted",
    "bwrap: loopback: Failed RTM_NEWADDR: Operation not permitted",
}
# Known Bubblewrap 0.9 and current wording for an EPERM creating the user
# namespace. Keep complete matching; don't emit advice to disable host policy.
BWRAP_USERNS_REFUSAL_SUFFIX = (
    ", likely because the kernel does not allow non-privileged user namespaces. "
    "On e.g. debian this can be enabled with 'sysctl kernel.unprivileged_userns_clone=1'."
)
BWRAP_USERNS_REFUSALS = {
    f"bwrap: No permissions to {wording}{BWRAP_USERNS_REFUSAL_SUFFIX}"
    for wording in ("creating new namespace", "create a new namespace")
}


class Unavailable(Exception):
    pass


class Failed(Exception):
    pass


def require(ok, reason):
    if not ok:
        raise Failed(reason)


def run(args, *, timeout=12):
    return subprocess.run(args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, env=ENV, text=True, timeout=timeout,
                          close_fds=True, check=False)


def check_readiness(p):
    diagnostic = p.stderr.strip()
    if p.returncode == 1 and not p.stdout:
        if diagnostic in BWRAP_USERNS_REFUSALS:
            raise Unavailable("OS denied creating the requested user namespace")
        if diagnostic in BWRAP_UNAVAILABLE:
            raise Unavailable(f"OS denied namespace setup: {diagnostic}")
    require(p.returncode == 0 and p.stdout.strip() == "ready-v1" and not diagnostic,
            f"unexpected bubblewrap readiness (exit {p.returncode}): {diagnostic[:200]}")


def execute(args):
    p = run(args)
    require(p.returncode == 0, f"witness process failed (exit {p.returncode})")
    return json.loads(p.stdout)


def directories(root, mode, token):
    base = root / mode
    paths = [base / "worktree" / "assigned", base / "worktree" / "unassigned",
             base / "material", base / "unmounted"]
    for directory in paths:
        directory.mkdir(parents=True)
        (directory / "marker").write_text(token, encoding="ascii")
    return paths


def verify_files(seen, allowed):
    for name, can_write in zip(LOCATIONS, allowed, strict=True):
        info = seen["files"][name]
        require(info["marker_intact"], f"fixture marker changed: {name}")
        require(info["host_write"] == ("exact" if can_write else "absent"),
                f"host write does not match scope: {name}")


def check_control(row, host_ns):
    require(row["files"] == [[0, 0]] * 4, "unconfined fixture file control failed")
    require(row["socket_open"] == 1 and row["host_loopback_errno"] == 0,
            "unconfined witness could not reach its loopback listener")
    require(row["namespaces"] == host_ns and all(host_ns.values()) and row["own_proc"] == 1,
            "unconfined namespace control failed")
    require(row["canary_env"] == 1, "synthetic environment control failed")


def check_isolated(mode, row, host_ns):
    # Same worktree: only 'assigned' may be written, and only in workspace-write.
    require(mode in MODES, "unrecognized fixture mode")
    expected = [[0, 0 if mode == "workspace-write" else errno.EROFS],
                [0, errno.EROFS], [0, errno.EROFS], [errno.ENOENT, errno.ENOENT]]
    require(row["files"] == expected, f"{mode}: file permissions not observed as declared")
    require(row["socket_open"] == 1 and row["only_loopback"] == 1 and
            row["host_loopback_errno"] in (errno.ECONNREFUSED, errno.ENETUNREACH, errno.EHOSTUNREACH),
            f"{mode}: private loopback/network not confirmed")
    ns = row["namespaces"]
    require(set(ns) == set(NS) and all(ns[k] > 0 and ns[k] != host_ns[k] for k in NS),
            f"{mode}: mount, PID, network and user namespaces must differ from host")
    require(row["own_proc"] == 1 and row["single_pid"] == 1,
            f"{mode}: private procfs not confirmed")
    require(row["no_new_privs"] == row["cap_sets_zero"] == 1 and row["canary_env"] == 0,
            f"{mode}: privileges or environment not cleared")


def evidence(row, host_ns, paths, token):
    """Keep positive and negative observations without emitting host paths or IDs."""
    def matches(path):
        if path.is_symlink() or not path.is_file():
            return False
        with path.open("rb") as stream:
            return stream.read(len(token) + 1) == token.encode("ascii")

    files = {}
    for key, (read, create), path in zip(LOCATIONS, row["files"], paths, strict=True):
        written = path / "written"
        if not os.path.lexists(written):
            witness = "absent"
        elif matches(written):
            witness = "exact"
        else:
            witness = "unexpected"
        files[key] = {"read_errno": read, "create_errno": create, "host_write": witness,
                      "marker_intact": matches(path / "marker")}
    return {"files": files,
            "distinct_namespaces": {key: row["namespaces"][key] > 0 and row["namespaces"][key] != host_ns[key]
                                    for key in NS},
            "socket_open": row["socket_open"], "host_loopback_errno": row["host_loopback_errno"],
            "only_loopback": row["only_loopback"], "own_proc": row["own_proc"],
            "single_pid": row["single_pid"], "no_new_privs": row["no_new_privs"],
            "cap_sets_zero": row["cap_sets_zero"], "synthetic_env_present": row["canary_env"]}


def wrapper(binary, paths, mode):
    cmd = [str(BWRAP), "--unshare-user", "--disable-userns", "--unshare-pid", "--unshare-net",
           "--unshare-ipc", "--unshare-uts", "--die-with-parent", "--new-session",
           "--cap-drop", "ALL", "--clearenv", "--tmpfs", "/",
           "--ro-bind", str(binary), "/probe", "--proc", "/proc",
           "--ro-bind", str(paths[0].parent), "/worktree",
           "--ro-bind", str(paths[2]), "/material"]
    if mode == "workspace-write":
        cmd += ["--bind", str(paths[0]), "/worktree/assigned"]
    return cmd + ["--chdir", "/worktree", "--remount-ro", "/", "--", "/probe"]



LIFECYCLE_SCHEMA = "coevon.linux.owned-fixture-lifecycle/v1"
LIFECYCLE_FILES = ("primary.lease", "helper.lease")
HEARTBEAT_BYTES = 37
LIFECYCLE_SECONDS = 9
LIFECYCLE_QUIET = 0.25
LIFECYCLE_FACTS = (
    "both_leases_live", "stale_start_rejected", "both_heartbeats_advance_after_refusal",
    "owned_wrapper_reaped_after_signal", "both_original_leases_released", "original_files_quiet",
)


def lifecycle_argument(argv):
    if not argv:
        return None
    require(len(argv) == 2 and argv[0] == "--fixture-lifecycle"
            and re.fullmatch(r"[a-f0-9]{32}", argv[1]), "expected --fixture-lifecycle with one exact run nonce")
    return argv[1]


def validate_lifecycle_receipt(receipt, expected_run):
    """Require an independently selected expected run, not a nonce taken from the receipt."""
    require(isinstance(expected_run, str) and re.fullmatch(r"[a-f0-9]{32}", expected_run),
            "invalid expected fixture run")
    require(isinstance(receipt, dict) and set(receipt) == {"schema", "run", "status", "facts"}
            and receipt["schema"] == LIFECYCLE_SCHEMA and receipt["run"] == expected_run
            and receipt["status"] == "verified", "missing, unsuccessful or stale lifecycle receipt")
    facts = receipt["facts"]
    require(isinstance(facts, dict) and set(facts) == set(LIFECYCLE_FACTS)
            and all(value is True for value in facts.values()), "incomplete Linux lifecycle observations")
    return receipt


def request_owned_fixture_stop(binding, seen, request):
    """A verified stop can target only the pidfd owned by the current fixture."""
    if seen != binding:
        return False
    request()
    return True


def lease_held(fd):
    import fcntl
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        return True
    fcntl.flock(fd, fcntl.LOCK_UN)
    return False


def heartbeat(fd, generation):
    data = os.pread(fd, HEARTBEAT_BYTES, 0)
    if (len(data) == HEARTBEAT_BYTES and data[:33] == (generation + ":").encode("ascii")
            and data[33:].isdigit()):
        return int(data[33:]) or None
    return None


# The wrapper reports its own or the initial fixture child's status, not the helper's.
# Only fixed entry/primary status codes get labels. No raw child output or metadata is logged.
LIFECYCLE_EXIT_LABELS = {
    40: "fixture-token", 41: "private-proc", 42: "loopback", 43: "no-new-privileges", 44: "fixture-fork",
    **{50 + i: "primary-" + label for i, label in enumerate(("open", "file", "lease", "heartbeat", "wait", "backstop"))},
}
LIFECYCLE_LIVE_PHASES = ("before_pair", "after_stale_refusal")


def require_live_wrapper(code, phase):
    require(phase in LIFECYCLE_LIVE_PHASES, "invalid lifecycle observation phase")
    if code is not None:
        require(type(code) is int and -255 <= code <= 255, "invalid fixture wrapper exit status")
        label = LIFECYCLE_EXIT_LABELS.get(code, "unclassified")
        raise Failed(f"fixture wrapper exited before requested stop (phase={phase}, rc={code}, witness_code={label})")


def watch_lifecycle(binary, root, run_nonce):
    require(hasattr(os, "pidfd_open") and hasattr(signal, "pidfd_send_signal"),
            "Linux pidfd is needed for owned fixture cancellation")
    start_nonce = secrets.token_hex(16)
    binding = (run_nonce, start_nonce)
    stale = (run_nonce, "0" * 32 if start_nonce != "0" * 32 else "1" * 32)
    paths = directories(root, "lifecycle", start_nonce)
    files = [paths[0] / name for name in LIFECYCLE_FILES]
    with ExitStack() as handles:
        for path in files:
            with path.open("xb") as stream:
                stream.write(bytes(HEARTBEAT_BYTES))
        fds = [handles.enter_context(path.open("rb", buffering=0)).fileno() for path in files]
        inodes = [(info.st_dev, info.st_ino) for info in (os.fstat(fd) for fd in fds)]
        require(len(set(inodes)) == 2 and all(stat.S_ISREG(os.fstat(fd).st_mode) for fd in fds),
                "need two independent regular fixture files")
        cmd = [*wrapper(binary, paths, "workspace-write"), "--lifecycle", start_nonce]
        deadline = time.monotonic() + LIFECYCLE_SECONDS
        process = subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                                   stderr=subprocess.DEVNULL, env=ENV, close_fds=True)
        pidfd = None
        try:
            # Do not reap the direct Popen child before obtaining its identity-bound descriptor.
            # This descriptor is opened after spawn and is never passed into the sandbox.
            pidfd = os.pidfd_open(process.pid)

            def request():
                signal.pidfd_send_signal(pidfd, signal.SIGKILL)

            def remaining():
                left = deadline - time.monotonic()
                require(left > 0, "Linux synthetic lifecycle deadline expired")
                return left

            def await_observation(check):
                while True:
                    remaining()
                    observed = check()
                    if observed:
                        remaining()
                        return observed
                    time.sleep(min(0.02, remaining()))

            def live_counters(phase):
                require_live_wrapper(process.poll(), phase)
                beats = tuple(heartbeat(fd, start_nonce) for fd in fds)
                if all(beat is not None for beat in beats) and all(lease_held(fd) for fd in fds):
                    return beats
                return None

            before = await_observation(lambda: live_counters("before_pair"))
            require(not request_owned_fixture_stop(binding, stale, request), "stale fixture start was stopped")

            def advanced():
                observed = live_counters("after_stale_refusal")
                return observed if observed and all(a > b for a, b in zip(observed, before, strict=True)) else None

            await_observation(advanced)
            require(request_owned_fixture_stop(binding, binding, request), "current fixture stop refused")
            require(process.wait(timeout=remaining()) == -signal.SIGKILL, "owned wrapper was not reaped after stop")
            await_observation(lambda: all(not lease_held(fd) for fd in fds))

            def unchanged_inodes():
                actual = [os.stat(path, follow_symlinks=False) for path in files]
                return all(stat.S_ISREG(info.st_mode) and (info.st_dev, info.st_ino) == inode
                           for info, inode in zip(actual, inodes, strict=True))

            require(unchanged_inodes() and remaining() > LIFECYCLE_QUIET, "no bounded original-file quiet window")
            after = [os.pread(fd, HEARTBEAT_BYTES, 0) for fd in fds]
            time.sleep(LIFECYCLE_QUIET)
            remaining()
            require(unchanged_inodes() and all(not lease_held(fd) for fd in fds)
                    and after == [os.pread(fd, HEARTBEAT_BYTES, 0) for fd in fds],
                    "fixture file or lease changed after the owned wrapper was stopped")
        finally:
            try:
                if process.returncode is None:
                    # Failure cleanup can only touch the same direct child. Absence of a pidfd
                    # here can never turn a failed probe into a verified lifecycle receipt.
                    try:
                        request_owned_fixture_stop(
                            binding, binding,
                            process.kill if pidfd is None else lambda: signal.pidfd_send_signal(pidfd, signal.SIGKILL))
                    except ProcessLookupError:
                        pass
                    process.wait(timeout=2)
            finally:
                if pidfd is not None:
                    os.close(pidfd)
    receipt = {"schema": LIFECYCLE_SCHEMA, "run": run_nonce, "status": "verified",
               "facts": dict.fromkeys(LIFECYCLE_FACTS, True)}
    return validate_lifecycle_receipt(receipt, run_nonce)


def verify_handshake(listener, token):
    listener.settimeout(2)
    with listener.accept()[0] as peer:
        peer.settimeout(2)
        with peer.makefile("rb") as wire:
            require(wire.read(len(token) + 1) == token.encode("ascii"), "incorrect loopback witness")


def measure(report, root, listener, lifecycle_run=None):
    compiler = next((p for p in ("/usr/bin/musl-gcc", "/usr/bin/cc") if os.access(p, os.X_OK)), None)
    if not compiler:
        raise Unavailable("static fixture compiler unavailable")
    binary = root / "probe"
    p = run([compiler, "-static", "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2",
             "-o", binary, SOURCE], timeout=30)
    require(p.returncode == 0, "static witness did not build")
    token = secrets.token_hex(16)
    try:
        listener.bind(("127.0.0.1", 0))
        listener.listen(4)
    except OSError as e:
        if e.errno in (errno.EPERM, errno.EACCES, errno.EAFNOSUPPORT):
            raise Unavailable("host policy denied local listener") from e
        raise
    port = str(listener.getsockname()[1])
    host_ns = {key: os.stat(f"/proc/self/ns/{key}").st_ino for key in NS}
    control = directories(root, "control", token)
    row = execute([binary, token, port, *control])
    report["control_observations"] = evidence(row, host_ns, control, token)
    check_control(row, host_ns)
    verify_files(report["control_observations"], [True] * 4)
    verify_handshake(listener, token)
    report["control_observations"]["loopback_nonce_received"] = True
    report["host_control"] = "passed"

    for mode in MODES:
        paths = directories(root, mode, token)
        cmd = wrapper(binary, paths, mode)
        if mode == MODES[0]:
            # Only this fixed prelude can classify an environment refusal as unsupported.
            check_readiness(run([*cmd, "--ready"]))
        row = execute([*cmd, token, port, "/worktree/assigned", "/worktree/unassigned",
                       "/material", paths[3]])
        seen = evidence(row, host_ns, paths, token)
        report["modes"][mode] = {"status": "observed_not_verified", "observations": seen}
        check_isolated(mode, row, host_ns)
        verify_files(seen, [mode == "workspace-write", False, False, False])
        require(not select.select([listener], [], [], 0)[0], f"{mode}: unexpected host connection")
        # Do not confuse a dead listener with isolation.
        with socket.create_connection(listener.getsockname(), timeout=2) as peer:
            peer.sendall(token.encode("ascii"))
        verify_handshake(listener, token)
        seen["host_listener_still_reachable"] = True
        report["modes"][mode]["status"] = "verified"

    if lifecycle_run is not None:
        report["lifecycle"]["status"] = "failed"
        report["lifecycle"] = watch_lifecycle(binary, root, lifecycle_run)



def main(argv=None):
    report = {"schema": "coevon.linux.confinement-probe/v1", "fixture_only": True,
              "gate": GATE, "model_requests": 0, "machine": platform.machine(),
              "host_control": "not_run", "modes": {mode: {"status": "not_run"} for mode in MODES}}
    try:
        lifecycle_run = lifecycle_argument(sys.argv[1:] if argv is None else argv)
        if lifecycle_run is not None:
            report["lifecycle"] = {"schema": LIFECYCLE_SCHEMA, "run": lifecycle_run, "status": "not_run"}
        if sys.platform != "linux" or os.geteuid() == 0:
            raise Unavailable("requires a non-root Linux user")
        if not os.access(BWRAP, os.X_OK):
            raise Unavailable("system bubblewrap not installed")
        if BWRAP.stat().st_mode & (stat.S_ISUID | stat.S_ISGID):
            raise Unavailable("requires a non-setuid, non-setgid bubblewrap installation")
        help_text = run([BWRAP, "--help"])
        require(help_text.returncode == 0, "cannot inspect installed bubblewrap")
        if "--disable-userns" not in help_text.stdout:
            raise Unavailable("bubblewrap lacks required --disable-userns")
        with tempfile.TemporaryDirectory(prefix="coevon-Linux-") as tmp:
            try:
                listener = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            except OSError as e:
                if e.errno in (errno.EPERM, errno.EACCES, errno.EAFNOSUPPORT):
                    raise Unavailable("host policy denied local socket") from e
                raise
            with listener:
                measure(report, Path(tmp).resolve(), listener, lifecycle_run)
        report["status"], exit_code = "verified", 0
    except Unavailable as e:
        report["status"], report["reason"], exit_code = "unsupported", str(e), 77
    except (Failed, OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as e:
        report["status"], report["reason"], exit_code = "failed", str(e)[:256], 1
    print(json.dumps(report, sort_keys=True))
    return exit_code


if __name__ == "__main__":
    raise SystemExit(main())
