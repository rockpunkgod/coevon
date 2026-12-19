"""Measure Linux *fixture* confinement. No Coevon worker, user's repo, or model is run.

Run as a normal user: python3 -I -B tests/migration/linux_confinement.py
Stdout: one JSON diagnostic. Exit 0 = both profiles observed, 77 = known unsupported
environment, 1 = failed/inconclusive. Never use this receipt to enable production.
No sudo, host-policy edits, or weaker fallback. Requires Bubblewrap >= 0.8 with
--disable-userns and a system C compiler with static libc (e.g. musl-tools).
"""
import errno
import json
import os
from pathlib import Path
import platform
import secrets
import select
import socket
import stat
import subprocess
import sys
import tempfile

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


def verify_handshake(listener, token):
    listener.settimeout(2)
    with listener.accept()[0] as peer:
        peer.settimeout(2)
        with peer.makefile("rb") as wire:
            require(wire.read(len(token) + 1) == token.encode("ascii"), "incorrect loopback witness")


def measure(report, root, listener):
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



def main():
    report = {"schema": "coevon.linux.confinement-probe/v1", "fixture_only": True,
              "gate": GATE, "model_requests": 0, "machine": platform.machine(),
              "host_control": "not_run", "modes": {mode: {"status": "not_run"} for mode in MODES}}
    try:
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
                measure(report, Path(tmp).resolve(), listener)
        report["status"], exit_code = "verified", 0
    except Unavailable as e:
        report["status"], report["reason"], exit_code = "unsupported", str(e), 77
    except (Failed, OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as e:
        report["status"], report["reason"], exit_code = "failed", str(e)[:256], 1
    print(json.dumps(report, sort_keys=True))
    return exit_code


if __name__ == "__main__":
    raise SystemExit(main())
