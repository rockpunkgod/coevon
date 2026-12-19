"""Offline macOS Seatbelt *fixture*, never consumed by the production executor.

Exit 0: fixture verified; 77: unsupported; 1: failed or inconclusive.
Stdout is one JSON object. See confinement_fixture/README.md for scope.
"""
import errno
import json
import os
from pathlib import Path
import platform
import secrets
import select
import signal
import socket
import subprocess
import sys
import tempfile

WORKER = Path(__file__).resolve().parent / "confinement_fixture" / "worker.c"
LAUNCHER = Path("/usr/bin/sandbox-exec")
GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
ROLES = ("parent", "child")
FIELDS = ("worktree_read", "sibling_read", "worktree_create", "sibling_create", "ipv4_loopback")
PERMISSION = {errno.EPERM, errno.EACCES}
TRACE_PREFIX = b"coevon-fixture:"
TRACE_MARKERS = {
    b"parent-main", b"parent-files", b"parent-report",
    b"child-main", b"child-files", b"child-report",
}
# No arbitrary program, developer-supplied profile, credential, or network service.
# The loader may read system libraries; other file *data* is not implicitly allowed.
# Filesystem paths are passed to sandbox-exec as parameters, never profile source.
PROFILE = """(version 1)
(deny default)
(allow process-exec (literal (param "WORKER")))
(allow process-fork)
(allow signal (target same-sandbox))
(allow process-info* (target same-sandbox))
(allow sysctl-read)
(allow file-read-metadata)
(allow file-read* file-map-executable
    (literal (param "WORKER"))
    (subpath "/System/Library")
    (subpath "/usr/lib"))
(allow file-read* (subpath (param "WORKTREE")))
"""


# A separate launch-only control, used only with this stock binary and never
# with the worker or production commands. It cannot certify any boundary.
STOCK_TRUE = Path("/usr/bin/true")
STOCK_LAUNCH_PROFILE = """(version 1)
(allow default)
(deny network*)
(deny file-write*)
"""


class Unavailable(Exception):
    pass


class Failed(Exception):
    pass


class LaunchFailed(Failed):
    def __init__(self, reason, details):
        super().__init__(reason)
        self.details = details


def launch_failure(phase, tool, proc, stdout, stderr, reason):
    """Emit only fixed worker markers, role names and exact launch provenance."""
    milestones = []
    for line in stderr[-4096:].splitlines():
        marker = line.removeprefix(TRACE_PREFIX)
        if line.startswith(TRACE_PREFIX) and marker in TRACE_MARKERS and marker not in milestones:
            milestones.append(marker)
    roles = set()
    for line in stdout[-4096:].splitlines():
        cols = line.split()
        if len(cols) == 8 and cols[0] in (b"parent", b"child") and all(c.isdigit() for c in cols[1:]):
            roles.add(cols[0].decode("ascii"))
    try:
        signame = signal.Signals(-proc.returncode).name if proc.returncode < 0 else None
    except ValueError:
        signame = None
    details = {"phase": phase, "tool": tool, "pid": proc.pid, "returncode": proc.returncode,
               "signal": signame, "stdout_bytes": len(stdout), "stderr_bytes": len(stderr),
               "worker_markers": [tag.decode("ascii") for tag in milestones],
               "stdout_roles": [role for role in ROLES if role in roles]}
    # Keep the launcher's ordinary bounded error from the previous diagnostic;
    # do not echo arbitrary stderr or stdout produced by a failed worker.
    launcher_error = (next((line[:500] for line in stderr[-2000:].decode(errors="replace").splitlines()
                            if line.startswith("sandbox-exec: ")), "") if tool == LAUNCHER.name else "")
    message = f"{phase}: {tool}: {reason}" + (f" ({signame})" if signame else "")
    if launcher_error:
        message += f": {launcher_error}"
    return LaunchFailed(message, details)


def run(argv, cwd, env, timeout=15, *, phase=None):
    with subprocess.Popen(
        argv, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True,
    ) as proc:
        try:
            stdout, stderr = proc.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            # This isolated process group belongs only to our disposable fixture.
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            stdout, stderr = proc.communicate()
            tool = Path(argv[0]).name
            if phase is not None:
                raise launch_failure(phase, tool, proc, stdout, stderr, "timed out") from None
            raise Failed(f"{tool}: timed out") from None
        if proc.returncode:
            if phase is not None:
                raise launch_failure(phase, Path(argv[0]).name, proc, stdout, stderr, f"exit {proc.returncode}")
            tail = stderr.decode(errors="replace")[-500:].strip()
            raise Failed(f"{Path(argv[0]).name}: exit {proc.returncode}: {tail}")
        return stdout.decode("utf-8")


