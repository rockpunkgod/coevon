import copy
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from types import SimpleNamespace
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1] / "scripts"
sys.path.insert(0, str(SCRIPTS))
import anchors
import archmap
from facts import clangd
from facts.cbm import CBM
from facts.context import FactError, RepoContext, fingerprint, safe_path
from facts.normalize import definitions
import worktask


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args], stderr=subprocess.PIPE)


class WindowCommands(unittest.TestCase):
    def test_business_entry_opens_its_conversation_and_the_graph_can_add_a_module(self):
        win = SCRIPTS.parent / "win"
        page = ET.parse(win / "MainWindow.xaml")
        code = "".join((win / name).read_text(encoding="utf8") for name in ("MainWindow.xaml.cs", "MainWindow.Host.cs"))
        business = page.find(".//{*}Button[@AutomationProperties.Name='提业务需求']")
        # The title-bar entry keeps one look; the page's own main action carries the accent (v3.4 design review, C2).
        self.assertEqual(business.get("Style"), "{StaticResource DefaultButtonStyle}")
        self.assertNotIn("BusinessBtn.Style", code)
        self.assertRegex(code, rf"void {business.get('Click')}\([^)]*\)\s*=>\s*OpenChat\(\"Business\"\);")
        self.assertRegex(code, r"void OpenChat\(string\? mode = null\)\s*\{\s*OpenPane\(ChatTab\);")
        commands = page.find(".//{*}StackPanel[@{http://schemas.microsoft.com/winfx/2006/xaml}Name='GraphCommands']")
        add = commands.find("{*}Button[@AutomationProperties.Name='添加接口模块']")
        self.assertRegex(code, rf"void {add.get('Click')}\([^)]*\)\s*=>\s*await modules\.ShowAddModuleAsync\(\)")
        # Without a map there is nothing to ask for: the entry is hidden and the pane cannot open (v3.4 design review, M8).
        self.assertIn("PaneToggle.IsEnabled = Data != null;", code)
        # Without a project there is no requirement to start; requirements belong to the strict workflow, an extension.
        self.assertIn("BusinessBtn.Visibility = Data != null && strict ? Visibility.Visible : Visibility.Collapsed;", code)
        # Below the map (v3.5 drill-down) the map's own commands do not apply, so they hide there too.
        self.assertIn('var below = Drilling && view == "graph";', code)
        self.assertIn('var g = view == "graph" && Data != null && !below;', code)
        # Adding a module belongs to the graph page; the row it sits in also shows on the flow page for the requirement switch.
        self.assertEqual(add.get("{http://schemas.microsoft.com/winfx/2006/xaml}Name"), "AddModuleBtn")
        self.assertIn("ZoomBox.Visibility = AllEdgesBtn.Visibility = AddModuleBtn.Visibility = g ?", code)
        self.assertIn('GraphCommands.Visibility = Data != null && view is "graph" or "flow" && !below ?', code)


