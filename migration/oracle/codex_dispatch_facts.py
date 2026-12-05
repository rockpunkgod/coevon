"""Run the native facts front door inside the actual Windows Codex MXC workspace-write sandbox."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

def cmd(args, cwd):
    return subprocess.run(list(map(str,args)),cwd=cwd,capture_output=True,timeout=180)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for k in ("cli","codex","output","scratch"):
        p.add_argument("--"+k,required=True,type=Path)
    a=p.parse_args()
    os.environ.setdefault("SystemDrive",Path(os.environ["SystemRoot"]).drive)
    cli=a.cli.resolve(strict=True)
    codex=a.codex.resolve(strict=True)
    with tempfile.TemporaryDirectory(dir=a.scratch,prefix="cbm-mxc-") as temp:
        base=Path(temp)
        repo=base/"work"
        repo.mkdir()
        (repo/"billing.py").write_text("def quote_total(amount):\n    return amount + 17\n",encoding="utf8")
        for args in (["init","-q","-b","verification"],["add","billing.py"],["-c","user.name=Test","-c","user.email=test@localhost","commit","-qm","fixture"]):
            result=cmd(["git",*args],repo)
            result.check_returncode()
        cli_args=[cli,"--repo",repo,"facts","locate","--symbol","quote_total"]
        regular=cmd(cli_args,repo)
        regular.check_returncode()
        expected=json.loads(regular.stdout)["data"][0]
        scope=["-c",'windows.sandbox="mxc"',"-c",'sandbox_mode="workspace-write"',
               "-c","sandbox_workspace_write.exclude_tmpdir_env_var=true",
               "-c","sandbox_workspace_write.exclude_slash_tmp=true",
               "-c","sandbox_workspace_write.writable_roots=[]"]
        run=cmd([codex,"sandbox",*scope,"--",*cli_args],repo)
        try:
            packet=json.loads(run.stdout)
        except ValueError:
            packet={}
        same=run.returncode==0 and any(all(row.get(k)==expected.get(k) for k in
             ("file","qualified_name","signature_hash","body_hash")) for row in packet.get("data") or [])
        clean=not cmd(["git","status","--porcelain"],repo).stdout
        data={"candidate_sha256":hashlib.sha256(cli.read_bytes()).hexdigest(),"client_sha256":hashlib.sha256(codex.read_bytes()).hexdigest(),
              "match":same,"clean":clean,"exit":run.returncode,"native_error":packet.get("error"),
              "stderr":run.stderr.decode("utf8",errors="replace")[-450:],"symbol":expected["qualified_name"],
              "fixture_head":cmd(["git","rev-parse","HEAD"],repo).stdout.decode().strip(),"model_requests":0}
        a.output.write_text(json.dumps(data,indent=2,ensure_ascii=False)+"\n",encoding="utf8")
        print(json.dumps(data,ensure_ascii=True))
        return int(not(same and clean))

if __name__=="__main__":
    raise SystemExit(main())
