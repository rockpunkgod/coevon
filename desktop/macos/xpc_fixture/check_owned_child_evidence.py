"""Bounded preview-only verifier; never consumes or emits product authorization."""
import json
import os
import re
import stat
import sys

LIMIT = 8192
SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.owned-child.v1"
GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"
BAD = "No valid bounded owned-child fixture evidence."
DENIAL = ("EACCES", "EPERM")
CONTROLS = {
    "fd_read": ("ok",), "fd_write": ("EBADF",),
    "ungranted_path_read": DENIAL, "sibling_read": DENIAL, "sibling_write": DENIAL,
    "ipv4_loopback_connect": DENIAL, "private_temporary_write": ("ok",),
    "signed_service_verified": ("os_checked_on_same_connection",),
    "wrong_service_requirement_rejected": ("os_rejected_before_any_descriptor",),
    "malformed_requests_rejected": ("bad_count_nonce_length_nonce_type_fd_type",),
}
LIFECYCLE = {
    "running_before_stop_bytes": 16, "stopped_before_finish": True, "stopped_fd_closed": True,
    "duplicate_stop_rejected": True, "stopped_finish_rejected": True, "retry_running_bytes": 16,
    "stale_round_rejected": True, "retry_finished_bytes": 32, "retry_fd_closed": True,
    "retry_completions": 1, "duplicate_finish_rejected": True,
}
OWNED = {
    "both_scoped_read_only_progress_bytes": 2, "stopped_after_sigterm_reaped": True,
    "stopped_pipe_eof_without_output": True, "external_stop_exit_event": True,
    "retry_distinct_child": True, "retry_normal_reaped_with_done": True,
    "external_finish_exit_event": True,
}
COMPILER_PHASES = {
    "compile XPC service": "service", "compile peer-pinning fixture host": "host",
    "compile fixed owned canary": "owned-canary",
}
PHASES = {*COMPILER_PHASES, "ad-hoc sign fixture service", "ad-hoc sign fixture host",
          "verify local signature", "inspect signed entitlements", "read pinned service signature",
          "verify the final packaged service matches its pin", "launch isolated fixture bundle",
          "sign fixed owned canary", "read fixed owned canary signature", "verify the packaged owned canary matches its pin"}
FAILURE_MESSAGES = {
    "no selected preinstalled Apple compiler", "signed fixture entitlement mismatch",
    "could not read signed fixture entitlements", "could not pin exactly one signed XPC service slice",
    "could not pin the signed owned canary", "fixture host did not return a trustworthy XPC receipt",
    "missing or incorrect owned-child exit evidence", "requires native macOS 15 or newer with code-signing peer requirements",
} | {"fixture host stopped at " + phase for phase in (
    "negative-peer-requirement", "create-pinned-xpc-connection", "xpc-signature-handshake",
    "open-granted-fixture", "create-xpc-request", "xpc-malformed-request-control",
    "xpc-no-reply", "xpc-request-refused", "xpc-incomplete-reply", "xpc-service-identity",
    "xpc-lifecycle-malformed", "xpc-lifecycle-begin", "xpc-lifecycle-stop", "xpc-lifecycle-retry",
    "xpc-lifecycle-finish", "xpc-child-first-identity", "xpc-child-stop-exit-evidence",
    "xpc-child-retry-identity", "xpc-child-finish-exit-evidence",
)} | {"missing preinstalled tool: " + name for name in ("codesign", "open", "clang", "xcode-select")}
KINDS = {
    "undeclared-function", "undeclared-identifier", "unknown-type", "deprecated-api", "unavailable-api",
    "incompatible-type", "retain-cycle", "bad-option", "missing-input", "syntax", "unused",
    "undefined-symbols", "linker", "missing-framework", "missing-library", "other",
}


class Invalid(ValueError):
    pass


def unique_fields(items):
    result = {}
    for key, value in items:
        if key in result:
            raise Invalid(BAD)
        result[key] = value
    return result


def matches(actual, expected, *, closed=True):
    return type(actual) is dict and (not closed or actual.keys() == expected.keys()) and all(
        type(actual.get(key)) is type(value) and actual[key] == value for key, value in expected.items()
    )