class HashTests(unittest.TestCase):
    @unittest.skipUnless(os.name == "nt", "Windows sandbox LocalAppData layout")
    def test_sandbox_discovers_user_engine_and_respects_override(self):
        with tempfile.TemporaryDirectory() as folder:
            user = Path(folder)
            private = user / "sandbox" / "AC"
            relative = Path("ArchMap/tools/cbm-0.9.0/codebase-memory-mcp.exe")
            installed = user / "AppData/Local" / relative
            installed.parent.mkdir(parents=True)
            installed.touch()
            # Restoring the real process environment drops empty Git config values on Windows.
            with patch.object(Path, "home", return_value=user), patch.object(
                os, "environ", dict(os.environ, LOCALAPPDATA=str(private), COEVON_CBM="", ARCHMAP_CBM="")
            ):
                self.assertEqual(CBM().exe, installed)
                chosen = user / "configured.exe"
                with patch.dict(os.environ, ARCHMAP_CBM=str(chosen)):
                    self.assertEqual(CBM().exe, chosen)
                    with patch.dict(os.environ, COEVON_CBM=str(installed)):
                        self.assertEqual(CBM().exe, installed)
                sandbox_engine = private / relative
                sandbox_engine.parent.mkdir(parents=True)
                sandbox_engine.touch()
                self.assertEqual(CBM().exe, sandbox_engine)

    def shape(self, src, file="a.py"):
        return definitions(file, src.encode())[0][0]

    def test_python_semantics(self):
        base = 'def f(x):\n    if x:\n        print("a b")\n    return 1\n'
        original = self.shape(base)
        for formatted in (base.replace("f(x)", "f( x )"), base.replace("if x:", "# regular\n    if x:")):
            self.assertEqual(original["body_hash"], self.shape(formatted)["body_hash"])
            self.assertEqual(original["signature_hash"], self.shape(formatted)["signature_hash"])
        for changed in (
            base.replace("a b", "ab"),
            base.replace("    return", "        return"),
            base.replace("return 1", "return 1 # type: ignore"),
        ):
            self.assertNotEqual(original["body_hash"], self.shape(changed)["body_hash"])

    def test_macro(self):
        base = "#define F(x) ((x) + \\\n  2)\n"
        h = self.shape(base, "macro.c")["body_hash"]
        self.assertEqual(h, self.shape(base.replace(" + ", "+"), "macro.c")["body_hash"])
        self.assertNotEqual(h, self.shape(base.replace("2)", "3)"), "macro.c")["body_hash"])
        self.assertNotEqual(h, self.shape("#define F(x) (x)\n+ 2\n", "macro.c")["body_hash"])

    def test_punctuation_in_comments_and_tool_directives(self):
        for file, code, prefix, directive in [
            ("test.py", "def f():\n    return 1 COMMENT\n", "# ", "type: ignore"),
            ("test.cpp", "int f(){\n    return 1; COMMENT\n}\n", "// ", "NOLINT(readability-magic-numbers)"),
        ]:
            with self.subTest(file=file):
                def body(comment):
                    return self.shape(code.replace("COMMENT", comment), file)["body_hash"]
                for ordinary in ("looks good!", "ask dev@example.org", "@owner", "! important"):
                    self.assertEqual(body(""), body(prefix + ordinary))
                self.assertNotEqual(body(""), body(prefix + directive))

    def test_graph_edges_preserve_evidence_and_topology(self):
        details = {"evidence": "compiler", "certainty": "unknown", "source": {"line": 9},
                   "ref": "src/io.c", "evidence_details": [{"evidence": "manual"}]}
        doc = {"stages": [{"id": "A", "nodes": [{"id": "A1"}, {"id": "A2"}]}],
               "links": [{"from": "A", "to": "B1", "label": "交接", **details},
                         {"from": "B1", "to": "B2"}],
               "loops": [{"from": "B2", "to": "A", "label": "重试", **details}]}
        modern = {"how": "用", "auto": True, "legacy": False, "at": "src/io.c:9"}
        edges = archmap.graph_edges(doc, {"A1": {"port": modern, "bus": {"how": "写", "auto": True}}})
        for e in [e for e in edges if e.get("label") in ("交接", "重试")]:
            for field, value in details.items():
                self.assertEqual(e["evidence_source" if field == "source" else field], value)
        self.assertEqual([(e["source"], e["target"]) for e in edges if e["kind"] == "loop"], [("B2", "A1")])
        self.assertEqual(archmap.trace(edges, "A2"), {"B1": 1, "B2": 2})
        plain = next(e for e in edges if e["source"] == "B1")
        self.assertEqual((plain["evidence"], plain["certainty"], plain["legacy"]), ("manual", "resolved", False))
        uses = [e for e in edges if e.get("auto") and e["label"] == "用"]
        self.assertEqual(len(uses), 2)
        for edge in uses:
            self.assertEqual((edge["evidence"], edge["certainty"], edge["legacy"], edge["at"]),
                             ("adapter", "inferred", False, modern["at"]))
        self.assertTrue(next(e for e in edges if e["target"] == "bus")["legacy"])

    def test_path_rejection(self):
        for name in ("../f", "C:/x", "/etc", "a\\b", "D:foo"):
            with self.assertRaises(FactError):
                safe_path(Path.cwd(), name)


