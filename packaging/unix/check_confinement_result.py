"""Classify an opt-in native fixture result. Never configures or enables a provider."""
import argparse
import json
import os
from pathlib import Path
import re
import sys

GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
EXPECTED = {0: "verified", 77: "unsupported", 1: "failed"}


PLATFORMS = {
    "linux-x86_64": ("coevon.linux.confinement-probe/v1", "machine", "x86_64"),
    "linux-arm64": ("coevon.linux.confinement-probe/v1", "machine", "aarch64"),
    "macos-x86_64": ("coevon.macos.confinement-fixture.v1", "arch", "x86_64"),
    "macos-arm64": ("coevon.macos.confinement-fixture.v1", "arch", "arm64"),
}


def require_observations(actual, wanted, path):
    """Require documented v1 facts; extra diagnostics may be added independently."""
    if isinstance(wanted, dict):
        if not isinstance(actual, dict):
            raise ValueError(f"missing observation object: {path}")
        for key, value in wanted.items():
            require_observations(actual.get(key), value, f"{path}.{key}")
        return
    allowed = wanted if isinstance(wanted, tuple) else (wanted,)
    # JSON integers and booleans are distinct evidence types (True == 1 in Python).
    if not any(type(actual) is type(option) and actual == option for option in allowed):
        raise ValueError(f"missing or invalid observation: {path}")


def mac_observations():
    required = {}
    for phase in ("control_before", "read_only", "workspace_write", "control_after"):
        control = phase.startswith("control_")
        denied = ("EPERM", "EACCES")
        fields = {"worktree_read": "ok", "sibling_read": "ok" if control else denied,
                  "worktree_create": denied if phase == "read_only" else "ok",
                  "sibling_create": "ok" if control else denied,
                  "ipv4_loopback": "ok" if control else denied}
        required[phase] = {role: fields for role in ("parent", "child")}
    return required


def linux_observations(mode):
    # Linux errno values in the v1 x86_64/aarch64 wire data, even on a non-Linux reader.
    enoent, erofs = 2, 30
    host_unreachable = (101, 111, 113)  # ENETUNREACH, ECONNREFUSED, EHOSTUNREACH
    control = mode == "control"
    required = {"distinct_namespaces": dict.fromkeys(("mnt", "pid", "net", "user"), not control),
                "socket_open": 1, "own_proc": 1, "synthetic_env_present": int(control),
                "host_loopback_errno": 0 if control else host_unreachable, "files": {}}
    if control:
        required["loopback_nonce_received"] = True
    else:
        required.update(only_loopback=1, single_pid=1, no_new_privs=1, cap_sets_zero=1,
                        host_listener_still_reachable=True)
    for location in ("assigned", "unassigned", "material", "unmounted"):
        visible = control or location != "unmounted"
        writable = control or (mode == "workspace-write" and location == "assigned")
        required["files"][location] = {
            "marker_intact": True, "host_write": "exact" if writable else "absent",
            "read_errno": 0 if visible else enoent,
            "create_errno": 0 if writable else (erofs if visible else enoent),
        }
    return required


def matches_target(report, label, verified):
    schema, key, machine = PLATFORMS[label]
    if report.get("schema") != schema or report.get(key) != machine:
        raise ValueError(f"receipt is not for {label}")
    if label.startswith("macos-"):
        if report.get("platform") != "darwin" or report.get("provider_execution_verified") is not False:
            raise ValueError("not a native fixture-only Darwin report")
        if verified:
            require_observations(report.get("observations"), mac_observations(), "observations")
    elif verified:
        required = {"host_control": "passed", "control_observations": linux_observations("control"),
                    "modes": {mode: {"status": "verified", "observations": linux_observations(mode)}
                              for mode in ("read-only", "workspace-write")}}
        require_observations(report, required, "probe")


def classify(report, code, label):
    if not isinstance(report, dict) or report.get("fixture_only") is not True:
        raise ValueError("missing fixture-only scope")
    if report.get("gate") != GATE:
        raise ValueError("fixture must leave the product's execution gate closed")
    requests = report.get("model_requests")
    if type(requests) is not int or requests != 0:
        raise ValueError("fixture must not make any model requests")
    if code not in EXPECTED or report.get("status") != EXPECTED[code]:
        raise ValueError(f"probe exit {code} does not match its reported status")
    matches_target(report, label, verified=code == 0)
    if code != 0 and not (isinstance(report.get("reason"), str) and report["reason"].strip()):
        raise ValueError("failed or unsupported probe must explain why")
    return EXPECTED[code]


