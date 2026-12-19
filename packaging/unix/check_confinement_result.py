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


def matches_target(report, label, verified):
    schema, key, machine = PLATFORMS[label]
    if report.get("schema") != schema or report.get(key) != machine:
        raise ValueError(f"receipt is not for {label}")
    if label.startswith("macos-"):
        if report.get("platform") != "darwin" or report.get("provider_execution_verified") is not False:
            raise ValueError("not a native fixture-only Darwin report")
        if verified:
            modes = report.get("observations")
            for mode in ("control_before", "read_only", "workspace_write", "control_after"):
                rows = modes.get(mode) if isinstance(modes, dict) else None
                if not isinstance(rows, dict) or not all(
                    isinstance(rows.get(role), dict) and rows[role] for role in ("parent", "child")
                ):
                    raise ValueError(f"missing direct or descendant observations: {mode}")
    elif verified:
        control = report.get("control_observations")
        if report.get("host_control") != "passed" or not isinstance(control, dict) or (
                control.get("loopback_nonce_received") is not True):
            raise ValueError("missing unconfined positive control")
        modes = report.get("modes")
        for mode in ("read-only", "workspace-write"):
            entry = modes.get(mode) if isinstance(modes, dict) else None
            if not isinstance(entry, dict) or entry.get("status") != "verified" or not (
                    isinstance(entry.get("observations"), dict) and entry["observations"]):
                raise ValueError(f"missing verified mode observations: {mode}")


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
