"""Dispatch previews and post-run differences, shared by CLI and desktop."""
import json
import re
from collections import Counter
from pathlib import Path
from archcode import CODE_SUFFIXES, spans
from facts.context import RepoContext, git, FactError
from facts.normalize import definitions
import map_activity as activity


def symbols(file, raw):
    try:
        found, complete = definitions(file, raw)
        if complete:
            return [(f["range"]["start_line"], f["range"]["end_line"], f["qualified_name"])
                    for f in found if f["kind"] not in ("class", "struct", "namespace")]
    except (ImportError, SyntaxError, ValueError, RuntimeError):
        pass
    text = raw.decode("utf-8", "replace")
    blocks = spans(text, Path(file).suffix.lower())
    lines = text.splitlines()
    declarations = r"\b(class|namespace|enum|interface|struct|record|trait|mod|impl|type)\s+"
    return [(lo, hi, ".".join([p for start, end, p in blocks if start < lo <= end] + [name]))
            for lo, hi, name in blocks
            if not re.search(declarations + re.escape(name) + r"\b", lines[lo-1])]


def difference(api, path, data, base):
    repo, root = api.fact_scope(path, data)
    rows = api.anchor_rows(path, data)
    hit, _, changes = api.touched(path, data, base, rows)
    mapped = {ref.replace("::", ".") for obj in api.bindings.owners(data) for ref in obj.get("code", [])}
    mapped.update(ref.replace("::", ".") for ref in data.get("excluded_functions", []))
    fresh = []
    from worktask import nul, task_for, attempt_id
    renamed = {}
    pairs = iter(nul(git(repo, "diff", "-M", "--name-status", "-z", base or "HEAD", "--").stdout))
    for flag in pairs:
        file = next(pairs)
        if flag.startswith(("R", "C")):
            renamed[next(pairs)] = file
    for file, lines in changes.items():
        src = (repo / file).resolve()
        if not src.is_file() or not src.is_relative_to(repo / root) or src.suffix.lower() not in CODE_SUFFIXES:
            continue
        relative = src.relative_to(repo / root).as_posix()
        before = git(repo, "show", f"{base or 'HEAD'}:{renamed.get(file, file)}", check=False)
        old = Counter(name for _, _, name in symbols(file, before.stdout)) if before.returncode == 0 else Counter()
        current = symbols(file, src.read_bytes())
        new = Counter(name for _, _, name in current) - old
        for start, end, name in current:
            ref = f"{relative}:{name}"
            if new[name] and ref not in mapped and f"{relative}:{name.split('.')[-1]}" not in mapped:
                if lines is None or any(start <= n <= end for n in lines):
                    fresh.append(ref)
    task = task_for(path, repo)
    stages = []
    if task:
        attempt = attempt_id(task)
        stages = [r["data"] for r in activity.events(path, kinds=("stage",)) if r["data"].get("attempt", "") == attempt]
    return dict(anchors=[r for r in rows if r["status"] != "verified"], touched=list(hit),
                files=sorted(changes), new_functions=sorted(set(fresh)),
                out_of_scope=sorted({f for s in stages for f in s.get("out_of_scope", [])}))


def preview(api, path, data, ids, approvals=()):
    from worktask import conflicts, approved_items
    if approvals:
        from copy import deepcopy
        data = deepcopy(data)
        stages = {s["id"]: s for s in data["stages"]}
        for item in approved_items(path, data, approvals):
            op = item["op"]
            fields = {k:v for k,v in item.items() if k not in ("op", "key", "stage", "depends_on")}
            if op == "add_step":
                stages[item["stage"]]["nodes"].append(fields)
            elif op == "add_module":
                data.setdefault("modules", []).append(fields)
            elif op == "flow" and item["group"] == "handoff":
                stages[item["from"]]["handoff"] = item["label"]
            elif op == "flow":
                edges = data.setdefault(item["group"], [])
                edges[:] = [e for e in edges if (e["from"], e["to"]) != (item["from"], item["to"])]
                if not item.get("remove"):
                    edges.append({k:item[k] for k in ("from", "to", "label") if k in item})
    repo, root = api.fact_scope(path, data)
    objs = {o["id"]: o for o in api.bindings.owners(data)}
    if set(ids) - objs.keys():
        raise ValueError("预演包含未知编号")
    links = api.module_links(path, data)
    graph = api.TraceGraph(api.graph_edges(data, links))
    directions = {d: sorted({target for start in ids for target in graph.trace(start, d)} - set(ids))
                  for d in ("up", "down")}
    related = set(ids + directions["up"] + directions["down"])
    files = sorted({(Path(root) / api.split_anchor(ref)[0]).as_posix()
                    for i in related for ref in objs[i].get("code", [])})
    who = api.owners(path, data)
    facts = []
    provider = api.CBM()
    try:
        result = provider.refresh(RepoContext.open(repo, root))
        if not provider.snapshot:
            facts.append(result)
        else:
            # All seeds use the same snapshot and the same bounded graph operation
            # as facts impact. Verify the snapshot once around this batch.
            for i in ids:
                for ref in objs[i].get("code", []):
                    file, symbol = api.split_anchor(ref)
                    file = (Path(root) / file).as_posix()
                    queries = [dict(file=file, symbol=symbol)] if symbol else [
                        s for s in provider.by_file.get(file, []) if s.get("kind") in ("function", "method", "Function", "Method")]
                    if not queries:
                        facts.append(dict(owner=i, file=file, status="partial", reason="此文件没有可核验的函数定义"))
                    for query in queries:
                        name = query.get("symbol") or query.get("qualified_name")
                        try:
                            graph = provider.graph(query, "both", 3, 200)
                            facts.append(dict(owner=i, file=file, symbol=name, status="ok", data=graph))
                        except FactError as exc:
                            facts.append(dict(owner=i, file=file, symbol=name, status="partial", reason=str(exc),
                                              error=dict(code=exc.code, message=str(exc))))
            provider.ensure_fresh()
            facts.append(dict(status="partial", reason="静态调用图覆盖有限，运行时分派和外部定义可能缺失"))
    except (OSError, FactError, ValueError) as exc:
        facts = [dict(status="partial", reason=str(exc))]
    finally:
        provider.close()
    map_files = files
    fact_files = sorted({s["file"] for result in facts if result.get("data")
                         for s in result["data"].get("symbols", []) if s.get("file")})
    files = sorted(set(map_files) | set(fact_files))
    team = api.team_of(data, repo)
    file_owners = {file: api.owner_of(team, file)["id"] for file in files}
    return dict(selected=ids, **directions, files=files, map_files=map_files, fact_files=fact_files,
                file_owners=file_owners, roles=sorted(set(file_owners.values()) | {r for i in related for r in who[i]}),
                owners={i: who[i] for i in sorted(related)},
                modules=sorted(related & api._modules_by_id(data).keys()), facts=facts,
                conflicts=conflicts(path, ids, files))