# These are publication fields, not additional proof requirements.
CRASH_PROJECTION = {
    "status": ("matched", "not_observed"),
    "exception": ("EXC_CRASH", "EXC_BAD_ACCESS", "EXC_BAD_INSTRUCTION", "EXC_BREAKPOINT",
                  "EXC_GUARD", "EXC_RESOURCE"),
    "signal": "SIGABRT",
    "startup_context": {
        "category": ("loader", "libsystem", "system_policy", "exec_reported"),
        "basis": ("termination_namespace", "faulting_startup_frame"),
    },
    "startup_context_unavailable": {
        "record": "duplicate_fields",
        "termination": ("not_recorded", "unusable", "namespace_missing", "signal_only",
                        "unrecognized_namespace", "recognized"),
        "frames": ("thread_not_recorded", "unusable", "no_recognized_marker", "conflicting_markers",
                   "recognized"),
    },
}
LAUNCH_PROJECTION = {
    "phase": ("control_before", "read_only", "workspace_write", "control_after", "stock_bare",
              "stock_sandboxed", "strict_startup_stock", "strict_startup_worker",
              "strict_startup_stock_worktree_tmpdir"),
    "tool": ("sandbox-exec", "fixture-worker", "true"),
    "returncode": (-15, -11, -9, -6, -4, 0, 1, 2, 5, 77, 124, 126, 127),
    "signal": ("SIGTERM", "SIGSEGV", "SIGKILL", "SIGABRT", "SIGILL", "SIGBUS", "SIGTRAP"),
    "stdout_bytes": 0, "stderr_bytes": 0,
    "native_crash": CRASH_PROJECTION,
}

def startup_control(phase, success):
    return {"status": (success, "unexpected_stdout", "failed"),
            "launch_failure": {**LAUNCH_PROJECTION, "phase": phase}}


MAC_LAUNCH_PROJECTION = {
    **LAUNCH_PROJECTION,
    "stock_launcher_control": {
        "bare": startup_control("stock_bare", "returned_zero"),
        "sandboxed": startup_control("stock_sandboxed", "returned_zero"),
    },
    "strict_startup_controls": {
        "worker": startup_control("strict_startup_worker", "startup_marker_seen"),
        "stock": startup_control("strict_startup_stock", "returned_zero"),
        "stock_worktree_tmpdir": startup_control("strict_startup_stock_worktree_tmpdir", "returned_zero"),
    },
}


MAC_FILE_RESULTS = ("ok", "EPERM", "EACCES", "ENOENT", "EIO", "EROFS",
                    "ENETUNREACH", "ECONNREFUSED", "EHOSTUNREACH")
LINUX_ERRNO_RESULTS = (0, 1, 2, 5, 13, 22, 30, 97, 98, 101, 111, 113)
LINUX_FLAGS = (0, 1)
LINUX_BOOLEANS = (True, False)
LINUX_FILE_OBSERVATIONS = {"read_errno": LINUX_ERRNO_RESULTS, "create_errno": LINUX_ERRNO_RESULTS,
                           "host_write": ("exact", "absent", "unexpected"), "marker_intact": LINUX_BOOLEANS}
LINUX_PUBLIC_OBSERVATIONS = {
    "distinct_namespaces": dict.fromkeys(("mnt", "pid", "net", "user"), LINUX_BOOLEANS),
    "files": dict.fromkeys(("assigned", "unassigned", "material", "unmounted"), LINUX_FILE_OBSERVATIONS),
    **dict.fromkeys(("socket_open", "own_proc", "single_pid", "only_loopback", "no_new_privs",
                     "cap_sets_zero", "synthetic_env_present"), LINUX_FLAGS),
    "host_loopback_errno": LINUX_ERRNO_RESULTS,
    **dict.fromkeys(("loopback_nonce_received", "host_listener_still_reachable"), LINUX_BOOLEANS),
}
PUBLICATION_FAILED = 74
LAUNCH_PROGRESS = {"worker_markers": ("parent-main", "parent-files", "parent-report",
                                       "child-main", "child-files", "child-report"),
                   "stdout_roles": ("parent", "child")}


