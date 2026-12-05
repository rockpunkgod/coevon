"""Worktree dispatch, boundary snapshots and acceptance receipts. No automatic commits."""

import argparse
import hashlib
import json
import os
import re
import sys
import tempfile
from pathlib import Path
from uuid import uuid4

from anchors import atomic_save, diagnostics
from facts.cbm import CBM
from facts.context import FactError, RepoContext, digest, fingerprint, git, packed, safe_path


def output(repo, *args):
    return git(repo, *args).stdout


def head(repo):
    return output(repo, "rev-parse", "HEAD").decode().strip()


def require_clean(repo):
    top = Path(output(repo, "rev-parse", "--show-toplevel").decode().strip()).resolve()
    if top != repo or output(repo, "status", "--porcelain=v1", "-z", "--untracked-files=all"):
        raise ValueError("派工需要干净的 Git 工作区，请先提交或 stash。")
    for state in ("MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply"):
        path = Path(output(repo, "rev-parse", "--git-path", state).decode().strip())
        if (repo / path).exists():
            raise ValueError("Git 合并或变基仍在进行")


def storage():
    return Path(os.getenv("LOCALAPPDATA", Path.home())) / "ArchMap/tasks"


def create(repo, map_path, plan=None):
    import archmap
    if plan is None:
        return _create(repo, map_path, {})
    # Serialize reservation of a business version with publication of its task.
    with archmap.module_write_lock(map_path.resolve()):
        frozen = freeze(repo, map_path.resolve(), plan)
        return _create(repo, map_path, frozen)


def _create(repo, map_path, frozen):
    require_clean(repo)
    base = head(repo)
    # Validate against the resolved main checkout and the commit to be copied,
    # before allocating any task directory or Git worktree.
    map_path = map_path.resolve(strict=True)
    internal = map_path.is_relative_to(repo)
    if internal:
        name = map_path.relative_to(repo).as_posix()
        if git(repo, "cat-file", "-t", f"{base}:{name}", check=False).stdout.strip() != b"blob":
            raise ValueError("Map must be tracked, or stored outside the checkout")
    doc = json.loads(map_path.read_bytes())
    if not isinstance(doc, dict):
        raise ValueError("Map must be a JSON object")
    value = doc.get("root", ".")
    if value is None or value == "":
        value = "."
    if not isinstance(value, str):
        raise ValueError("Source root must be a path string")
    root = Path(value)
    if root.is_absolute():
        scope = root.resolve().relative_to(repo)
        scope = safe_path(repo, scope.as_posix())
    else:
        scope = safe_path(repo, root.as_posix())
    if not scope.is_dir():
        raise ValueError("Source directory does not exist")
    root = scope.relative_to(repo)
    if root != Path(".") and git(repo, "cat-file", "-t", f"{base}:{root.as_posix()}", check=False).stdout.strip() != b"tree":
        raise ValueError("Source directory must exist in the task commit")
    parent = storage().resolve()
    if parent.is_relative_to(repo):
        raise ValueError("Task storage must be outside main checkout")
    parent.mkdir(parents=True, exist_ok=True)
    folder = Path(tempfile.mkdtemp(prefix="run-", dir=parent))
    task = folder / "work"
    branch = "archmap/" + folder.name
    output(repo, "worktree", "add", "-b", branch, str(task), base)
    if internal:
        taskmap = task / map_path.relative_to(repo)
    else:
        taskmap = folder / "map" / map_path.name
        taskmap.parent.mkdir()
        doc.update(repo=str(task), root=root.as_posix())
        atomic_save(taskmap, doc)
    info = dict(
        id=folder.name,
        main=str(repo),
        repo=str(task),
        map=str(taskmap),
        original_map=str(map_path),
        base=base,
        branch=branch,
        root=root.as_posix(),
        plan=frozen,
    )
    atomic_save(folder / "task.json", info)
    if head(task) != base or head(repo) != base:
        raise ValueError("HEAD changed during dispatch; task retained at " + str(task))
    require_clean(repo)
    receipt(info, "base", snapshot(info))
    return info


def approved_items(path, doc, requested):
    from map_proposal import validate
    from map_activity import events
    approved = []
    approvals = {r["id"]: r for r in events(path) if r["kind"] == "approve"} if requested else {}
    if set(requested) - approvals.keys():
        for task in board(path):
            approvals.update((r["id"], r) for r in events(Path(task["map"])) if r["kind"] == "approve")
    for event_id in requested:
        if event_id not in approvals:
            raise ValueError("找不到已批准的提案版本")
        approved.extend(approvals[event_id]["data"]["items"])
    if approved:
        validate(doc, approved)
    return approved


