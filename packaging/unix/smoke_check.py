"""Helpers for packaging/unix/smoke.sh.

    python3 smoke_check.py map OUTPUT.json [--kind draft] [--min-steps 1]
        checks what `coevon map --no-open --json` printed: exactly one JSON object naming an HTML page and a map
    python3 smoke_check.py timed OUTPUT -- COMMAND...
        runs COMMAND with its stdout in OUTPUT and prints the seconds it took
"""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import time

KINDS = ("draft", "overview", "existing")


def fail(message):
    print(f"smoke_check: {message}", file=sys.stderr)
    sys.exit(1)


def check_map(path, kind, min_steps):
    text = Path(path).read_text("utf8")
    try:
        data = json.loads(text)
    except json.JSONDecodeError as error:
        fail(f"coevon map --json printed something other than one JSON object ({error}):\n{text[:1000]}")
    if not isinstance(data, dict):
        fail(f"coevon map --json printed {type(data).__name__}, not an object")
    missing = [k for k in ("html", "map", "kind", "stages", "steps", "files", "seconds") if k not in data]
    if missing:
        fail(f"coevon map --json lacks {missing}: {data}")
    html, saved = Path(data["html"]), Path(data["map"])
    for name, file in (("html", html), ("map", saved)):
        if not file.is_absolute() or not file.is_file():
            fail(f"{name} is not an existing absolute path: {file}")
    if "<html" not in html.read_text("utf8", errors="replace").lower():
        fail(f"{html} is not an HTML page")
    if data["kind"] not in KINDS or (kind and data["kind"] != kind):
        fail(f"kind is {data['kind']!r}, expected {kind or ' or '.join(KINDS)}")
    if not isinstance(data["steps"], int) or data["steps"] < min_steps:
        fail(f"the map has {data['steps']} steps, expected at least {min_steps}")
    if not isinstance(data["seconds"], (int, float)):
        fail(f"seconds is {data['seconds']!r}")
    print(f"{data['kind']} map: {data['stages']} stages, {data['steps']} steps, {data['files']} files, "
          f"{data['seconds']:.2f} s, {html}")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = p.add_subparsers(dest="action", required=True)
    m = sub.add_parser("map")
    m.add_argument("output")
    m.add_argument("--kind", choices=KINDS)
    m.add_argument("--min-steps", type=int, default=0)
    t = sub.add_parser("timed")
    t.add_argument("output")
    t.add_argument("command", nargs=argparse.REMAINDER)
    args = p.parse_args()
    if args.action == "map":
        check_map(args.output, args.kind, args.min_steps)
        return
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        p.error("timed needs a command after --")
    started = time.monotonic()
    with open(args.output, "wb") as out:
        code = subprocess.run(command, stdout=out).returncode
    seconds = time.monotonic() - started
    if code:
        fail(f"{' '.join(command)} exited with {code}")
    print(f"{seconds:.2f}")


if __name__ == "__main__":
    main()
