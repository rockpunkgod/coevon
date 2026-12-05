"""Exercise the pinned CBM through the Rust executable, using two real Git worktrees.
Source and symbols are synthetic. Nothing is run in either user's project or real devices.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from facts.normalize import definitions


def git(repo, *args):
    return subprocess.run(["git", "-C", repo, *args], capture_output=True, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path)
    args = parser.parse_args()
    binary = args.exe.resolve(strict=True)
    def facts(repo, *args, ok=True, env=None):
        proc = subprocess.run([binary,"facts",*args,"--repo",repo],capture_output=True,env=env,timeout=140)
        assert (proc.returncode == 0) == ok, (proc.returncode,proc.stdout,proc.stderr)
        return json.loads(proc.stdout)
    with tempfile.TemporaryDirectory() as temp:
        parent = Path(temp)
        repo = parent/"base"; repo.mkdir()
        work = parent/"isolated"
        git(repo,"init","-q","-b","feature")
        original=b"#ifdef ENABLE\nint sense(void){return 3;}\n#endif\nint report(void){return sense();}\n"
        (repo/"device.c").write_bytes(original)
        git(repo,"add","device.c")
        git(repo,"-c","user.name=fixture","-c","user.email=fixture@example.invalid","commit","-qm","baseline")
        git(repo,"worktree","add","-q","--detach",str(work),"HEAD")
        primary=facts(repo,"symbols","--file","device.c")
        checkout=facts(work,"symbols","--file","device.c")
        assert primary["snapshot"]["index_id"] != checkout["snapshot"]["index_id"]
        assert primary["snapshot"]["commit"] == checkout["snapshot"]["commit"]
        assert Path(checkout["snapshot"]["repo_path"]).samefile(work)
        expected,complete=definitions("device.c",original)
        assert complete
        byname=lambda rows:{s["qualified_name"]:s for s in rows}
        reference=byname(expected); candidate=byname(primary["data"])
        for key,symbol in reference.items():
            for field in ("signature_hash","body_hash","range","hash_version"):
                assert symbol[field] == candidate[key][field],(key,field,symbol,candidate[key])
        body=original.replace(b"return 3;",b"/* changed formatting */ return 3 ;")
        (work/"device.c").write_bytes(body)
        fmt=facts(work,"locate","--symbol","sense","--file","device.c")
        assert fmt["snapshot"]["worktree_fingerprint"]!=checkout["snapshot"]["worktree_fingerprint"]
        assert fmt["data"][0]["body_hash"]==candidate["sense"]["body_hash"]
        (work/"device.c").write_bytes(body.replace(b"return 3",b"return 4"))
        changed=facts(work,"locate","--symbol","sense")
        assert changed["data"][0]["body_hash"]!=candidate["sense"]["body_hash"]
        assert changed["snapshot"]["commit"]==checkout["snapshot"]["commit"]
        calls=facts(repo,"callees","--symbol","report")
        assert any(e["from"]["qualified_name"]=="report" and e["to"]["qualified_name"]=="sense" for e in calls["data"])
        denied=facts(repo,"refresh",env=dict(os.environ,ARCHMAP_CBM=str(parent/"absent.exe")),ok=False)
        assert denied["snapshot"] is None and denied["error"]["code"]=="ENGINE_UNAVAILABLE"
        assert (repo/"device.c").read_bytes()==original
        assert not (repo/".codebase-memory").exists() and not (work/".codebase-memory").exists()
    print("PASS native CBM worktree/root isolation, dirty HEAD, legacy C fingerprints, CALLS, missing engine and private index")
if __name__=="__main__":
    main()
