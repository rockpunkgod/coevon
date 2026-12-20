import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1] / "scripts"
sys.path.insert(0, str(SCRIPTS))
import archmap
import map_activity as activity
import map_edit
import map_mcp
import map_proposal
import map_runtime
import worktask


class ActivityTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.parent = Path(tmp.name)
        self.repo = self.parent / "repo"
        self.path = self.repo / "docs/arch-map.json"
        self.path.parent.mkdir(parents=True)
        self.doc = dict(schema=2, project="demo", root=".", stages=[
            dict(id="A", name="flow", main=True, nodes=[
                dict(id="A1", title="read", what="read input", code=["code.py:read"]),
                dict(id="A2", title="run", what="run", code=["code.py:run"], modules=["port:读"])])],
            modules=[dict(id="port", name="port")], retired={"A3": "A2"}, history=[])
        self.path.write_text(json.dumps(self.doc), encoding="utf8")
        self.code = self.repo / "code.py"
        self.code.write_text("def read():\n    return 0\n\ndef run():\n    return read()\n", encoding="utf8")
        for args in (["init", "-q"], ["config", "user.name", "Test"], ["config", "user.email", "test@localhost"],
                     ["add", "."], ["commit", "-qm", "base"]):
            subprocess.run(["git", "-C", self.repo, *args], check=True, capture_output=True)
        self.env = os.environ.copy()
        for key in ("ARCHMAP_TASK_MAP", "ARCHMAP_TASK_REPO"):
            self.env.pop(key, None)
        self.env["LOCALAPPDATA"] = str(self.parent / "app")
        self.env["ARCHMAP_ACTIVITY_ROOT"] = str(self.parent / "events")
        self.enterContext(patch.object(os, "environ", self.env))

    def revision(self, path=None):
        path = path or self.path
        return map_edit.revision(path, path.read_bytes())

    def edit(self, op, payload):
        return map_edit.write(archmap, self.path, self.revision(), op, payload)

    def test_edit_roundtrip_and_stale_form(self):
        old = self.revision()
        self.edit("set-criteria", dict(step="A1", criteria={"io": "输入为整数"}))
        self.edit("bind-tests", dict(step="A1", tests=["s::green"]))
        self.edit("decision", dict(ids=["A1"], question="Q", options=["A"], answer="A", agent="Codex"))
        before = self.path.read_bytes()
        with self.assertRaises(ValueError):
            map_edit.write(archmap, self.path, old, "bind-tests", dict(step="A1", tests=[]))
        self.assertEqual(self.path.read_bytes(), before)
        other = self.path.with_name("other.json")
        other.write_bytes(before)
        self.assertNotEqual(self.revision(other), self.revision())
        doc = json.loads(before)
        self.assertFalse(archmap.check(self.path, doc))
        exported = archmap.export(self.path, doc)
        self.assertEqual(exported["revision"], self.revision())
        self.assertEqual(exported["stages"][0]["nodes"][0]["tests"], ["s::green"])
        self.assertIn("输入为整数", archmap.render_html(self.path, doc, {}))
        from importlib.util import module_from_spec, spec_from_file_location
        spec = spec_from_file_location("archmap_qt_model", SCRIPTS.parent / "app/model.py")
        qt = module_from_spec(spec)
        spec.loader.exec_module(qt)
        self.assertFalse(qt.load_map(self.path).problems)
        self.assertIn("输入为整数", archmap.render_md(self.path, doc, {}))
        self.assertIn("Q", archmap.render_md(self.path, doc, {}))
        kept = map_edit.trim(doc["history"] + [{"note": str(i)} for i in range(81)], 60)
        self.assertEqual((len(kept), kept[0]["answer"], kept[1]["note"]), (61, "A", "21"))

    def test_new_function_scope_and_ignore(self):
        self.code.write_text(self.code.read_text().replace("return 0", "return 1") + "\ndef added():\n    pass\n")
        delta = map_runtime.difference(archmap, self.path, self.doc, "HEAD")
        self.assertEqual(delta["new_functions"], ["code.py:added"])
        self.assertEqual(delta["touched"], ["A1"])
        self.edit("exclude-function", {"code": "code.py:added"})
        doc = archmap.load(self.path)
        self.assertEqual(map_runtime.difference(archmap, self.path, doc, None)["new_functions"], [])
        self.assertNotIn("code.py: added", archmap.touched(self.path, doc, None)[1])
        self.edit("include-function", {"step": "A2", "code": "code.py:added"})
        doc = archmap.load(self.path)
        self.assertEqual(doc["excluded_functions"], [])
        self.assertEqual(map_runtime.difference(archmap, self.path, doc, None)["new_functions"], [])

    def test_map_preview_and_parallel_tasks(self):
        scope = dict(steps=["A1"], allowed_steps=["A1"], files=[], business_version="v1")
        first = worktask.create(self.repo, self.path, scope)
        second = worktask.create(self.repo, self.path, dict(scope, business_version="v2"))
        self.assertNotEqual(first["repo"], second["repo"])
        with self.assertRaisesRegex(ValueError, "已派工"):
            worktask.create(self.repo, self.path, scope)
        with patch.dict(os.environ, COEVON_CBM="", ARCHMAP_CBM=str(self.parent / "missing")):
            preview = map_runtime.preview(archmap, self.path, self.doc, ["A1"])
        self.assertIn("A2", preview["down"])
        self.assertEqual(preview["facts"][0]["error"]["code"], "ENGINE_UNAVAILABLE")
        self.assertEqual(len(preview["conflicts"]), 2)
        self.assertEqual(preview["conflicts"][0]["files"], ["code.py"])
        checkpoint = worktask.checkpoint(first)
        (Path(first["repo"]) / "outside.py").write_text("print(1)")
        end = worktask.checkpoint(first, checkpoint["token"])
        self.assertEqual(end["out_of_scope"], ["outside.py"])
        self.assertEqual(worktask.board(self.path, True)[0]["status"], "running")

    def test_questions_and_receipts(self):
        info = worktask.create(self.repo, self.path, dict(steps=["A1"], files=[]))
        repo, path = Path(info["repo"]), Path(info["map"])
        start = worktask.checkpoint(info)
        for title in ["兼容旧输入？", "降级时返回什么？"]:
            question = map_mcp.call(archmap, path, repo, "Cursor", "question",
                                    dict(steps=["A1", "A2"], question=title, options=["a", "b"]))
            activity.answer(archmap, path, repo, question["id"], "b", self.revision(path))
        stage = worktask.checkpoint(info, start["token"])
        self.assertEqual(stage["record_files"], ["docs/arch-map.json"])
        self.assertEqual(stage["out_of_scope"], [])
        self.assertFalse(activity.overlay(path, archmap.load(path))["questions"])
        self.assertFalse(archmap.load(self.path)["history"])
        modified = archmap.load(path)
        modified["stages"][0]["nodes"][0]["title"] += "!"
        archmap.save(path, modified)
        self.assertFalse(worktask.checkpoint(info, start["token"])["record_files"])

    def test_stdio_protocol_and_readonly(self):
        def messages(readonly):
            requests = [("initialize", {"protocolVersion": "2025-06-18"}),
                        ("tools/list", {}),
                        ("tools/call", {"name": "claim", "arguments": {"steps": ["A1"]}}),
                        ("tools/call", {"name": "claim", "arguments": {"steps": ["absent"]}}),
                        ("tools/call", {"name": "where", "arguments": {"ids": ["A1"]}})]
            wire = "\n".join(json.dumps(dict(jsonrpc="2.0", id=i, method=m, params=p)) for i, (m,p) in enumerate(requests))
            cmd = [sys.executable, "-I", "-B", "-X", "utf8", str(SCRIPTS / "archmap.py"), "--map", str(self.path),
                   "--repo", str(self.repo), "mcp", "--agent", "Cursor"]
            out = subprocess.run(cmd + (["--read-only"] if readonly else []), input=wire, text=True,
                                 encoding="utf8", capture_output=True, check=True, env=self.env)
            return [json.loads(s) for s in out.stdout.splitlines()]
        writable = messages(False)
        self.assertEqual(writable[0]["result"]["protocolVersion"], "2025-06-18")
        self.assertTrue(writable[3]["result"]["isError"])
        readonly = messages(True)
        self.assertEqual({t["name"] for t in readonly[1]["result"]["tools"]}, set(map_mcp.READ))
        self.assertIn("error", readonly[2])
        self.assertEqual(writable[4]["result"], readonly[4]["result"])
        row, = activity.events(self.path)
        self.assertTrue(row["self_report"])
        self.assertEqual(row["workspace"], str(self.repo))
        self.assertFalse(activity.database(self.path).is_relative_to(self.repo))

    def test_proposal_version_approval_and_verify(self):
        add = dict(key="new", op="add_step", id="A4", stage="A", title="new", what="read", code=["code.py:read"])
        link = dict(key="wire", op="flow", group="links", **{"from":"A2", "to":"A4"}, label="ready", depends_on=["new"])
        retired = dict(key="end", op="retire", id="A1", destination="A4")
        items = [add, link, retired]
        self.assertEqual(map_proposal.validate(self.doc, items), items)
        for bad in ([dict(add,id="A3")], [dict(add,id="A2")], [add,add], [link], [dict(retired,destination="missing")]):
            with self.assertRaises(ValueError):
                map_proposal.validate(self.doc, bad)
        p = dict(proposal="change", steps=["A2"], items=items)
        a = map_proposal.save_version(self.path, self.repo, "Codex", p)
        b = map_proposal.save_version(self.path, self.repo, "Codex", p)
        with self.assertRaises(ValueError):
            map_proposal.review(self.path, self.repo, self.doc, dict(action="approve", proposal="change", expected=a["id"]))
        approval = map_proposal.review(self.path, self.repo, self.doc,
                                       dict(action="approve", proposal="change", expected=b["id"], items=[add]))
        plan = worktask.freeze(self.repo, self.path, dict(steps=["A4"], allowed_steps=["A4"], approvals=[approval["id"]]))
        self.assertEqual(plan["approved"], [add])
        self.assertFalse(map_proposal.verify(self.path, self.doc, [add])[0]["passed"])
        self.doc["stages"][0]["nodes"].append(add)
        self.assertTrue(map_proposal.verify(self.path, self.doc, [add])[0]["passed"])

    def test_codex_host_events_and_live_states(self):
        info = worktask.create(self.repo, self.path)
        path, repo = Path(info["map"]), Path(info["repo"])
        packet = map_mcp.call(archmap, path, repo, "Codex", "claim", {"steps":["A1"]}, host_events=True)
        self.assertFalse(activity.events(path))
        subprocess.run([sys.executable, "-X", "utf8", str(SCRIPTS / "worktask.py"), "agent-event",
                        "--task", str(repo.parent), "--kind", "claim"], input=json.dumps(packet),
                       encoding="utf8", capture_output=True, check=True, env=self.env)
        self.assertEqual(worktask.board(self.path)[0]["claims"], ["A1"])
        worktask.observe(info, "实施", ["code.py"], "reading")
        (repo / "code.py").write_text(self.code.read_text().replace("return 0", "return 42"))
        for status in ("modified", "pending", "returned"):
            worktask.observe(info, "实施", [], status)
            states = activity.overlay(path, archmap.load(path))["steps"]
            self.assertEqual(states["A1"]["status"], status)
            self.assertEqual(states["A2"]["status"], "reading")

    def test_include_migrated_step_projection(self):
        self.code.write_text(self.code.read_text() + "\ndef added():\n    pass\n")
        doc = archmap.load(self.path)
        step = doc["stages"][0]["nodes"][0]
        step.update(code=["code.py"], anchors=[dict(id="a1", file="code.py", kind="file")])
        archmap.save(self.path, doc)
        self.edit("include-function", dict(step="A1", code="code.py:added"))
        node = archmap.load(self.path)["stages"][0]["nodes"][0]
        self.assertEqual(node["code"], ["code.py", "code.py:added"])
        self.assertEqual(node["anchors"][1]["id"], "a2")
        self.assertEqual(node["anchors"][1]["symbol"], "added")

    def test_junit_evidence_stale_and_map_isolation(self):
        self.edit("bind-tests", dict(step="A1", tests=["suite::ok"]))
        self.edit("bind-tests", dict(step="A2", tests=["suite::bad"]))
        doc = archmap.load(self.path)
        (self.repo / "junit.xml").write_text('<testsuites><testsuite><testcase classname="suite" name="ok"/>'
              '<testcase classname="suite" name="bad"><failure/></testcase></testsuite></testsuites>')
        map_mcp.call(archmap, self.path, self.repo, "Codex", "test_result", {"file":"junit.xml"})
        self.assertEqual(activity.view(self.path, doc)["tests"], {"A1":"green","A2":"red"})
        log = self.repo / "can.log"
        log.write_text("100#ABCD\n")
        map_mcp.call(archmap, self.path, self.repo, "Cursor", "module_evidence",
                     dict(file="can.log", module="port", format="CAN"))
        log.unlink()
        self.code.write_text("def read(): pass")
        map_mcp.call(archmap, self.path, self.repo, "Codex", "test_result", {"file":"junit.xml"})
        result = archmap.export(self.path, doc)["activity"]
        self.assertEqual(result["tests"], {"A1":"stale","A2":"stale"})
        r, = result["module_evidence"]["port"]
        self.assertEqual(r["data"]["text"].splitlines(), ["100#ABCD"])
        self.assertEqual(r["agent"], "Cursor")
        self.assertFalse(activity.events(self.path.with_name("other.json")))

    def test_gemini_agent_validation_and_frozen_roster(self):
        self.assertEqual(archmap.AGENTS.get("gemini"), "Gemini")
        doc_with_gemini = json.loads(json.dumps(self.doc))
        doc_with_gemini["team"] = {"roles": [
            {"id": "backend", "agent": "codex", "owns": ["code.py"]},
            {"id": "design", "agent": "gemini", "owns": ["docs/arch-map.json"]},
        ]}
        self.assertFalse(archmap.check(self.path, doc_with_gemini))
        bad_doc = json.loads(json.dumps(doc_with_gemini))
        bad_doc["team"]["roles"][1]["agent"] = "unknown_agent"
        self.assertTrue(any("agent" in p for p in archmap.check(self.path, bad_doc)))

        plan = worktask.freeze(self.repo, self.path, {
            "steps": ["A1"],
            "allowed_steps": ["A1"],
            "files": ["code.py"],
            "role_agents": {"backend": "codex", "design": "gemini"},
            "roster": [
                {"role_id": "backend", "role_label": "后端", "duty": "后端实施（1 条）",
                 "agent": "codex", "agent_name": "Codex", "model": "gpt-6.2-astra",
                 "effort": "xhigh", "model_text": "GPT-6.2 Astra（gpt-6.2-astra） · 推理强度 xhigh",
                 "planned_steps": ["A1"], "stage_kind": "implement"},
                {"role_id": "design", "role_label": "总设计、前端", "duty": "只读验收后端交付",
                 "agent": "gemini", "agent_name": "Gemini", "model": "gemini-4-neon",
                 "effort": "xhigh", "model_text": "Gemini 4 Neon（gemini-4-neon） · 推理强度 xhigh",
                 "planned_steps": ["A1"], "stage_kind": "accept"},
            ],
        })
        self.assertEqual(plan["role_agents"], {"backend": "codex", "design": "gemini"})
        self.assertEqual([r["agent"] for r in plan["roster"]], ["codex", "gemini"])
        with self.assertRaises(ValueError):
            worktask.freeze(self.repo, self.path, {"steps": ["A1"], "role_agents": {"design": "unknown_bot"}})

    def test_agent_board_four_states_truthful_empty_and_redo_reset(self):
        scope = {
            "steps": ["A1"],
            "allowed_steps": ["A1"],
            "files": ["code.py"],
            "role_agents": {"backend": "codex", "design": "gemini"},
            "roster": [
                {"role_id": "backend", "role_label": "后端", "duty": "后端实施（1 条）",
                 "agent": "codex", "agent_name": "Codex", "model": "gpt-6.2-astra",
                 "effort": "xhigh", "model_text": "GPT-6.2 Astra · xhigh", "planned_steps": ["A1"]},
                {"role_id": "design", "role_label": "总设计、前端", "duty": "只读验收后端交付",
                 "agent": "gemini", "agent_name": "Gemini", "model": "gemini-4-neon",
                 "effort": "xhigh", "model_text": "Gemini 4 Neon · xhigh", "planned_steps": ["A1"]},
            ],
        }
        info = worktask.create(self.repo, self.path, scope)
        task_map, task_repo = Path(info["map"]), Path(info["repo"])
        folder = task_repo.parent
        (folder / "attempt.txt").write_text("attempt-1", encoding="utf8")

        # 1. Right after creation: both agents are waiting with truthful empty progress/time/steps.
        initial = worktask.board(self.path)[0]["agents"]
        self.assertEqual([(a["role_id"], a["agent"], a["status"]) for a in initial],
                         [("backend", "codex", "waiting"), ("design", "gemini", "waiting")])
        for a in initial:
            self.assertEqual(a["last_progress"], "")
            self.assertEqual(a["updated_at"], "")
            self.assertEqual(a["current_steps"], [])
            self.assertEqual(a["planned_steps"], ["A1"])

        # 2. Backend starts running without real progress yet -> status=running, progress stays empty.
        activity.append(task_map, task_repo, "agent_status", {
            "role_id": "backend", "agent": "codex", "status": "running",
            "status_detail": "实施中", "steps": ["A1"], "attempt": "attempt-1",
        }, "ArchMap")
        running_view = {a["role_id"]: a for a in worktask.board(self.path)[0]["agents"]}
        self.assertEqual(running_view["backend"]["status"], "running")
        self.assertEqual(running_view["backend"]["last_progress"], "")
        self.assertEqual(running_view["backend"]["current_steps"], ["A1"])
        self.assertTrue(running_view["backend"]["updated_at"])
        self.assertEqual(running_view["design"]["status"], "waiting")
        self.assertEqual(running_view["design"]["last_progress"], "")

        # 3. Real MCP progress records step progress + agent + timestamp; backend completes, design fails.
        map_mcp.call(archmap, task_map, task_repo, "Codex", "progress", {"steps": ["A1"], "message": "已修改 read()"})
        ov = activity.overlay(task_map, archmap.load(task_map))
        self.assertEqual(ov["steps"]["A1"]["progress"], "已修改 read()")
        self.assertEqual(ov["steps"]["A1"]["progress_agent"], "Codex")
        self.assertTrue(ov["steps"]["A1"]["progress_at"])

        activity.append(task_map, task_repo, "agent_status", {
            "role_id": "backend", "agent": "codex", "status": "completed",
            "status_detail": "已交付", "progress": "已完成 read() 修改", "attempt": "attempt-1",
        }, "ArchMap")
        activity.append(task_map, task_repo, "agent_status", {
            "role_id": "design", "agent": "gemini", "status": "failed",
            "status_detail": "验收出错", "progress": "agy 退出码 1", "attempt": "attempt-1",
        }, "ArchMap")
        after = {a["role_id"]: a for a in worktask.board(self.path)[0]["agents"]}
        self.assertEqual(after["backend"]["status"], "completed")
        self.assertEqual(after["backend"]["last_progress"], "已完成 read() 修改")
        self.assertEqual(after["design"]["status"], "failed")
        self.assertEqual(after["design"]["last_progress"], "agy 退出码 1")

        # 4. Redo attempt resets stale progress and steps from attempt-1.
        (folder / "attempt.txt").write_text("attempt-2", encoding="utf8")
        activity.append(task_map, task_repo, "agent_status", {
            "role_id": "backend", "agent": "codex", "status": "running",
            "status_detail": "重做中", "steps": ["A2"], "attempt": "attempt-2",
        }, "ArchMap")
        redo = {a["role_id"]: a for a in worktask.board(self.path)[0]["agents"]}
        self.assertEqual(redo["backend"]["status"], "running")
        self.assertEqual(redo["backend"]["current_steps"], ["A2"])
        self.assertEqual(redo["backend"]["last_progress"], "")
        self.assertEqual(redo["design"]["status"], "waiting")
        self.assertEqual(redo["design"]["last_progress"], "")
        self.assertEqual(redo["design"]["updated_at"], "")
        self.assertEqual(redo["design"]["current_steps"], [])

    def test_legacy_task_board_compat_and_workspace_agents(self):
        # Legacy task without role_agents / roster in plan, only delivery.jsonl logs.
        info = worktask.create(self.repo, self.path, {"steps": ["A1"], "files": ["code.py"]})
        folder = Path(info["repo"]).parent
        rows = [
            {"at": "2026-11-28T10:00:00Z", "role": "task", "message": "base " + info["base"], "verdict": None},
            {"at": "2026-11-28T10:01:00Z", "role": "backend", "message": "已交付后端改动\n明细", "verdict": None},
            {"at": "2026-11-28T10:02:00Z", "role": "design", "message": "Return\n缺少边界测试", "verdict": "Return"},
            {"at": "2026-11-28T10:02:05Z", "role": "stop", "message": "执行完了，但没有全部通过：\n验收退回了后端的交付", "verdict": None},
        ]
        (folder / "delivery.jsonl").write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in rows) + "\n", encoding="utf8")
        task = worktask.board(self.path)[0]
        self.assertEqual(task["status"], "returned")
        by_role = {a["role_id"]: a for a in task["agents"]}
        self.assertEqual(by_role["backend"]["model"], "")
        self.assertEqual(by_role["backend"]["status"], "waiting")
        self.assertEqual(by_role["backend"]["last_progress"], "已交付后端改动")
        self.assertEqual(by_role["design"]["model"], "")
        self.assertEqual(by_role["design"]["status"], "completed")
        self.assertEqual(by_role["design"]["updated_at"], "2026-11-28T10:02:00Z")

        # Main workspace external MCP agent with claim + unanswered question, no progress reported.
        map_mcp.call(archmap, self.path, self.repo, "Cursor", "claim", {"steps": ["A1"]})
        map_mcp.call(archmap, self.path, self.repo, "Cursor", "question",
                     {"steps": ["A1"], "question": "要兼容旧接口吗？", "options": ["是", "否"]})
        ws_agents = activity.overlay(self.path, archmap.load(self.path))["workspace_agents"]
        self.assertEqual(len(ws_agents), 1)
        self.assertEqual(ws_agents[0]["agent_name"], "Cursor")
        self.assertEqual(ws_agents[0]["status"], "waiting")
        self.assertEqual(ws_agents[0]["current_steps"], ["A1"])
        self.assertEqual(ws_agents[0]["last_progress"], "")
