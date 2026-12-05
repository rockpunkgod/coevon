"""Run legacy/Rust writers on one disposable Windows map and compare bytes and conflicts."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def digest(path):
    return hashlib.sha256(os.fsencode(os.path.normcase(str(path.resolve()))) + b"\0" + path.read_bytes()).hexdigest()


def verify(executable):
    src = Path(__file__).resolve().parents[2] / "scripts" / "archmap.py"
    legacy = [sys.executable, "-X", "utf8", str(src)]
    rust = [str(executable.resolve())]
    initial = json.dumps({"schema": 2, "project": "UTF-8 传感器", "stages": [
        {"id": "A", "nodes": [{"id": "A1", "code": ["app.py:read"], "title": "读取", "unknown": ["保持"]}]}],
        "vendor": {"custom": True}}, ensure_ascii=False).encode("utf-8")
    cases = [
        ("set-criteria", {"step": "A1", "criteria": {"budget": " 50 ms ", "io": " 输入/输出 "}}, 0),
        ("bind-tests", {"step": "A1", "tests": [" a::b ", "a::b", "c::d"]}, 0),
        ("set-criteria", {"step": "A1", "criteria": {"unknown": "target"}}, 1),
        ("bind-tests", {"step": "A1", "tests": "a::b"}, 1),
        ("bind-tests", {"step": "gone", "tests": []}, 1),
        ("decision", {"ids": ["X"], "agent": "QA", "question": "Q", "answer": "A"}, 1),
        ("decision", {"ids": ["A1"], "agent": "QA", "question": "Q", "answer": "A",
                      "options": ["A","B"], "question_id": "q-1"}, 0),
    ]
    with tempfile.TemporaryDirectory() as directory:
        base = Path(directory).resolve()
        root = base / "repo"
        path = root / "docs/arch-map.json"
        path.parent.mkdir(parents=True)
        env = dict(os.environ, LOCALAPPDATA=str(base / "state"), ARCHMAP_ACTIVITY_ROOT=str(base / "events"), PYTHONUTF8="1")
        for k in ("ARCHMAP_TASK_REPO","ARCHMAP_TASK_MAP"):
            env.pop(k, None)

        def call(tool, act, data, revision=None, context=None, direct=False):
            args = [*tool,"--map",str(path),act,"--expected", revision or digest(path), "--data", json.dumps(data, ensure_ascii=False)]
            p = subprocess.Popen(args, cwd=root, env=env | (context or {}), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            return p if direct else wait(p)

        def wait(p):
            out,err = p.communicate(timeout=30)
            return p.returncode,out.decode("utf8").strip(),err.decode("utf8").strip()

        for act, data, rc in cases:
            results=[]
            for tool in (legacy, rust):
                path.write_bytes(initial)
                before=digest(path)
                status,revision,error=call(tool,act,data)
                assert status == rc,(act, status, error)
                if rc:
                    assert digest(path) == before
                    result=(status,error)
                elif act == "decision":
                    assert digest(path)==revision
                    saved=json.loads(path.read_bytes())
                    entry=saved["history"][0]
                    stamp=entry.pop("at")
                    assert datetime.datetime.fromisoformat(stamp).utcoffset() == datetime.timedelta(0)
                    result=saved
                    assert call(tool,act,data) == (0,revision,"")
                    assert call(tool,act,data|{"answer":"B"}) == (1,"","问题已有其他回答")
                else:
                    assert digest(path)==revision
                    result=(revision,path.read_bytes())
                results.append(result)
            assert results[0] == results[1],(act,results)

        for tool in (legacy,rust):
            path.write_bytes(initial)
            assert call(tool,"bind-tests",{"step":"A1","tests":[]},revision="0"*64) == (1,"","地图已切换或已变更，请重新打开")
            other = base / "other"
            other.mkdir(exist_ok=True)
            frozen = other / "map.json"
            frozen.write_bytes(initial)
            args={"step":"A1","tests":[]}
            assert call(tool,"bind-tests",args,context={"ARCHMAP_TASK_REPO":str(other)}) == (1,"","WORKSPACE_MISMATCH: 只能写任务地图")
            assert call(tool,"bind-tests",args,context={"ARCHMAP_TASK_REPO":str(root),"ARCHMAP_TASK_MAP":str(frozen)}) == (1,"","WORKSPACE_MISMATCH: 编辑命令只绑定当前任务地图")
            assert call(tool,"bind-tests",args,context={"ARCHMAP_TASK_REPO":str(other),"ARCHMAP_TASK_MAP":str(path)})[0]==0

        sys.path.insert(0,str(src.parent))
        import archmap
        old_ld = os.environ.get("LOCALAPPDATA")
        os.environ["LOCALAPPDATA"]=env["LOCALAPPDATA"]
        try:
            path.write_bytes(initial)
            with archmap.module_write_lock(path):
                p=call(rust,"bind-tests",{"step":"A1","tests":["first"]},direct=True)
                time.sleep(.5)
                assert p.poll() is None and path.read_bytes()==initial, "Rust did not honor Python lock"
            assert wait(p)[0]==0
            for a,b in ((rust,legacy),(legacy,rust)):
                path.write_bytes(initial)
                revision=digest(path)
                procs=[call(tool,"bind-tests",{"step":"A1","tests":[str(i)]},revision,direct=True) for i,tool in enumerate((a,b))]
                results=[wait(p) for p in procs]
                assert sorted(r[0] for r in results)==[0,1],results
                assert any(e=="地图已切换或已变更，请重新打开" for _,_,e in results)
                assert [f.name for f in path.parent.iterdir()]==["arch-map.json"]
        finally:
            if old_ld is None: os.environ.pop("LOCALAPPDATA",None)
            else: os.environ["LOCALAPPDATA"]=old_ld
    print("PASS 7 payloads, decision replay/conflict, stale revision, three task bindings, Python-held lock and two competing legacy/Rust writers")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe",required=True,type=Path)
    verify(parser.parse_args().exe)