def freeze(repo, path, plan):
    import archmap
    from map_edit import strings
    doc = json.loads(path.read_bytes())
    indexed = {o["id"]: o for o in archmap.bindings.owners(doc)}
    planned = strings(plan.get("steps", []), "steps")
    selected = strings(plan.get("allowed_steps", []), "allowed_steps")
    files = set(strings(plan.get("files", []), "files"))
    approved = approved_items(path, doc, strings(plan.get("approvals", []), "approvals"))
    proposed = {i["id"]: i for i in approved if i["op"] in ("add_step", "add_module")}
    indexed.update(proposed)
    if (set(planned) | set(selected)) - indexed.keys():
        raise ValueError("派工包含未知编号")
    root = archmap.code_root(path, doc)
    for ident in selected:
        files.update((root / archmap.split_anchor(r)[0]).resolve().relative_to(repo).as_posix()
                     for r in indexed[ident].get("code", []))
    for file in files - {"@external-map"}:
        safe_path(repo, file)
    version = plan.get("business_version")
    if version and any(t.get("plan", {}).get("business_version") == version and t["status"] not in ("failed", "stopped")
                       for t in board(path)):
        raise ValueError("同一版业务方案已派工")
    frozen = dict(steps=planned, allowed_steps=selected, files=sorted(files), approved=approved,
                  approvals=plan.get("approvals", []), business_version=version)
    role_agents = plan.get("role_agents")
    if role_agents is not None:
        if not isinstance(role_agents, dict):
            raise ValueError("role_agents 需要对象")
        cleaned = {}
        for role_id, agent_id in role_agents.items():
            if not isinstance(role_id, str) or not role_id.strip():
                raise ValueError("role_agents 的角色编号不能为空")
            norm = _normalize_agent(agent_id)
            if norm not in archmap.AGENTS:
                raise ValueError(f"role_agents 包含未知 Agent：{agent_id}")
            cleaned[role_id.strip()] = norm
        if cleaned:
            frozen["role_agents"] = cleaned
    roster = plan.get("roster")
    if roster is not None:
        if not isinstance(roster, list):
            raise ValueError("roster 需要列表")
        cleaned_roster = []
        for item in roster:
            if not isinstance(item, dict):
                raise ValueError("roster 条目需要对象")
            role_id = str(item.get("role_id") or "").strip()
            agent_id = _normalize_agent(item.get("agent"))
            if not role_id:
                raise ValueError("roster 条目缺少 role_id")
            if agent_id not in archmap.AGENTS:
                raise ValueError(f"roster 包含未知 Agent：{item.get('agent')}")
            cleaned_roster.append(dict(
                role_id=role_id,
                role_label=str(item.get("role_label") or role_id).strip(),
                duty=str(item.get("duty") or "").strip(),
                agent=agent_id,
                agent_name=str(item.get("agent_name") or archmap.AGENTS[agent_id]).strip(),
                model=str(item.get("model") or "").strip(),
                effort=str(item.get("effort") or "").strip(),
                model_text=str(item.get("model_text") or "").strip(),
                planned_steps=strings(item.get("planned_steps", []), "planned_steps"),
                stage_kind=str(item.get("stage_kind") or "").strip(),
            ))
        if cleaned_roster:
            frozen["roster"] = cleaned_roster
    return frozen


def _normalize_agent(name):
    low = str(name or "").strip().lower()
    if low in ("claude", "claude code", "claude-code"):
        return "claude"
    if low in ("gemini", "agy", "antigravity"):
        return "gemini"
    if low == "codex":
        return "codex"
    return str(name or "").strip()


def _agent_display(agent, fallback=""):
    norm = _normalize_agent(agent)
    return {"codex": "Codex", "claude": "Claude Code", "gemini": "Gemini"}.get(norm, fallback or str(agent or "").strip())


def _canonical_agent_status(raw):
    low = str(raw or "").strip().lower()
    if low == "running":
        return "running"
    if low in ("waiting", "returned", "pending", "idle"):
        return "waiting"
    if low in ("failed", "error", "stopped", "cancelled", "canceled"):
        return "failed"
    if low in ("completed", "done", "accepted", "passed", "finished", "merged"):
        return "completed"
    return "waiting"


def _summary_line(text):
    lines = [line.strip() for line in str(text or "").replace("\r", "").splitlines() if line.strip()]
    if not lines:
        return ""
    if lines[0] in ("Pass", "Return", "None") and len(lines) > 1:
        line = lines[1]
    else:
        line = lines[0]
    return line[:177] + "…" if len(line) > 180 else line


def _merge_steps(target, additions):
    for step in additions or []:
        if isinstance(step, str) and step and step not in target:
            target.append(step)