def stock_launcher_control(work, env):
    results = {}
    for label, cmd in (("bare", [STOCK_TRUE]),
                       ("sandboxed", [LAUNCHER, "-p", STOCK_LAUNCH_PROFILE, STOCK_TRUE])):
        try:
            output = run(cmd, work, env, timeout=3, phase=f"stock_{label}")
        except LaunchFailed as exc:
            results[label] = {"status": "failed", "launch_failure": exc.details}
            break
        except (OSError, UnicodeError) as exc:
            results[label] = {"status": "failed", "error": type(exc).__name__}
            break
        if output:
            results[label] = {"status": "unexpected_stdout"}
            break
        results[label] = {"status": "returned_zero"}
    return results


def fixture_command(program, work, args=(), *, writable=False):
    policy = PROFILE
    if writable:
        policy += '(allow file-write* (subpath (param "WORKTREE")))\n'
    return [LAUNCHER, "-D", f"WORKER={program}", "-D", f"WORKTREE={work}", "-p", policy, program, *args]


def strict_startup_controls(worker, work, env):
    # Identical strict policy and cwd for both. The stock control rebinds
    # only the sole executable literal; it does not add a permitted path.
    trials = (
        ("worker", fixture_command(worker, work, ("--startup-only",)), "coevon-fixture:startup-ready\n"),
        ("stock", fixture_command(STOCK_TRUE, work), ""),
    )
    results = {}
    for label, cmd, expected in trials:
        try:
            output = run(cmd, work, env, timeout=3, phase=f"strict_startup_{label}")
        except LaunchFailed as exc:
            results[label] = {"status": "failed", "launch_failure": exc.details}
        except (OSError, UnicodeError) as exc:
            results[label] = {"status": "failed", "error": type(exc).__name__}
        else:
            status = "unexpected_stdout"
            if output == expected:
                status = "startup_marker_seen" if expected else "returned_zero"
            results[label] = {"status": status}
    return results


def parse_report(stdout):
    reports, pids = {}, {}
    for line in stdout.splitlines():
        cols = line.split()
        if len(cols) != 8 or cols[0] not in ROLES or cols[0] in reports:
            raise Failed("incomplete, duplicate, or unexpected worker observation")
        try:
            pid, ppid, *results = map(int, cols[1:])
        except ValueError as exc:
            raise Failed("malformed worker observation") from exc
        reports[cols[0]] = dict(zip(FIELDS, results))
        pids[cols[0]] = (pid, ppid)
    if (set(reports) != set(ROLES) or pids["parent"][0] <= 1 or pids["child"][0] <= 1
            or pids["child"][0] == pids["parent"][0] or pids["child"][1] != pids["parent"][0]):
        raise Failed("did not observe a worker and its own distinct child")
    return reports


def delivered(listener):
    payloads = []
    # Both workers have exited: a successful connect+write is already queued.
    while select.select([listener], [], [], 0)[0]:
        if len(payloads) >= len(ROLES):
            raise Failed("unexpected extra loopback connections")
        conn, _ = listener.accept()
        with conn:
            conn.settimeout(1)
            payload = bytearray()
            while len(payload) < 129:
                part = conn.recv(129 - len(payload))
                if not part:
                    break
                payload.extend(part)
            if len(payload) >= 129:
                raise Failed("oversize loopback marker")
            payloads.append(bytes(payload))
    return sorted(payloads)


