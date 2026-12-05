"""Exercise explicit migration, stale/ambiguous choices and independent fingerprint domains on real CBM."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile


def verify(exe):
    with tempfile.TemporaryDirectory() as name:
        repo=Path(name)/"project"
        docs=repo/"docs"
        docs.mkdir(parents=True)
        path=docs/"arch-map.json"
        model={"schema":2,"project":"anchor","root":".","stages":[{"id":"A","nodes":[
            {"id":"A1","title":"C","what":"读取","code":["sense.c:sense"]},
            {"id":"A2","title":"Python","what":"核对","code":["worker.py:run"]}]}]}
        path.write_text(json.dumps(model,ensure_ascii=False),encoding="utf8")
        (repo/"sense.c").write_bytes(b"int sense(void) { return 7; }\n")
        (repo/"worker.py").write_bytes(b"def run():\n    return 4\n")
        env=dict(os.environ,ARCHMAP_DATA_DIR=str(Path(name)/"data"),ARCHMAP_ACTIVITY_ROOT=str(Path(name)/"events"))
        def call(args,ok=True):
            p=subprocess.run(args,cwd=repo,env=env,capture_output=True,timeout=180)
            assert (p.returncode==0)==ok,(args,p.returncode,p.stderr.decode("utf8",errors="replace")[:600])
            return p.stdout
        for args in [["init","-q","-b","feature/anchor"],["config","core.autocrlf","false"],["add","."],
                     ["-c","user.name=Test","-c","user.email=test@localhost","commit","-qm","baseline"]]:
            call(["git",*args])
        def anchors(*args,ok=True):
            return call([str(exe),"--map",str(path),"anchors",*args],ok)
        def rows():return {r["owner_id"]:r for r in json.loads(anchors("status"))}
        assert all(r["status"]=="unverified" and "legacy" in r["flags"] for r in rows().values())
        for owner in ["A1","A2"]:anchors("migrate","--owner",owner)
        data=json.loads(path.read_bytes())
        one,two=(n["anchors"][0] for n in data["stages"][0]["nodes"])
        assert one["hash_version"]=="token-v1" and two["hash_version"]=="rustpython-ast-v1"
        assert all(r["status"]=="verified" for r in rows().values())
        (repo/"sense.c").write_bytes(b"int sense(void) { /*note*/ return  7; }\n")
        assert rows()["A1"]["status"]=="verified"
        (repo/"sense.c").write_bytes(b"int sense(void) { return 8; }\n")
        assert "body_changed" in rows()["A1"]["flags"]
        anchors("accept","--owner","A1")
        assert rows()["A1"]["status"]=="verified"
        # An identical symbol name is insufficient evidence to compare different structural serializers.
        data=json.loads(path.read_bytes())
        data["stages"][0]["nodes"][1]["anchors"][0]["hash_version"]="token-v1"
        path.write_text(json.dumps(data),encoding="utf8")
        assert rows()["A2"]["status"]=="unverified"
        old=path.read_bytes()
        anchors("accept","--owner","A2",ok=False)
        assert path.read_bytes()==old
        anchors("accept","--owner","A2","--choices",json.dumps({"a1":{"file":"worker.py","symbol":"run"}}))
        assert rows()["A2"]["status"]=="verified"
        data=json.loads(path.read_bytes())
        data["stages"][0]["nodes"][0]["code"]=["worker.py:run"]
        path.write_text(json.dumps(data),encoding="utf8")
        assert "conflict" in rows()["A1"]["flags"]
        old=path.read_bytes()
        anchors("accept","--owner","A1",ok=False)
        assert path.read_bytes()==old
        print("legacy and modern projections, C edit and explicit accept, Python hash version choice, conflicting map preserved",
              hashlib.sha256(exe.read_bytes()).hexdigest())


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("exe",type=Path)
    verify(p.parse_args().exe.resolve(strict=True))
