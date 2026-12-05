"""Replay legacy and native publishing in the same temporary project and compare user-visible files."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/archmap.py"


def main(executable):
    old = [sys.executable, "-X", "utf8", str(SCRIPT)]
    new = [str(executable.resolve())]
    with tempfile.TemporaryDirectory() as tmp:
        scratch = Path(tmp)
        repo = scratch / "工作区"
        repo.mkdir()
        path = repo / "docs" / "arch-map.json"
        env = dict(os.environ, PYTHONUTF8="1", PYTHONDONTWRITEBYTECODE="1",
                   ARCHMAP_ACTIVITY_ROOT=str(scratch / "activity"), ARCHMAP_DATA_DIR=str(scratch / "data"))

        def run(exe, args, expect=0):
            result = subprocess.run([*exe, "--map", str(path), *args], cwd=repo, env=env,
                                    text=True, encoding="utf-8", capture_output=True)
            assert result.returncode == expect, (args, result.returncode, result.stdout, result.stderr)
            return result.stdout

        opts = ["init", "--project", "验收 <&>", "--root", "."]
        run(old, opts)
        initial = json.loads(path.read_bytes())
        path.unlink()
        run(new, opts)
        assert initial == json.loads(path.read_bytes())
        before = path.read_bytes()
        run(new, opts, 1)
        assert before == path.read_bytes()
        (repo / "app.py").write_text("def process():\n    return 1\n", encoding="utf-8")
        initial["stages"] = [{"id":"A","main":True,"lane":"main","name":"订单","nodes":[
            {"id":"A2","title":"接入","what":"处理订单","code":["app.py:process"],"modules":["db:读"]}]}]
        initial["modules"] = [{"id":"db","name":"数据库","kind":"外设","what":"保存 \u003c/script> 片段","group":"存储"}]
        payload = json.dumps(initial, ensure_ascii=False, indent=2).encode("utf-8")
        path.write_bytes(payload)
        for cmd in [["init","-q","-b","work"],["config","user.name","test"],["config","user.email","test@localhost"],
                    ["add","."],["commit","-qm","baseline"]]:
            subprocess.run(["git",*cmd],cwd=repo,check=True,capture_output=True)
        md = path.with_suffix(".md")
        html = path.with_suffix(".html")

        def snapshot(exe):
            run(exe, ["build","--html"])
            m = md.read_text(encoding="utf-8")
            m = m.replace(f'python "{SCRIPT}"', '"ARCHMAP"').replace(f'"{executable.resolve()}"','"ARCHMAP"')
            h = html.read_text(encoding="utf-8")
            blob = json.loads(re.search(r'<script type="application/json" id="arch-data">(.*?)</script>',h,re.S).group(1))
            assert blob["modules"] == initial["modules"]
            assert "<title>验收 &lt;&amp;" in h
            exported=json.loads(run(exe,["export"]))
            for key in ["anchors","problems","team","links","edges","traces"]:
                assert key in exported["resolved"]
            args=["record","--ids","A2,db","--note","履约完成","--by","测试","--rev","demo"]
            run(exe,args)
            change = json.loads(path.read_bytes())["history"][-1]
            del change["at"]
            path.write_bytes(payload)
            return m, blob, exported, change

        a,b=snapshot(old),snapshot(new)
        assert a[0]==b[0], __import__("difflib").unified_diff(a[0].splitlines(),b[0].splitlines())
        for k in ["stages","modules","module_links","edges","project","rules"]:
            assert a[1][k]==b[1][k], k
        for k in ["problems","links","edges","traces","team"]:
            assert a[2]["resolved"][k]==b[2]["resolved"][k], (k,a[2]["resolved"][k],b[2]["resolved"][k])
        assert a[2]["revision"]==b[2]["revision"]
        assert a[3]==b[3]
        old_ids=run(old,["touched","--ids-only"])
        (repo/"app.py").write_text("def process():\n    return 2\n", encoding="utf-8")
        assert run(old,["touched","--ids-only"])==run(new,["touched","--ids-only"])=="A2\n"
        assert old_ids != "A2\n"
        print("init, duplicate guard, native command links, Markdown, offline HTML data, export, revision, history, touched matched",
              hashlib.sha256(executable.read_bytes()).hexdigest())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    main(parser.parse_args().exe)
