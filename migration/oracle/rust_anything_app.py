"""Drive the official Rust Anything application recorder/replayer on isolated ArchMap CLI cases."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from baseline_files import BASELINE, extract_original
from export_inference import fixture,SOURCE
from config_import import fixtures as write_config_fixtures

def cases():
    prefix=["--map","project/docs/arch-map.json"]
    rows=[]
    def add(name,args,stdin=None):
        item={"name":name,"args":[*prefix,*args]}
        if stdin is not None:item["stdin"]=stdin
        rows.append(item)
    for name,ids in [
        ("node",["A1"]),("module",["uart3"]),("batch",["B1","B2","A1","B1"]),
        ("range",["A1-A5"]),("search",["poll"]),("unknown",["X72"]),
    ]:add("where-"+name,["where",*ids])
    for name,args in [
        ("check",["check"]),("impact-up",["impact","A1","--up"]),
        ("impact-down",["impact","B1"]),("impact-via",["impact","imu"]),
        ("impact-both",["impact","uart3","--both"]),("impact-unknown",["impact","X72"]),
        ("criteria",["criteria","A1","B2"]),("owners",["owners","A1","uart3"]),
        ("stage-range-owner",["owners","A1-A3"]),("owner-unknown",["owners","missing"]),
        ("add-module",["add-module","--id","signal-gate","--name","信号边界","--step","A1"]),
        ("add-module-file",["add-module","--id","io","--name","文件接口","--code","drv.py","--step","A2"]),
        ("add-module-occupied",["add-module","--id","uart3","--name","重复编号"]),
        ("add-module-retired",["add-module","--id","retired-io","--name","旧接口"]),
        ("add-module-unknown-step",["add-module","--id","io","--name","缺步骤","--step","A88"]),
        ("add-module-invalid",["add-module","--id","!","--name","非法编号"]),
        ("reject-stale-edit",["set-criteria","--expected","stale-test","--data",'{"step":"A1","criteria":{"io":"已修订"}}']),
        ("reject-stale-bind",["bind-tests","--expected","stale-test","--data",'{"step":"A2","tests":["smoke"]}']),
        ("reject-stale-decision",["decision","--expected","stale-test","--data",'{"ids":["B1"],"question":"继续？","answer":"是","agent":"Codex"}']),
    ]:add(name,args)
    for directory in ["board","browser","vscode","figma","obsidian","package","python","tree","compose","plugin"]:
        add("import-"+directory,["import","project/config/"+directory,"--root","project/config","--json"])
    hello={"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"official-oracle","version":"1"}}}
    ready={"jsonrpc":"2.0","method":"notifications/initialized"}
    for name,tool,param in [
        ("claim","claim",{"steps":["A1","A1"]}),("progress","progress",{"steps":["A2"],"message":"已对齐"}),
        ("question","question",{"steps":["B1"],"question":"选择分支？","options":["一","二"]}),
        ("forged-role","claim",{"steps":["A1"],"role_id":"reviewer"}),
        ("privileged","merged",{"steps":["A1"]}),("read-only","claim",{"steps":["A1"]}),
    ]:
        wire={"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":tool,"arguments":param}}
        flags=["--read-only"] if name=="read-only" else ["--host-events"]
        rows_in=[hello,ready,wire]
        add("mcp-host-"+name,["mcp","--agent","Gemini",*flags],"".join(json.dumps(v,ensure_ascii=False)+"\n" for v in rows_in))
        if name=="claim":
            add("mcp-before-initialize",["mcp","--agent","Gemini","--host-events"],json.dumps(wire,ensure_ascii=False)+"\n")
    return rows

def freeze_recordings(directory):
    files = {}
    digest = hashlib.sha256()
    for path in sorted(directory.rglob("*"), key=lambda p: p.as_posix()):
        if not path.is_file() or path.name == "rust-anything.json" or path.name.endswith("report.md"):
            continue
        name = path.relative_to(directory).as_posix()
        raw = path.read_bytes()
        files[name] = raw.decode("utf-8")
        digest.update(name.encode() + b"\0" + raw + b"\0")
    return files, digest.hexdigest()


def verify_oracle(files):
    # Check that these recorded cases actually reached their intended behavior.
    # A zero exit from the long-lived MCP server does not imply a successful call.
    for kind in ("claim", "progress", "question", "forged-role", "privileged", "read-only"):
        handshake, reply = (json.loads(line) for line in files[f"mcp-host-{kind}.stdout"].splitlines())
        assert handshake["result"]["protocolVersion"] == "2025-06-18"
        assert reply["id"] == 2
        if kind in ("claim", "progress", "question"):
            event = json.loads(reply["result"]["content"][0]["text"])
            assert event["archmap_event"] == 1 and event["kind"] == kind, event
        elif kind == "forged-role":
            assert reply["result"]["isError"] and "inputSchema" in reply["result"]["content"][0]["text"]
        else:
            assert reply["error"] == {"code": -32602, "message": "Unknown or unavailable tool"}
    assert json.loads(files["mcp-before-initialize.stdout"])["error"]["message"] == "Initialize first"
    for name, identifier in [("add-module", "signal-gate"), ("add-module-file", "io")]:
        after = json.loads(files[f"{name}.out/project/docs/arch-map.json"])
        assert identifier in [module["id"] for module in after["modules"]]
    for name in ("edit", "bind", "decision"):
        assert "地图已切换或已变更" in files[f"reject-stale-{name}.stderr"]


def run(ra,exe,work,save_recordings=None,compare_recordings=None):
    work.mkdir(parents=True,exist_ok=False)
    original = work / "original-application"
    extract_original(original, ["scripts", "assets"])
    original_cli = original / "scripts/archmap.py"
    project=work/"project";docs=project/"docs";docs.mkdir(parents=True)
    data=fixture()
    data["retired"]={"retired-io":"uart3"}
    (docs/"arch-map.json").write_text(json.dumps(data,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
    (project/"drv.py").write_text(SOURCE,encoding="utf8")
    write_config_fixtures(project/"config")
    rows=cases()
    inputs=work/"inputs.jsonl"
    inputs.write_text("".join(json.dumps(row,ensure_ascii=False)+"\n" for row in rows),encoding="utf8")
    env=dict(os.environ,PYTHONUTF8="1",PYTHONDONTWRITEBYTECODE="1",LOCALAPPDATA=str(work/"local"),ARCHMAP_ACTIVITY_ROOT=str(work/"isolated-activity"),ARCHMAP_TASKS=str(work/"tasks"),ARCHMAP_DATA_DIR=str(work/"appdata"))
    for k in ("ARCHMAP_TASK_MAP","ARCHMAP_TASK_REPO","ARCHMAP_CBM"):
        env.pop(k,None)
    def invoke(name,args,required=True):
        proc=subprocess.run([str(ra),*args],cwd=work,env=env,capture_output=True,timeout=600)
        (work/(name+".json")).write_bytes(proc.stdout)
        (work/(name+".stderr")).write_bytes(proc.stderr)
        if required and proc.returncode:
            raise RuntimeError((name,proc.returncode,proc.stdout.decode("utf8","replace")[:450],proc.stderr.decode("utf8","replace")[:450]))
        return proc.returncode,json.loads(proc.stdout)
    _,record=invoke("record",["app","record",".","--inputs",str(inputs),"--fresh","project","--name","archmap","--no-traps","--normalize","key-order","--json","--",sys.executable,"-X","utf8",str(original_cli)])
    _,control=invoke("original",["app","replay",".","--json"])
    code,replay=invoke("replay",["app","replay",".","--build",str(exe),"--json"],False)
    drift_code,drift=invoke("drift",["app","drift",".","--build",str(exe),"--json"],False)
    recordings=work/"rust/app-cases"
    # Portable fingerprint of the official per-case expected outputs, exit statuses and file effects.
    files,digest=freeze_recordings(recordings)
    verify_oracle(files)
    if save_recordings:
        save_recordings.write_text(json.dumps(files,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
    differences=[]
    if compare_recordings:
        frozen=json.loads(compare_recordings.read_bytes())
        differences=[name for name in sorted(files.keys() | frozen.keys()) if files.get(name) != frozen.get(name)]
    report={
        "rust_anything_version":subprocess.check_output([str(ra),"--version"],text=True).strip(),
        "rust_anything_sha256":hashlib.sha256(ra.read_bytes()).hexdigest(),
        "archmap_sha256":hashlib.sha256(exe.read_bytes()).hexdigest(),
        "baseline_commit":BASELINE,"baseline_sha256":hashlib.sha256(original_cli.read_bytes()).hexdigest(),
        "case_outputs_sha256":digest,"original_recorded":record["cases"],"timed_out":record["timed_out"],
        "frozen_recording_differences":differences,"recorded_files":len(files),
        "unstable":record.get("unstable",[]),"original_replay":[control["passed"],control["total"]],
        "rust_replay":[replay["passed"],replay["total"]],"skipped":replay["skipped"],
        "failures":replay.get("failures",[]),"drift_status":drift_code,
        "drift":{k:drift[k] for k in ("cases","changed","failing","new","drifted")},"names":[r["name"] for r in rows],
    }
    passed=(len(record["recorded"])==len(rows)==record["cases"]==control["passed"]==control["total"]==replay["passed"]==replay["total"]
            and not (differences or record["timed_out"] or report["unstable"] or replay["skipped"] or control["skipped"]
                     or replay.get("fallback") or control.get("fallback") or report["failures"] or drift["drifted"]))
    return report,code or drift_code or int(not passed)

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--rust-anything",type=Path,required=True)
    p.add_argument("--exe",type=Path,required=True)
    p.add_argument("--work",type=Path,help="New scratch folder, outside the production project")
    p.add_argument("--output",type=Path)
    p.add_argument("--save-recordings",type=Path,help="Write a portable copy of the official UTF-8 fixture, stdin, TOML, streams and filesystem expectations")
    p.add_argument("--compare-recordings",type=Path,help="Fail if any newly recorded fixture or baseline output differs from this frozen capture")
    a=p.parse_args()
    ra,exe=a.rust_anything.resolve(),a.exe.resolve()
    if a.work: report,status=run(ra,exe,a.work,a.save_recordings,a.compare_recordings)
    else:
        with tempfile.TemporaryDirectory(prefix="archmap-official-") as tmp:
            report,status=run(ra,exe,Path(tmp)/"gate",a.save_recordings,a.compare_recordings)
    if a.output:a.output.write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
    print(json.dumps({k:report[k] for k in ["original_recorded","original_replay","rust_replay","skipped","unstable","drift_status"]},ensure_ascii=False))
    sys.exit(status)
if __name__=="__main__":main()

