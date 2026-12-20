"""Fail-closed reader of the normalized synthetic receipt, not a workflow."""
from enum import Enum
import json
import os
from pathlib import Path
import re
import stat
import sys


SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.manual-proposal.v1"
ATEXIT_VARIANT = "group3-atexit"
OS = re.compile(r"15\.[0-9]{1,3}(?:\.[0-9]{1,3})?\Z", re.ASCII)
DIGEST = re.compile(r"[0-9a-f]{64}\Z", re.ASCII)
OBSERVATIONS = {
    "native_stop_and_close_before_reply": True, "native_a_b_distinct_receipts": True,
    "wrong_pin_without_fd_and_live_controls": True, "producer_sent_no_output_or_directory_fds": True,
    "b_and_stale_attempts_did_not_arm": True, "cancel_stale_and_changed_original_rejected": True,
    "ack_only_rejected": True, "native_preview_expiry_no_write": True, "explicit_test_pty_apply": 1, "replay_rejected": True,
    "independent_git_and_file_oracle_passed": True,
}


class Phase(str, Enum):
    PREFLIGHT = "native-preflight"
    WORKSPACE = "workspace-seed"
    SETUP = "fixture-setup"
    COMPILE_SERVICE = "service-compile"
    SIGN_SERVICE = "service-signature"
    COMPILE_HOST = "host-compile"
    SIGN_HOST = "host-signature"
    MATERIAL = "freeze-synthetic-material"
    PRE_LAUNCH = "pre-launch-controls"
    LAUNCH = "launch-signed-host"
    POST_LAUNCH = "post-launch-controls"
    WRONG_PIN = "xpc-wrong-pin-control"
    HELLO = "xpc-trusted-hello"
    DESCRIPTOR = "xpc-descriptor-lifecycle"
    FINISH = "xpc-finish-or-end"
    BRIDGE = "private-bridge-receipt"
    BROKER = "manual-broker"
    ORACLE = "independent-git-and-file-oracle"
    CLEANUP = "fixture-cleanup"


class LaunchKind(str, Enum):
    SPAWN = "open-spawn-error"
    NONZERO = "open-nonzero-exit"
    SIGNALED = "open-signaled"
    TIMEOUT = "open-timeout"


class LaunchCase(str, Enum):
    STOP_AND_B = "stop-and-independent-b"
    CANCEL = "cancel"
    STALE_SELECTION = "stale-selection"
    CHANGED_ORIGINAL = "changed-original"
    EXPIRY = "preview-expiry"
    APPLY_AND_REPLAY = "explicit-apply-and-replay"


class MainEntry(str, Enum):
    OBSERVED = "fixture-main-entry-observed"
    UNOBSERVED = "fixture-main-entry-unobserved"


class BridgeObservation(str, Enum):
    MATCHED = "bound-bridge-receipt-observed"
    UNOBSERVED = "bound-bridge-receipt-unobserved"


class Group3AtexitObservation(str, Enum):
    OBSERVED = "bound-group3-atexit-observed"
    UNOBSERVED = "bound-group3-atexit-unobserved"


COMPILE_STAGES = {Phase.COMPILE_SERVICE.value: "service", Phase.COMPILE_HOST.value: "host"}


