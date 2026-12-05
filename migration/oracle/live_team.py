"""Create a disposable, synthetic Codex implementation task and independent Gemini review."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("cli","harness","scratch"):
        p.add_argument("--"+name,type=Path,required=True)
    args=p.parse_args()
    cli=args.cli.resolve(strict=True)
    root=Path(tempfile.mkdtemp(prefix="archmap-live-pair-",dir=args.scratch.resolve(strict=True)))
    repo=root/"repo"
    (repo/"docs").mkdir(parents=True)
    taskroot=root/"tasks"
    taskroot.mkdir()
    env={**os.environ,"ARCHMAP_TASK_ROOT":str(taskroot),"ARCHMAP_ACTIVITY_ROOT":str(root/"activity")}
    def run(argv):
        result=subprocess.run(list(map(str,argv)),cwd=repo,env=env,capture_output=True,timeout=180)
        if result.returncode:
            raise ValueError(result.stderr.decode("utf8",errors="replace")[-700:])
        return result.stdout
    (repo/"billing.py").write_text("def quote_total(amount):\n    return amount + 17\n",encoding="utf8")
    mapfile=repo/"docs"/"arch-map.json"
    mapfile.write_text(json.dumps({"schema":2,"project":"Receipt fixture","stages":[{"id":"A","name":"Billing","nodes":[
              {"id":"A1","title":"Quote total","what":"Resolve the billing function using the native index",
               "code":["billing.py:quote_total"]}]}]}),encoding="utf8")
    for params in [["init","-q","-b","fixture/live-agents"],["add","."],
                   ["-c","user.name=Fixture","-c","user.email=fixture@localhost","commit","-qm","Create synthetic billing fixture"]]:
        run(["git",*params])
    expected=json.loads(run([cli,"--repo",repo,"facts","locate","--symbol","quote_total"]))["data"][0]
    truth=root/"ground-truth.json"
    truth.write_text(json.dumps({k:expected[k] for k in ("file","qualified_name","signature_hash","body_hash")}),encoding="utf8")
    def front(*args):
        return json.loads(run([cli,"--map",mapfile,"--repo",repo,"worktask",*args]))
    spec=front("baseline")
    spec["assignments"]={"build":{"role":"implementation","provider":"codex","model":"gpt-6.2-astra","effort":"xhigh",
        "steps":["A1"],"files":["symbol-receipt.json"],"depends_on":[],"reviewer":"audit","required_tests":["symbol-projection"]}}
    goal=(f"Use the project's Windows ArchMap binary at {cli} from your own task worktree. "
          "Run its 'facts locate --symbol quote_total' command in your task worktree to build/query its private CBM 0.9.0 index. "
          "From the matching data row write a UTF-8 symbol-receipt.json object with file, qualified_name, signature_hash and body_hash, "
          "copying each value exactly. Only that one new file is authorized. Do not change the original source or commit. "
          "In the delivery note state the command, symbol and observed fingerprint version. Use no network tools.")
    spec["inputs"]={"build":{"prompt":goal,"reviewer":{"provider":"gemini","model":"gemini-4-neon-xhigh","effort":"xhigh"}}}
    task=front("create","--plan",json.dumps(spec))
    # The desktop uses the signed CLI beside its executable. Recreate the same layout for the isolated host driver.
    helper=root/"bin"
    helper.mkdir()
    shutil.copyfile(args.harness,helper/"live_team_probe.exe")
    shutil.copyfile(cli,helper/"archmap.exe")
    shutil.copytree(cli.parent/"tools",helper/"tools")
    print("Synthetic run:",root,"task:",task["id"],flush=True)
    result=subprocess.run([helper/"live_team_probe.exe",task["folder"],truth,root/"receipt.json"],cwd=repo,env=env,timeout=3600)
    if result.returncode: return result.returncode
    assert not run(["git","status","--porcelain"])
    assert run(["git","rev-parse","HEAD"]).decode().strip()==spec["base"]
    report=json.loads((root/"receipt.json").read_bytes())
    print(json.dumps({"task":task["id"],"snapshot":report["snapshot"],"main_unchanged":True,
                      "native_sha256":hashlib.sha256(cli.read_bytes()).hexdigest()}),flush=True)
    return 0

if __name__=="__main__":
    raise SystemExit(main())
