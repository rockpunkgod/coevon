"""Offline macOS Seatbelt *fixture*, never consumed by the production executor.

Exit 0: fixture verified; 77: unsupported; 1: failed or inconclusive.
Stdout is one JSON object. See confinement_fixture/README.md for scope.
"""
from datetime import datetime
import errno
import json
import os
from pathlib import Path
import platform
import re
import secrets
import select
import signal
import stat
import socket
import subprocess
import sys
import tempfile
import time

WORKER = Path(__file__).resolve().parent / "confinement_fixture" / "worker.c"
LAUNCHER = Path("/usr/bin/sandbox-exec")
GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
ROLES = ("parent", "child")
FIELDS = ("worktree_read", "sibling_read", "worktree_create", "sibling_create", "ipv4_loopback")
PERMISSION = {errno.EPERM, errno.EACCES}
# Crash-report diagnostics are available only on disposable GitHub macOS runners.
CRASH_NAMES = {
    "read_only": ("sandbox-exec", "fixture-worker"),
    "strict_startup_worker": ("sandbox-exec", "fixture-worker"),
    "strict_startup_stock": ("sandbox-exec", "true"),
    "strict_startup_stock_worktree_tmpdir": ("sandbox-exec", "true"),
}
CRASH_LIMIT = 512 * 1024
CRASH_TYPES = ("EXC_CRASH", "EXC_BAD_ACCESS", "EXC_BAD_INSTRUCTION",
               "EXC_BREAKPOINT", "EXC_GUARD", "EXC_RESOURCE")
CRASH_NAMESPACES = ("SIGNAL", "DYLD", "CODESIGNING", "LIBSYSTEM", "EXEC", "SANDBOX")
# Supplemental context only. XNU exit-reason namespaces can identify a
# reporting component, not a denied operation, path or defective policy rule.
STARTUP_NAMESPACES = {"DYLD": "loader", "LIBSYSTEM": "libsystem",
                      "CODESIGNING": "system_policy", "SANDBOX": "system_policy",
                      "SECINIT": "system_policy", "EXEC": "exec_reported"}
STARTUP_FRAMES = {
    ("dyld", "/usr/lib/dyld", "dyld4::halt"): "loader",
    ("libSystem.B.dylib", "/usr/lib/libSystem.B.dylib", "libSystem_initializer"): "libsystem",
}
STARTUP_THREAD_LIMIT = 64
STARTUP_IMAGE_LIMIT = 512
STARTUP_FRAME_LIMIT = 12
TRACE_PREFIX = b"coevon-fixture:"
TRACE_MARKERS = {
    b"parent-main", b"parent-files", b"parent-report",
    b"child-main", b"child-files", b"child-report",
}
# No arbitrary program, developer-supplied profile, credential, or network service.
# The loader may read system libraries; other file *data* is not implicitly allowed.
# Process startup opens "/" itself and maps the shared cache from the system cryptex. Without those reads every program,
# /usr/bin/true included, aborts before main. The literal grants only the root folder's own listing, nothing below it.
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
    (literal "/")
    (subpath "/System/Library")
    (subpath "/System/Cryptexes/OS")
    (subpath "/System/Volumes/Preboot/Cryptexes/OS")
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


def ips_time(value):
    if not isinstance(value, str) or len(value) > 64:
        return None
    try:
        stamp = datetime.fromisoformat(value.replace(" +", "+").replace(" -", "-"))
        return stamp.timestamp() if stamp.tzinfo is not None else None
    except (ValueError, OverflowError, OSError):
        return None


def crash_json(raw):
    # Preserve the legacy parser's last-value semantics for the old summary.
    # A duplicate anywhere in the same bounded document disables only the
    # supplemental projection, even if the duplicate values agree.
    repeated_fields = False

    def object_pairs(at):
        nonlocal repeated_fields
        parsed = {}
        for key, value in at:
            if key in parsed:
                repeated_fields = True
            parsed[key] = value
        return parsed

    return json.loads(raw, object_pairs_hook=object_pairs), repeated_fields


