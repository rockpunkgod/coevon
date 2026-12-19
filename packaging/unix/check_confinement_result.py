"""Classify an opt-in native fixture result. Never configures or enables a provider."""
import argparse
import json
import os
from pathlib import Path
import sys

GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
EXPECTED = {0: "verified", 77: "unsupported", 1: "failed"}


def classify(report, code):
    if not isinstance(report, dict) or report.get("fixture_only") is not True:
        raise ValueError("missing fixture-only scope")
    if report.get("gate") != GATE:
        raise ValueError("fixture must leave the product's execution gate closed")
    requests = report.get("model_requests")
    if type(requests) is not int or requests != 0:
        raise ValueError("fixture must not make any model requests")
    if code not in EXPECTED or report.get("status") != EXPECTED[code]:
        raise ValueError(f"probe exit {code} does not match its reported status")
    return EXPECTED[code]


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("report", type=Path)
    p.add_argument("exit_code", type=int)
    args = p.parse_args()
    try:
        status = classify(json.loads(args.report.read_text(encoding="utf-8")), args.exit_code)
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