def unique(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ValueError("duplicate field")
        obj[key] = value
    return obj


def strict_dict(seen, expected):
    return (type(seen) is dict and seen.keys() == expected.keys() and all(
        type(seen[k]) is type(expected[k]) and seen[k] == expected[k] for k in expected
    ))


def identity(arch, os_version):
    return {"schema": SCHEMA, "fixture_only": True, "platform": "darwin", "arch": arch,
            "os_version": os_version, "backend": "apple-app-sandbox-xpc",
            "gate": "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED", "model_requests": 0,
            "provider_execution_verified": False, "per_task_workspace_scope_verified": False,
            "outgoing_fd_confidentiality_verified": False, "consent": "test-pty-not-actual-human"}


def receipt(raw, arch, os_version):
    if arch not in ("arm64", "x86_64") or type(os_version) is not str or not OS.fullmatch(os_version) or \
            type(raw) is not bytes or not 0 < len(raw) <= 4096:
        raise ValueError("receipt context invalid")
    data = json.loads(raw, object_pairs_hook=unique)
    if type(data) is not dict:
        raise ValueError("receipt shape invalid")
    return data


def verify(raw, actual_exit, arch, os_version):
    if type(actual_exit) is not int or actual_exit != 0:
        raise ValueError("receipt or process outcome invalid")
    data = receipt(raw, arch, os_version)
    if "diagnostic_variant" in data:
        raise ValueError("instrumented fixture cannot supply the ordinary positive receipt")
    observed = data.pop("observations", None)
    hashes = data.pop("binary_sha256", None)
    exact = identity(arch, os_version) | {"status": "verified"}
    if (not strict_dict(data, exact) or not strict_dict(observed, OBSERVATIONS)
            or type(hashes) is not dict or set(hashes) != {"host", "service"}
            or any(type(d) is not str or not DIGEST.fullmatch(d) for d in hashes.values())
            or len(set(hashes.values())) != 2):
        raise ValueError("verification evidence invalid")
    return data | {"observations": observed, "binary_sha256": hashes}


def failure(raw, actual_exit, arch, os_version):
    # Failure projection is not verification. A known nonzero process exit,
    # exact private context and one fixed enum are necessary; no other report
    # field (including bounded private Clang metadata) reaches the log.
    if type(actual_exit) is not int or actual_exit != 1:
        raise ValueError("not a native failure")
    data = receipt(raw, arch, os_version)
    instrumented = "diagnostic_variant" in data
    if instrumented and (arch != "x86_64" or data.pop("diagnostic_variant") != ATEXIT_VARIANT):
        raise ValueError("private diagnostic fixture context invalid")
    phase = Phase(data.pop("phase", None))
    result = {"schema": SCHEMA, "status": "not-verified", "failure_phase": phase.value}
    if "launch" in data:
        launch = data.pop("launch")
        keys = {"kind", "case"}
        if phase is not Phase.LAUNCH or type(launch) is not dict \
                or not keys <= launch.keys() <= (keys | {"main_entry", "bridge_receipt", "group3_atexit"}) \
                or any(type(value) is not str for value in launch.values()):
            raise ValueError("private launch context invalid")
        kind, case = LaunchKind(launch["kind"]), LaunchCase(launch["case"])
        result["launch"] = {"kind": kind.value, "case": case.value}
        if "bridge_receipt" in launch:
            if kind is not LaunchKind.NONZERO:
                raise ValueError("private bridge observation context invalid")
            result["launch"]["bridge_receipt"] = BridgeObservation(launch["bridge_receipt"]).value
        if "group3_atexit" in launch:
            if not instrumented or kind is not LaunchKind.NONZERO or case is not LaunchCase.CANCEL \
                    or launch.get("bridge_receipt") != BridgeObservation.MATCHED.value:
                raise ValueError("private Group 3 callback observation context invalid")
            result["launch"]["group3_atexit"] = Group3AtexitObservation(launch["group3_atexit"]).value
        if "main_entry" in launch:
            if kind is not LaunchKind.NONZERO or case is not LaunchCase.STALE_SELECTION:
                raise ValueError("private entry context invalid")
            result["launch"]["main_entry"] = MainEntry(launch["main_entry"]).value
    if "compiler" in data:
        summary = data.pop("compiler")
        if phase.value not in COMPILE_STAGES or type(summary) is not dict \
                or set(summary) != {"stage", "truncated", "items"} \
                or summary["stage"] != COMPILE_STAGES[phase.value] \
                or type(summary["truncated"]) is not bool or type(summary["items"]) is not list \
                or len(summary["items"]) > 4:
            raise ValueError("private compiler context invalid")
    if not strict_dict(data, identity(arch, os_version) | {"status": "failed"}):
        raise ValueError("failure context invalid")
    return result


def main():
    if len(sys.argv) != 5:
        return 2
    try:
        path = Path(sys.argv[1])
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC)
        with os.fdopen(fd, "rb") as file:
            info = os.fstat(file.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_nlink != 1 \
                    or not 0 < info.st_size <= 4096:
                raise ValueError("receipt file invalid")
            raw = file.read(4097)
            after = os.fstat(file.fileno())
            if (info.st_mtime_ns, info.st_ctime_ns, info.st_size) != (after.st_mtime_ns, after.st_ctime_ns, after.st_size) \
                    or len(raw) != info.st_size:
                raise ValueError("receipt file changed")
        code = int(sys.argv[2])
        if code == 0:
            result = verify(raw, code, sys.argv[3], sys.argv[4])
        else:
            result = failure(raw, code, sys.argv[3], sys.argv[4])
    except (OSError, ValueError, RecursionError):
        print(json.dumps({"schema": SCHEMA, "status": "not-verified"}))
        return 1
    print(json.dumps(result, sort_keys=True))
    return 0 if code == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
