"""Validate proposed map changes as a set; never apply them to the live map."""
import re
from pathlib import Path
from map_edit import required, strings
from map_activity import append


def validate(doc, items):
    import archmap
    if not isinstance(items, list) or not items:
        raise ValueError("提案至少需要一条差异")
    stages = {s["id"] for s in doc["stages"]}
    steps = {n["id"] for _, n in archmap.all_nodes(doc)}
    modules = {m["id"] for m in archmap.modules_of(doc)}
    known = stages | steps | modules
    reserved = known | set(doc.get("retired", {}))
    keys, retired, flow_slots = set(), set(), set()
    for item in items:
        if not isinstance(item, dict):
            raise ValueError("每条差异需要对象")
        key = required(item.get("key"), "key")
        if key != item["key"]:
            raise ValueError("差异编号含有首尾空格")
        if key in keys:
            raise ValueError(f"重复差异编号 {key}")
        keys.add(key)
        op = item.get("op")
        fields = {"add_step": {"id", "stage", "title", "what", "code", "modules"},
                  "add_module": {"id", "name", "kind", "group", "what", "code", "via"},
                  "retire": {"id", "destination"}, "flow": {"group", "from", "to", "label", "remove"}}
        if op not in fields or set(item) - fields[op] - {"op", "key", "depends_on"}:
            raise ValueError(f"差异 {key} 存在未定义的操作或字段")
        if op in ("add_step", "add_module"):
            ident = required(item.get("id"), "id")
            if ident != item["id"]:
                raise ValueError("编号含有首尾空格")
            if ident in reserved:
                raise ValueError(f"{ident} 已使用或已退役")
            if op == "add_step":
                stage = item.get("stage")
                if stage not in stages or not re.fullmatch(re.escape(stage) + r"\d+[a-z]?", ident):
                    raise ValueError(f"无效的段或步骤编号 {ident}")
                required(item.get("title"), "title")
                required(item.get("what"), "what")
                if not item.get("code"):
                    raise ValueError("新步骤需要代码位置")
            else:
                if not archmap.MODULE_ID.fullmatch(ident):
                    raise ValueError("无效模块编号")
                required(item.get("name"), "name")
                modules.add(ident)
            for ref in strings(item.get("code", []), "code"):
                file, _ = archmap.split_anchor(ref)
                if not file or Path(file).is_absolute() or ".." in Path(file).parts:
                    raise ValueError("代码位置应在源码根内")
            reserved.add(ident)
            known.add(ident)
        elif op == "retire":
            ident = item.get("id")
            if ident not in steps or ident in retired:
                raise ValueError(f"步骤不能退役 {ident}")
            retired.add(ident)
        elif op == "flow":
            group = item.get("group")
            if group == "handoff":
                if item.get("from") not in stages or "to" in item or item.get("remove"):
                    raise ValueError("handoff 引用不存在的段")
                required(item.get("label"), "label")
            elif group in ("links", "loops"):
                required(item.get("from"), "from")
                required(item.get("to"), "to")
                if "remove" in item and not isinstance(item["remove"], bool):
                    raise ValueError("remove 需要布尔值")
            else:
                raise ValueError("未知流向种类")
            slot = (group, item["from"], item.get("to"))
            if slot in flow_slots:
                raise ValueError(f"多条差异修改同一流向 {slot}")
            flow_slots.add(slot)
        else:
            raise ValueError(f"未知操作 {op}")
    active = known - retired
    for item in items:
        if set(strings(item.get("depends_on", []), "depends_on")) - keys:
            raise ValueError("引用的差异不存在")
        if item["op"] == "retire" and item.get("destination") not in active:
            raise ValueError("退役去向不存在或已退役")
        refs = strings(item.get("via", []), "via") + [r.partition(":")[0] for r in strings(item.get("modules", []), "modules")]
        if set(refs) - modules:
            raise ValueError("引用的接口模块不存在")
        if item["op"] == "flow":
            ends = {item[k] for k in ("from", "to") if k in item}
            if ends - (known if item.get("remove") else active):
                raise ValueError("流向引用不存在或退役的对象")
            if item.get("remove") and not any(e["from"] == item["from"] and e["to"] == item["to"]
                                              for e in doc.get(item["group"], [])):
                raise ValueError("要删除的流向不存在")
    return items


def save_version(path, repo, agent, args, self_report=True):
    proposal = required(args.get("proposal"), "proposal")
    if not isinstance(args.get("items"), list) or not all(isinstance(i, dict) for i in args["items"]):
        raise ValueError("items 需要差异对象列表")
    def version(rows, row):
        prior = [r for r in rows if r["kind"] == "proposal" and r["data"]["proposal"] == proposal]
        row["data"]["version"] = len(prior) + 1
    return append(path, repo, "proposal", dict(proposal=proposal, items=args["items"], steps=args.get("steps", [])),
                  agent, self_report, version)


def review(path, repo, doc, args):
    action = args["action"]
    if action not in ("approve", "reject"):
        raise ValueError("需要 approve 或 reject")
    def match(rows, row):
        latest = next((r for r in reversed(rows) if r["kind"] in ("proposal", "approve", "reject")
                       and r["data"]["proposal"] == args["proposal"]), None)
        if not latest or latest["kind"] != "proposal" or latest["id"] != args["expected"]:
            raise ValueError("提案版本已变化或已处理")
        items = args.get("items", latest["data"]["items"])
        if action == "approve":
            validate(doc, items)
        row["data"].update(items=items, version=latest["data"]["version"], steps=latest["data"]["steps"])
    import archmap
    with archmap.module_write_lock(path):
        doc = archmap.load(path)
        return append(path, repo, action, dict(proposal=args["proposal"]), "human", check=match)


def verify(path, doc, items):
    import archmap
    steps = {n["id"]: (s["id"], n) for s, n in archmap.all_nodes(doc)}
    mods = archmap._modules_by_id(doc)
    stages = {s["id"]: s for s in doc["stages"]}
    root = archmap.code_root(path, doc)
    results = []
    for i in items:
        op, ident = i["op"], i.get("id")
        issues = []
        if op in ("add_step", "add_module"):
            stage, obj = steps.get(ident, (None, {})) if op == "add_step" else (None, mods.get(ident, {}))
            if not obj or (op == "add_step" and stage != i["stage"]):
                issues.append("对象或所在段不符")
            for field in ("title", "what", "name", "kind", "group"):
                if field in i and obj.get(field) != i[field]:
                    issues.append(f"{field} 与批准内容不同")
            for ref in i.get("code", []):
                if ref not in obj.get("code", []):
                    issues.append(f"缺少代码位置 {ref}")
                archmap._check_anchor(ident, ref, root, archmap.read, issues)
            for field in ("via", "modules"):
                if set(i.get(field, [])) - set(obj.get(field, [])):
                    issues.append(f"缺少批准的 {field} 关系")
        elif op == "retire":
            if ident in steps or doc.get("retired", {}).get(ident) != i["destination"]:
                issues.append("步骤仍在使用或 retired 去向不符")
        elif i["group"] == "handoff":
            if stages.get(i["from"], {}).get("handoff") != i["label"]:
                issues.append("段交接内容不符")
        else:
            edges = [e for e in doc.get(i["group"], []) if e["from"] == i["from"] and e["to"] == i["to"]]
            if (bool(edges) if i.get("remove") else not any(e.get("label", "") == i.get("label", "") for e in edges)):
                issues.append("流向与批准内容不同")
        results.append(dict(key=i["key"], passed=not issues, reason="；".join(issues) or "已核对"))
    return results
