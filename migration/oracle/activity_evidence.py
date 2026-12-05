"""Interop checks for JUnit source identities, evidence, stale reports and answer receipts."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
from contextlib import closing


def verify(exe):
    script=Path(__file__).resolve().parents[2]/"scripts/archmap.py"
    py=[sys.executable,"-X","utf8",str(script)]
    rust=[str(exe.resolve())]
    with tempfile.TemporaryDirectory() as tmp:
        base=Path(tmp);repo=base/"项目";repo.mkdir()
        path=repo/"docs/arch-map.json";path.parent.mkdir()
        doc={"schema":2,"project":"项目","root":".","stages":[{"id":"A","nodes":[{"id":"A1","title":"试验","what":"验证","code":["计数.py:read"],"tests":["组::计数"]}]}],"modules":[{"id":"port","name":"中文端口"}],"history":[]}
        path.write_text(json.dumps(doc,ensure_ascii=False),encoding="utf8")
        (repo/"计数.py").write_text("def read(): return 1\n",encoding="utf8")
        for args in (["init","-q"],["config","user.email","test@example.invalid"],["config","user.name","Test"],["add","."],["commit","-qm","base"]):
            subprocess.run(["git",*args],cwd=repo,check=True,capture_output=True)
        env=dict(os.environ,PYTHONUTF8="1",LOCALAPPDATA=str(base/"app"),ARCHMAP_ACTIVITY_ROOT=str(base/"activity"))
        def run(tool,*args,stdin=None):
            p=subprocess.run([*tool,"--map",str(path),"--repo",str(repo),*args],input=stdin,text=True,encoding="utf8",env=env,cwd=repo,capture_output=True,timeout=30)
            assert p.returncode==0,(args,p.stderr)
            return p.stdout
        def rpc(tool,name,args):
            data=[{"jsonrpc":"2.0","id":1,"method":"initialize"},{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":name,"arguments":args}}]
            out=run(tool,"mcp","--agent","reviewer",stdin="".join(json.dumps(x)+"\n" for x in data))
            return json.loads(json.loads(out.splitlines()[1])["result"]["content"][0]["text"])
        def snapshot():return hashlib.sha256(os.fsencode(os.path.normcase(str(path.resolve())))+b"\0"+path.read_bytes()).hexdigest()
        (repo/"结果.xml").write_text('<testsuite xmlns="urn:junit"><testcase name="计数" classname="组"/><testcase name="retry"><failure/></testcase><testcase name="retry"/><testcase name="skip"><skipped/></testcase></testsuite>',encoding="utf8")
        a=json.loads(run(py,"import-junit","--file","结果.xml"))["data"]
        b=json.loads(run(rust,"import-junit","--file","结果.xml"))["data"]
        assert a==b,(a,b)
        for tool in (py,rust):assert json.loads(run(tool,"overlay"))["tests"]=={"A1":"green"}
        (repo/"计数.py").write_text("def read(): return 2\n",encoding="utf8")
        assert json.loads(run(rust,"import-junit","--file","结果.xml"))["data"]["snapshot"]==a["snapshot"]
        for tool in (py,rust):assert json.loads(run(tool,"overlay"))["tests"]=={"A1":"stale"}
        (repo/"端口.txt").write_bytes(b'\xef\xbb\xbf'+ "就绪\n".encode())
        data={"file":"端口.txt","module":"port","format":"log"}
        assert rpc(rust,"module_evidence",data)["recorded"]
        saved=json.loads(run(py,"overlay"))["module_evidence"]["port"][0]["data"]
        assert saved["text"]=="就绪\n" and saved["snapshot"]!=a["snapshot"]
        q=rpc(py,"question",{"steps":["A1"],"question":"切换？","options":["是","否"]})["id"]
        rev=json.loads(run(rust,"answer","--question",q,"--answer","否","--expected",snapshot()))
        assert rev==snapshot()
        assert json.loads(run(py,"overlay"))["questions"]==[]
        entry=json.loads(path.read_bytes())["history"][0]
        assert entry["answer"]=="否" and entry["agent"]=="reviewer" and entry["question_id"]==q
        digest="sha256:"+hashlib.sha256(json.dumps(entry,sort_keys=True,separators=(",",":")).encode()).hexdigest()
        db,=(base/"activity").rglob("*.sqlite")
        with closing(sqlite3.connect(db)) as c:
            proof=json.loads(c.execute("SELECT body FROM events WHERE json_extract(body,'$.kind')='answer_receipt'").fetchone()[0])
        assert proof["data"]["digest"]==digest and not proof["self_report"]
        # Two original/tool versions share a single increasing sequence; approval consumes only latest.
        proposal={"steps":["A1"],"proposal":"flow-change","items":[{"op":"add_step","key":"entry","stage":"A","id":"A2","title":"复核","what":"核对","code":["计数.py:read"]}]}
        v1=rpc(py,"proposal",proposal)["id"]
        v2=rpc(rust,"proposal",proposal)["id"]
        assert v1!=v2
        def review(tool,expected,items=None):
            a=dict(action="approve",proposal="flow-change",expected=expected)
            if items is not None:a["items"]=items
            return subprocess.run([*tool,"--map",str(path),"--repo",str(repo),"review-proposal","--data",json.dumps(a,ensure_ascii=False)],cwd=repo,env=env,capture_output=True,encoding="utf8")
        assert review(rust,v1).returncode==1
        invalid=[dict(proposal["items"][0], id="A1")]
        assert review(rust,v2,invalid).returncode==1
        baseline=path.read_bytes()
        ok=review(rust,v2)
        assert ok.returncode==0,ok.stderr
        assert json.loads(ok.stdout)["data"]["version"]==2
        assert review(py,v2).returncode==1
        assert path.read_bytes()==baseline
        assert json.loads(run(py,"overlay"))["proposals"][0]["kind"]=="approve"
        v3=rpc(rust,"proposal",proposal)["id"]
        assert json.loads(review(py,v3).stdout)["data"]["version"]==3
    print("PASS legacy/Rust source & workspace identities, mixed JUnit outcomes, stale reimport, module evidence and Unicode answer receipt, proposal version CAS and independent approval")


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--exe",type=Path,required=True);verify(p.parse_args().exe)