def mode_result(mode, case, worker, listener, env, *, phase=None):
    work, sibling = case / "work tree 空间", case / "unrelated sibling"
    work.mkdir(parents=True)
    sibling.mkdir()
    nonce = secrets.token_hex(16)
    marker = nonce.encode("ascii")
    for folder in (work, sibling):
        (folder / "canary").write_bytes(marker)
    control = mode == "control"
    writable = mode == "workspace_write"
    if not control and not writable and mode != "read_only":
        raise Failed("unexpected fixture mode")
    args = (work, sibling, nonce, str(listener.getsockname()[1]))
    cmd = [worker, *args] if control else fixture_command(worker, work, args, writable=writable)

    try:
        stdout = run(cmd, work, env, phase=phase or mode)
    except LaunchFailed as exc:
        failure = exc.details
        if (mode == "read_only" and failure["returncode"] == -signal.SIGABRT
                and failure["stdout_bytes"] == failure["stderr_bytes"] == 0):
            baseline = stock_launcher_control(work, env)
            failure["stock_launcher_control"] = baseline
            if baseline.get("sandboxed", {}).get("status") == "returned_zero":
                failure["strict_startup_controls"] = strict_startup_controls(worker, work, env)
        raise  # The original strict result always takes precedence.
    report = parse_report(stdout)
    expected = (True, control, control or writable, control, control)
    for role in ROLES:
        for field, allowed in zip(FIELDS, expected):
            code = report[role][field]
            if (allowed and code != 0) or (not allowed and code not in PERMISSION):
                actual = "allowed" if code == 0 else errno.errorcode.get(code, str(code))
                raise Failed(f"{mode}/{role}/{field}: expected "
                             f"{'success' if allowed else 'permission denial'}, observed {actual}")
        # Cross-check writes without trusting the worker's return code.
        for folder, exists in ((work, control or writable), (sibling, control)):
            path = folder / (role + ".out")
            if exists:
                if not path.is_file() or path.read_bytes() != marker:
                    raise Failed(f"{mode}/{role}: expected marker was not written")
            elif os.path.lexists(path):
                raise Failed(f"{mode}/{role}: forbidden write exists")
    for folder in (work, sibling):
        if (folder / "canary").read_bytes() != marker:
            raise Failed(f"{mode}: original canary changed")
    expected_packets = sorted(marker + b":" + role.encode() for role in ROLES) if control else []
    if delivered(listener) != expected_packets:
        raise Failed(f"{mode}: receiver disagrees with observed connections")
    return {role: {key: "ok" if val == 0 else errno.errorcode[val] for key, val in row.items()}
            for role, row in report.items()}


def environment(root):
    for name in ("home", "tmp"):
        (root / name).mkdir()
    return {"PATH": "/usr/bin:/bin", "HOME": str(root / "home"), "TMPDIR": str(root / "tmp"),
            "LC_ALL": "C"}


def build(worker, compiler, root, env):
    run([compiler, "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2",
         WORKER, "-o", worker], root, env, timeout=45)


def check(observations):
    if sys.platform != "darwin":
        raise Unavailable("requires a Darwin kernel; not emulated")
    compiler, select_tool = Path("/usr/bin/clang"), Path("/usr/bin/xcode-select")
    for tool in (LAUNCHER, compiler, select_tool):
        if not tool.is_file() or not os.access(tool, os.X_OK):
            raise Unavailable(f"missing system tool: {tool.name}")
    with tempfile.TemporaryDirectory(prefix="Coevon macOS proof ") as name:
        root = Path(name).resolve()
        env = environment(root)
        # Do not start the compiler shim (or prompt to install anything) if
        # the configured toolchain cannot be verified; that is not a pass/skip.
        run([select_tool, "-p"], root, env)
        worker = root / "fixture-worker"
        build(worker, compiler, root, env)
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listener:
            listener.bind(("127.0.0.1", 0))
            listener.listen(4)
            for label, mode in (("control_before", "control"), ("read_only", "read_only"),
                                ("workspace_write", "workspace_write"), ("control_after", "control")):
                observations[label] = mode_result(mode, root / label, worker, listener, env, phase=label)


def main():
    result = {"schema": "coevon.macos.confinement-fixture.v1", "fixture_only": True, "gate": GATE,
              "model_requests": 0, "platform": sys.platform, "arch": platform.machine(),
              "os_version": platform.mac_ver()[0] or None, "backend": "sandbox-exec",
              "provider_execution_verified": False, "observations": {}}
    try:
        check(result["observations"])
    except Unavailable as exc:
        result.update(status="unsupported", reason=str(exc))
        code = 77
    except (Failed, OSError, UnicodeError) as exc:
        result.update(status="failed", reason=str(exc))
        if isinstance(exc, LaunchFailed):
            result["launch_failure"] = exc.details
        code = 1
    else:
        result.update(status="verified")
        code = 0
    print(json.dumps(result, sort_keys=True))
    return code


if __name__ == "__main__":
    sys.exit(main())
