"""Differential Windows MCP & SQLite fixture. No accounts, external tools or live tasks."""
import argparse
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
from contextlib import closing


def verify(exe):
    original=Path(__file__).resolve().parents[2]/"scripts/archmap.py"
    old=[sys.executable,"-X","utf8",str(original)]
    new=[str(exe.resolve())]
    with tempfile.TemporaryDirectory() as tmp:
        base=Path(tmp);repo=base/"project";journal=base/"activity"
        path=repo/"docs/arch-map.json";path.parent.mkdir(parents=True)
        doc={"schema":2,"project":"p","root":".","stages":[{"id":"A","nodes":[{"id":"A1","title":"接收","what":"write","code":["s.py:run"]}]}],"history":[]}
        path.write_text(json.dumps(doc),encoding="utf8")
        env=dict(os.environ,PYTHONUTF8="1",LOCALAPPDATA=str(base/"app"),ARCHMAP_ACTIVITY_ROOT=str(journal))
        def run(tool,args,stdin=""):
            p=subprocess.run([*tool,"--map",str(path),"--repo",str(repo),*args],input=stdin,cwd=repo,env=env,encoding="utf8",capture_output=True,timeout=15)
            assert p.returncode==0,(p.returncode,p.stderr)
            return p.stdout
        def rpc(tool,name,args,*opts):
            wire=[{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}},
                  {"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":name,"arguments":args}}]
            out=run(tool,["mcp","--agent","Gemini",*opts],"".join(json.dumps(r)+"\n" for r in wire))
            return json.loads(out.splitlines()[-1])
        for tool in (old,new):
            x=rpc(tool,"claim",{"steps":["A1","A1"]},"--host-events")
            assert json.loads(x["result"]["content"][0]["text"])=={"archmap_event":1,"kind":"claim","data":{"steps":["A1"]}}
            assert not list(journal.rglob("*.sqlite"))
            assert "error" in rpc(tool,"verdict",{"steps":["A1"],"result":"通过"})
            assert "error" in rpc(tool,"progress",{"steps":["A1"],"message":"x"},"--read-only")
            assert rpc(tool,"progress",{"steps":["A1"],"message":"x","attempt":"spoof"})["result"]["isError"]
            assert rpc(tool,"claim",{"steps":["X7"]})["result"]["isError"]
        calls=[("claim",{"steps":["A1"]}),("progress",{"steps":["A1"],"message":"录制"}),("question",{"steps":["A1"],"question":"选项？","options":["甲","乙"]})]
        for tool in (old,new):
            for kind,args in calls:
                result=rpc(tool,kind,args)
                assert json.loads(result["result"]["content"][0]["text"])["recorded"]
        db,=journal.rglob("*.sqlite")
        with closing(sqlite3.connect(db)) as conn:
            rows=[json.loads(r[0]) for r in conn.execute("select body from events order by seq")]
        assert len(rows)==6
        assert [r["data"] for r in rows[:3]]==[r["data"] for r in rows[3:]]
        for r in rows:
            assert r["workspace"]==str(repo) and r["map"]==str(path) and r["agent"]=="Gemini" and r["self_report"] is True and len(r["id"])==32
        py=json.loads(run(old,["overlay"]));rs=json.loads(run(new,["overlay"]))
        assert py==rs,(py,rs)
        assert rs["workspace_agents"][0]["status"]=="waiting"
        assert rs["steps"]["A1"]["progress"]=="录制"
        assert rs["questions"][0]["id"]==rows[2]["id"]
        assert not rs["judgments"] and not rs["stages"]
        task=base/"app"/"ArchMap"/"tasks"/"run-test"
        work=task/"work"
        tmap=work/"docs"/"arch-map.json"
        tmap.parent.mkdir(parents=True)
        tmap.write_bytes(path.read_bytes())
        roster=[{"role_id":rid,"role_label":rid,"agent":"gemini","agent_name":"Gemini","planned_steps":["A1"]} for rid in ("writer","reviewer")]
        meta={"original_map":str(path),"repo":str(work),"map":str(tmap),"main":str(repo),"base":"1"*40,"branch":"archmap/run-test","plan":{"steps":["A1"],"roster":roster}}
        (task/"task.json").write_text(json.dumps(meta),encoding="utf8")
        (task/"attempt.txt").write_text("attempt-2",encoding="utf8")
        import hashlib
        key=hashlib.sha256(os.fsencode(os.path.normcase(str(tmap)))).hexdigest()
        db2=journal/key/"events.sqlite"
        db2.parent.mkdir(parents=True)
        events=[
            dict(kind="verdict",data={"attempt":"attempt-1","steps":["A1"],"key":"A1","reason":"old","result":"不通过"}),
            dict(kind="task_status",data={"attempt":"attempt-2","phase":"work/design","status":"running"}),
            dict(kind="agent_status",data={"attempt":"attempt-2","role_id":"writer","agent":"gemini","status":"running"}),
            dict(kind="progress",self_report=True,role_id="writer",data={"attempt":"attempt-2","steps":["A1"],"message":"writer progress"}),
            dict(kind="progress",self_report=True,role_id="reviewer",data={"attempt":"attempt-2","steps":["A1"],"message":"reviewer progress"}),
        ]
        with closing(sqlite3.connect(db2)) as c,c:
            c.execute("CREATE TABLE events(seq INTEGER PRIMARY KEY, body TEXT NOT NULL)")
            for seq,ev in enumerate(events,1):
                row=dict(id=str(seq),at=f"2026-01-01T00:00:{seq:02d}Z",workspace=str(work),map=str(tmap),agent="Gemini",self_report=False)|ev
                c.execute("insert into events(body) values (?)",(json.dumps(row),))
        tasks=json.loads(run(new,["overlay"]))["tasks"]
        entry,=tasks
        assert entry["recorded_status"]=="running" and entry["status"]=="unverified"
        assert not entry["overlay"]["judgments"]
        by_role={a["role_id"]:a for a in entry["agents"]}
        assert by_role["writer"]["last_progress"]=="writer progress"
        assert by_role["reviewer"]["last_progress"]=="reviewer progress"
    print("PASS old/Rust MCP host packets, read-only and privileged-tool denials, schema checks, shared SQLite append/read and overlay projection")


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--exe",type=Path,required=True);verify(parser.parse_args().exe)