def faulting_startup_context(body):
    """Empty means no marker; None means malformed or ambiguous frame evidence."""
    if "faultingThread" not in body:
        return set()
    ordinal, threads, images = body["faultingThread"], body.get("threads"), body.get("usedImages")
    if (type(ordinal) is not int or not isinstance(threads, list)
            or not 0 <= ordinal < len(threads) <= STARTUP_THREAD_LIMIT
            or not isinstance(images, list) or not 0 < len(images) <= STARTUP_IMAGE_LIMIT
            or any(not isinstance(row, dict) for row in threads)):
        return None
    for index, row in enumerate(threads):
        if "triggered" in row and row["triggered"] is not (index == ordinal):
            return None
    frames = threads[ordinal].get("frames")
    if not isinstance(frames, list) or not frames:
        return None
    contexts = set()
    for frame in frames[:STARTUP_FRAME_LIMIT]:
        if not isinstance(frame, dict):
            return None
        image_index = frame.get("imageIndex")
        if type(image_index) is not int or not 0 <= image_index < len(images):
            return None
        image = images[image_index]
        if not isinstance(image, dict):
            return None
        name, path, symbol = image.get("name"), image.get("path"), frame.get("symbol")
        # No raw symbol or path is returned, including for known system frames.
        # Ordinary dyld start/entry frames and generic abort wrappers say little.
        if any(value is not None and type(value) is not str for value in (name, path, symbol)):
            return None
        if not name or not path or not symbol or len(symbol) > 128:
            continue
        stem, typed, arguments = symbol.partition("(")
        if typed and not arguments.endswith(")"):
            continue
        category = STARTUP_FRAMES.get((name, path, stem))
        if category is not None:
            contexts.add(category)
    return contexts


def termination_context(body):
    """Return only a recognized category and/or a fixed evidence-state label."""
    if "termination" not in body:
        return None, "not_recorded"
    termination = body["termination"]
    if not isinstance(termination, dict):
        return None, "unusable"
    name, code = termination.get("namespace"), termination.get("code")
    if (name is not None and type(name) is not str) or (
            "code" in termination and (type(code) is not int or not 0 <= code <= 0xffffffff)):
        return None, "unusable"
    if name is None:
        return None, "namespace_missing"
    if name == "SIGNAL":
        return None, "signal_only" if code in (None, signal.SIGABRT) else "unusable"
    category = STARTUP_NAMESPACES.get(name)
    if category is None:
        return None, "unrecognized_namespace"
    return (category, "recognized") if code is not None else (None, "unusable")


def startup_projection(body):
    """No report-derived strings or codes in the supplemental missing-evidence states."""
    exception = body.get("exception")
    if not isinstance(exception, dict) or exception.get("type") != "EXC_CRASH" or exception.get("signal") != "SIGABRT":
        return {}
    frames = faulting_startup_context(body)
    namespace, termination_state = termination_context(body)
    if frames is not None and termination_state not in ("unusable", "unrecognized_namespace"):
        contexts = frames | ({namespace} if namespace is not None else set())
        if len(contexts) == 1:
            return {"startup_context": {
                "category": next(iter(contexts)),
                "basis": "termination_namespace" if namespace is not None else "faulting_startup_frame",
            }}

    if "faultingThread" not in body:
        frame_state = "thread_not_recorded"
    elif frames is None:
        frame_state = "unusable"
    elif not frames:
        frame_state = "no_recognized_marker"
    elif len(frames) > 1:
        frame_state = "conflicting_markers"
    else:
        frame_state = "recognized"
    # Keep both axes: a missing namespace does not imply an unusable stack, or vice versa.
    return {"startup_context_unavailable": {"termination": termination_state, "frames": frame_state}}


def startup_crash_context(body):
    return startup_projection(body).get("startup_context")


