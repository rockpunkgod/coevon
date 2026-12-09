"""Offline executable for the structured client transport tests."""
import json
import os
from pathlib import Path
import sys
import time

if sys.argv[1] == "account":
    provider, login, *args = sys.argv[2:]
    if provider == "Codex":
        assert args == ["login", "status"]
        sys.exit(0 if login == "yes" else 1)
    if provider == "Claude":
        assert args == ["auth", "status"]
        print(json.dumps({"loggedIn": login == "yes"}))
    else:
        assert args == ["models"]
        print("gemini-4-neon-high  Fixture" if login == "yes" else "login required")
    sys.exit(0)

provider, scenario, expected_dir, access, *args = sys.argv[1:]
cwd = Path.cwd()
assert cwd.samefile(expected_dir)
schema = json.loads((Path(__file__).resolve().parents[3] / "assets/schemas/team-handoff-v1.json").read_text(encoding="utf-8"))
assert schema.pop("$schema") == "https://json-schema.org/draft/2020-12/schema"
session = "thread-1"
resume = scenario in ("resume", "mismatch")
delivery = {"status": "done", "summary": "fixture", "files": [], "next": []}
usage = {"input_tokens": 8, "output_tokens": 3}
model = "claude-sonnet-5-5" if provider == "Claude" else "gemini-4-neon-high"


def arg(key):
    return args[args.index(key) + 1]


def emit(value):
    print(json.dumps(value), flush=True)


if provider == "Codex":
    assert arg("-a") == "never" and 'windows.sandbox="mxc"' in args
    assert "--ephemeral" not in args and "--ignore-user-config" in args
    assert "sandbox_workspace_write.writable_roots=[]" in args
    assert json.loads(Path(arg("--output-schema")).read_text(encoding="utf-8")) == schema
    assert arg("--sandbox") == access and cwd.samefile(arg("--cd"))
    assert arg("--model") == "fixture-model"
    assert "--json" in args and args[-1] == "-"
    assert ("resume" in args) == resume
    if resume:
        assert args.index("--cd") < args.index("resume") < args.index("--json")
        assert args[-2] == session
else:
    assert json.loads(arg("--json-schema")) == schema
    assert arg("--input-format") == arg("--output-format") == "stream-json"
    assert arg("--model") == model and "--disable-slash-commands" in args
    flag = "--resume" if provider == "Claude" else "--conversation"
    assert (flag in args) == resume
    if resume:
        assert arg(flag) == session
    if provider == "Claude":
        assert "--print" in args and "--verbose" in args and "--tools=" in args
        assert "--no-session-persistence" not in args
        assert arg("--max-turns") == "2"
        assert "--strict-mcp-config" in args and arg("--permission-mode") == "dontAsk"
    else:
        assert os.getenv("AGY_CLI_DISABLE_AUTO_UPDATE") == "true"
        permissions = json.loads(arg("--settings"))
        assert permissions["toolPermission"] == "strict"
        assert set(permissions["permissions"]["deny"]) == {
            "read_file(*)", "write_file(*)", "command(*)", "unsandboxed(*)",
            "read_url(*)", "execute_url(*)", "mcp(*)"
        }
        assert sys.stdin.readline().strip() == ""

if scenario == "mismatch":
    session = "someone-else"
if provider == "Codex":
    emit({"type": "thread.started", "thread_id": session})
elif provider == "Claude":
    init_lines = Path(__file__).with_name("claude-init-2.1.308.jsonl").read_text(encoding="utf-8").splitlines()
    init = json.loads(init_lines[1])
    if scenario == "tools":
        init["tools"].append("Bash")
    emit(dict(init, cwd=str(cwd), session_id=session))
else:
    emit({"event":"init","conversation_id":session,"init":{"cwd":str(cwd),"model":model,
          "permission_mode":"strict"}})

if scenario in ("timeout", "cancel"):
    time.sleep(30)
prompt = sys.stdin.read()
if provider != "Codex":
    prompt = json.loads(prompt)["message"]["content"]
assert prompt == "host material"
if provider == "Codex":
    emit({"type":"item.completed","item":{"type":"agent_message","text":json.dumps(delivery)}})
    if scenario != "bad":
        emit({"type":"turn.completed","usage":usage})
elif provider == "Claude":
    transcript = Path(__file__).with_name("claude-handoff.jsonl").read_text(encoding="utf-8")
    for line in transcript.splitlines():
        event = json.loads(line)
        event["session_id"] = session
        if event["type"] == "result":
            if scenario == "bad":
                event.update(subtype="error", is_error=True)
            elif resume:
                del event["structured_output"]
        emit(event)
else:
    emit({"event":"result","result":{"conversation_id":session,"status":"ERROR" if scenario=="bad" else "SUCCESS",
          "response":json.dumps(delivery),"stats":usage}})