def agent_board(info, rows, delivery_logs, task_status, task_doc=None):
    import archmap
    team_roles = {}
    if isinstance(task_doc, dict):
        try:
            team = archmap.team_of(task_doc, Path(info["repo"]))
            team_roles = {r["id"]: r for r in team.get("roles", [])}
        except Exception:
            team_roles = {}
    plan = info.get("plan") or {}
    frozen_agents = plan.get("role_agents") or {}
    entries = {}
    for item in plan.get("roster") or []:
        role_id = item.get("role_id") or ""
        if not role_id:
            continue
        meta = team_roles.get(role_id) or {}
        agent_id = _normalize_agent(item.get("agent") or frozen_agents.get(role_id) or meta.get("agent"))
        entries[role_id] = dict(
            role_id=role_id,
            role_label=item.get("role_label") or meta.get("label") or role_id,
            duty=item.get("duty") or meta.get("duty") or "",
            agent=agent_id,
            agent_name=item.get("agent_name") or _agent_display(agent_id, meta.get("agent_name", "")),
            model=item.get("model") or "",
            effort=item.get("effort") or "",
            model_text=item.get("model_text") or "",
            status="waiting",
            status_detail="等待执行",
            current_steps=[],
            planned_steps=list(item.get("planned_steps") or []),
            last_progress="",
            progress_source="",
            progress_at="",
            updated_at="",
        )

    def ensure_role_entry(role_id, fallback_agent="", fallback_name=""):
        if role_id in entries:
            return entries[role_id]
        meta = team_roles.get(role_id) or {}
        agent_id = _normalize_agent(frozen_agents.get(role_id) or fallback_agent or meta.get("agent") or role_id)
        entry = dict(
            role_id=role_id,
            role_label=meta.get("label") or role_id,
            duty=meta.get("duty") or "历史任务记录",
            agent=agent_id,
            agent_name=_agent_display(agent_id, fallback_name or meta.get("agent_name", "") or role_id),
            model="",
            effort="",
            model_text="",
            status="waiting",
            status_detail="",
            current_steps=[],
            planned_steps=list(plan.get("steps") or []) if not entries else [],
            last_progress="",
            progress_source="",
            progress_at="",
            updated_at="",
        )
        entries[role_id] = entry
        return entry

    def match_agent_entry(agent_raw):
        norm = _normalize_agent(agent_raw)
        running = [e for e in entries.values() if e["status"] == "running" and _normalize_agent(e["agent"]) == norm]
        if running:
            return running[-1]
        matched = [e for e in entries.values() if _normalize_agent(e["agent"]) == norm]
        if matched:
            return matched[-1]
        for rid, meta in team_roles.items():
            eff = _normalize_agent(frozen_agents.get(rid) or meta.get("agent"))
            if eff == norm:
                return ensure_role_entry(rid, norm, _agent_display(norm, agent_raw))
        key = "agent:" + (norm or str(agent_raw or "unknown"))
        if key not in entries:
            entries[key] = dict(
                role_id="",
                role_label="外部 Agent",
                duty="任务工作树内 MCP 协同",
                agent=norm or str(agent_raw or ""),
                agent_name=_agent_display(norm, str(agent_raw or "")),
                model="",
                effort="",
                model_text="",
                status="running" if task_status == "running" else "completed",
                status_detail="Agent 自报活动",
                current_steps=[],
                planned_steps=[],
                last_progress="",
                progress_source="",
                progress_at="",
                updated_at="",
            )
        return entries[key]

    attempt = None
    status_from_events = set()
    for r in rows:
        kind, d = r["kind"], r["data"]
        row_attempt = d.get("attempt") if kind in ("task_status", "stage", "verdict", "agent_status") else None
        if row_attempt is not None and attempt != row_attempt:
            if attempt is not None:
                for e in entries.values():
                    e["status"] = "waiting"
                    e["status_detail"] = "等待重做"
                    e["current_steps"] = []
                    e["last_progress"] = ""
                    e["progress_source"] = ""
                    e["progress_at"] = ""
                    e["updated_at"] = ""
                status_from_events.clear()
            attempt = row_attempt
        if kind == "agent_status":
            rid = str(d.get("role_id") or "").strip()
            entry = ensure_role_entry(rid, d.get("agent", ""), d.get("agent_name", "")) if rid else match_agent_entry(d.get("agent") or d.get("agent_name") or r.get("agent"))
            for k in ("role_label", "duty", "model", "effort", "model_text", "status_detail"):
                if isinstance(d.get(k), str) and d[k].strip():
                    entry[k] = d[k].strip()
            if d.get("agent"):
                entry["agent"] = _normalize_agent(d["agent"])
                entry["agent_name"] = str(d.get("agent_name") or _agent_display(entry["agent"])).strip()
            if d.get("status"):
                entry["status"] = _canonical_agent_status(d["status"])
                status_from_events.add(entry["role_id"] or entry["agent"])
            if isinstance(d.get("steps"), list):
                _merge_steps(entry["current_steps"], d["steps"])
            if isinstance(d.get("step"), str) and d["step"].strip():
                _merge_steps(entry["current_steps"], [d["step"].strip()])
            if isinstance(d.get("progress"), str) and d["progress"].strip():
                entry["last_progress"] = d["progress"].strip()
                entry["progress_source"] = str(d.get("progress_source") or "runner").strip()
                entry["progress_at"] = r["at"]
            entry["updated_at"] = r["at"]
        elif kind == "claim":
            entry = match_agent_entry(r["agent"])
            _merge_steps(entry["current_steps"], d.get("steps"))
            entry["updated_at"] = r["at"]
            if entry["status"] == "waiting":
                entry["status"] = "running"
                entry["status_detail"] = entry["status_detail"] or "已认领步骤"
        elif kind == "progress":
            entry = match_agent_entry(r["agent"])
            _merge_steps(entry["current_steps"], d.get("steps"))
            msg = str(d.get("message") or "").strip()
            if msg:
                entry["last_progress"] = msg
                entry["progress_source"] = "self_report"
                entry["progress_at"] = r["at"]
            entry["updated_at"] = r["at"]
        elif kind == "state":
            active = [e for e in entries.values() if e["status"] == "running"]
            target = active[-1] if active else None
            if target is None:
                phase_agent = r.get("agent") or ""
                for key, hint in (("codex", "Codex"), ("claude", "Claude"), ("gemini", "Gemini")):
                    if hint.lower() in phase_agent.lower():
                        target = match_agent_entry(key)
                        break
            if target is not None and d.get("status") != "idle":
                _merge_steps(target["current_steps"], d.get("steps"))
                if not target["updated_at"] or r["at"] > target["updated_at"]:
                    target["updated_at"] = r["at"]

    last_start = 0
    for idx, log in enumerate(delivery_logs):
        if log.get("role") == "task":
            last_start = idx
    attempt_logs = delivery_logs[last_start:]
    stop_message = next((str(l.get("message") or "") for l in reversed(attempt_logs) if l.get("role") == "stop"), "")
    role_logs = [l for l in attempt_logs if l.get("role") and l.get("role") not in ("task", "business", "net", "stop")]
    for idx, log in enumerate(role_logs):
        role = log.get("role")
        entry = ensure_role_entry(role)
        msg = (log.get("message") or "").strip()
        at = log.get("at") or ""
        verdict = log.get("verdict")
        is_last = idx == len(role_logs) - 1
        if (entry["role_id"] or entry["agent"]) not in status_from_events:
            if verdict == "Pass":
                entry["status"] = "completed"
                entry["status_detail"] = "验收通过"
            elif verdict in ("Return", "None"):
                entry["status"] = "completed"
                entry["status_detail"] = "验收退回" if verdict == "Return" else "验收无结论"
            elif task_status == "failed" and is_last and ("没交付" in stop_message or any(s in msg for s in ("出错", "失败", "未找到", "未登录", "超时"))):
                entry["status"] = "failed"
                entry["status_detail"] = "执行出错"
            else:
                entry["status"] = "completed"
                entry["status_detail"] = "已交付"
        if verdict in ("Return", "None") and task_status == "returned":
            accepted_role = (team_roles.get(role) or {}).get("accepts")
            if accepted_role and accepted_role in entries:
                entries[accepted_role]["status"] = "waiting"
                entries[accepted_role]["status_detail"] = "验收退回，等待重做"
        if not entry["last_progress"] and msg:
            entry["last_progress"] = _summary_line(msg)
            entry["progress_source"] = "delivery"
            entry["progress_at"] = at
        if at and (not entry["updated_at"] or at > entry["updated_at"]):
            entry["updated_at"] = at

    if not entries and rows:
        last_status = next((r for r in reversed(rows) if r["kind"] == "task_status"), None)
        if last_status:
            phase = str(last_status["data"].get("phase") or "")
            for rid, meta in team_roles.items():
                eff = _normalize_agent(frozen_agents.get(rid) or meta.get("agent"))
                if _agent_display(eff).lower() in phase.lower() or (meta.get("accepts") and "验收" in phase):
                    entry = ensure_role_entry(rid)
                    entry["status"] = _canonical_agent_status(task_status)
                    entry["status_detail"] = phase or entry["status_detail"]
                    entry["updated_at"] = last_status["at"]
                    break

    for entry in entries.values():
        if task_status in ("stopped", "failed"):
            if entry["status"] == "running":
                entry["status"] = "failed"
                entry["status_detail"] = "已停止" if task_status == "stopped" else (entry["status_detail"] or "执行失败")
            elif entry["status"] == "waiting" and not entry["status_detail"]:
                entry["status_detail"] = "前置未完成，未启动"
        elif task_status in ("accepted", "merged"):
            if entry["status"] == "running":
                entry["status"] = "completed"
                entry["status_detail"] = "已合入" if task_status == "merged" else "已完成"
        elif task_status == "returned":
            if entry["status"] == "running":
                entry["status"] = "waiting"
                entry["status_detail"] = "等待重做"
    return list(entries.values())


