"""Cross-check native map edits, partial/real-fact previews and Git hunk classification via real CLI invocations."""
from pathlib import Path
import argparse,hashlib,json,os,subprocess,sys,tempfile
ROOT=Path(__file__).resolve().parents[2]
def run(exe,work):
    project=work/"p";project.mkdir();docs=project/"docs";docs.mkdir()
    path=docs/"arch-map.json"
    code=project/"app.py"
    code.write_text("def sample():\n    return 10\n\ndef idle():\n    return 1\n",encoding="utf8")
    base={"schema":2,"root":".","project":"分类","stages":[{"id":"A","name":"处理","main":True,"nodes":[
        {"id":"A1","title":"取样","code":["app.py:sample"]},{"id":"A2","title":"等待","code":[],"modules":["store:写"]}]}],
        "modules":[{"id":"store","name":"存储"}],"excluded_functions":[],"history":[]}
    original=(json.dumps(base,ensure_ascii=False,indent=2)+"\n").encode("utf8")
    path.write_bytes(original)
    env=dict(os.environ,PYTHONUTF8="1",LOCALAPPDATA=str(work/"local"),ARCHMAP_ACTIVITY_ROOT=str(work/"activity"),ARCHMAP_DATA_DIR=str(work/"data"),ARCHMAP_TASKS=str(work/"tasks"))
    # Both programs use the exact same workspace/map/binary identity, including when checking edit revisions.
    env.pop("ARCHMAP_CBM",None)
    engine=Path(os.environ.get("ARCHMAP_CBM",Path(os.environ["LOCALAPPDATA"])/"ArchMap/tools/cbm-0.9.0/codebase-memory-mcp.exe"))
    if not engine.is_file():raise RuntimeError("pinned CBM 0.9.0 required for real preview")
    cmds=([sys.executable,str(ROOT/"scripts/archmap.py")],[str(exe)])
    def git(*args):return subprocess.run(["git",*args],cwd=project,check=True,capture_output=True)
    git("init","-q");git("config","core.autocrlf","false");git("add",".");git("-c","user.name=Oracle","-c","user.email=oracle@example.invalid","commit","-qm","base")
    def cli(cmd,args,cbm=None):
        e=dict(env,ARCHMAP_CBM=str(cbm or (work/"absent.exe")))
        p=subprocess.run(cmd+["--map",str(path),*args],cwd=project,env=e,capture_output=True,timeout=150)
        return p.returncode,p.stdout.decode("utf8").strip(),p.stderr.decode("utf8").strip()
    def rev():
        return hashlib.sha256(os.fsencode(os.path.normcase(str(path.resolve())))+b"\0"+path.read_bytes()).hexdigest()
    out={}
    def edits(cmd):
        path.write_bytes(original)
        log=[]
        for name,method,reference in [("exclude","exclude-function","app.py:idle"),("include","include-function","app.py:idle"),
                                      ("duplicate","include-function","app.py:idle"),("already-mapped","exclude-function","app.py:idle"),
                                      ("unknown","include-function","app.py:unknown")]:
            status,stdout,stderr=cli(cmd,[method,"--expected",rev(),"--data",json.dumps({"step":"A2","code":reference})])
            log.append([name,status,stdout,stderr,json.loads(path.read_bytes())])
        status,stdout,stderr=cli(cmd,["add-module","--id","sensor","--name","温度传感器","--code","app.py","--step","A2"])
        log.append(["add-module",status,stdout,stderr,json.loads(path.read_bytes())])
        return log
    a,b=[edits(cmd) for cmd in cmds]
    for old,new in zip(a,b):
        assert old==new,(old[0],old[:4],new[:4],old[4],new[4])
        out[old[0]]={"status":old[1],"same_map_and_note":True}
    absent=dict(base)
    del absent["excluded_functions"]
    snapshots=[]
    for cmd in cmds:
        path.write_text(json.dumps(absent,ensure_ascii=False),encoding="utf8")
        status,stdout,stderr=cli(cmd,["include-function","--expected",rev(),"--data",json.dumps({"step":"A2","code":"app.py:idle"})])
        assert status==0,(stdout,stderr)
        snapshots.append(json.loads(path.read_bytes()))
    assert snapshots[0]==snapshots[1] and "excluded_functions" not in snapshots[1]
    out["include-without-excluded-list"]={"matching_map":True,"optional_key_stays_absent":True}
    path.write_bytes(original)
    for name,cbm in [("partial",None),("cbm",engine)]:
        results=[cli(c,["preview","A1"],cbm) for c in cmds]
        assert all(r[0]==0 for r in results),results
        old,native=[json.loads(r[1]) for r in results]
        keys=["selected","up","down","files","map_files","fact_files","file_owners","owners","roles","modules","conflicts"]
        assert all(old[k]==native[k] for k in keys),[(k,old[k],native[k]) for k in keys if old[k]!=native[k]]
        a={f["status"] for f in old["facts"]};b={f["status"] for f in native["facts"]}
        assert a==b and (name!="cbm" or "ok" in b),(old["facts"],native["facts"])
        out["preview-"+name]={"matching_semantic_fields":keys,"fact_states":sorted(b)}
    code.write_text("def sample():\n    return 11\n\ndef idle():\n    return 2\n\ndef new_fn():\n    return sample()\n",encoding="utf8")
    (project/"fresh.py").write_text("def helper():\n    return 4\n",encoding="utf8")
    (project/"bridge.go").write_text("package bridge\n\nfunc relay() {\n    next()\n}\n",encoding="utf8")
    results=[cli(cmd,["map-diff","--since","HEAD"]) for cmd in cmds]
    assert all(r[0]==0 for r in results),results
    old,native=[json.loads(r[1]) for r in results]
    keys=["files","touched","out_of_scope","new_functions"]
    assert all(old[k]==native[k] for k in keys),[(k,old[k],native[k]) for k in keys if old[k]!=native[k]]
    assert native["new_functions"]==["app.py:new_fn","bridge.go:relay","fresh.py:helper"]
    out["map-diff"]={k:native[k] for k in keys}
    legacy_text=cli(cmds[0],["touched","--since","HEAD"])[1]
    assert native["unmapped_functions"]==["app.py: idle","app.py: new_fn","bridge.go: relay","fresh.py: helper"],(native,legacy_text)
    assert all("  "+s in legacy_text.splitlines() for s in native["unmapped_functions"])
    assert native["touched_names"]=={"A1":["sample"]}
    out["touched"]={"names":native["touched_names"],"unmapped":native["unmapped_functions"]}
    return out

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--exe",type=Path,required=True);p.add_argument("--output",type=Path)
    args=p.parse_args()
    with tempfile.TemporaryDirectory(prefix="archmap-workbench-") as d: report=run(args.exe.resolve(),Path(d))
    text=json.dumps(report,ensure_ascii=False,indent=2)
    if args.output:args.output.write_text(text+"\n",encoding="utf8")
    print(text)



