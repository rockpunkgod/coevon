import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "archmap.py"


class ManualModuleTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.base = Path(tmp.name)
        self.repo = self.base / "源码 有空格"
        self.source = self.repo / "src"
        self.source.mkdir(parents=True)
        (self.source / "api.py").write_text("class Service:\n    def start(self):\n        pass\n", encoding="utf8")
        self.map = self.base / "地图.json"
        self.doc = {
            "schema": 2, "project": "示例", "repo": str(self.repo), "root": "src",
            "stages": [{"id": "A", "name": "主路", "nodes": [
                {"id": "A1", "title": "启动", "what": "准备", "code": ["api.py:Service.start"], "modules": ["old:读"]},
                {"id": "A2", "title": "重试", "what": "重连", "code": ["api.py:Service.start"]},
            ]}],
            "modules": [{"id": "old", "name": "原模块", "custom": {"value": 3}}],
            "retired": {"gone": "合并"}, "history": [{"note": "旧记录"}], "extension": [1, 2],
        }
        self.map.write_text(json.dumps(self.doc, ensure_ascii=False), encoding="utf8")
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("ARCHMAP_TASK_")}
        if self.env.get("COEVON_CBM"):
            self.env["ARCHMAP_CBM"] = self.env.pop("COEVON_CBM")
        self.env.update(LOCALAPPDATA=str(self.base / "appdata"), PYTHONIOENCODING="utf8")

    def command(self, *args, **kwargs):
        return subprocess.run(
            [sys.executable, "-X", "utf8", str(SCRIPT), "--map", str(self.map), *args],
            capture_output=True, encoding="utf8", env=self.env, timeout=180, **kwargs,
        )

    def add(self, mid, *args):
        return self.command("add-module", "--id", mid, "--name", "接口", *args)

    def assert_rejected(self, mid, *args):
        before = self.map.read_bytes()
        result = self.add(mid, *args)
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue(result.stderr.strip())
        self.assertNotIn("Traceback", result.stderr)
        self.assertEqual(self.map.read_bytes(), before)
        return result.stderr

    def test_add_round_trip_and_preserve_existing_fields(self):
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True)
        name = '-支付 "接口" & 数据'
        result = self.command(
            "add-module", "--id", "pay-2", f"--name={name}", "--kind", "API", "--group", "服务",
            "--what", "第一行\n第二行", "--code", "api.py:Service.start", "--code", "api.py",
            "--code", "./api.py", "--code", "api.py:start", "--step", "A1", "--step", "A1", "--step", "A2",
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.doc["modules"].append({
            "id": "pay-2", "name": name, "group": "服务", "kind": "API",
            "what": "第一行\n第二行", "code": ["api.py:Service.start", "api.py"],
        })
        self.doc["stages"][0]["nodes"][0]["modules"].append("pay-2")
        self.doc["stages"][0]["nodes"][1]["modules"] = ["pay-2"]
        saved = json.loads(self.map.read_bytes())
        symbol, file = saved["modules"][-1].pop("anchors")
        self.assertEqual((symbol["id"], symbol["kind"], symbol["file"], symbol["symbol"]),
                         ("a1", "symbol", "src/api.py", "Service.start"))
        self.assertEqual(symbol["hash_version"], "token-v1")
        self.assertRegex(symbol["body_hash"], r"^sha256:[0-9a-f]{64}$")
        self.assertRegex(symbol["signature_hash"], r"^sha256:[0-9a-f]{64}$")
        self.assertEqual((file["id"], file["kind"], file["file"]), ("a2", "file", "src/api.py"))
        self.assertNotIn("body_hash", file)
        self.assertEqual(saved, self.doc)
        result = self.command("export")
        self.assertEqual(result.returncode, 0, result.stderr)
        resolved = json.loads(result.stdout)["resolved"]
        for step in ("A1", "A2"):
            self.assertEqual(resolved["links"][step]["pay-2"]["evidence"], "manual")
        self.assertEqual(resolved["problems"], [])

    def test_empty_map_without_optional_fields(self):
        self.map.write_text('{"schema":2,"project":"first"}', encoding="utf8")
        result = self.add("first")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(self.map.read_bytes())["modules"], [{"id": "first", "name": "接口"}])

    def test_file_without_engine_uses_actual_git_root(self):
        subprocess.run(["git", "init", "-q", str(self.base)], check=True)
        self.env["ARCHMAP_CBM"] = str(self.base / "absent.exe")
        result = self.add("api", "--code=./api.py")
        self.assertEqual(result.returncode, 0, result.stderr)
        module = json.loads(self.map.read_bytes())["modules"][-1]
        self.assertEqual(module["code"], ["api.py"])
        anchor, = module["anchors"]
        self.assertEqual(anchor["file"], (self.source / "api.py").relative_to(self.base).as_posix())
        self.assertEqual(anchor["kind"], "file")
        self.assertNotIn("symbol", anchor)
        self.assertIn("ENGINE_UNAVAILABLE", self.assert_rejected(
            "mixed", "--step=A1", "--code=api.py", "--code=api.py:Service.start"))

    def test_ambiguous_symbol_and_invalid_config_leave_map_intact(self):
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True)
        (self.source / "other.py").write_text("def elsewhere(): pass\n", encoding="utf8")
        with (self.source / "api.py").open("a", encoding="utf8") as f:
            f.write("class Other:\n    def start(self): pass\n")
        (self.source / "board.ioc").write_text("Used=Missing\nDuplicate=1\nDuplicate=2\n", encoding="utf8")
        for ref, reason in (("api.py:start", "多个同名定义"), ("api.py:elsewhere", "找不到"),
                            ("board.ioc:Missing", "missing"), ("board.ioc:Duplicate", "ambiguous")):
            with self.subTest(ref=ref):
                self.assertIn(reason, self.assert_rejected("mixed", "--step=A1", "--code=api.py", "--code", ref))

    def test_git_add_module_status_and_worktask_verify(self):
        (self.source / "orders.py").write_text("def submit(): return 1\n", encoding="utf8")
        (self.source / "board.ioc").write_text("USART1.BaudRate=9600\n", encoding="utf8")
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True)
        subprocess.run(["git", "-C", str(self.repo), "add", "src"], check=True)
        subprocess.run(["git", "-C", str(self.repo), "-c", "user.name=Fixture", "-c", "user.email=test@localhost",
                        "commit", "-qm", "fixture"], check=True)
        # Dispatch copies the external map into a separate task bound to the same non-dot source root.
        self.doc["stages"][0]["nodes"] = [dict(id="A1", title="订单", what="提交", code=["api.py"],
                                              anchors=[dict(id="a1", kind="file", file="src/api.py")])]
        self.map.write_text(json.dumps(self.doc), encoding="utf8")
        result = self.command("add-module", "--id=orders", "--name=订单", "--step=A1", "--code=orders.py")
        self.assertEqual(result.returncode, 0, result.stderr)
        result = self.add("order-submit", "--code=board.ioc:USART1.BaudRate", "--code=orders.py:submit")
        self.assertEqual(result.returncode, 0, result.stderr)

        def task(*args):
            result = subprocess.run([sys.executable, "-X", "utf8", str(SCRIPT.with_name("worktask.py")), *args],
                                    env=self.env, capture_output=True, encoding="utf8", timeout=60)
            self.assertEqual(result.returncode, 0, result.stderr)
            return json.loads(result.stdout)

        info = task("create", "--repo", str(self.repo), "--map", str(self.map))
        self.map = Path(info["map"])
        self.env.update(ARCHMAP_TASK_MAP=info["map"], ARCHMAP_TASK_REPO=info["repo"])
        status = self.command("anchors", "status")
        self.assertEqual(status.returncode, 0, status.stderr)
        rows = [row for row in json.loads(status.stdout) if row["owner_id"] in ("orders", "order-submit")]
        proof = task("verify", "--task", str(Path(info["repo"]).parent))
        self.assertEqual(proof["issues"], [])
        self.assertEqual([(r["owner_id"], r["anchor_id"], r["status"]) for r in rows],
                         [("orders", "a1", "verified"), ("order-submit", "a1", "verified"),
                          ("order-submit", "a2", "verified")])
        doc = json.loads(self.map.read_bytes())
        self.assertEqual(doc["stages"][0]["nodes"][0]["modules"], ["orders"])
        orders, submit = doc["modules"][-2:]
        self.assertEqual(orders["code"], ["orders.py"])
        self.assertEqual(submit["code"], ["board.ioc:USART1.BaudRate", "orders.py:submit"])
        anchors = orders["anchors"] + submit["anchors"]
        self.assertEqual([(a["kind"], a["file"], a.get("symbol")) for a in anchors],
                         [("file", "src/orders.py", None), ("config", "src/board.ioc", "USART1.BaudRate"),
                          ("symbol", "src/orders.py", "submit")])
        self.assertEqual({a.get("last_verified_commit") for a in anchors}, {info["base"]})

    def test_reject_colliding_retired_and_invalid_ids(self):
        for mid in ("old", "gone", "A1", "-invalid", "has space", "字母", "full１", "has_underscore", ""):
            with self.subTest(mid=mid):
                self.assert_rejected(mid)
        self.assert_rejected("valid", "--name", "  ")

    def test_reject_bad_code_and_steps_atomically(self):
        for ref in ("missing.py", "api.py:unknown", "../src/api.py", str(self.source / "api.py"),
                    "C:/outside.py", "C:outside.py", "api.py:", "api.py:..."):
            with self.subTest(ref=ref):
                self.assert_rejected("valid", "--step", "A1", "--code", "api.py", "--code", ref)
        self.assertIn("A99", self.assert_rejected("valid", "--step", "A1", "--step", "A99"))

    def test_reject_link_outside_source_root(self):
        outside = self.repo / "other"
        outside.mkdir()
        (outside / "private.txt").write_text("outside", encoding="utf8")
        alias = self.source / "link"
        ref = "link/private.txt"
        if os.name != "nt":
            alias.symlink_to(outside, target_is_directory=True)
        else:
            import _winapi
            try:
                _winapi.CreateJunction(str(outside), str(alias))
            except PermissionError:
                # A restricted Windows process can still exercise the real All Users redirect.
                users = Path.home().parent
                ref = "All Users/Microsoft/Windows/Start Menu/desktop.ini"
                target = users / ref
                if target.resolve().is_relative_to(users) or not target.is_file():
                    raise
                self.map.write_text(json.dumps({**self.doc, "repo": str(users.parent), "root": users.name}),
                                    encoding="utf8")
        self.assertIn("Path escapes workspace", self.assert_rejected("valid", "--code", ref))

    def test_write_bound_to_task_map_and_repo(self):
        self.assertIn("--repo", self.assert_rejected("valid", "--repo", str(self.repo)))
        self.env["ARCHMAP_TASK_REPO"] = str(self.repo)
        self.assertIn("WORKSPACE_MISMATCH", self.assert_rejected("valid"))
        self.env["ARCHMAP_TASK_MAP"] = str(self.map)
        self.env["ARCHMAP_CBM"] = str(self.base / "absent.exe")
        result = self.add("valid", "--code", "api.py")
        self.assertEqual(result.returncode, 0, result.stderr)
        anchor, = json.loads(self.map.read_bytes())["modules"][-1]["anchors"]
        self.assertEqual(anchor, {"id": "a1", "kind": "file", "file": "src/api.py"})

    def test_concurrent_adds_keep_distinct_modules_and_recheck_ids(self):
        # Hold each writer in the final save window to exercise actual cross-process serialization.
        worker = (
            "import archmap, time\n"
            "real_save = archmap.save\n"
            "def delayed_save(path, data):\n"
            "    time.sleep(0.3)\n"
            "    real_save(path, data)\n"
            "archmap.save = delayed_save\n"
            "archmap.main()\n"
        )
        processes = [
            subprocess.Popen(
                [sys.executable, "-X", "utf8", "-c", worker, "--map", str(self.map),
                 "add-module", "--id", mid, "--name", mid, "--step", "A1"],
                cwd=SCRIPT.parent, env=self.env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf8",
            )
            for mid in ("one", "one", "two", "three")
        ]
        errors = []
        for process in processes:
            _, stderr = process.communicate(timeout=30)
            if process.returncode:
                errors.append(stderr)
        self.assertEqual(len(errors), 1, errors)
        self.assertIn("已存在 ID one", errors[0])
        doc = json.loads(self.map.read_bytes())
        self.assertCountEqual([m["id"] for m in doc["modules"]], ["old", "one", "two", "three"])
        self.assertCountEqual(doc["stages"][0]["nodes"][0]["modules"], ["old:读", "one", "two", "three"])


if __name__ == "__main__":
    unittest.main()