def query_details(api, path, doc, name, ids):
    if name == "owners":
        return {i: roles for i, roles in api.owners(path, doc).items() if i in ids}
    decisions = [e for e in doc.get("history", []) if e.get("kind") == "decision"]
    # Direct membership is cheaper than indexing decision lists for a few requested IDs.
    if (type(ids) is not list or len(ids) < 5 or any(type(node_id) is not str for node_id in ids)
            or any(type(event.get("ids")) is not list for event in decisions)):
        # Legacy maps can use strings or objects for membership, or fail on malformed IDs.
        return {n["id"]: dict(criteria=n.get("criteria", {}), decisions=[e for e in decisions if n["id"] in e["ids"]])
                for _, n in api.all_nodes(doc) if n["id"] in ids}

    requested = set(ids)
    result = {}
    for _, node in api.all_nodes(doc):
        node_id = node["id"]
        if type(node_id) is str and node_id in requested:
            result[node_id] = dict(criteria=node.get("criteria", {}), decisions=[])
    if result:
        for event in decisions:
            # Each event contributes once per ID, including when its ID list repeats it.
            matched = {node_id for node_id in event["ids"] if type(node_id) is str and node_id in result}
            for node_id in matched:
                result[node_id]["decisions"].append(event)
    return result


def register(add, api):
    def run(args):
        import map_proposal
        from worktask import board
        path = api.find_map(args.map)
        doc = api.load(path)
        repo = api.project_dir(path, doc)
        try:
            if args.command == "preview":
                result = preview(api, path, doc, args.ids, args.approval)
            elif args.command == "map-diff":
                result = difference(api, path, doc, args.since)
            elif args.command == "overlay":
                result = activity.overlay(path, doc)
                result["tasks"] = board(path, include_overlay=True)
            elif args.command == "answer":
                result = activity.answer(api, path, repo, args.question, args.answer, args.expected)
            elif args.command == "review-proposal":
                result = map_proposal.review(path, repo, doc, json.loads(args.data))
            elif args.command in ("owners", "criteria"):
                result = query_details(api, path, doc, args.command, args.ids)
            else:
                result = activity.evidence(path, repo, doc, "test_result" if args.command == "import-junit"
                                           else "module_evidence", vars(args), args.source, False)
            print(json.dumps(result, ensure_ascii=False))
        except (OSError, ValueError, KeyError, FactError) as exc:
            raise SystemExit(str(exc))
    for cmd in ("preview", "map-diff", "overlay", "answer", "review-proposal", "import-junit", "attach-evidence", "owners", "criteria"):
        p = add(cmd)
        if cmd in ("preview", "owners", "criteria"):
            p.add_argument("ids", nargs="*" if cmd == "preview" else "+")
        if cmd == "preview":
            p.add_argument("--approval", action="append", default=[], help="预演已批准的差异版本，可重复")
        if cmd == "map-diff":
            p.add_argument("--since")
        if cmd == "review-proposal":
            p.add_argument("--data", required=True)
        if cmd == "answer":
            for k in ("question", "answer", "expected"):
                p.add_argument("--" + k, required=True)
        if cmd in ("import-junit", "attach-evidence"):
            p.add_argument("--file", required=True)
            p.add_argument("--source", default="human")
        if cmd == "attach-evidence":
            p.add_argument("--module", required=True)
            p.add_argument("--format", required=True)
        p.set_defaults(func=run)
