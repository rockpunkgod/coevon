"""Run the native host and a deterministic test client on three independent project copies."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import tempfile

from migrate_python_anchors import migrate

WORKSPACE = Path(__file__).resolve().parents[2]


def run(argv, cwd, env=None):
    p=subprocess.run(list(map(str,argv)),cwd=cwd,env=env,capture_output=True,timeout=900)
    if p.returncode:
        raise RuntimeError((argv,p.stdout.decode("utf8",errors="replace")[-1600:],p.stderr.decode("utf8",errors="replace")[-1600:]))
    return p.stdout


def main(opts):
    exe=opts.exe.resolve(strict=True)
    artifacts=run(["cargo","test","--locked","-p","archmap-runtime","--lib","--no-run","--message-format=json"],WORKSPACE)
    hosts=[Path(v["executable"]) for row in artifacts.splitlines() if (v:=json.loads(row)).get("reason")=="compiler-artifact"
           and v.get("executable") and v["target"]["name"]=="archmap_runtime" and v["profile"]["test"]]
    if len(hosts)!=1:
        raise ValueError("Expected the pinned native runtime test executable")
    reports={}
    anchor_migration=None
    with tempfile.TemporaryDirectory(dir=opts.scratch_parent,prefix="project-e2e-") as temp:
        base=Path(temp)
        runner=base/hosts[0].name
        shutil.copyfile(hosts[0],runner)
        runner_sha=hashlib.sha256(runner.read_bytes()).hexdigest()
        for project in ("ArchMap","Answer Agent","CubeMX"):
            repo=base/project
            repo.mkdir()
            if project=="ArchMap":
                # Use the full candidate, including native sources not yet committed.
                listing=run(["git","ls-files","-z","--cached","--others","--exclude-standard"],WORKSPACE)
                for rel in listing.decode("utf8").split("\0"):
                    if not rel:continue
                    src=WORKSPACE/rel
                    if src.is_file() and not src.is_symlink() and src.resolve().is_relative_to(WORKSPACE.resolve()):
                        target=repo/rel
                        target.parent.mkdir(parents=True,exist_ok=True)
                        shutil.copyfile(src,target)
            elif project=="Answer Agent":
                # Clone only Git objects. Runtime account data and user preferences stay outside the fixture.
                run(["git","clone","-q","--no-hardlinks",opts.answer,repo],base)
                converted = base/"answer-rust-map.json"
                anchor_migration = migrate(opts.answer_map, repo, converted, exe)
                collision = base/"existing-map.json"
                collision.write_bytes(b"preserve this previous copy")
                try:
                    migrate(opts.answer_map, repo, collision, exe)
                    raise AssertionError("Migration overwrote an existing map")
                except FileExistsError:
                    assert collision.read_bytes() == b"preserve this previous copy"
                source_doc = json.loads(opts.answer_map.read_bytes())
                first = next(a for stage in source_doc["stages"] for n in stage["nodes"]
                             for a in n.get("anchors",[]) if a.get("hash_version")=="token-v1" and a.get("language")=="python")
                fixture_file = repo/first["file"]
                raw = fixture_file.read_bytes()
                short_name = first["symbol"].rsplit(".",1)[-1].encode("ascii")
                changed, count = re.subn(rb"(?m)^([ \t]*(?:async )?def )"+re.escape(short_name)+rb"(?=\s*\()",
                                         rb"\g<1>"+short_name+b"_fixture_drift", raw, count=1)
                assert count==1
                rejected = base/"should-not-be-created.json"
                try:
                    fixture_file.write_bytes(changed)
                    try:
                        migrate(opts.answer_map, repo, rejected, exe)
                        raise AssertionError("Stale original anchor accepted")
                    except ValueError as exc:
                        assert "original CPython fingerprint differs" in str(exc) and not rejected.exists()
                finally:
                    fixture_file.write_bytes(raw)
                anchor_migration["negative_cases"] = ["existing output preserved", "changed original definition refused"]
                input_map=json.loads(converted.read_bytes())
                input_map.pop("repo",None)
                (repo/"docs").mkdir(exist_ok=True)
                (repo/"docs/arch-map.json").write_text(json.dumps(input_map,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
            else:
                (repo/"docs").mkdir()
                for folder in ("Core","Drivers"):
                    src=opts.firmware/folder
                    if src.is_dir():shutil.copytree(src,repo/folder)
                ioc=next(opts.firmware.glob("*.ioc"))
                shutil.copyfile(ioc,repo/ioc.name)
                run([exe,"init","--project","STM32/CubeMX"],repo)
                path=repo/"docs/arch-map.json"
                doc=json.loads(path.read_bytes())
                doc["stages"]=[{"id":"A","name":"固件启动","lane":doc["lanes"][0]["id"],"main":True,"nodes":[{"id":"A1","title":"初始化系统","what":"运行 CubeMX 生成的主程序","code":["Core/Src/main.c:main"]}]}]
                path.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
                run([exe,"import",ioc.name,"--merge"],repo)
            if project!="Answer Agent":
                run(["git","init","-q","-b","acceptance/sample"],repo)
            else:
                run(["git","switch","-q","-c","acceptance/sample"],repo)
            for k,v in [("core.autocrlf","false"),("user.name","Fixture"),("user.email","fixture@localhost")]:
                run(["git","config",k,v],repo)
            run(["git","add","--all"],repo)
            run(["git","commit","-qm","Prepare integration fixture","--allow-empty"],repo)
            print(f"Running strict map/receipt integration: {project}",flush=True)
            storage=base/(project+"-runs")
            storage.mkdir()
            result=base/(project+".json")
            env=dict(os.environ,ARCHMAP_SAMPLE_REPO=str(repo),ARCHMAP_SAMPLE_CLI=str(exe),
                     ARCHMAP_SAMPLE_STORAGE=str(storage),ARCHMAP_SAMPLE_RESULT=str(result),
                     ARCHMAP_DATA_DIR=str(base/"state"),ARCHMAP_ACTIVITY_ROOT=str(base/"activity"))
            run([runner,"run_host::tests::samples::sample_project_delivery","--ignored","--exact"],WORKSPACE,env)
            reports[project]=json.loads(result.read_text(encoding="utf8"))
    output={"runtime_probe_sha256":runner_sha,"native_sha256":hashlib.sha256(exe.read_bytes()).hexdigest(),"executor":"deterministic child CLI; independent lookup and Git verified, no model or physical device invoked","projects":reports,"answer_anchor_migration":anchor_migration}
    opts.report.write_text(json.dumps(output,indent=2,ensure_ascii=False)+"\n",encoding="utf8")
    print("Verified sample dispatch, review, mandatory test, explicit merge and journal identity:",", ".join(reports))


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    for k in ["exe","answer","answer-map","firmware","scratch-parent","report"]:
        parser.add_argument("--"+k,required=True,type=Path)
    main(parser.parse_args())