def board(path, include_overlay=False):
    import map_activity as activity
    import archmap
    tasks = []
    for folder in sorted(storage().glob("run-*")):
        if not (folder / "task.json").is_file():
            continue
        info = load_task(folder)
        if Path(info["original_map"]) != path or not Path(info["map"]).is_file():
            continue
        taskmap = Path(info["map"])
        rows = activity.events(taskmap, kinds=("claim", "progress", "files", "task_status", "stage", "state", "verdict", "question", "agent_status"))
        status = "running"
        phase = "created"
        verdict = None
        claims, files = set(), set()
        for r in rows:
            d = r["data"]
            if r["kind"] == "claim":
                claims.update(d["steps"])
            if r["kind"] == "files":
                files = set(d["files"])
            if r["kind"] in ("task_status", "stage"):
                status = d.get("status", status)
                phase = d.get("phase") or phase
                files.update(d.get("changed", []))
        delivery_logs = []
        if (folder / "delivery.jsonl").exists():
            for line in (folder / "delivery.jsonl").read_text(encoding="utf-8-sig").splitlines():
                try:
                    log = json.loads(line)
                    delivery_logs.append(log)
                    if log.get("role") == "task":
                        verdict = None
                        if status != "merged":
                            status = "running"
                    elif log.get("verdict"):
                        verdict = log["verdict"]
                    if log.get("role") == "stop":
                        message = log["message"]
                        if status != "merged":
                            status = ("stopped" if "已停止" in message else "failed" if any(s in message for s in
                                      ("出错", "没交付", "没做完", "验收没跑完")) else "returned" if verdict in ("Return", "None")
                                      else "accepted" if verdict == "Pass" else "finished")
                except ValueError:
                    continue
        try:
            task_doc = json.loads(taskmap.read_bytes())
        except (ValueError, OSError):
            task_doc = None
        agents = agent_board(info, rows, delivery_logs, status, task_doc)
        task = dict(info, status=status, phase=phase, claims=sorted(claims), changed=sorted(files), agents=agents)
        if include_overlay:
            prior = archmap.REPO_OVERRIDE
            try:
                archmap.REPO_OVERRIDE = Path(info["repo"])
                task["overlay"] = activity.overlay(taskmap, task_doc if task_doc is not None else json.loads(taskmap.read_bytes()))
                if verdict in ("Return", "None"):
                    for state in task["overlay"]["steps"].values():
                        if state.get("status") == "pending":
                            state["status"] = "returned"
            finally:
                archmap.REPO_OVERRIDE = prior
        tasks.append(task)
    return tasks


