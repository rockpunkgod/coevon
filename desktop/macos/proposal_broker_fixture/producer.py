"""Fixed fixture-only data producer. It accepts no workspace or command input."""
import fcntl
import hashlib
import json
import os
import stat
import sys


def wire(obj):
    return json.dumps(obj, ensure_ascii=True, sort_keys=True, separators=(",", ":")).encode("ascii")


def produce():
    if (len(sys.argv) != 1 or not stat.S_ISFIFO(os.fstat(0).st_mode)
            or fcntl.fcntl(0, fcntl.F_GETFL) & os.O_ACCMODE != os.O_RDONLY):
        return 1
    packet = sys.stdin.buffer.read(513)
    if not 0 < len(packet) <= 512:
        return 1
    obj = json.loads(packet)
    if (type(obj) is not dict or set(obj) != {"schema", "target", "material"}
            or packet != wire(obj) or obj["schema"] != "coevon.fixture.frozen-input.v1"):
        return 1
    outputs = {"synthetic source: A\n": "reviewed synthetic proposal: A\n",
               "synthetic source: B\n": "reviewed synthetic proposal: B\n"}
    if obj["target"] != "same target in both worktrees\n" or obj["material"] not in outputs:
        return 1
    reply = {"schema": "coevon.fixture.proposal.v1", "file_id": "answer",
             "base_sha256": hashlib.sha256(obj["target"].encode("ascii")).hexdigest(),
             "new_content": outputs[obj["material"]]}
    sys.stdout.buffer.write(wire(reply))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(produce())
    except (OSError, TypeError, ValueError, UnicodeError):
        raise SystemExit(1)
