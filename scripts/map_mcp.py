"""On-demand MCP over newline-delimited JSON-RPC, with a fixed map, workspace and role."""
import argparse
from contextlib import redirect_stdout
from io import StringIO
import json
import os
import sys
from pathlib import Path
from xml.etree.ElementTree import ParseError

import map_activity as activity
import map_proposal
from map_edit import required, strings
from facts.context import FactError, safe_path

READ = {"where": "查步骤、代码和决策", "impact": "地图影响", "owners": "按文件归属查角色", "criteria": "验收标准与历史决策"}
WRITE = {"claim": "认领步骤", "progress": "报告进度", "question": "挂起问题并继续独立工作",
         "proposal": "提交地图差异的新版本", "test_result": "登记工作区内 JUnit XML",
         "module_evidence": "登记工作区内接口证据文本"}
FIELDS = {"where": ["ids"], "impact": ["ids", "direction?"], "owners": ["ids"], "criteria": ["ids"],
          "claim": ["steps"], "progress": ["steps", "message"], "question": ["steps", "question", "options?"],
          "proposal": ["steps", "proposal", "items"], "test_result": ["file"], "module_evidence": ["module", "file", "format"]}
VERSIONS = ("2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05")


def schema(name):
    props, required_keys = {}, []
    for field in FIELDS[name]:
        key = field.rstrip("?")
        if key == field:
            required_keys.append(key)
        prop = {"type": "string"}
        if key in ("ids", "steps", "options", "items"):
            prop = {"type": "array", "items": {"type": "object" if key == "items" else "string"}}
        if key == "direction":
            prop["enum"] = ["up", "down", "both"]
        props[key] = prop
    return dict(type="object", properties=props, required=required_keys, additionalProperties=False)


def call(api, path, repo, agent, name, args, host_events=False):
    doc = api.load(path)
    spec = schema(name)
    if not isinstance(args, dict) or args.keys() - spec["properties"].keys() or set(spec["required"]) - args.keys():
        raise ValueError("工具参数与 inputSchema 不一致")
    if name in READ:
        ids = strings(args["ids"], "ids")
        if name in ("where", "impact", "owners"):
            _, source = api.fact_scope(path, doc)
            for owner in api.bindings.owners(doc):
                for ref in owner.get("code", []):
                    safe_path(repo / source, api.split_anchor(ref)[0])
        ns = argparse.Namespace(map=str(path), query=ids, ids=ids, up=args.get("direction") == "up",
                                both=args.get("direction") == "both")
        if name in ("impact", "where"):
            with redirect_stdout(StringIO()) as stream:
                (api.cmd_where if name == "where" else api.cmd_impact)(ns)
                return stream.getvalue()
        from map_runtime import query_details
        return query_details(api, path, doc, name, ids)
    if name in ("test_result", "module_evidence"):
        data = activity.evidence_data(path, repo, doc, name, args)
    else:
        data = dict(steps=activity.step_ids(doc, args["steps"]))
        if name == "proposal":
            data.update(proposal=required(args["proposal"], "proposal"), items=args["items"])
            if not isinstance(data["items"], list) or not all(isinstance(i, dict) for i in data["items"]):
                raise ValueError("items 需要差异对象列表")
        else:
            if name == "progress":
                data["message"] = required(args["message"], "message")
            if name == "question":
                data.update(question=required(args["question"], "question"), options=strings(args.get("options", []), "options"))
    if host_events:
        # Codex transports this result on its existing stdout. Only the desktop
        # app appends it. No shared writable directory or secondary service.
        return dict(archmap_event=1, kind=name, data=data)
    row = persist(path, repo, agent, name, data)
    return {"id": row["id"], "recorded": True}


def persist(path, repo, agent, name, data):
    if name not in WRITE:
        raise ValueError("不是 Agent 可报告的事件")
    if name == "proposal":
        return map_proposal.save_version(path, repo, agent, data)
    if name in ("test_result", "module_evidence"):
        return activity.record_evidence(path, repo, name, data, agent, True)
    return activity.append(path, repo, name, data, agent, True)


def serve(api, path, repo, agent, readonly, stdin, stdout, host_events=False):
    allowed = READ if readonly else READ | WRITE
    initialized = False
    for line in stdin:
        msg = None
        try:
            msg = json.loads(line)
            if not isinstance(msg, dict) or msg.get("jsonrpc") != "2.0" or not isinstance(msg.get("method"), str):
                raise ValueError("Invalid Request")
            method = msg["method"]
            if "id" not in msg:
                continue
            params = msg.get("params", {})
            if method == "initialize":
                version = params.get("protocolVersion")
                result = dict(protocolVersion=version if version in VERSIONS else VERSIONS[0],
                              capabilities={"tools": {}}, serverInfo={"name": "archmap", "version": "1"})
                initialized = True
            elif method == "ping":
                result = {}
            elif not initialized:
                raise ValueError("Initialize first")
            elif method == "tools/list":
                result = {"tools": [dict(name=n, description=desc, inputSchema=schema(n)) for n, desc in allowed.items()]}
            elif method == "tools/call":
                name = params.get("name")
                if name not in allowed:
                    raise ValueError("Unknown or unavailable tool")
                try:
                    value = call(api, path, repo, agent, name, params.get("arguments", {}), host_events)
                    text = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False)
                    result = {"content": [{"type": "text", "text": text}]}
                except (OSError, ValueError, FactError, KeyError, TypeError, SystemExit, ParseError) as error:
                    result = {"isError": True, "content": [{"type": "text", "text": str(error)}]}
            else:
                raise LookupError("Method not found")
            reply = {"result": result}
        except (TypeError, ValueError, LookupError, AttributeError) as exc:
            code = (-32700 if isinstance(exc, json.JSONDecodeError) else -32600 if not isinstance(msg, dict)
                    or msg.get("jsonrpc") != "2.0" or not isinstance(msg.get("method"), str)
                    else -32601 if isinstance(exc, LookupError) else -32602)
            reply = {"error": {"code": code, "message": str(exc)}}
        print(json.dumps(dict(jsonrpc="2.0", id=msg.get("id") if isinstance(msg, dict) else None, **reply)),
              file=stdout, flush=True)


def register(add, api):
    def run(args):
        path = api.find_map(args.map)
        repo = api.project_dir(path, api.load(path))
        if args.command == "mcp-config":
            argv = ["-I", "-B", "-X", "utf8", api.tool_path(), "--map", str(path), "--repo", str(repo),
                    "mcp", "--agent", args.agent]
            argv.extend(["--activity-root", str(activity.database(path).parent.parent)])
            if args.read_only:
                argv.append("--read-only")
            print(json.dumps({"mcpServers": {"archmap": {"command": sys.executable, "args": argv}}}, ensure_ascii=False))
        else:
            if args.activity_root:
                os.environ["ARCHMAP_ACTIVITY_ROOT"] = str(Path(args.activity_root).resolve())
            serve(api, path, repo, args.agent, args.read_only, sys.stdin, sys.stdout, args.host_events)
    for name in ("mcp-config", "mcp"):
        p = add(name)
        p.add_argument("--agent", default="external")
        p.add_argument("--read-only", action="store_true")
        if name == "mcp":
            p.add_argument("--activity-root", help="宿主绑定的工作区外事件目录")
            p.add_argument("--host-events", action="store_true", help="由桌面宿主接收 Codex 工具结果并持久化事件")
        p.set_defaults(func=run)