def conflicts(path, steps, files):
    out = []
    for task in board(path):
        if task["status"] != "running":
            continue
        plan = task.get("plan", {})
        ids = sorted(set(steps) & set(plan.get("steps", []) + plan.get("allowed_steps", []) + task["claims"]))
        occupied = {os.path.normcase(f) for f in plan.get("files", []) + task["changed"]}
        paths = sorted({f for f in files if os.path.normcase(f) in occupied})
        if ids or paths:
            out.append(dict(task=task["id"], steps=ids, files=paths))
    return out


def receipt(info, label, data):
    path = Path(info["repo"]).parent / (label + ".json")
    atomic_save(path, data)


def load_task(folder):
    folder = Path(folder).resolve()
    if folder.parent != storage().resolve():
        raise ValueError("Unknown task directory")
    info = json.loads((folder / "task.json").read_bytes())
    if Path(info["repo"]).resolve() != folder / "work":
        raise ValueError("Task path mismatch")
    return info


def task_for(path, repo):
    folder = repo.parent
    if folder.parent != storage().resolve() or not (folder / "task.json").is_file():
        return None
    info = load_task(folder)
    return info if Path(info["map"]) == path and Path(info["repo"]) == repo else None


def nul(data):
    return [os.fsdecode(s) for s in data.split(b"\0") if s]


def diff_paths(repo, *args):
    fields = iter(nul(output(repo, "diff", "--name-status", "-z", "-M", *args, "--")))
    paths = []
    for tag in fields:
        if tag[:1] not in "ACDMRTUXB":
            raise ValueError("Unexpected Git status")
        paths.append(next(fields))
        if tag[:1] in "RC":
            paths.append(next(fields))
    return paths


def entries(data):
    result = {}
    for row in nul(data):
        meta, name = row.split("\t", 1)
        result[name] = meta
    return result


def workhash(path):
    if path.is_symlink():
        return "link:" + str(path.readlink())
    if not path.exists():
        return None
    if not path.is_file():
        raise ValueError("Nested checkout or unsupported worktree entry: " + str(path))
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def snapshot(info):
    repo = Path(info["repo"])
    rev = head(repo)
    committed = entries(output(repo, "ls-tree", "-rz", rev))
    index = entries(output(repo, "ls-files", "--stage", "-z"))
    if any(not v.endswith(" 0") for v in index.values()):
        raise ValueError("Unmerged index")
    untracked = nul(output(repo, "ls-files", "--others", "--exclude-standard", "-z"))
    touched = set(
        diff_paths(repo, info["base"], rev) + diff_paths(repo, "--cached", rev) + diff_paths(repo) + untracked
    )
    files = {}
    for f in sorted(set(committed) | set(index) | set(untracked) | touched):
        path = repo / f
        if not path.parent.resolve().is_relative_to(repo):
            raise ValueError("Path traverses external directory: " + f)
        files[f] = [committed.get(f), index.get(f), workhash(path)]
    external = Path(info["map"])
    if not external.is_relative_to(repo):
        files["@external-map"] = [None, None, workhash(external)]
    if rev != head(repo) or index != entries(output(repo, "ls-files", "--stage", "-z")):
        raise ValueError("Git state changed during snapshot")
    try:
        doc = json.loads(external.read_bytes())
        records = doc.pop("history", [])
        history = [digest(packed(e)) for e in records]
        decisions = [h for h, e in zip(history, records) if e.get("kind") == "decision"]
        semantics = digest(packed(doc))
    except (ValueError, OSError, AttributeError):
        history, semantics, decisions = [], None, []
    return dict(head=rev, files=files, touched=sorted(touched), map_semantics=semantics, history=history, decisions=decisions)


