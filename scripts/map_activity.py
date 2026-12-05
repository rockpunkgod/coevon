"""Append-only per-map events. The task worktree and the original map have separate journals."""
import json
import os
import hashlib
import sqlite3
from contextlib import closing
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4
from xml.etree import ElementTree

from facts.context import FactError, RepoContext, digest, fingerprint, packed, safe_path
from map_edit import required, strings


def database(path):
    import archmap
    key = hashlib.sha256(os.fsencode(os.path.normcase(str(path.resolve())))).hexdigest()
    folder = os.environ.get("ARCHMAP_ACTIVITY_ROOT")
    root = Path(folder).resolve() if folder else archmap.app_data_dir() / "activity"
    return root / key / "events.sqlite"


def events(path, after=0, kinds=()):
    db = database(path)
    if not db.is_file():
        return []
    with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True)) as con:
        if not con.execute("SELECT 1 FROM sqlite_master WHERE type='table' AND name='events'").fetchone():
            return []
        where = "seq > ?"
        if kinds:
            where += " AND json_extract(body, '$.kind') IN (" + ",".join("?" for _ in kinds) + ")"
        rows = con.execute(f"SELECT seq, body FROM events WHERE {where} ORDER BY seq", (after, *kinds))
        return [dict(json.loads(body), seq=seq) for seq, body in rows]


def append(path, repo, kind, data, agent, self_report=False, check=None):
    db = database(path)
    if db.is_relative_to(repo):
        raise ValueError("事件目录必须在工作区外")
    db.parent.mkdir(parents=True, exist_ok=True)
    row = dict(id=uuid4().hex, at=datetime.now(timezone.utc).isoformat(), workspace=str(repo),
               map=str(path), kind=kind, agent=agent, self_report=self_report, data=data)
    with closing(sqlite3.connect(db, timeout=15)) as con, con:
        con.execute("CREATE TABLE IF NOT EXISTS events(seq INTEGER PRIMARY KEY, body TEXT NOT NULL)")
        con.execute("BEGIN IMMEDIATE")
        if check:
            check([json.loads(body) for body, in con.execute("SELECT body FROM events ORDER BY seq")], row)
        con.execute("INSERT INTO events(body) VALUES (?)", (json.dumps(row, ensure_ascii=False),))
    return row


def step_ids(doc, ids):
    values = strings(ids, "steps")
    known = {n["id"] for s in doc["stages"] for n in s["nodes"]}
    if not values or set(values) - known:
        raise ValueError(f"需要地图上的步骤：{values}")
    return values


def code_identity(path, doc):
    import archmap
    ctx = RepoContext.open(*archmap.fact_scope(path, doc))
    workspace, manifest, gaps, config = fingerprint(ctx)
    # Test reports are products, and importing a report must not invalidate older shards.
    from archcode import CODE_SUFFIXES
    build_inputs = {".xaml", ".csproj", ".props", ".targets", ".toml", ".cmake", ".gradle", ".ioc", ".dts", ".dtsi"}
    sources = {k: v for k, v in manifest.items() if Path(k).suffix.lower() in CODE_SUFFIXES | build_inputs
               or Path(k).name in ("CMakeLists.txt", "Makefile", "Cargo.lock", "package.json", "go.mod")}
    return dict(commit=ctx.commit, snapshot=digest(packed([sources, config])), workspace_snapshot=workspace, gaps=gaps)


def junit(content):
    try:
        root = ElementTree.fromstring(content)
    except ElementTree.ParseError as exc:
        raise ValueError(f"JUnit XML 格式错误：{exc}") from exc
    if root.tag.rsplit("}", 1)[-1] not in ("testsuite", "testsuites"):
        raise ValueError("需要 JUnit testsuite/testsuites")
    result = {}
    for case in root.iter():
        if case.tag.rsplit("}", 1)[-1] != "testcase":
            continue
        name = required(case.get("name"), "testcase.name")
        key = "::".join(filter(None, (case.get("classname"), name)))
        tags = {e.tag.rsplit("}", 1)[-1] for e in case}
        status = "red" if tags & {"failure", "error"} else "none" if "skipped" in tags else "green"
        result[key] = worst([result.get(key, "green"), status])
    return result


def worst(values):
    return next((s for s in ("red", "stale", "none") if s in values), "green") if values else "none"


def evidence_data(path, repo, doc, kind, args):
    src = safe_path(repo, required(args.get("file"), "file"))
    if not src.is_file():
        raise ValueError("证据文件不存在")
    before = code_identity(path, doc)
    stat = src.stat()
    content = src.read_bytes()
    if kind == "test_result":
        details = dict(results=junit(content))
    else:
        mid = required(args.get("module"), "module")
        if mid not in {m["id"] for m in doc.get("modules", [])}:
            raise ValueError("接口模块不存在")
        details = dict(module=mid, format=required(args.get("format"), "format"),
                       text=content.decode("utf-8-sig", errors="replace"))
    if stat.st_mtime_ns != src.stat().st_mtime_ns or before != code_identity(path, doc):
        raise ValueError("读取证据时源码已变化")
    return dict(file=args["file"], file_hash=digest(content), mtime_ns=stat.st_mtime_ns, **before, **details)


def record_evidence(path, repo, kind, details, agent, self_report):
    def original_snapshot(rows, row):
        for previous in reversed(rows):
            d = previous["data"]
            if previous["kind"] == kind and all(details[k] == d.get(k) for k in ("file", "file_hash", "mtime_ns")):
                for key in ("commit", "snapshot", "workspace_snapshot", "gaps"):
                    row["data"][key] = d[key]
                return
    return append(path, repo, kind, details, agent, self_report, original_snapshot if kind == "test_result" else None)


