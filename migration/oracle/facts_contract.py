"""Exercise the same CBM executable through frozen Python and Rust in two real Git worktrees."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def fingerprint(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def audit(legacy, exe, cbm):
    exe, cbm, script = exe.resolve(strict=True), cbm.resolve(strict=True), (legacy/"scripts/archmap.py").resolve(strict=True)
    tools = ([sys.executable, "-B", "-X", "utf8", str(script)], [str(exe)])
    env = dict(os.environ, ARCHMAP_CBM=str(cbm), PYTHONDONTWRITEBYTECODE="1", PYTHONUTF8="1")
    git = lambda project, *args: subprocess.run(["git","-C",project,*args], check=True, capture_output=True)
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        project, ci = base/"main", base/"detached CI"
        folder = project/"src"
        folder.mkdir(parents=True)
        git(project, "init", "-q", "-b", "fixture")
        git(project, "config", "core.autocrlf", "false")
        for name in ("alpha.py", "beta.py"):
            (folder/name).write_bytes(b"def common():\n    return 1\n")
        (folder/"firmware.c").write_bytes(b"int tick(void){return 1;}\nint main(void){return tick();}\n")
        git(project, "add", ".")
        git(project,"-c","user.name=fixture","-c","user.email=ci@example.invalid","commit","-qm","baseline")
        git(project, "worktree", "add", "-q", "--detach", str(ci), "HEAD")
        def query(tool, repo, op, *args, code=0):
            r = subprocess.run([*tool,"--repo",repo,"facts",op,"--root","src",*args], env=env, cwd=repo,
                               capture_output=True, encoding="utf8", timeout=120)
            assert r.returncode == code,(op,args,r.returncode,r.stderr,r.stdout)
            return json.loads(r.stdout)
        def pair(repo, op, *args, code=0):
            return [query(t,repo,op,*args,code=code) for t in tools]
        def refresh(repo):
            a,b = (r["snapshot"] for r in pair(repo,"refresh"))
            assert a["coverage"] == b["coverage"] == "partial"
            for k in ("repo_path","root","commit","worktree_fingerprint","build_context_fingerprint",
                      "excluded","skipped_count","unreadable","file_count","scope_policy"):
                assert a[k] == b[k], (k,a[k],b[k])
            return a["worktree_fingerprint"]
        baseline = refresh(project)
        assert refresh(ci) == baseline
        (ci/"src/app.log").write_bytes(b"ordinary runtime log")
        (ci/"outside.py").write_bytes(b"unrelated = 1")
        assert refresh(ci) == baseline
        (ci/"src/alpha.py").write_bytes(b"def common():\n    return 2\n")
        assert refresh(ci) != baseline and refresh(project) == baseline
        cases = []
        for op, args, status, error, code in (
            ("locate", ["--symbol","common"], "partial","AMBIGUOUS",1),
            ("impact", ["--symbol","common"], "partial","AMBIGUOUS",1),
            ("callees", ["--symbol","absent"], "partial","INCOMPLETE_COVERAGE",1),
            ("locate", ["--symbol","absent","--file","src/alpha.py"], "error","NOT_FOUND",1),
            ("symbols", ["--file","../outside"], "error","INVALID_ARGUMENT",1),
            ("locate", ["--symbol","common","--file","./src/alpha.py"], "ok",None,0),
            ("impact", ["--symbol","main","--direction","down","--depth","3","--limit","1"],"ok",None,0),
        ):
            for r in pair(ci,op,*args,code=code):
                assert r["status"]==status and (r["error"] or {}).get("code")==error,(op,args,r)
                if error=="AMBIGUOUS":
                    assert [s["file"] for s in r["data"]]==["src/alpha.py","src/beta.py"]
                if status == "error":
                    assert r["snapshot"] is None
                if op=="impact" and status=="ok":
                    assert r["data"]["truncated"] and len(r["data"]["symbols"])==1
            cases.append({"command":op,"args":args,"status":status,"error":error})
        for i, tool in enumerate(tools):
            inflight = base/("inflight-"+str(i))
            inflight.mkdir()
            private_env = dict(env,TEMP=str(inflight),TMP=str(inflight),TMPDIR=str(inflight))
            target = ci/"src/alpha.py"
            original = target.read_bytes()
            with subprocess.Popen([*tool,"--repo",ci,"facts","refresh","--root","src"],env=private_env,
                                  cwd=ci,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as child:
                end = time.monotonic()+45
                try:
                    while not any(inflight.glob("*/request.json")):
                        if child.poll() is not None or time.monotonic()>end:
                            raise AssertionError("private CBM indexing request not observed")
                        time.sleep(.005)
                    # Both implementations write the private request only after capturing input identity.
                    target.write_bytes(original+b"# concurrent source change\n")
                    stdout, stderr = child.communicate(timeout=120)
                    answer=json.loads(stdout)
                    assert child.returncode==1 and answer["error"]["code"]=="SOURCE_CHANGED" and answer["snapshot"] is None,(answer,stderr)
                finally:
                    if child.poll() is None:
                        child.kill()
                        child.wait()
                    target.write_bytes(original)
            assert not list(inflight.iterdir())
        inside=ci/".git-temp"
        inside.mkdir()
        for i, tool in enumerate(tools):
            outside=base/("outside-"+str(i))
            outside.mkdir()
            private_env=dict(env,TEMP=str(inside),TMP=str(inside),TMPDIR=str(inside),LOCALAPPDATA=str(outside))
            r=subprocess.run([*tool,"--repo",ci,"facts","refresh","--root","src"],cwd=ci,env=private_env,
                             capture_output=True,check=True,timeout=120)
            assert json.loads(r.stdout)["status"]=="ok" and not list(inside.iterdir())
            assert (outside/"ArchMap/fact-cache").is_dir()
    return {"legacy_sha256":fingerprint(script),"native_sha256":fingerprint(exe),"cbm_sha256":fingerprint(cbm),
            "same_detached_head_equal_scoped_identity":True,"unrelated_log_and_out_of_scope_file_stable":True,
            "dirty_detached_source_changes_only_its_fingerprint":True,"coverage_details_match":True,
            "source_changed_after_engine_request_refused_by_both":True,
            "workspace_local_temp_redirected_to_outside_cache":True,"queries":cases}


if __name__ == "__main__":
    p=argparse.ArgumentParser(description=__doc__)
    for flag in ("legacy-root","exe","cbm","out"):
        p.add_argument("--"+flag, type=Path, required=True)
    arg=p.parse_args()
    result=json.dumps(audit(arg.legacy_root,arg.exe,arg.cbm),indent=2)+"\n"
    arg.out.write_text(result,encoding="utf8")
    print(result)