def changed(a, b):
    return sorted(k for k in a["files"].keys() | b["files"].keys() if a["files"].get(k) != b["files"].get(k))


def checkpoint(info, previous=None):
    state = snapshot(info)
    token = "stage-" + uuid4().hex
    receipt(info, token, state)
    folder = Path(info["repo"]).parent
    baseline = json.loads((folder / "base.json").read_bytes())
    if previous and not re.fullmatch("stage-[0-9a-f]{32}", previous):
        raise ValueError("Invalid checkpoint token")
    prior = json.loads((folder / (previous + ".json")).read_bytes()) if previous else baseline
    net = [
        f
        for f in baseline["files"].keys() | state["files"].keys()
        if baseline["files"].get(f, [None] * 3)[2] != state["files"].get(f, [None] * 3)[2]
    ]
    task_map = Path(info["map"])
    task_repo = Path(info["repo"])
    map_key = (
        task_map.relative_to(task_repo).as_posix() if task_map.is_relative_to(task_repo) else "@external-map"
    )
    shared = []
    appended = shared_history(info, prior, state)
    if (
        state["map_semantics"]
        and state["map_semantics"] == prior["map_semantics"]
        and appended
        and state["files"][map_key][:2] == prior["files"][map_key][:2]
    ):
        shared.append(map_key)
    files = changed(prior, state)
    plan = info.get("plan", {})
    allowed = {os.path.normcase(f) for f in plan.get("files", []) + shared}
    outside = [f for f in files if os.path.normcase(f) not in allowed] if "files" in plan else []
    result = dict(token=token, head=state["head"], changed=files, net=sorted(net), record_files=shared,
                  out_of_scope=outside)
    if previous:
        from map_activity import append, events
        phases = events(task_map, kinds=("task_status",))
        phase = phases[-1]["data"].get("phase") if phases else None
        append(task_map, task_repo, "stage", dict(result, phase=phase, attempt=attempt_id(info)), "ArchMap")
    return result


def shared_history(info, prior, state):
    from map_activity import events
    old, new = prior["history"], state["history"]
    if old == new:
        return False
    old_d, new_d = prior.get("decisions", []), state.get("decisions", [])
    if new_d[:len(old_d)] != old_d:
        return False
    added = new_d[len(old_d):]
    if added:
        receipts = {r["data"]["digest"] for r in events(Path(info["map"]), kinds=("answer_receipt",))}
        if set(added) - receipts:
            return False
    # Keep decision order, and allow one ordinary delivery record plus any answered questions.
    prior_set = set(old_d)
    fresh = set(added)
    remaining = [h for h in new if h not in fresh]
    if remaining == old:
        return bool(added)
    if not remaining or remaining[-1] in prior_set:
        return False
    candidate = old + [remaining[-1]]
    discard = max(0, len(candidate) - len(old_d) - 60)
    retained = []
    for h in candidate:
        if h not in prior_set and discard:
            discard -= 1
        else:
            retained.append(h)
    return remaining == retained


def delivery_identity(state):
    # A user's commit can move HEAD and index without changing the reviewed files.
    return digest(packed({f: values[2] for f, values in state["files"].items() if values[2] is not None}))


def attempt_id(info):
    file = Path(info["repo"]).parent / "attempt.txt"
    return file.read_text(encoding="utf-8-sig").strip() if file.is_file() else ""


def observe(info, phase, read_paths, status):
    import archmap
    from map_activity import append, events
    path, repo = Path(info["map"]), Path(info["repo"])
    doc = json.loads(path.read_bytes())
    prior = archmap.REPO_OVERRIDE
    try:
        archmap.REPO_OVERRIDE = repo
        root = archmap.code_root(path, doc)
        nodes = {n["id"]: n for _, n in archmap.all_nodes(doc)}
        reads = {(repo / f).resolve() for f in read_paths}
        reading = {i for i, n in nodes.items()
                   if reads.intersection((root / archmap.split_anchor(ref)[0]).resolve() for ref in n.get("code", []))
                   or reads.intersection((repo / a["file"]).resolve() for a in n.get("anchors", []))}
        last = {}
        records = events(path, kinds=("state", "files"))
        attempt = attempt_id(info)
        for row in records:
            if row["kind"] == "state" and row["data"].get("attempt", "") == attempt:
                last.update(dict.fromkeys(row["data"]["steps"], row["data"]["status"]))
        if reading:
            ids = sorted(i for i in reading if i not in last or last[i] == "idle")
            if ids:
                append(path, repo, "state", dict(steps=ids, status="reading", attempt=attempt), phase)
        if status in ("modified", "pending", "returned"):
            hit, _, files = archmap.touched(path, doc, info["base"])
            previous_files = next((r["data"]["files"] for r in reversed(records) if r["kind"] == "files"), [])
            if sorted(files) != previous_files:
                append(path, repo, "files", dict(files=sorted(files)), phase)
            changed_steps = hit.keys() & nodes.keys()
            for state, group in ((status, changed_steps), ("idle", {i for i,s in last.items() if s == "modified"} - changed_steps)):
                ids = sorted(i for i in group if last.get(i) != state)
                if ids:
                    append(path, repo, "state", dict(steps=ids, status=state, attempt=attempt), phase)
            return dict(steps=sorted(changed_steps), files=sorted(files))
        return dict(steps=sorted(reading))
    finally:
        archmap.REPO_OVERRIDE = prior


