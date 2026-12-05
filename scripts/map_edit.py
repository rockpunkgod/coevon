"""Optional schema-2 fields and optimistic, atomic map edits."""
import hashlib
import json
import os
from datetime import datetime, timezone

LABELS = {"io": "输入输出", "invariants": "不变量", "budget": "性能预算", "red_lines": "红线"}
COMMANDS = ("set-criteria", "bind-tests", "decision", "include-function", "exclude-function")


def required(value, label):
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"{label} 需要非空文字")
    return value.strip()


def strings(values, label):
    if not isinstance(values, list):
        raise ValueError(f"{label} 需要文字列表")
    return list(dict.fromkeys(required(value, label) for value in values))


def criteria(value):
    if not isinstance(value, dict) or value.keys() - LABELS.keys():
        raise ValueError("criteria 仅接受 " + ", ".join(LABELS))
    return {key: required(text, key) for key, text in value.items()}


def decision(entry, known):
    ids = strings(entry.get("ids"), "ids")
    if not ids or set(ids) - known:
        raise ValueError("决策需要有效的步骤编号")
    for key in ("question", "answer", "agent"):
        required(entry.get(key), key)
    strings(entry.get("options", []), "options")


def problems(data, nodes):
    result = []
    for step in nodes.values():
        try:
            criteria(step.get("criteria", {}))
            strings(step.get("tests", []), "tests")
        except ValueError as exc:
            result.append(f"{step['id']} · {exc}")
    try:
        from pathlib import PureWindowsPath
        mapped = {ref for owner in [*nodes.values(), *(data.get("modules") or [])] for ref in owner.get("code", [])}
        for ref in strings(data.get("excluded_functions", []), "excluded_functions"):
            file, _, name = ref.partition(":")
            if not file or not name or PureWindowsPath(file).anchor or ".." in PureWindowsPath(file).parts:
                raise ValueError(f"需要 文件:符号 · {ref}")
            if ref in mapped:
                result.append(f"函数同时属于流程并标记为流程外：{ref}")
    except ValueError as exc:
        result.append(str(exc))
    for entry in data.get("history", []):
        if isinstance(entry, dict) and entry.get("kind") == "decision":
            try:
                decision(entry, nodes.keys() | data.get("retired", {}).keys())
            except ValueError as exc:
                result.append(str(exc))
    return result


def trim(history, keep):
    ordinary = sum(e.get("kind") != "decision" for e in history)
    result = []
    for e in history:
        if e.get("kind") != "decision" and ordinary > keep:
            ordinary -= 1
        else:
            result.append(e)
    return result


def revision(path, content):
    return hashlib.sha256(os.fsencode(os.path.normcase(str(path.resolve()))) + b"\0" + content).hexdigest()


def apply(api, path, data, action, payload):
    nodes = {n["id"]: n for _, n in api.all_nodes(data)}
    if action == "decision":
        entry = {k: payload[k] for k in ("ids", "agent", "question", "answer", "options") if k in payload}
        decision(entry, nodes.keys())
        entry.update(kind="decision", at=datetime.now(timezone.utc).isoformat(),
                     note=f"{entry['question']} → {entry['answer']}")
        if payload.get("question_id"):
            entry["question_id"] = required(payload["question_id"], "question_id")
            for old in data.get("history", []):
                if old.get("question_id") == entry["question_id"]:
                    if all(old.get(k) == entry.get(k) for k in ("ids", "question", "answer", "options", "agent")):
                        return
                    raise ValueError("问题已有其他回答")
        data.setdefault("history", []).append(entry)
        return
    if action != "exclude-function":
        step = nodes.get(payload.get("step"))
        if step is None:
            raise ValueError("找不到步骤")
    if action == "set-criteria":
        step["criteria"] = criteria(payload["criteria"])
    elif action == "bind-tests":
        step["tests"] = strings(payload["tests"], "tests")
    else:
        ref = required(payload.get("code"), "code")
        ctx = api.module_context(path, data)
        anchor = api.module_reference(ctx, ref)
        if anchor["kind"] != "symbol":
            raise ValueError("请选择一个函数")
        ref = api.bindings.projection(anchor, ctx)
        excluded = data.get("excluded_functions", [])
        if action == "exclude-function" and any(ref in n.get("code", []) for n in api.bindings.owners(data)):
            raise ValueError("函数已在地图上")
        if action == "include-function" and ref in step.get("code", []):
            return
        if action == "include-function" and "anchors" in step:
            projections, anchors = api.module_code(path, data, step["id"], [ref])
            used = {a["id"] for a in step["anchors"]}
            i = 1
            while f"a{i}" in used:
                i += 1
            anchors[0]["id"] = f"a{i}"
            step["anchors"].extend(anchors)
            step["code"].extend(projections)
        else:
            issues = []
            api._check_anchor("函数", ref, api.code_root(path, data), api.read, issues)
            if issues:
                raise ValueError("；".join(issues))
            if action == "exclude-function":
                data["excluded_functions"] = list(dict.fromkeys([*excluded, ref]))
                return
            step.setdefault("code", []).append(ref)
        if ref in excluded:
            excluded.remove(ref)


def write(api, path, expected, action, payload, before_save=None):
    with api.module_write_lock(path):
        original = path.read_bytes()
        if revision(path, original) != expected:
            raise ValueError("地图已切换或已变更，请重新打开")
        data = json.loads(original)
        apply(api, path, data, action, payload)
        if path.read_bytes() != original:
            raise ValueError("地图在编辑期间已变更")
        if before_save:
            before_save(data)
        api.save(path, data)
        return revision(path, path.read_bytes())


def register(add, api):
    def run(args):
        path = api.find_map(args.map)
        try:
            print(write(api, path, args.expected, args.command, json.loads(args.data)))
        except (OSError, TypeError, KeyError, ValueError, api.FactError) as exc:
            raise SystemExit(str(exc))
    for command in COMMANDS:
        p = add(command)
        p.add_argument("--expected", required=True, help="打开地图时 export 返回的 revision")
        p.add_argument("--data", required=True, help="JSON 对象")
        p.set_defaults(func=run)
