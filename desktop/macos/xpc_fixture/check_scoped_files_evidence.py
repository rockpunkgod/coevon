"""Strict, bounded validation for the distinct two-file Mac preview probe."""
import importlib.util
import json
import os
from pathlib import Path
import re
import stat
import sys

LIMIT = 8192
SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.scoped-files.v1"
LEGACY_SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.owned-child.v1"
BAD = "No valid bounded scoped-file fixture evidence."
EXPECTED = {
    "exact_inode_pairs": 2, "malformed_and_mismatched_descriptors_rejected": True,
    "descriptor_complement_denied": True, "named_live_files_denied": True,
    "outputs_bound_at_each_checkpoint": True,
    "assigned_outputs_same_inode_and_exact_bytes": 2,
    "material_neighbors_and_git_state_unchanged": True,
    "outside_account_access_controls_passed": True,
}
BASE_KEYS = {"schema", "fixture_only", "platform", "arch", "os_version", "backend",
             "network_scope", "gate", "model_requests", "provider_execution_verified",
             "per_task_workspace_scope_verified", "status"}
SCOPE_REASONS = {
    "missing preinstalled tool: git",
    "unexpected synthetic file identity", "synthetic file length changed during observation",
    "synthetic branches do not share the original Git commit",
    "ordinary account did not open the exact synthetic file",
    "synthetic Git worktrees are not independent, clean canaries",
    "outer oracle did not observe exactly the two assigned writes",
    "outer oracle observed unexpected Git metadata changes",
    "missing or incorrect same-inode synthetic file-scope evidence",
} | {"fixture host stopped at xpc-scoped-file-" + item for item in ("open", "controls", "checkpoint")}
_OWNED = None


class Invalid(ValueError):
    pass


def unique_fields(items):
    result = {}
    for key, value in items:
        if key in result:
            raise Invalid(BAD)
        result[key] = value
    return result


def owned_verifier():
    # Python -I omits the script's directory; do not add cwd or anything
    # caller-controlled to sys.path. The preview preflight pins this old blob.
    global _OWNED
    if _OWNED is None:
        try:
            source = Path(__file__).resolve().with_name("check_owned_child_evidence.py")
            spec = importlib.util.spec_from_file_location("coevon_exact_owned_evidence", source)
            if spec is None or spec.loader is None:
                raise Invalid(BAD)
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
        except (ImportError, OSError, SyntaxError, ValueError):
            raise Invalid(BAD) from None
        _OWNED = module
    return _OWNED


def validate(raw, code, version, machine):
    if type(code) is not int or code not in {0, 1, 77} or not 0 < len(raw) <= LIMIT:
        raise Invalid(BAD)
    try:
        received = json.loads(raw, object_pairs_hook=unique_fields)
    except (ValueError, RecursionError):
        raise Invalid(BAD) from None
    if type(received) is not dict or received.get("schema") != SCHEMA:
        raise Invalid(BAD)

    old = owned_verifier()
    # Only adapt the new schema and the independently validated new fields.
    # The existing strict verifier must still see exactly the old success set.
    legacy = received | {"schema": LEGACY_SCHEMA}
    scope = None
    if code == 0:
        seen = received.get("observations")
        scope = seen.get("scoped_files") if type(seen) is dict else None
        if not old.matches(scope, EXPECTED):
            raise Invalid(BAD)
        legacy["observations"] = {key: value for key, value in seen.items() if key != "scoped_files"}
    else:
        expected_failure = BASE_KEYS | {"reason"}
        if code == 1 and "compiler" in received:
            expected_failure |= {"compiler"}
        if received.keys() != expected_failure or type(received["reason"]) is not str:
            raise Invalid(BAD)

    try:
        result = old.validate(json.dumps(legacy, separators=(",", ":")).encode(), code, version, machine)
    except (ValueError, RecursionError):
        raise Invalid(BAD) from None
    result["schema"] = SCHEMA
    if scope is not None:
        result["observations"]["scoped_files"] = dict(scope)
    else:
        reason = received["reason"]
        if reason in SCOPE_REASONS or re.fullmatch(r"local synthetic Git control: (?:timed out|could not start|exit -?[0-9]{1,3})", reason):
            result["reason"] = reason
        elif result.get("reason") == "native owned-child fixture failed or unavailable (details withheld)":
            result["reason"] = "native scoped-file fixture failed or unavailable (details withheld)"
    return result


def main():
    try:
        _, filename, exit_text, version, machine = sys.argv
        if exit_text not in {"0", "1", "77"}:
            raise Invalid(BAD)
        fd = os.open(filename, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        with os.fdopen(fd, "rb") as handle:
            info = os.fstat(handle.fileno())
            if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid()
                    or info.st_nlink != 1 or not 0 < info.st_size <= LIMIT):
                raise Invalid(BAD)
            raw = handle.read(LIMIT + 1)
        if len(raw) != info.st_size:
            raise Invalid(BAD)
        status = int(exit_text)
        kept = validate(raw, status, version, machine)
    except (OSError, ValueError):
        print(BAD, file=sys.stderr)
        return 1
    print(json.dumps(kept, sort_keys=True))
    return status


if __name__ == "__main__":
    sys.exit(main())