def verify(info):
    p = CBM()
    try:
        start = snapshot(info)
        doc = json.loads(Path(info["map"]).read_bytes())
        root = Path(doc.get("root") or ".")
        if root.is_absolute():
            origin = Path(info["main"]) if root.is_relative_to(Path(info["main"])) else Path(info["repo"])
            root = root.resolve().relative_to(origin.resolve())
        ctx = RepoContext.open(info["repo"], root.as_posix())
        result = p.refresh(ctx)
        if not p.snapshot:
            raise ValueError(str(result["error"]))
        rows = diagnostics(doc, ctx.repo_path, ctx.root, p)
        invalid = [r for r in rows if r["status"] != "verified"]
        import archmap

        saved = archmap.REPO_OVERRIDE
        try:
            archmap.REPO_OVERRIDE = ctx.repo_path
            structural = archmap.check(Path(info["map"]), doc, rows)
            from map_proposal import verify as verify_proposal
            from map_activity import view as evidence_view
            tests = evidence_view(Path(info["map"]), doc)["tests"]
            approved = verify_proposal(Path(info["map"]), doc, info.get("plan", {}).get("approved", []))
            structural.extend(f"{r['key']} · {r['reason']}" for r in approved if not r["passed"])
        finally:
            archmap.REPO_OVERRIDE = saved
        invalid.extend(dict(owner_id="", status="unverified", reason=message) for message in structural)
        from map_activity import events
        attempt = attempt_id(info)
        for row in events(Path(info["map"]), kinds=("stage",)):
            if row["data"].get("attempt", "") == attempt and row["data"].get("out_of_scope"):
                invalid.append(dict(owner_id="", status="out_of_scope", reason="超出范围：" + "、".join(row["data"]["out_of_scope"])))
        p.ensure_fresh()
        if snapshot(info) != start:
            raise ValueError("SOURCE_CHANGED: 工作区在验收中有改动")
        return dict(
            snapshot=p.snapshot,
            issues=[{k: r[k] for k in ("owner_id", "status", "reason")} for r in invalid],
            content=digest(packed(start)),
            delivery=delivery_identity(start),
            map_hash=workhash(Path(info["map"])),
            approved=approved,
            tests={n["id"]: tests[n["id"]] for _, n in archmap.all_nodes(doc) if n.get("tests")},
        )
    finally:
        p.close()


def checkout_line_endings(reviewed, merged):
    """Compare freshly verified checkouts, allowing Git's LF/CRLF expansion of text only."""
    if reviewed["worktree_fingerprint"] == merged["worktree_fingerprint"]:
        return []

    manifests, text_paths, roots = [], [], []
    for proof in (reviewed, merged):
        ctx = RepoContext.open(proof["repo_path"], proof["root"])
        identity, manifest, gaps, _ = fingerprint(ctx)
        if identity != proof["worktree_fingerprint"] or gaps:
            raise ValueError("合入后源码快照变化或覆盖不完整，保留任务供核对")
        manifests.append(manifest)
        roots.append(ctx.repo_path)
        paths = set()
        for entry in nul(output(ctx.repo_path, "ls-files", "--eol", "-z")):
            meta, path = entry.split("\t", 1)
            index_eol, work_eol = meta.split()[:2]
            if index_eol == "i/lf" and work_eol in ("w/lf", "w/crlf", "w/mixed") and "-text" not in meta:
                paths.add(path)
        text_paths.append(paths)
    left, right = manifests
    if left.keys() != right.keys():
        raise ValueError("合入后源码文件清单不一致")
    differences = sorted(f for f in left if left[f] != right[f])
    for name in differences:
        if name not in text_paths[0] or name not in text_paths[1]:
            raise ValueError(f"合入后源码与交付不一致：{name}")
        contents = []
        for root, manifest in zip(roots, manifests):
            data = safe_path(root, name).read_bytes()
            if digest(data) != manifest[name]:
                raise ValueError(f"合入核对期间源码有变化：{name}")
            contents.append(data.replace(b"\r\n", b"\n"))
        if contents[0] != contents[1]:
            raise ValueError(f"合入后源码与交付不一致：{name}")
    return differences


