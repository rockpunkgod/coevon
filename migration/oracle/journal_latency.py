"""Compare the complete CLI activity overlay from a long, synthetic legacy-format SQLite journal."""
import argparse
from datetime import datetime, timedelta, timezone
import json
import os
from pathlib import Path
import platform
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
from baseline_files import BASELINE, extract_original
from query_latency import sha, summarise


def seed(path, repo, count):
    # Build a workload in the original SQLite format, with stable ordered timestamps.
    key = sha(os.fsencode(os.path.normcase(str(path.resolve()))))
    database = repo.parent / "activity" / key / "events.sqlite"
    database.parent.mkdir(parents=True)
    start = datetime(2026, 1, 1, tzinfo=timezone.utc)

    def rows():
        for pos in range(count):
            step = f"A{(pos % 3) + 1}"
            data = {"steps": [step], "message": f"第 {pos} 次对齐 {step}"}
            kind = "progress"
            if pos % 127 == 0:
                data = {"steps": [step], "question": f"第 {pos} 次确认", "options": ["是","否"]}
                kind = "question"
            row = {"id":f"test-{pos:06}","at":(start+timedelta(seconds=pos)).isoformat(),
                   "map":str(path),"workspace":str(repo),"kind":kind,
                   "self_report":True,"agent":["Codex","Gemini"][pos%2],"data":data}
            yield (json.dumps(row,ensure_ascii=False),)

    with sqlite3.connect(database) as connection:
        connection.execute("CREATE TABLE events(seq INTEGER PRIMARY KEY, body TEXT NOT NULL)")
        connection.executemany("INSERT INTO events(body) VALUES (?)", rows())
    return database


def capture(exe,count,samples):
    with tempfile.TemporaryDirectory(prefix="archmap-journal-latency-") as directory:
        scratch = Path(directory).resolve()
        original = scratch/"original"
        extract_original(original,["scripts","assets"])
        pinned=scratch/"archmap.exe"
        shutil.copyfile(exe,pinned)
        repo=scratch/"project"
        path=repo/"docs/arch-map.json"
        path.parent.mkdir(parents=True)
        steps=[{"id":f"A{i}","title":f"步骤{i}"} for i in (1,2,3)]
        path.write_text(json.dumps({"schema":2,"root":".","project":"活动查询","stages":[{"id":"A","name":"运行","nodes":steps}],"modules":[]},ensure_ascii=False),encoding="utf8")
        db=seed(path,repo,count)
        env=dict(os.environ,PYTHONUTF8="1",PYTHONDONTWRITEBYTECODE="1",LOCALAPPDATA=str(scratch/"local"),
                 ARCHMAP_ACTIVITY_ROOT=str(scratch/"activity"),ARCHMAP_TASKS=str(scratch/"tasks"),ARCHMAP_DATA_DIR=str(scratch/"data"))
        for key in ("ARCHMAP_TASK_MAP","ARCHMAP_TASK_REPO","ARCHMAP_CBM"):
            env.pop(key,None)
        cmds={"python":[sys.executable,"-X","utf8",str(original/"scripts/archmap.py")],"rust_release":[str(pinned)]}
        times={name:[] for name in cmds}
        outputs={}
        for i in range(samples+1):
            for name in list(cmds) if i%2==0 else list(reversed(cmds)):
                begin=time.perf_counter_ns()
                result=subprocess.run([*cmds[name],"--map",str(path),"overlay"],cwd=repo,env=env,capture_output=True,timeout=60)
                times[name].append(round((time.perf_counter_ns()-begin)/1e6,3))
                if result.returncode:
                    raise RuntimeError((name,result.stderr.decode("utf8","replace")[:350]))
                output=json.loads(result.stdout)
                if name in outputs and outputs[name]!=output:
                    raise AssertionError((name,"overlay changed across read-only requests"))
                outputs[name]=output
        baseline=outputs["python"]
        native=outputs["rust_release"]
        mismatches=[key for key in baseline.keys() | native.keys() if baseline.get(key)!=native.get(key)]
        assert len(baseline["questions"])==len(range(0,count,127)), baseline.keys()
        return {"baseline_commit":BASELINE,"rust_release_sha256":sha(pinned.read_bytes()),"host":platform.platform(),
                "rows":count,"sqlite_bytes":db.stat().st_size,"open_questions":len(baseline["questions"]),
                "latest_progress":{k:e["progress"] for k,e in baseline["steps"].items()},
                "agents":[a["agent"] for a in baseline["workspace_agents"]],"mismatched_fields":mismatches,
                "timings":{name:{"first_observed_ms":values[0],**summarise(values[1:])} for name,values in times.items()},
                "scope":"CLI extraction of complete legacy-format journal, including parsing and JSON output; no graphical scrolling or display latency measurement"}


if __name__=="__main__":
    ap=argparse.ArgumentParser()
    ap.add_argument("--release-exe",required=True,type=Path)
    ap.add_argument("--rows",default=10000,type=int)
    ap.add_argument("--samples",default=10,type=int)
    ap.add_argument("--output",required=True,type=Path)
    args=ap.parse_args()
    if args.rows<3 or args.samples<2:
        ap.error("at least three rows and two warm samples are required")
    result=capture(args.release_exe.resolve(),args.rows,args.samples)
    args.output.write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
    print(json.dumps({"rows":result["rows"],"mismatched":result["mismatched_fields"]}))
    sys.exit(int(bool(result["mismatched_fields"])))

