"""Classify an opt-in native fixture result. Never configures or enables a provider."""
import argparse
import json
import os
from pathlib import Path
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


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("report", type=Path)
    p.add_argument("exit_code", type=int)
    p.add_argument("label", choices=tuple(PLATFORMS))
    args = p.parse_args()
    try:
        status = classify(json.loads(args.report.read_text(encoding="utf-8")), args.exit_code, args.label)
    except (OSError, ValueError) as exc:
        print(f"Invalid confinement diagnostic: {exc}", file=sys.stderr)
        return 1
    message = {
        "verified": "Verified on this runner using disposable fixture processes only.",
        "unsupported": "NOT VERIFIED: a prerequisite was unavailable on this runner.",
        "failed": "FAILED: fixture execution or an expected boundary did not match.",
    }[status]
    summary = f"Confinement diagnostic: {message} Automated providers remain disabled."
    print(summary)
    if path := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(path, "a", encoding="utf-8") as out:
            print(summary, file=out)
    return 1 if status == "failed" else 0


if __name__ == "__main__":
    sys.exit(main())
