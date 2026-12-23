"""Measure one signed synthetic lifecycle arm on one disposable Intel macOS 15 VM.

Each job owns its entire VM. Never invoke or infer the other arm, never retry, and
never convert a diagnostic arm or a pair of such arms into product acceptance.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import platform
import re
import subprocess
import sys


HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("coevon_pinned_lifecycle_pair", HERE / "appkit_ab.py")
if SPEC is None or SPEC.loader is None:
    raise ImportError("fixed lifecycle fixture missing")
pair = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(pair)

SCHEMA = "coevon.synthetic.mac-intel.independent-lifecycle-arm.v1"
ARMS = ("foundation", "background-appkit")
UNKNOWN = "unknown"


def allowed_results():
    # Output only independently constructed finite labels, never a private diagnostic,
    # path or exception. In particular a bound reply is NOT an opener success.
    for value in ("full-fixture-completed", "invalid-completion", "unsupported"):
        yield {"outcome": value}
    for phase in pair.native.Phase:
        yield {"outcome": "failed", "phase": phase.value}
    base = {"outcome": "failed", "phase": pair.native.Phase.LAUNCH.value}
    for kind in pair.native.LaunchKind:
        for case in pair.native.LaunchCase:
            launch = {"kind": kind.value, "case": case.value}
            yield base | {"launch": launch}
            if kind is pair.native.LaunchKind.NONZERO:
                for receipt in pair.native.BridgeObservation:
                    yield base | {"launch": launch | {"bridge_receipt": receipt.value}}


def run_arm(arm):
    if arm not in ARMS:
        return {"outcome": "invalid-measurement"}
    try:
        raw = pair.measure(arm == "background-appkit")
        return next(fixed for fixed in allowed_results() if raw == fixed)
    except Exception:
        return {"outcome": "invalid-measurement"}


def product_version(command, pattern):
    # Only total, fixed Apple tool versions may be logged. A metadata timeout affects
    # comparability, not the arm; subprocess.run may reap only its OWN version command.
    try:
        result = subprocess.run(command, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                stderr=subprocess.DEVNULL, check=False, timeout=4, close_fds=True)
    except (OSError, subprocess.SubprocessError):
        return UNKNOWN
    if result.returncode != 0 or len(result.stdout) > 2048:
        return UNKNOWN
    match = re.fullmatch(pattern, result.stdout.rstrip(b"\n"), flags=re.ASCII)
    return match.group(1).decode("ascii") if match else UNKNOWN


def cohort(image):
    # Measurements happen BEFORE metadata queries so starting a tool cannot prime the
    # lifecycle under test. Unknown/different cohort fields prohibit an A/B comparison.
    version = platform.mac_ver()[0]
    return {
        "runner_image_version": image if re.fullmatch(r"[0-9]{8}\.[0-9]{1,8}\.[0-9]{1,8}", image) else UNKNOWN,
        "python": ".".join(str(n) for n in sys.version_info[:3]),
        "arch": "x86_64",
        "macos": version if pair.native.diagnostic_schema.OS.fullmatch(version) else UNKNOWN,
        "sdk_build": product_version(("/usr/bin/xcrun", "--sdk", "macosx", "--show-sdk-build-version"),
                                     rb"([0-9A-Za-z.]{2,24})"),
        "os_build": product_version(("/usr/bin/sw_vers", "-buildVersion"), rb"([0-9]{2}[A-Z][0-9]{1,6}[a-zA-Z]{0,2})"),
        "xcode_build": product_version(("/usr/bin/xcodebuild", "-version"),
                                       rb"Xcode [0-9.]{1,16}\nBuild version ([0-9A-Za-z]{2,20})"),
        "clang_build": product_version(("/usr/bin/clang", "--version"),
                                       rb"Apple clang version [0-9.]{1,24} \((clang-[0-9.]{1,40})\)(?:\n[^\n]*){0,12}"),
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--disposable-mac", action="store_true", required=True)
    parser.add_argument("--manual-proposal", action="store_true", required=True)
    parser.add_argument("--arm", required=True, choices=ARMS)
    parser.add_argument("--image-version", default="")
    args = parser.parse_args(argv)
    output = {"schema": SCHEMA, "fixture_only": True, "ordinary_acceptance": False,
              "gate": pair.native.fx.GATE, "model_requests": 0, "arm": args.arm}
    if (sys.platform != "darwin" or platform.machine() != "x86_64"
            or not pair.native.diagnostic_schema.OS.fullmatch(platform.mac_ver()[0])):
        print(json.dumps(output | {"status": "unsupported"}, sort_keys=True))
        return 77
    # No shared receipt, artifact, build directory, PTY, or LaunchServices domain
    # with the sibling job. No process discovery/signals or changed opener deadlines.
    result = run_arm(args.arm)
    ok = result == {"outcome": "full-fixture-completed"}
    print(json.dumps(output | {"result": result, "cohort": cohort(args.image_version),
                               "status": "arm-diagnostic-completed" if ok else "not-verified"}, sort_keys=True))
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
