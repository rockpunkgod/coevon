"""Start Coevon's MCP server exactly as an agent would from `coevon mcp-config` output, and talk to it over stdio.

    python3 packaging/unix/mcp_probe.py --config cursor.json --cwd FIXTURE [--expect-command ~/.local/bin/coevon]

The config is the JSON `coevon mcp-config --print --client cursor` prints. The probe sends initialize,
notifications/initialized and tools/list, checks that a tool named `where` is listed, calls it, and expects an answer
that is not an error. Messages are one JSON object per line in both directions, as crates/archmap-cli/src/mcp.rs reads
and writes them; anything else on the server's stdout fails the probe. Closing stdin must end the server.
"""
import argparse
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import tempfile
import threading
import time


def fail(message, server_errors=None):
    print(f"mcp_probe: {message}", file=sys.stderr)
    if server_errors:
        server_errors.seek(0)
        tail = server_errors.read()[-4000:]
        if tail.strip():
            print("--- server stderr ---\n" + tail, file=sys.stderr)
    sys.exit(1)


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--config", type=Path, required=True, help="output of coevon mcp-config --print --client cursor")
    p.add_argument("--cwd", required=True, help="folder the agent starts the server in")
    p.add_argument("--expect-command", help="the command must be this file (after resolving links)")
    p.add_argument("--startup-timeout", type=float, default=10, help="seconds for initialize and tools/list")
    p.add_argument("--timeout", type=float, default=120, help="seconds for the where call")
    args = p.parse_args()

    server = json.loads(args.config.read_text("utf8"))["mcpServers"]["coevon"]
    command = server["command"]
    if not os.path.isabs(command):
        fail(f"mcp-config printed a command that is not an absolute path: {command}")
    if args.expect_command and os.path.realpath(command) != os.path.realpath(args.expect_command):
        fail(f"mcp-config printed {command}, expected {args.expect_command}")
    # Cursor substitutes ${workspaceFolder}; do the same for a project-scoped entry.
    argv = [command] + [str(a).replace("${workspaceFolder}", args.cwd) for a in server.get("args", [])]
    environment = os.environ.copy()
    environment.update({k: str(v) for k, v in (server.get("env") or {}).items()})

    errors = tempfile.TemporaryFile(mode="w+", encoding="utf-8", errors="replace")
    started = time.monotonic()
    proc = subprocess.Popen(argv, cwd=args.cwd, env=environment, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=errors, text=True, encoding="utf-8", bufsize=1)
    lines = queue.Queue()

    def pump():
        for line in proc.stdout:
            lines.put(line)
        lines.put(None)

    threading.Thread(target=pump, daemon=True).start()

    def send(message):
        try:
            proc.stdin.write(json.dumps(message) + "\n")
            proc.stdin.flush()
        except OSError as error:
            fail(f"could not write to the server: {error}", errors)

    def answer(ident, seconds, what):
        deadline = time.monotonic() + seconds
        while True:
            left = deadline - time.monotonic()
            if left <= 0:
                fail(f"no answer to {what} within {seconds:g} s", errors)
            try:
                line = lines.get(timeout=left)
            except queue.Empty:
                continue
            if line is None:
                fail(f"the server exited (code {proc.wait()}) before answering {what}", errors)
            try:
                message = json.loads(line)
            except json.JSONDecodeError:
                fail(f"the server wrote something that is not a protocol message: {line.rstrip()[:300]}", errors)
            if message.get("id") != ident:
                continue  # notifications and requests from the server
            if "error" in message:
                fail(f"{what} failed: {message['error']}", errors)
            return message.get("result")

    send({"jsonrpc": "2.0", "id": 1, "method": "initialize",
          "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                     "clientInfo": {"name": "coevon-smoke", "version": "1"}}})
    hello = answer(1, args.startup_timeout, "initialize")
    if not isinstance(hello, dict) or "protocolVersion" not in hello:
        fail(f"initialize returned {hello!r}", errors)
    send({"jsonrpc": "2.0", "method": "notifications/initialized"})
    send({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
    listed = answer(2, args.startup_timeout, "tools/list")
    ready = time.monotonic() - started
    tools = {t.get("name"): t for t in (listed or {}).get("tools", [])}
    if "where" not in tools:
        fail(f"tools/list has no 'where' tool: {sorted(tools)}", errors)

    schema = tools["where"].get("inputSchema", {}).get("properties", {})
    if "ids" in schema:
        call = {"ids": ["A1"]}
    elif "query" in schema:
        call = {"query": "main"}
    else:
        call = {}
    asked = time.monotonic()
    send({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "where", "arguments": call}})
    result = answer(3, args.timeout, "the where call")
    took = time.monotonic() - asked
    if not isinstance(result, dict) or result.get("isError"):
        fail(f"where returned an error: {json.dumps(result, ensure_ascii=False)[:1000]}", errors)
    text = "".join(part.get("text", "") for part in result.get("content", []) if isinstance(part, dict))
    if not text.strip():
        fail("where returned no text", errors)

    proc.stdin.close()
    try:
        proc.wait(timeout=20)
    except subprocess.TimeoutExpired:
        proc.kill()
        fail("the server kept running after its input was closed", errors)
    print(f"MCP server ready in {ready:.2f} s with {len(tools)} tools; where answered in {took:.2f} s "
          f"({len(text)} characters)")


if __name__ == "__main__":
    main()