def public_fields(source, allowed, *, unexpected=None):
    """Walk only fixed keys/types and retain an invalid value's absence distinction."""
    if isinstance(allowed, dict):
        if not isinstance(source, dict):
            return unexpected
        result = {}
        for key, spec in allowed.items():
            if key not in source:
                continue
            item = public_fields(source[key], spec, unexpected=unexpected)
            if item is not None:
                result[key] = item
        if allowed is CRASH_PROJECTION and isinstance(context := result.get("startup_context"), dict):
            # EXEC is a namespace-only witness, not a frame classification.
            if context.get("category") == "exec_reported" and context.get("basis") != "termination_namespace":
                del result["startup_context"]
        return result if unexpected is not None else (result or None)
    choices = allowed if isinstance(allowed, tuple) else (allowed,)
    return next((choice for choice in choices if type(source) is type(choice) and source == choice), unexpected)


def publish_stock_image_roles(raw_launch, shown_launch):
    """Only annotate the two exact failed stock controls; never copy a report string."""
    raw = raw_launch.get("strict_startup_controls")
    shown = shown_launch.get("strict_startup_controls")
    if not isinstance(raw, dict) or not isinstance(shown, dict):
        return
    for slot in ("stock", "stock_worktree_tmpdir"):
        item = shown.get(slot, {})
        failure = item.get("launch_failure", {})
        crash = failure.get("native_crash", {})
        if (item.get("status") != "failed" or failure.get("phase") != "strict_startup_" + slot
                or failure.get("tool") != "sandbox-exec" or failure.get("returncode") != -6
                or failure.get("signal") != "SIGABRT" or failure.get("stdout_bytes") != 0
                or failure.get("stderr_bytes") != 0 or crash.get("status") != "matched"
                or crash.get("exception") != "EXC_CRASH" or crash.get("signal") != "SIGABRT"
                or crash.get("startup_context_unavailable", {}).get("record") == "duplicate_fields"):
            continue
        # This exact nesting was already validated by public_fields above.
        private = raw[slot]["launch_failure"]["native_crash"]
        identity = (private.get("process"), private.get("reported_image_role"))
        if identity == ("sandbox-exec", "launcher"):
            crash["reported_image_role"] = "launcher"
        elif identity == ("true", "stock_target"):
            crash["reported_image_role"] = "stock_target"
            # Exact, closed values on the primary stock control only. Never use
            # a supplemental observation to change the fixture result or gate.
            if slot == "stock" and private.get("sandbox_report") in (
                    "not_observed", "unavailable", "file_read", "file_write", "executable_map",
                    "service_lookup", "execution", "outbound", "other_denial"):
                crash["sandbox_report"] = private["sandbox_report"]


def mac_canned_boundary_failure(reason):
    # The Mac worker's boundary failure is sometimes raised before the affected
    # observation is attached. Match only its exact bounded, known vocabulary.
    phases = mac_observations()
    for mode in ("control", "read_only", "workspace_write"):
        sample = phases["control_before" if mode == "control" else mode]
        for role, fields in sample.items():
            for field, expected in fields.items():
                expectation = "success" if expected == "ok" else "permission denial"
                for result in MAC_FILE_RESULTS:
                    if result == expected or (isinstance(expected, tuple) and result in expected):
                        continue
                    observed = "allowed" if result == "ok" else result
                    if reason == f"{mode}/{role}/{field}: expected {expectation}, observed {observed}":
                        return {"mode": mode, "role": role, "field": field, "observed": result,
                                "expected": "allowed" if expected == "ok" else "permission_denied"}
    return None