class Checkout(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name) / "one" / "project"
        self.repo.mkdir(parents=True)
        git(self.repo, "init", "-q")
        git(self.repo, "config", "user.name", "Contract Test")
        git(self.repo, "config", "user.email", "test@localhost")
        self.put("src/a.py", "from b import callee\n\ndef example():\n    return callee()\n")
        self.put("src/b.py", "def callee():\n    return 2\n")
        self.doc = {
            "schema": 2,
            "project": "contract",
            "root": "src",
            "stages": [
                {
                    "id": "A",
                    "name": "A",
                    "nodes": [{"id": "A1", "title": "调用", "what": "调用", "code": ["a.py:example"]}],
                }
            ],
            "modules": [],
            "history": [],
        }
        self.put("docs/arch-map.json", json.dumps(self.doc))
        git(self.repo, "add", ".")
        git(self.repo, "commit", "-qm", "base")
        self.ctx = RepoContext.open(self.repo, "src")
        self.engine = CBM()
        self.addCleanup(self.engine.close)

    def put(self, f, text):
        path = self.repo / f
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf8")
        return path

    def refresh(self):
        r = self.engine.refresh(RepoContext.open(self.repo, "src"))
        self.assertIsNotNone(r["snapshot"], r)
        return self.engine.snapshot

    def test_graph_and_snapshot(self):
        s = self.refresh()
        locate = self.engine.locate(s, {"symbol": "example"})["data"]
        self.assertEqual(locate[0]["file"], "src/a.py")
        self.assertEqual(self.engine.symbols_in_file(s, "src/b.py")["data"][0]["qualified_name"], "callee")
        self.assertTrue(self.engine.callees(s, locate[0])["data"])
        target = self.engine.locate(s, {"symbol": "callee"})["data"][0]
        self.assertTrue(self.engine.callers(s, target)["data"])
        self.assertTrue(self.engine.impact(s, locate[0], "both", 3, 1)["data"]["truncated"])
        self.assertEqual(self.engine.impact(s, locate[0], "bad")["error"]["code"], "INVALID_ARGUMENT")
        self.assertEqual(git(self.repo, "status", "--porcelain", "--ignored"), b"")
        other = Path(self.tmp.name) / "two/project"
        other.parent.mkdir()
        git(self.repo, "worktree", "add", "--detach", str(other), "HEAD")
        self.assertEqual(self.ctx.commit, RepoContext.open(other).commit)
        self.put("src/new.py", "def example(): pass\n")
        self.assertEqual(self.engine.locate(s, {"symbol": "example"})["error"]["code"], "SOURCE_CHANGED")
        second = CBM()
        try:
            other_snapshot = second.refresh(RepoContext.open(other, "src"))["snapshot"]
            self.assertIsNotNone(other_snapshot)
            self.assertNotEqual(other_snapshot["index_id"], s["index_id"])
            self.assertEqual(second.locate(s, {"symbol": "example"})["error"]["code"], "INDEX_STALE")
        finally:
            second.close()
        new = self.refresh()
        self.assertNotEqual(s["worktree_fingerprint"], new["worktree_fingerprint"])
        self.assertEqual(self.engine.locate(new, {"symbol": "example"})["error"]["code"], "AMBIGUOUS")

    def test_refresh_failure(self):
        original = self.engine.index_graph

        def mutate(scope):
            original(scope)
            self.put("src/new.py", "x=1\n")

        with patch.object(self.engine, "index_graph", mutate):
            self.assertEqual(self.engine.refresh(self.ctx)["error"]["code"], "SOURCE_CHANGED")
            self.assertIsNone(self.engine.snapshot)
        self.refresh()
        with patch.object(self.engine, "cli", side_effect=FactError("TIMEOUT", "expired", True)):
            self.assertEqual(self.engine.refresh(self.ctx)["error"]["code"], "TIMEOUT")
            self.assertIsNone(self.engine.snapshot)

    def test_one_hop_candidates_can_be_selected(self):
        self.put("src/other.py", "def callee(): return 0\n")
        snap = self.refresh()
        for operation in (self.engine.callers, self.engine.callees):
            result = operation(snap, {"symbol": "callee"})
            self.assertEqual((result["status"], result["error"]["code"]), ("partial", "AMBIGUOUS"))
            self.assertEqual([s["file"] for s in result["data"]], ["src/b.py", "src/other.py"])
            selected = operation(snap, result["data"][0])
            self.assertEqual(selected["status"], "ok")
            self.assertIsInstance(selected["data"], list)
        target = self.engine.callers(snap, {"file": "src/b.py", "symbol": "callee"})
        self.assertEqual(target["data"][0]["from"]["qualified_name"], "example")

    def test_touched_migrated_symbol_and_unmapped_homonym(self):
        code = "class One:\n    def edit(self):\n        return 1\n\nclass Two:\n    def edit(self):\n        return 2\n"
        self.put("src/a.py", code)
        git(self.repo, "add", "src/a.py")
        git(self.repo, "commit", "-qm", "two definitions")
        self.doc["stages"][0]["nodes"][0]["code"] = ["a.py:One.edit"]
        self.refresh()
        anchors.confirm(self.doc, "A1", self.engine, "migrate")
        map_path = self.repo / "docs/arch-map.json"
        for both in (False, True):
            changed = code.replace("return 1", "return 3")
            self.put("src/a.py", changed.replace("return 2", "return 4") if both else changed)
            hit, unmapped, _ = archmap.touched(map_path, self.doc, None)
            self.assertIn("One.edit", hit["A1"][1])
            self.assertEqual(unmapped, ["src/a.py: edit"] if both else [])

    def test_lost_overload_and_single_signature_edit(self):
        code = ("int f(int n){return 1;}\nint f(double n){return 1;}\nint g(int n){return 2;}\n"
                "int cross(int n){return 4;}\n")
        self.put("src/over.cpp", code)
        self.put("src/other.cpp", "int cross(double n){return 4;}\n")
        git(self.repo, "add", "src/over.cpp", "src/other.cpp")
        git(self.repo, "commit", "-qm", "overload baseline")
        self.refresh()
        owner = self.doc["stages"][0]["nodes"][0]
        owner["code"] = ["over.cpp:f", "over.cpp:g", "over.cpp:cross"]
        f = self.engine.find({"file": "src/over.cpp", "symbol": "f"})
        chosen = next(s for s in f if s["range"]["start_line"] == 1)
        anchors.confirm(self.doc, "A1", self.engine, "migrate", {"a1": dict(chosen, symbol="f")})
        f_base, g_base, cross_base = owner["anchors"]
        self.put("src/over.cpp", "int f(double n){return 1;}\nint g(long n){return 2;}\n")
        self.refresh()
        for saved in (True, False):
            for anchor, status in ((f_base, "ambiguous"), (g_base, "changed"), (cross_base, "ambiguous")):
                base = dict(anchor)
                if not saved:
                    base.pop("overload_count", None)  # pre-existing schema 2 anchor
                diag = anchors.diagnose("A1", base, self.engine)
                self.assertEqual(diag["status"], status, diag)
                if status == "changed":
                    self.assertIn("signature_changed", diag["flags"])
                else:
                    self.assertEqual(len(diag["candidate"]), 1)
        with self.assertRaises(FactError):
            anchors.confirm(self.doc, "A1", self.engine, "accept")
        self.assertEqual(f_base["signature_hash"], chosen["signature_hash"])

    def test_rename_with_new_body_uses_only_nonempty_call_context(self):
        self.refresh()
        anchors.confirm(self.doc, "A1", self.engine, "migrate")
        owner = self.doc["stages"][0]["nodes"][0]
        original = copy.deepcopy(owner["anchors"][0])
        self.put("src/a.py", "from b import callee\ndef renamed(): return 1 + callee()\n"
                             "def unrelated(): return 3\n")
        self.refresh()
        diag = anchors.diagnose("A1", original, self.engine)
        self.assertEqual(diag["status"], "ambiguous", diag)
        self.assertEqual([s["qualified_name"] for s in diag["candidate"]], ["renamed"])
        with self.assertRaises(FactError):
            anchors.confirm(self.doc, "A1", self.engine, "accept")
        self.assertEqual(original, owner["anchors"][0])
        empty = anchors.diagnose("A1", dict(original, relations_hash=anchors.EMPTY_RELATIONS), self.engine)
        self.assertIsNone(empty["candidate"])
        anchors.confirm(self.doc, "A1", self.engine, "accept", {"a1": {"file": "src/a.py", "symbol": "renamed"}})
        self.assertEqual(owner["code"], ["a.py:renamed"])

    def test_migrate_config_labels(self):
        files = {"board.dtsi": "port: device {};\n", "startup.asm": "reset:\n",
                 "board.dts": "port: device {};\n", "startup.s": "reset:\n"}
        owner = self.doc["stages"][0]["nodes"][0]
        owner["code"] = [f"{f}:{text.split(':')[0]}" for f, text in files.items()]
        for f, text in files.items():
            self.put("src/" + f, text)
        self.refresh()
        anchors.confirm(self.doc, "A1", self.engine, "migrate")
        self.assertEqual([a["kind"] for a in owner["anchors"]], ["config"] * len(files))
        self.put("src/startup.asm", "different:\n")
        self.refresh()
        self.assertEqual(anchors.diagnose("A1", owner["anchors"][1], self.engine)["status"], "missing")

    def test_command_errors_retain_request_identity(self):
        def run(repo, *args):
            env = dict(os.environ, ARCHMAP_TASK_REPO=str(repo))
            p = subprocess.run([sys.executable, str(SCRIPTS / "archmap.py"), *args, "--repo", str(repo)],
                               cwd=repo, capture_output=True, env=env)
            result = json.loads(p.stdout)
            self.assertEqual(p.returncode, int(result["status"] != "ok"), p.stderr)
            return result

        for args in (["facts", "locate", "--database", "missing"],
                     ["facts", "refresh", "--root", "../outside"],
                     ["facts", "locate", "--file", "src/a.py", "--symbol", "absent"],
                     ["clangd-check", "--file", "src/a.c", "--database", "absent.json",
                      "--driver", "absent", "--clangd", "absent"]):
            result = run(self.repo, *args)
            self.assertEqual(result["status"], "error")
            self.assertIsNone(result["snapshot"])
            self.assertEqual(result["request"]["repo_path"], str(self.repo))
            self.assertEqual(result["request"]["commit"], self.ctx.commit)
        plain = Path(self.tmp.name)
        result = run(plain, "facts", "refresh", "--root", "absent")
        self.assertEqual(result["request"]["repo_path"], str(plain))
        self.assertIsNone(result["request"]["commit"])
        self.assertIsNone(result["snapshot"])
        good = run(self.repo, "facts", "locate", "--symbol", "example")
        self.assertEqual(good["status"], "ok")
        self.assertEqual(good["snapshot"]["commit"], self.ctx.commit)

    def test_clangd_success_binds_compiler_reply_to_checkout(self):
        # Only the native compiler responses are simulated. Read the database and Git checkout
        # and calculate the snapshot just as a real compiler probe would.
        tu = self.put("src/board.c", "int pin(void) { return 3; }\n")
        tools = Path(self.tmp.name) / "toolchain"
        tools.mkdir()
        driver, server = tools / "arm-none-eabi-gcc.exe", tools / "clangd.exe"
        driver.write_bytes(b"driver fixture")
        server.write_bytes(b"server fixture")
        db = self.put("compile_commands.json", json.dumps([
            dict(file=str(tu), directory=str(self.repo), arguments=[str(driver), "-mcpu=cortex-m3", "-c", str(tu)])
        ]))
        args = SimpleNamespace(repo=str(self.repo), file="src/board.c", driver=str(driver), clangd=str(server),
                               database=str(db), line=None, column=1)
        real_run = subprocess.run

        def compiler_or_git(argv, **kwargs):
            if argv[0] in (str(driver), str(server)):
                return subprocess.CompletedProcess(argv, 0, b"fixture version\n", b"Compile command from CDB\n")
            return real_run(argv, **kwargs)

        with patch.object(subprocess, "run", side_effect=compiler_or_git), patch.object(clangd, "lsp", return_value=([], [])):
            result = clangd.check(args)
        self.assertEqual(result["status"], "ok")
        self.assertEqual(result["request"]["repo_path"], str(self.repo))
        self.assertEqual(result["snapshot"]["commit"], self.ctx.commit)
        self.assertIsNotNone(result["snapshot"]["build_context_fingerprint"])

    def test_migrate_drift(self):
        self.refresh()
        anchors.confirm(self.doc, "A1", self.engine, "migrate")
        owner = self.doc["stages"][0]["nodes"][0]
        base = copy.deepcopy(owner["anchors"][0])
        self.assertEqual(base["last_verified_commit"], self.ctx.commit)

        def row():
            self.refresh()
            return anchors.diagnose("A1", base, self.engine)

        self.assertEqual(row()["status"], "verified")
        self.put("src/a.py", "from b import callee\n\ndef example( ):\n    return callee( ) # note\n")
        self.assertEqual(row()["status"], "verified")
        git(self.repo, "mv", "src/a.py", "src/moved.py")
        self.assertEqual(row()["status"], "relocated")
        self.put("src/moved.py", "def example(n=3):\n    return n+4\n")
        drift = row()
        self.assertEqual(drift["status"], "changed")
        self.assertTrue(
            {"moved", "body_changed", "signature_changed", "relations_changed"} <= set(drift["flags"])
        )
        (self.repo / "src/moved.py").unlink()
        self.assertEqual(row()["status"], "missing")
        owner["code"] = ["else.py"]
        self.assertIn("conflict", anchors.diagnostics(self.doc, self.repo, "src", self.engine)[0]["flags"])
        owner["code"] = ["a.py:example"]
        with patch.object(os, "environ", dict(os.environ, COEVON_CBM="", ARCHMAP_CBM=str(self.repo / "absent.exe"))):
            self.assertEqual(anchors.diagnostics(self.doc, self.repo, "src")[0]["status"], "unverified")

    def test_overloads_and_symbol_rename(self):
        self.put("src/over.cpp", "int f(int i){return i;}\nint f(double i){return 1;}\n")
        snap = self.refresh()
        found = self.engine.locate(snap, dict(symbol="f", file="src/over.cpp"))
        self.assertEqual(found["error"]["code"], "AMBIGUOUS")
        sigs = {s.get("signature_hash") for s in found["data"]}
        self.assertEqual(len(sigs), 2)
        self.assertNotIn(None, sigs)
        chosen = self.engine.locate(
            snap, dict(symbol="f", file="src/over.cpp", signature_hash=next(iter(sigs)))
        )
        self.assertEqual(len(chosen["data"]), 1)
        anchors.confirm(self.doc, "A1", self.engine, "migrate")
        base = self.doc["stages"][0]["nodes"][0]["anchors"][0]
        self.assertIsNone(base["last_verified_commit"])
        src = self.repo / "src/a.py"
        src.write_text(src.read_text().replace("example", "renamed"))
        self.refresh()
        drift = anchors.diagnose("A1", base, self.engine)
        self.assertIn("moved", drift["flags"])
        self.assertEqual(drift["candidate"]["symbol"], "renamed")

    def test_cancel_timeout_and_stale_index(self):
        import threading

        event = threading.Event()
        event.set()
        self.engine.cancel = event
        self.assertEqual(self.engine.refresh(self.ctx)["error"]["code"], "CANCELLED")
        self.engine.cancel = None
        self.engine.timeout = 0.0001
        self.assertEqual(self.engine.refresh(self.ctx)["error"]["code"], "TIMEOUT")
        self.engine.timeout = 45
        self.put("src/.codebase-memory/graph.db.zst", "unverified")
        self.assertEqual(self.engine.refresh(self.ctx)["error"]["code"], "INDEX_STALE")

    def test_external_task_and_authorized_merge(self):
        with patch.object(worktask, "storage", return_value=Path(self.tmp.name) / "tasks"):
            outside = Path(self.tmp.name) / "external.json"
            self.refresh()
            anchors.confirm(self.doc, "A1", self.engine, "migrate")
            outside.write_text(json.dumps(self.doc), encoding="utf8")
            before = outside.read_bytes()
            info = worktask.create(self.repo, outside)
            task = Path(info["repo"])
            self.assertNotEqual(Path(info["map"]), outside)
            self.assertEqual(json.loads(Path(info["map"]).read_bytes())["repo"], str(task))
            (task / "src/new.py").write_text("def another(): return 1\n")
            proof = worktask.verify(info)
            self.assertEqual(proof["issues"], [])
            worktask.receipt(
                info,
                "accepted",
                dict(
                    head=worktask.head(task),
                    content=proof["content"],
                    delivery=proof["delivery"],
                    map_hash=proof["map_hash"],
                ),
            )
            git(task, "add", "src/new.py")
            git(task, "commit", "-qm", "explicit user commit")
            hold = self.put("hold", "user work")
            with self.assertRaises(ValueError):
                worktask.merge(info)
            hold.unlink()
            result = worktask.merge(info)
            self.assertEqual(result["commit"], worktask.head(task))
            self.assertEqual(worktask.merge(info)["commit"], result["commit"])
            self.assertEqual(outside.read_bytes(), before)
            self.assertTrue((self.repo / "src/new.py").is_file())

    def test_checkout_proof_accepts_only_git_text_line_endings(self):
        git(self.repo, "config", "core.autocrlf", "true")
        other = Path(self.tmp.name) / "eol-checkout"
        git(self.repo, "worktree", "add", "--detach", str(other), "HEAD")
        name = "src/b.py"
        path = other / name
        (self.repo / name).write_bytes(b"def callee():\n    return 2\n")
        path.write_bytes(b"def callee():\r\n    return 2\r\n")

        def proof(repo):
            ctx = RepoContext.open(repo, "src")
            return dict(repo_path=str(repo), root="src", worktree_fingerprint=fingerprint(ctx)[0])

        baseline = proof(self.repo)
        self.assertIn(name, worktask.checkout_line_endings(baseline, proof(other)))
        path.write_bytes(b"def callee():\r\n    return 2\n")
        self.assertIn(name, worktask.checkout_line_endings(baseline, proof(other)))
        path.write_bytes(b"def callee():\r\n    return 3\r\n")
        with self.assertRaisesRegex(ValueError, name):
            worktask.checkout_line_endings(baseline, proof(other))

    def test_draft_never_overwrites(self):
        existing = self.repo / "docs/arch-map.json"
        original = existing.read_bytes()
        cmd = [sys.executable, str(SCRIPTS / "archmap.py"), "draft", "--root", str(self.repo / "src")]
        ps = subprocess.run(cmd, capture_output=True)
        self.assertEqual(json.loads(ps.stdout)["status"], "needs_review")
        self.assertNotEqual(subprocess.run([*cmd, "--out", str(existing)], capture_output=True).returncode, 0)
        self.assertEqual(existing.read_bytes(), original)

    def test_redirect_calls(self):
        self.refresh()
        anchors.confirm(self.doc, "A1", self.engine, "migrate")
        self.put("src/c.py", "def callee():\n    return 2\n")
        self.put("src/a.py", "from c import callee\n\ndef example():\n    return callee()\n")
        self.refresh()
        row = anchors.diagnose("A1", self.doc["stages"][0]["nodes"][0]["anchors"][0], self.engine)
        self.assertIn("relations_changed", row["flags"])
        self.assertNotIn("body_changed", row["flags"])

    def test_legacy_commands(self):
        # CLI operates on this fixture's repository, including when the suite is
        # itself launched from an ArchMap implementation worktree.
        env = {k: v for k, v in os.environ.items() if k not in ("ARCHMAP_TASK_MAP", "ARCHMAP_TASK_REPO")}
        for args in (
            ["check"],
            ["build", "--html"],
            ["where", "A1"],
            ["impact", "A1"],
            ["touched"],
            ["record", "--ids", "A1", "--note", "tested"],
            ["export"],
        ):
            p = subprocess.run(
                [sys.executable, str(SCRIPTS / "archmap.py"), *args], cwd=self.repo, capture_output=True, env=env
            )
            self.assertEqual(p.returncode, 0, (args, p.stderr, p.stdout))
        d = json.loads(p.stdout)
        self.assertEqual(d["resolved"]["anchors"][0]["flags"], ["legacy"])

    def test_invalid_task_inputs_leave_no_worktree(self):
        tasks = Path(self.tmp.name) / "tasks"
        outside = Path(self.tmp.name) / "external.json"
        ignored = self.put(".gitignore", "ignored.json\nignored-root/\n")
        git(self.repo, "add", ignored.name)
        git(self.repo, "commit", "-qm", "ignore map")
        ignored_map = self.put("ignored.json", json.dumps(self.doc))
        self.put("ignored-root/file", "x")
        before = (git(self.repo, "branch", "--list"), git(self.repo, "worktree", "list", "--porcelain"))
        cases = [(self.repo / "missing.json", None), (ignored_map, None), (outside, "{"), (outside, "[]")]
        for root in ("../outside", str(outside.parent), "missing", "src/a.py", "ignored-root", 123):
            cases.append((outside, json.dumps({**self.doc, "root": root})))
        with patch.object(worktask, "storage", return_value=tasks):
            for path, content in cases:
                with self.subTest(path=path, content=content):
                    if content is not None:
                        path.write_text(content, encoding="utf8")
                    with self.assertRaises((ValueError, OSError, FactError)):
                        worktask.create(self.repo, path)
                    self.assertFalse(tasks.exists() and any(tasks.iterdir()))
                    self.assertEqual(before, (git(self.repo, "branch", "--list"), git(self.repo, "worktree", "list", "--porcelain")))
            untracked = self.put("untracked.json", json.dumps(self.doc))
            with self.assertRaises(ValueError):
                worktask.create(self.repo, untracked)
            self.assertFalse(tasks.exists() and any(tasks.iterdir()))
            self.assertEqual(before, (git(self.repo, "branch", "--list"), git(self.repo, "worktree", "list", "--porcelain")))

    def test_valid_task_maps(self):
        outside = Path(self.tmp.name) / "external.json"
        outside.write_text(json.dumps({**self.doc, "root": str(self.repo / "src")}), encoding="utf8")
        with patch.object(worktask, "storage", return_value=Path(self.tmp.name) / "tasks"):
            for path in (self.repo / "docs/arch-map.json", outside):
                info = worktask.create(self.repo, path)
                task = Path(info["repo"])
                self.assertEqual(info["root"], "src")
                self.assertEqual(worktask.head(task), worktask.head(self.repo))
                self.assertTrue((task / "src/a.py").is_file())
                self.assertEqual(json.loads(Path(info["map"]).read_bytes())["root"], "src")

    def test_task_resolves_redirected_paths(self):
        alias = Path(self.tmp.name) / "redirect"
        try:
            if os.name == "nt":
                subprocess.check_output(["cmd", "/c", "mklink", "/J", str(alias), str(self.repo)], stderr=subprocess.PIPE)
            else:
                alias.symlink_to(self.repo, target_is_directory=True)
        except (OSError, subprocess.CalledProcessError) as exc:
            self.skipTest(f"Directory redirect unavailable: {exc}")
        outside = Path(self.tmp.name) / "external.json"
        outside.write_text(json.dumps({**self.doc, "root": str(alias / "src")}), encoding="utf8")
        with patch.object(worktask, "storage", return_value=Path(self.tmp.name) / "tasks"):
            info = worktask.create(self.repo, outside)
            self.assertEqual(info["root"], "src")
            self.assertEqual(json.loads(Path(info["map"]).read_bytes())["root"], "src")
            info = worktask.create(self.repo, alias / "docs/arch-map.json")
            self.assertEqual(Path(info["map"]), Path(info["repo"]) / "docs/arch-map.json")

    def test_worktree_audit(self):
        with patch.object(worktask, "storage", return_value=Path(self.tmp.name) / "tasks"):
            mapfile = self.repo / "docs/arch-map.json"
            dirty = self.put("untracked", "x")
            with self.assertRaises(ValueError):
                worktask.create(self.repo, mapfile)
            dirty.unlink()
            info = worktask.create(self.repo, mapfile)
            task = Path(info["repo"])
            start = worktask.checkpoint(info)
            git(task, "mv", "src/a.py", "src/moved.py")
            git(task, "commit", "-qm", "agent commit")
            a = worktask.checkpoint(info, start["token"])
            self.assertEqual(a["changed"], ["src/a.py", "src/moved.py"])
            (task / "src/b.py").unlink()
            (task / "new.txt").write_text("x")
            b = worktask.checkpoint(info, a["token"])
            self.assertEqual(b["changed"], ["new.txt", "src/b.py"])
            self.assertEqual(set(b["net"]), {"src/a.py", "src/moved.py", "src/b.py", "new.txt"})
            self.assertTrue((self.repo / "src/a.py").is_file())
            self.assertEqual(worktask.verify(info)["issues"][0]["status"], "unverified")
            self.assertEqual(git(self.repo, "status", "--porcelain"), b"")


if __name__ == "__main__":
    unittest.main()