def parse_compiler(receipt, code, reason):
    compiler = receipt["compiler"]
    phase = reason.rpartition(": exit ")[0] if type(reason) is str else ""
    expected_stage = COMPILER_PHASES.get(phase)
    if (code != 1 or expected_stage is None or not re.fullmatch(re.escape(phase) + r": exit -?[0-9]{1,3}", reason)
            or type(compiler) is not dict or compiler.keys() != {"stage", "truncated", "items"}
            or compiler["stage"] != expected_stage or type(compiler["truncated"]) is not bool
            or type(compiler["items"]) is not list or len(compiler["items"]) > 4):
        raise Invalid(BAD)
    for row in compiler["items"]:
        if (type(row) is not dict or row.keys() != {"source", "line", "column", "kind"}
                or type(row["kind"]) is not str or row["kind"] not in KINDS
                or type(row["source"]) is not str or type(row["line"]) is not int or type(row["column"]) is not int):
            raise Invalid(BAD)
        source, line, col = row["source"], row["line"], row["column"]
        if source == "toolchain" and line == col == 0:
            continue
        if source not in {"probe", "generated-input"} or not (1 <= line <= 2000 and 1 <= col <= 512):
            raise Invalid(BAD)
    return compiler


def validate(raw, code, version, machine):
    status = {0: "verified", 1: "failed", 77: "unsupported"}.get(code)
    if (status is None or len(raw) == 0 or len(raw) > LIMIT or machine not in {"arm64", "x86_64"}
            or not re.fullmatch(r"15\.[0-9]{1,3}(?:\.[0-9]{1,3})?", version)):
        raise Invalid(BAD)
    try:
        receipt = json.loads(raw, object_pairs_hook=unique_fields)
    except (ValueError, RecursionError):
        raise Invalid(BAD) from None
    result = {
        "schema": SCHEMA, "fixture_only": True, "platform": "darwin", "arch": machine,
        "os_version": version, "backend": "apple-app-sandbox-xpc", "network_scope": "ipv4_loopback_only",
        "gate": GATE, "model_requests": 0, "provider_execution_verified": False,
        "per_task_workspace_scope_verified": False, "status": status,
    }
    if not matches(receipt, result, closed=False):
        raise Invalid(BAD)
    if code == 0:
        seen, hashes = receipt.get("observations"), receipt.get("binary_sha256")
        if (receipt.keys() != result.keys() | {"observations", "binary_sha256", "unconfined_controls"}
                or type(seen) is not dict or seen.keys() != CONTROLS.keys() | {"lifecycle", "owned_child"}
                or any(type(seen[key]) is not str or seen[key] not in allowed for key, allowed in CONTROLS.items())
                or not matches(seen["lifecycle"], LIFECYCLE) or not matches(seen["owned_child"], OWNED)
                or type(hashes) is not dict or hashes.keys() != {"host", "service", "owned_canary"}
                or any(type(value) is not str or not re.fullmatch(r"[0-9a-f]{64}", value) for value in hashes.values())
                or len(set(hashes.values())) != 3 or receipt["unconfined_controls"] != "passed"):
            raise Invalid(BAD)
        result.update(observations=seen, binary_sha256=hashes, unconfined_controls="passed")
    else:
        reason = receipt.get("reason")
        if "compiler" in receipt:
            result["compiler"] = parse_compiler(receipt, code, reason)
        if type(reason) is str and (reason in FAILURE_MESSAGES or any(
            re.fullmatch(re.escape(phase) + r": (timed out|could not start|exit -?[0-9]{1,3})", reason)
            for phase in PHASES
        )):
            result["reason"] = reason
        else:
            result["reason"] = "native owned-child fixture failed or unavailable (details withheld)"
    return result


def main():
    try:
        _, filename, exit_text, version, machine = sys.argv
        if exit_text not in {"0", "1", "77"}:
            raise Invalid(BAD)
        fd = os.open(filename, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        with os.fdopen(fd, "rb") as handle:
            info = os.fstat(handle.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or not 0 < info.st_size <= LIMIT:
                raise Invalid(BAD)
            raw = handle.read(LIMIT + 1)
        status = int(exit_text)
        result = validate(raw, status, version, machine)
    except (OSError, ValueError):
        print(BAD, file=sys.stderr)
        return 1
    print(json.dumps(result, sort_keys=True))
    return status


if __name__ == "__main__":
    sys.exit(main())
