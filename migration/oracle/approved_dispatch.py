"""Compare signed, selected map changes with the original verifier in an isolated Git checkout."""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def run(exe, output=None):
    sys.path.insert(0, str(ROOT / "scripts"))
    from map_proposal import verify as original_verify
    with tempfile.TemporaryDirectory(prefix="archmap-approval-") as base:
        base = Path(base)
        repo = base / "project"
        path = repo / "docs" / "arch-map.json"
        path.parent.mkdir(parents=True)
        task_root = base / "tasks"
        task_root.mkdir()
        env = dict(os.environ, LOCALAPPDATA=str(base / "app"), ARCHMAP_TASK_ROOT=str(task_root),
                   ARCHMAP_ACTIVITY_ROOT=str(base / "events"), PYTHONUTF8="1")
        doc = {"project":"test", "schema":2,"root":".","stages":[{"id":"A","name":"业务","nodes":[
            {"id":"A1","title":"输入","what":"读取","code":["model.py:read"]}]}],"modules":[]}
        path.write_text(json.dumps(doc,ensure_ascii=False),encoding="utf8")
        (repo/"model.py").write_text("def read(): return 1\n",encoding="utf8")
        for args in (["init","-q","-b","approved"],["config","user.email","proof@example.invalid"],
                     ["config","user.name","Proof"],["add","."],["commit","-qm","original"]):
            subprocess.run(["git",*args],cwd=repo,capture_output=True,check=True)
        original_bytes = path.read_bytes()

        def cli(*args, stdin=None, fail=False, bound=repo):
            result = subprocess.run([exe,"--map",path,"--repo",bound,*args],capture_output=True,
                                    text=True, encoding="utf8",input=stdin,cwd=bound,env=env,timeout=90)
            if fail:
                assert result.returncode, args
                return result.stderr.strip()
            assert result.returncode==0, (args,result.stderr)
            return result.stdout

        def native(*args):
            return json.loads(cli(*args))

        def propose(ident, items, bound=repo):
            requests = [{"jsonrpc":"2.0","id":1,"method":"initialize"},{"jsonrpc":"2.0","id":2,
                "method":"tools/call","params":{"name":"proposal","arguments":{"steps":["A1"],"proposal":ident,"items":items}}}]
            reply=cli("mcp","--agent","fixture",bound=bound,stdin="".join(json.dumps(r)+"\n" for r in requests))
            return json.loads(json.loads(reply.splitlines()[1])["result"]["content"][0]["text"])["id"]

        first = {"key":"step","op":"add_step","stage":"A","id":"A2","title":"支付","what":"编排","code":["model.py:read"]}
        other = {"key":"port","op":"add_module","id":"payment","name":"支付服务"}
        proposal=propose("step-and-module",[first,other])
        event=native("review-proposal","--data",json.dumps({"proposal":"step-and-module","expected":proposal,"action":"approve"}))
        plan=native("worktask","baseline")
        plan["inputs"]={"build":{"prompt":"落实批准的 A2","reviewer":{"provider":"manual","model":"","effort":""}}}
        plan["assignments"]={"build":{"role":"build","provider":"codex","model":"fixture","effort":"high","steps":["A1","A2"],
            "files":["docs/arch-map.json"],"depends_on":[],"reviewer":"human","required_tests":[]}}
        plan["approved"]=[{"approval":event["id"],"item":first,"steps":["A1","A2"]}]
        rejected={}
        for key in ("content","target","receipt"):
            forged=copy.deepcopy(plan)
            item=forged["approved"][0]
            if key=="content": item["item"]["what"]="擅改"
            if key=="target": item["steps"]=["A2"]
            if key=="receipt": item["approval"]="0"*32
            rejected[key]=cli("worktask","create","--plan",json.dumps(forged),fail=True)
        result=native("worktask","create","--plan",json.dumps(plan))
        task=result["id"]
        taskmap=Path(result["folder"])/"work"/"docs"/"arch-map.json"
        assert taskmap.is_file()

        # Bind the exact same external map to two distinct checkouts with the same Git HEAD.
        clone=base/"other-checkout"
        subprocess.run(["git","clone","--quiet","--local",repo,clone],check=True,capture_output=True)
        assert json.loads(cli("worktask","board",bound=clone))==[]
        assert task not in cli("overlay",bound=clone)
        assert json.loads(cli("worktask","conflicts","--data",json.dumps({"steps":["A1"],"files":[]}),bound=clone))==[]
        cli("worktask","inspect","--task",task,bound=clone,fail=True)
        foreign=propose("step-and-module",[other],bound=clone)
        foreign_payload={"proposal":"step-and-module","expected":foreign,"action":"approve"}
        cli("review-proposal","--data",json.dumps(foreign_payload),fail=True)
        assert json.loads(cli("review-proposal","--data",json.dumps(foreign_payload),bound=clone))["id"]
        assert foreign not in cli("overlay") and proposal not in cli("overlay",bound=clone)

        evidence=[]
        for name,title in [("missing",None),("wrong","错误"),("exact","支付")]:
            candidate=copy.deepcopy(doc)
            if title:
                node={k:v for k,v in first.items() if k not in {"op","key","stage"}}
                node["title"]=title
                candidate["stages"][0]["nodes"].append(node)
            taskmap.write_text(json.dumps(candidate,ensure_ascii=False),encoding="utf8")
            legacy=original_verify(taskmap,candidate,[first])
            current=native("worktask","verify","--task",task)["approved"]
            assert len(current)==len(legacy)==1 and current[0]["key"]==legacy[0]["key"]=="step"
            assert current[0]["passed"]==legacy[0]["passed"]==(name=="exact"), (legacy,current)
            evidence.append({"case":name,"original":legacy,"rust":current})
        propose("step-and-module",[first,other])
        stale=cli("worktask","create","--plan",json.dumps(plan),fail=True)
        assert "新版" in stale, stale
        assert path.read_bytes()==original_bytes
        record={"cli_sha256":hashlib.sha256(Path(exe).read_bytes()).hexdigest(),
                "original_map_unchanged":True,"selected_items":1,"approved_items":2,
                "same_external_map_other_checkout":{"task_hidden":True,"no_false_conflict":True,"direct_inspect_refused":True,"journal_and_reviews_scoped":True},"rejected":rejected,"superseded_refused":True,"cases":evidence}
        if output: output.write_text(json.dumps(record,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
        print("PASS exact signed approval, subset dispatch, reject tampering and superseded receipt, original/native structural verdicts")


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe",type=Path,required=True)
    parser.add_argument("--output",type=Path)
    args=parser.parse_args()
    run(args.exe.resolve(strict=True),args.output)