def public_receipt(report, status, label):
    """Project only a validator result; never use its free-form reason as publication text."""
    if status == "invalid":
        return {"schema": "coevon.invalid-confinement-diagnostic/v1", "target": label, "status": status}

    schema, machine_key, machine = PLATFORMS[label]
    result = {"schema": schema, machine_key: machine, "status": status, "projection": "public-v1",
              "fixture_only": True, "gate": GATE, "model_requests": 0}
    if status != "verified":
        result["reason"] = {"failed": "Fixture execution or a required boundary check failed.",
                            "unsupported": "A fixture prerequisite was unavailable."}[status]

    if label.startswith("macos-"):
        result.update(platform="darwin", provider_execution_verified=False)
        os_version = report.get("os_version")
        if isinstance(os_version, str) and re.fullmatch(r"[0-9]{1,2}\.[0-9]{1,2}(?:\.[0-9]{1,2})?", os_version):
            result["os_version"] = os_version
        result.update(public_fields(report, {"backend": "sandbox-exec", "launch_failure": MAC_LAUNCH_PROJECTION})
                      or {})
        launch = report.get("launch_failure")
        if isinstance(launch, dict) and isinstance(result.get("launch_failure"), dict):
            if status == "failed":
                publish_stock_image_roles(launch, result["launch_failure"])
            for key, known in LAUNCH_PROGRESS.items():
                trace = launch.get(key)
                if isinstance(trace, list) and len(trace) <= len(known):
                    # Preserve ordering from this bounded prefix, never copy unknown text.
                    names = [name for observed in trace for name in known
                             if type(observed) is str and observed == name]
                    result["launch_failure"][key] = list(dict.fromkeys(names))
        domains = {phase: {role: dict.fromkeys(fields, MAC_FILE_RESULTS) for role, fields in roles.items()}
                   for phase, roles in mac_observations().items()}
        result.update(public_fields(report, {"observations": domains}, unexpected="unexpected"))
        if status == "failed" and (failure := mac_canned_boundary_failure(report.get("reason"))):
            result["boundary_failure"] = failure
    else:
        mode_shape = {"status": ("verified", "failed", "not_run", "observed_not_verified"),
                      "observations": LINUX_PUBLIC_OBSERVATIONS}
        modes = dict.fromkeys(("read-only", "workspace-write"), mode_shape)
        result.update(public_fields(report, {"host_control": ("passed", "failed", "not_run"),
                                             "control_observations": LINUX_PUBLIC_OBSERVATIONS,
                                             "modes": modes}, unexpected="unexpected"))
        known_loopback_error = ("OS denied namespace setup: bwrap: loopback: "
                                "Failed RTM_NEWADDR: Operation not permitted")
        if status == "unsupported" and report.get("reason") == known_loopback_error:
            result["prerequisite"] = "linux_namespace_loopback_denied"
    return result

class DiagnosticArgumentParser(argparse.ArgumentParser):
    def error(self, _message):
        # argparse otherwise echoes unexpected values supplied on the command line.
        self.exit(2, "Invalid confinement diagnostic arguments.\n")


def main():
    p = DiagnosticArgumentParser(description=__doc__)
    p.add_argument("report", type=Path)
    p.add_argument("exit_code", type=int)
    p.add_argument("label", choices=tuple(PLATFORMS))
    p.add_argument("--public-json", action="store_true", help="emit an allowlisted CI artifact on stdout")
    args = p.parse_args()
    report = None
    try:
        report = json.loads(args.report.read_text(encoding="utf-8"))
        status = classify(report, args.exit_code, args.label)
    except (OSError, ValueError, RecursionError):
        # Errors can contain private paths or include a value from an invalid probe.
        status = "invalid"
        print("Invalid confinement diagnostic: no verified fixture receipt.", file=sys.stderr)
    message = {
        "verified": "Verified on this runner using disposable fixture processes only.",
        "unsupported": "NOT VERIFIED: a prerequisite was unavailable on this runner.",
        "failed": "FAILED: fixture execution or an expected boundary did not match.",
        "invalid": "NOT VERIFIED: invalid fixture receipt.",
    }[status]
    summary = f"Confinement diagnostic: {message} Automated providers remain disabled."
    publication_failed = False
    if args.public_json:
        try:
            evidence = public_receipt(report, status, args.label)
            # This verifies the publication preserves the exact positive witness,
            # never substitutes its shape for the raw report's original verdict.
            if status != "invalid":
                classify(evidence, args.exit_code, args.label)
            print(json.dumps(evidence, sort_keys=True), flush=True)
        except (OSError, ValueError, TypeError, RecursionError):
            publication_failed = True
            print(f"{summary} Public evidence generation failed; preview package blocked.", file=sys.stderr)
    elif status != "invalid":
        print(summary)
    if (status != "invalid" or publication_failed) and (path := os.environ.get("GITHUB_STEP_SUMMARY")):
        try:
            with open(path, "a", encoding="utf-8") as out:
                print(summary, file=out)
                if publication_failed:
                    print("Public evidence generation failed; preview package blocked.", file=out)
        except (OSError, ValueError):
            # A display-only summary must not change the actual fixture result or the evidence gate.
            print("Confinement diagnostic summary could not be written.", file=sys.stderr)
    if status in ("failed", "invalid"):
        return 1
    return PUBLICATION_FAILED if publication_failed else 0


if __name__ == "__main__":
    sys.exit(main())