def merge(info):
    import archmap
    with archmap.module_write_lock(Path(info["main"]).resolve()):
        return merge_locked(info)


def merge_locked(info):
    folder = Path(info["repo"]).parent
    accepted = json.loads((folder / "accepted.json").read_bytes())
    repo, main = Path(info["repo"]), Path(info["main"])
    require_clean(main)
    require_clean(repo)
    target = head(repo)
    main_head = head(main)
    if main_head not in (info["base"], target):
        raise ValueError(f"主工作区 HEAD 已从 {info['base']} 移到 {main_head}，保留任务 {repo}")
    if git(repo, "merge-base", "--is-ancestor", info["base"], target, check=False).returncode:
        raise ValueError("待合入版本已变化，保留任务")
    proof = verify(info)
    if (
        proof["issues"]
        or proof["delivery"] != accepted["delivery"]
        or proof["map_hash"] != accepted["map_hash"]
    ):
        raise ValueError("待合入内容需要重新验收")
    original = Path(info["original_map"])
    if not original.is_relative_to(main):
        original_doc = json.loads(original.read_bytes())
        task_doc = json.loads(Path(info["map"]).read_bytes())
        for doc in (original_doc, task_doc):
            doc.pop("repo", None)
            doc.pop("root", None)
        if original_doc != task_doc:
            raise ValueError("外部地图与任务副本有差异，保留任务供确认")
    require_clean(main)
    if head(main) == info["base"]:
        output(main, "merge", "--ff-only", target)
    if head(main) != target or head(repo) != target:
        raise ValueError("合入核对期间 HEAD 已变化")
    post = verify({**info, "repo": str(main), "map": info["original_map"]})
    if post["issues"]:
        raise ValueError("已快进合入，合入后地图仍需核对")
    differences = checkout_line_endings(proof["snapshot"], post["snapshot"])
    require_clean(main)
    if head(main) != target:
        raise ValueError("主工作区 HEAD 已变化")
    return dict(commit=target, snapshot=post["snapshot"], line_ending_differences=differences)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("action", choices=("create", "checkpoint", "verify", "accept", "merge", "board", "conflicts", "event", "observe", "agent-event"))
    for field in ("repo", "map", "task", "previous", "proof", "plan", "data", "kind", "agent"):
        p.add_argument("--" + field)
    a = p.parse_args()
    if a.action == "create":
        data = create(Path(a.repo).resolve(), Path(a.map), json.loads(a.plan) if a.plan else None)
    elif a.action in ("board", "conflicts"):
        path = Path(a.map).resolve()
        data = board(path) if a.action == "board" else conflicts(path, **json.loads(a.data))
    else:
        info = load_task(a.task)
        if a.action == "agent-event":
            import map_mcp
            from map_activity import step_ids
            path = Path(info["map"])
            event = json.load(sys.stdin)
            # Always use the trusted task's map and worktree. Agent evidence is
            # already text, never an instruction for the host to open a file.
            if event.get("archmap_event") != 1 or event.get("kind") != a.kind or a.kind not in map_mcp.WRITE:
                raise ValueError("无效的 Agent 事件")
            payload = event["data"]
            doc = json.loads(path.read_bytes())
            if a.kind not in ("module_evidence", "test_result"):
                step_ids(doc, payload["steps"])
            elif a.kind == "module_evidence" and payload["module"] not in {m["id"] for m in doc.get("modules", [])}:
                raise ValueError("未知模块")
            row = map_mcp.persist(path, Path(info["repo"]), a.agent or "Codex", a.kind, payload)
            data = {"id": row["id"]}
        elif a.action == "observe":
            data = observe(info, **json.loads(a.data))
        elif a.action == "event":
            from map_activity import append
            data = append(Path(info["map"]), Path(info["repo"]), a.kind, dict(json.loads(a.data), attempt=attempt_id(info)), "ArchMap")
        elif a.action == "checkpoint":
            data = checkpoint(info, a.previous)
        elif a.action == "merge":
            data = merge(info)
            from map_activity import append
            append(Path(info["map"]), Path(info["repo"]), "task_status", dict(status="merged", phase="合入"), "ArchMap")
        else:
            data = verify(info)
            if a.action == "accept":
                if data["issues"] or data["content"] != a.proof:
                    raise ValueError("验收时存在未核验锚点或内容变化")
                receipt(
                    info,
                    "accepted",
                    dict(
                        head=head(Path(info["repo"])),
                        content=data["content"],
                        delivery=data["delivery"],
                        map_hash=data["map_hash"],
                    ),
                )
                from map_activity import append
                append(Path(info["map"]), Path(info["repo"]), "task_status", dict(status="accepted", phase="已验收"), "ArchMap")
    print(json.dumps(data, ensure_ascii=False))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        main()
    except (FactError, OSError, ValueError, KeyError, StopIteration) as e:
        print(str(e), file=sys.stderr)
        sys.exit(1)