def evidence(path, repo, doc, kind, args, agent, self_report):
    return record_evidence(path, repo, kind, evidence_data(path, repo, doc, kind, args), agent, self_report)


def view(path, doc, rows=None):
    rows = events(path, kinds=("test_result", "module_evidence")) if rows is None else rows
    reports, modules = {}, {}
    for row in rows:
        d = row["data"]
        if row["kind"] == "test_result":
            for name, status in d["results"].items():
                reports[name] = (status, d)
        if row["kind"] == "module_evidence":
            modules.setdefault(d["module"], []).append(row)
    snapshot = code_identity(path, doc) if reports else {}
    tests = {}
    for stage in doc.get("stages", []):
        for node in stage["nodes"]:
            statuses = []
            for name in node.get("tests", []):
                status, imported = reports.get(name, ("none", None))
                if imported and (imported["snapshot"] != snapshot["snapshot"] or imported["commit"] != snapshot["commit"]
                                 or imported["gaps"] or snapshot["gaps"]):
                    status = "stale"
                statuses.append(status)
            tests[node["id"]] = worst(statuses)
    return dict(tests=tests, module_evidence=modules)


def _normalize_agent_id(name):
    low = (name or "").strip().lower()
    if low in ("claude", "claude code", "claude-code"):
        return "claude"
    if low in ("gemini", "agy", "antigravity"):
        return "gemini"
    if low == "codex":
        return "codex"
    return (name or "").strip()


def _agent_display_name(name):
    norm = _normalize_agent_id(name)
    return {"codex": "Codex", "claude": "Claude Code", "gemini": "Gemini"}.get(norm, (name or "").strip() or "外部 Agent")


def overlay(path, doc):
    rows = events(path)
    answered = {e.get("question_id") for e in doc.get("history", []) if e.get("kind") == "decision"}
    steps, proposals = {}, {}
    questions, judgments, stages = [], [], []
    workspace_agents = {}
    attempt = None
    for row in rows:
        kind, d = row["kind"], row["data"]
        row_attempt = d.get("attempt") if kind in ("task_status", "stage", "verdict", "agent_status") else None
        if row_attempt is not None and attempt != row_attempt:
            if attempt is not None:
                for s in steps.values():
                    for field in ("status", "verdict", "judgments"):
                        s.pop(field, None)
                judgments.clear()
                stages.clear()
            attempt = row_attempt
        if kind == "verdict":
            judgments.append(d)
        elif kind == "stage":
            stages.append(d)
        if kind in ("proposal", "approve", "reject"):
            proposals[d["proposal"]] = row
        if kind == "question" and row["id"] not in answered:
            questions.append(row)
        if row.get("self_report") and kind in ("claim", "progress", "question", "proposal", "test_result", "module_evidence"):
            agent_key = _normalize_agent_id(row["agent"]) or row["agent"]
            entry = workspace_agents.setdefault(
                agent_key,
                dict(
                    role_id="",
                    role_label="外部 Agent",
                    duty="在这个工作区里协作（Agent 自己说的）",
                    agent=agent_key,
                    agent_name=_agent_display_name(row["agent"]),
                    model="",
                    effort="",
                    model_text="",
                    status="running",
                    status_detail="本工作区活动中",
                    current_steps=[],
                    planned_steps=[],
                    last_progress="",
                    progress_source="",
                    progress_at="",
                    updated_at="",
                ),
            )
            entry["updated_at"] = row["at"]
            for step in d.get("steps", []):
                if step not in entry["current_steps"]:
                    entry["current_steps"].append(step)
            if kind == "progress":
                entry["last_progress"] = d["message"]
                entry["progress_source"] = "self_report"
                entry["progress_at"] = row["at"]
        for step in d.get("steps", []):
            state = steps.setdefault(step, {})
            if kind == "claim":
                state.setdefault("claims", {})[row["agent"]] = row["at"]
            if kind == "progress":
                state["progress"] = d["message"]
                state["progress_agent"] = row["agent"]
                state["progress_at"] = row["at"]
            if kind == "state" and (d["status"] != "reading" or state.get("status") not in ("modified", "pending", "returned")):
                state["status"] = d["status"]
            if kind == "verdict":
                state.setdefault("judgments", {})[d["key"]] = d
                state["verdict"] = next((v for v in state["judgments"].values() if v["result"] != "通过"), d)
                if d["result"] != "通过":
                    state["status"] = "returned"
    waiting_agents = {_normalize_agent_id(q["agent"]) or q["agent"] for q in questions}
    for key, entry in workspace_agents.items():
        if key in waiting_agents:
            entry["status"] = "waiting"
            entry["status_detail"] = "有待答问题，等待确认"
    return dict(steps=steps, questions=questions, proposals=list(proposals.values()),
                judgments=judgments, stages=stages, workspace_agents=list(workspace_agents.values()),
                **view(path, doc, rows))


def answer(api, path, repo, question_id, answer_text, expected):
    import map_edit
    question = next((r for r in events(path) if r["kind"] == "question" and r["id"] == question_id), None)
    if not question or question["workspace"] != str(repo):
        raise ValueError("问题不在此工作区")
    d = question["data"]
    def receipt(doc):
        # Publish proof of this exact answer before the atomic replace, so a
        # checkpoint can never observe an authorized decision without its proof.
        entry = next(e for e in doc["history"] if e.get("question_id") == question_id)
        append(path, repo, "answer_receipt", dict(digest=digest(packed(entry))), "ArchMap")
    return map_edit.write(api, path, expected, "decision", dict(ids=d["steps"], question=d["question"],
                          options=d["options"], agent=question["agent"], answer=answer_text,
                          question_id=question_id), before_save=receipt)