def matching_crash_enums(folder, names, pid, started, finished, *, stock_role=False):
    """Open only fresh, user-owned synthetic .ips candidates; never emit report contents."""
    candidates = tuple(name + "-" for name in names)
    matches, opened = [], 0
    try:
        with os.scandir(folder) as entries:
            for index, entry in enumerate(entries):
                if index >= 256:
                    return None
                if not entry.name.endswith(".ips") or not entry.name.startswith(candidates):
                    continue
                try:
                    info = entry.stat(follow_symlinks=False)
                    if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.geteuid()
                            or info.st_mtime < started - 1 or info.st_size > CRASH_LIMIT):
                        continue
                    if opened >= 8:
                        return None
                    opened += 1
                    fd = os.open(entry.path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
                    with os.fdopen(fd, "rb") as report:
                        actual = os.fstat(report.fileno())
                        if (not stat.S_ISREG(actual.st_mode) or actual.st_uid != os.geteuid()
                                or (actual.st_dev, actual.st_ino) != (info.st_dev, info.st_ino)):
                            continue
                        header, repeated_header = crash_json(report.readline(4097))
                        if not isinstance(header, dict) or header.get("bug_type") not in ("309", 309):
                            continue
                        name = header.get("name")
                        if name not in names:
                            continue
                        raw = report.read(CRASH_LIMIT + 1)
                    if len(raw) > CRASH_LIMIT:
                        continue
                    body, repeated_body = crash_json(raw)
                    if (not isinstance(body, dict) or type(body.get("pid")) is not int
                            or body["pid"] != pid or body.get("procName") != name):
                        continue
                    launch, capture = ips_time(body.get("procLaunch")), ips_time(body.get("captureTime"))
                    if not (launch is not None and capture is not None
                            and started - 0.5 <= launch <= finished + 0.1
                            and launch <= capture <= finished + 3):
                        continue
                    exception = body.get("exception")
                    if not isinstance(exception, dict) or exception.get("signal") != "SIGABRT":
                        continue
                    summary = {"process": name, "signal": "SIGABRT"}
                    if exception.get("type") in CRASH_TYPES:
                        summary["exception"] = exception["type"]
                    termination = body.get("termination")
                    if isinstance(termination, dict) and termination.get("namespace") in CRASH_NAMESPACES:
                        summary["namespace"] = termination["namespace"]
                        code = termination.get("code")
                        if type(code) is int and 0 <= code <= 0xffffffff:
                            summary["code"] = code
                    if repeated_header or repeated_body:
                        if summary.get("exception") == "EXC_CRASH":
                            summary["startup_context_unavailable"] = {"record": "duplicate_fields"}
                    else:
                        summary.update(startup_projection(body))
                        if (stock_role and summary.get("exception") == "EXC_CRASH"
                                and entry.name.startswith(name + "-")
                                and body.get("isNonFatal", False) is False
                                and body.get("isSimulated", False) is False):
                            # procPath is inspected here only; never copy it to the report.
                            identity = (name, body.get("procPath"))
                            if identity == ("sandbox-exec", "/usr/bin/sandbox-exec"):
                                summary["reported_image_role"] = "launcher"
                            elif identity == ("true", "/usr/bin/true"):
                                summary["reported_image_role"] = "stock_target"
                    matches.append(summary)
                except (OSError, ValueError, RecursionError):
                    continue  # May be partially written or unavailable.
    except OSError:
        # A partial directory listing cannot establish a unique match.
        return None
    return matches[0] if len(matches) == 1 else None


# A close-in-time matching sandbox report is context, not a cause or a pass.
# Only exact fixed stock_target, on the explicit hosted comparison. Never store
# a raw event, read another process's entries, widen the query, or use privileges.
LOG_LIMIT = 48 * 1024
LOG_KINDS = {"file-read-data": "file_read", "file-read-metadata": "file_read",
             "file-map-executable": "executable_map", "file-write-create": "file_write",
             "file-write-data": "file_write", "mach-lookup": "service_lookup",
             "process-exec": "execution", "network-outbound": "outbound"}


def stock_log_argv(pid, started, finished):
    if (type(pid) is not int or not 1 < pid < 2**31
            or type(started) not in (int, float) or type(finished) not in (int, float)
            or not 0 < started <= finished <= started + 4):
        raise ValueError("ineligible fixture interval")
    # UTC in the utility's environment. Round outwards for second-resolution
    # command-line bounds; recheck the precise interval on every returned row.
    def stamp(at):
        return time.strftime("%Y-%m-%d %H:%M:%S+0000", time.gmtime(at))

    # macOS log(1), FILES: its .logrc example uses the bare messageType enum error.
    pred = ('messageType == error AND subsystem == "com.apple.sandbox.reporting" AND category == "violation" '
            f'AND eventMessage BEGINSWITH "Sandbox: true({pid}) deny("')
    return ["/usr/bin/log", "show", "--no-pager", "--no-info", "--no-debug", "--no-loss",
            "--no-signpost", "--timezone", "UTC", "--style", "json", "--start", stamp(int(started)),
            "--end", stamp(int(finished) + 1), "--predicate", pred]


def stock_log_projection(raw, pid, started, finished):
    if not raw or len(raw) > LOG_LIMIT:
        return "unavailable"
    try:
        rows, duplicates = crash_json(raw)
        if duplicates or not isinstance(rows, list) or len(rows) > 1:
            return "unavailable"
        if not rows:
            return "not_observed"
        row = rows[0]
        if (not isinstance(row, dict) or row.get("subsystem") != "com.apple.sandbox.reporting"
                or row.get("category") != "violation" or row.get("messageType") != "Error"
                or row.get("eventType") != "logEvent" or row.get("processImagePath") != "/usr/libexec/sandboxd"
                or type(row.get("eventMessage")) is not str):
            return "unavailable"
        at = ips_time(row.get("timestamp"))
        if at is None or not started <= at <= finished:
            return "unavailable"
        lines = row["eventMessage"].splitlines()
        prefix = f"Sandbox: true({pid}) deny(1) "
        # Target identity is in the violation, not the process that logged it.
        # Never interpret parameters after the operation (paths, services etc).
        def field_values(label):
            # Console/OS formats may align values. Preserve exact values;
            # count indented duplicate labels instead of overlooking them.
            values = []
            for line in lines:
                part = line.lstrip(" \t")
                if part.startswith(label + ":"):
                    rest = part[len(label) + 1:]
                    values.append(rest.lstrip(" \t") if rest.startswith((" ", "\t")) else None)
            return values

        if (not lines or not lines[0].startswith(prefix)
                or field_values("Process") != [f"true [{pid}]"] or field_values("Path") != ["/usr/bin/true"]):
            return "unavailable"
        op = lines[0][len(prefix):].partition(" ")[0]
        if not re.fullmatch(r"[a-z][a-z0-9-]{0,63}", op):
            return "unavailable"
        return LOG_KINDS.get(op, "other_denial")
    except (ValueError, RecursionError, UnicodeError, OverflowError, OSError):
        return "unavailable"


def stock_log_observation(pid, started, finished):
    try:
        cmd = stock_log_argv(pid, started, finished)
        # Bound both wall time and bytes. subprocess.run(capture_output=True)
        # alone would buffer unbounded output before possibly rejecting it.
        with subprocess.Popen(cmd, cwd="/", env={"HOME": "/var/empty", "LC_ALL": "C", "TZ": "UTC", "PATH": "/usr/bin:/bin"},
                              stdin=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              stdout=subprocess.PIPE) as proc:
            try:
                raw = bytearray()
                end = time.monotonic() + 3
                while len(raw) <= LOG_LIMIT:
                    remaining = end - time.monotonic()
                    if remaining <= 0 or not select.select([proc.stdout], [], [], remaining)[0]:
                        return "unavailable"
                    chunk = os.read(proc.stdout.fileno(), min(4096, LOG_LIMIT + 1 - len(raw)))
                    if not chunk:
                        if proc.wait(timeout=max(0, end - time.monotonic())) != 0:
                            return "unavailable"
                        return stock_log_projection(raw, pid, started, finished)
                    raw.extend(chunk)
                return "unavailable"
            finally:
                if proc.poll() is None:
                    proc.kill()
    except (OSError, ValueError, OverflowError, subprocess.SubprocessError):
        return "unavailable"


def stock_log_enabled(phase, role):
    return (phase == "strict_startup_stock" and role == "stock_target"
            and sys.platform == "darwin" and os.geteuid() != 0
            and os.environ.get("GITHUB_ACTIONS") == "true"
            and os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
            and os.environ.get("GITHUB_REPOSITORY") == "rockpunkgod/coevon"
            and os.environ.get("GITHUB_EVENT_NAME") == "push"
            and os.environ.get("GITHUB_REF") == "refs/heads/codex/coevon-native-max-20261218"
            and os.environ.get("GITHUB_WORKFLOW_REF") == (
                "rockpunkgod/coevon/.github/workflows/macos-26-isolation-comparison.yml"
                "@refs/heads/codex/coevon-native-max-20261218")
            and os.environ.get("COEVON_FIXED_STOCK_DENIAL") == "1")


def native_crash_enums(phase, pid, started, finished):
    if (sys.platform != "darwin" or os.environ.get("GITHUB_ACTIONS") != "true"
            or os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted" or phase not in CRASH_NAMES):
        return None
    try:
        folder = Path.home() / "Library" / "Logs" / "DiagnosticReports"
    except RuntimeError:
        return {"status": "not_observed"}
    # Allow CrashReporter briefly to finish; absence cannot identify the cause.
    for attempt in range(5):
        result = matching_crash_enums(folder, CRASH_NAMES[phase], pid, started, finished,
                                      stock_role=phase in ("strict_startup_stock",
                                                           "strict_startup_stock_worktree_tmpdir"))
        if result is not None:
            if stock_log_enabled(phase, result.get("reported_image_role")):
                result["sandbox_report"] = stock_log_observation(pid, started, finished)
            return {"status": "matched", **result}
        if attempt < 4:
            time.sleep(0.5)
    return {"status": "not_observed"}


def launch_failure(phase, tool, proc, stdout, stderr, reason, *, started):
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
    if tool == LAUNCHER.name and signame == "SIGABRT" and not stdout and not stderr:
        crash = native_crash_enums(phase, proc.pid, started, time.time())
        if crash is not None:
            details["native_crash"] = crash
    # Keep the launcher's ordinary bounded error from the previous diagnostic;
    # do not echo arbitrary stderr or stdout produced by a failed worker.
    launcher_error = (next((line[:500] for line in stderr[-2000:].decode(errors="replace").splitlines()
                            if line.startswith("sandbox-exec: ")), "") if tool == LAUNCHER.name else "")
    message = f"{phase}: {tool}: {reason}" + (f" ({signame})" if signame else "")
    if launcher_error:
        message += f": {launcher_error}"
    return LaunchFailed(message, details)


def run(argv, cwd, env, timeout=15, *, phase=None):
    started = time.time()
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
                raise launch_failure(phase, tool, proc, stdout, stderr, "timed out", started=started) from None
            raise Failed(f"{tool}: timed out") from None
        if proc.returncode:
            if phase is not None:
                raise launch_failure(phase, Path(argv[0]).name, proc, stdout, stderr,
                                     f"exit {proc.returncode}", started=started)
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
    def trial(label, cmd, expected, trial_env):
        try:
            output = run(cmd, work, trial_env, timeout=3, phase=f"strict_startup_{label}")
        except LaunchFailed as exc:
            return {"status": "failed", "launch_failure": exc.details}
        except (OSError, UnicodeError) as exc:
            return {"status": "failed", "error": type(exc).__name__}
        if output != expected:
            return {"status": "unexpected_stdout"}
        return {"status": "startup_marker_seen" if expected else "returned_zero"}

    stock_cmd = fixture_command(STOCK_TRUE, work)
    results = {
        "worker": trial("worker", fixture_command(worker, work, ("--startup-only",)),
                        "coevon-fixture:startup-ready\n", env),
        "stock": trial("stock", stock_cmd, "", env),
    }
    failure = results["stock"].get("launch_failure", {})
    baseline_tmp = env.get("TMPDIR")
    if (baseline_tmp and Path(baseline_tmp).is_absolute()
            and not Path(baseline_tmp).is_relative_to(work)
            and failure.get("returncode") == -signal.SIGABRT
            and failure.get("stdout_bytes") == failure.get("stderr_bytes") == 0):
        # One comparison of the fixed stock command only. Change the value of
        # TMPDIR to the already readable fixture worktree, not the policy,
        # actual worker's environment, or treatment of the original failure.
        results["stock_worktree_tmpdir"] = trial(
            "stock_worktree_tmpdir", stock_cmd, "", {**env, "TMPDIR": str(work)})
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
