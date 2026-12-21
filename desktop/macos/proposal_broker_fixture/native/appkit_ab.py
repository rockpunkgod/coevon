"""Single-run diagnostic pair on a disposable Intel macOS 15 host; never an acceptance receipt."""
import argparse
import importlib.util
import json
from pathlib import Path
import platform
import sys


HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("coevon_paired_native_fixture", HERE / "check.py")
if SPEC is None or SPEC.loader is None:
    raise ImportError("fixed fixture missing")
native = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = native
SPEC.loader.exec_module(native)

SCHEMA = "coevon.synthetic.mac-intel.background-lifecycle-pair.v1"


def measure(appkit):
    diag = native.Diagnostic(background_appkit=appkit)
    evidence = native.diagnostic_schema
    try:
        flags, hashes = native.run_native(diag)
        if (diag.phase is not native.Phase.CLEANUP or not evidence.strict_dict(flags, evidence.OBSERVATIONS)
                or type(hashes) is not dict or hashes.keys() != {"host", "service"}
                or any(type(d) is not str or not evidence.DIGEST.fullmatch(d) for d in hashes.values())
                or hashes["host"] == hashes["service"]):
            return {"outcome": "invalid-completion"}
        return {"outcome": "full-fixture-completed"}
    except native.checked.Unavailable:
        return {"outcome": "unsupported"}
    except Exception:
        # Only finite program-owned labels; never echo an exception or native streams.
        result = {"outcome": "failed", "phase": diag.phase.value}
        if diag.phase is native.Phase.LAUNCH and diag.launch is not None:
            kind, case = diag.launch
            result["launch"] = {"kind": kind.value, "case": case.value}
            if kind is native.LaunchKind.NONZERO and diag.bridge_receipt is not None:
                result["launch"]["bridge_receipt"] = diag.bridge_receipt.value
        return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--disposable-mac", action="store_true", required=True)
    parser.add_argument("--manual-proposal", action="store_true", required=True)
    parser.parse_args()
    output = {"schema": SCHEMA, "fixture_only": True, "ordinary_acceptance": False,
              "gate": native.fx.GATE, "model_requests": 0}
    if (sys.platform != "darwin" or platform.machine() != "x86_64"
            or not native.diagnostic_schema.OS.fullmatch(platform.mac_ver()[0])):
        print(json.dumps(output | {"status": "unsupported"}, sort_keys=True))
        return 77
    # Same machine and binary toolchain; each arm builds, signs and checks its
    # own fresh service/Host, workspace, nonce, listener, and synthetic inputs.
    # A complete arm joined every PTY helper. The one known failure occurs
    # before the first PTY helper is created. Do not start a second arm in
    # this interpreter after any other failure: a daemon could still be alive.
    first = measure(False)
    expected_before_pty = {"outcome": "failed", "phase": native.Phase.LAUNCH.value, "launch": {
        "kind": native.LaunchKind.NONZERO.value, "case": native.LaunchCase.CANCEL.value,
        "bridge_receipt": native.BridgeObservation.MATCHED.value}}
    eligible = first == {"outcome": "full-fixture-completed"} or first == expected_before_pty
    second = measure(True) if eligible else {"outcome": "not-run-baseline-ineligible"}
    results = {"foundation": first, "background-appkit": second}
    complete = all(r["outcome"] == "full-fixture-completed" for r in results.values())
    print(json.dumps(output | {"arms": results, "status": "diagnostic-completed" if complete else "not-verified"},
                     sort_keys=True))
    return 0 if complete else 1


if __name__ == "__main__":
    raise SystemExit(main())
