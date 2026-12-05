"""Exercise public refresh/locate operations with a real isolated CBM 0.9.0 binary."""
import argparse
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
import time
from query_latency import BASELINE, original_files, sha, summarise, synthetic


def measure(exe, engine, samples):
    with tempfile.TemporaryDirectory(prefix="archmap-index-perf-") as temporary:
        scratch = Path(temporary).resolve()
        original = scratch / "original"
        original_files(original)
        pinned = scratch / "archmap.exe"
        shutil.copyfile(exe, pinned)
        commands = {"python": [sys.executable, "-X", "utf8", str(original/"scripts/archmap.py")],
                    "rust_release": [str(pinned)]}
        result = {"python": platform.python_version(), "host": platform.platform(),
                  "baseline_commit": BASELINE, "rust_sha256": sha(pinned.read_bytes()),
                  "engine_version": subprocess.run([str(engine),"--version"],capture_output=True,text=True,check=True).stdout.strip(),
                  "engine_sha256": sha(engine.read_bytes()), "sets": {},
                  "measurement": "end-to-end standalone CLI process, including repo snapshot / CBM sidecar startup, index preparation and JSON response. First-observed plus alternating repetitions on same host with OS cache retained; no resident indexed-service latency inferred."}
        for count in (100, 1000):
            path, node = synthetic(scratch/f"map{count}", count)
            repo = path.parent.parent
            for git_args in [["init","-q"],["add","."],["-c","user.name=Oracle","-c","user.email=oracle@example.invalid",
                                                        "commit","-qm","synthetic Python sources"]]:
                subprocess.run(["git",*git_args],cwd=repo,check=True)
            source = node.rstrip("0123456789") + ".py"
            group = {"source_files":count//20,"functions":count,"file":source,"symbol":"sample_10","results":{}}
            result["sets"][str(count)] = group
            for op, flags in [("refresh",[]),("locate",["--file",source,"--symbol","sample_10"])]:
                times = {name: [] for name in commands}
                identities = {}
                group["results"][op] = outcome = {}
                for index in range(samples + 1):
                    for name in list(commands) if index % 2 == 0 else list(reversed(commands)):
                        # Dedicated per-implementation data roots preserve cache isolation.
                        local = scratch/f"{name}-{count}"
                        env = dict(os.environ,PYTHONUTF8="1",PYTHONDONTWRITEBYTECODE="1",ARCHMAP_CBM=str(engine),
                                   LOCALAPPDATA=str(local),ARCHMAP_ACTIVITY_ROOT=str(local/"activity"),
                                   ARCHMAP_DATA_DIR=str(local/"data"),ARCHMAP_TASKS=str(local/"tasks"))
                        for k in ("ARCHMAP_TASK_MAP","ARCHMAP_TASK_REPO"):
                            env.pop(k,None)
                        started = time.perf_counter_ns()
                        proc = subprocess.run([*commands[name],"--repo",str(repo),"facts",op,*flags],
                                              cwd=repo,env=env,capture_output=True,timeout=120)
                        times[name].append(round((time.perf_counter_ns()-started)/1e6,3))
                        res = json.loads(proc.stdout)
                        if proc.returncode or res["status"]!="ok":
                            raise RuntimeError((name,count,op,proc.returncode,res.get("error")))
                        assert res["snapshot"]["commit"], (name,count,op)
                        if op=="locate":
                            rows=res["data"]
                            assert len(rows)==1 and rows[0]["file"]==source
                            row=rows[0]
                            identity={k:row[k] for k in ("file","qualified_name","kind","language","range")}
                            if name in identities and identity!=identities[name]:
                                raise AssertionError((name,"unstable locate",identity))
                            identities[name]=identity
                for name,values in times.items():
                    outcome[name]={"first_observed_ms":values[0],**summarise(values[1:])}
                if op=="locate":
                    outcome["observed_symbols"]=identities
                    outcome["public_identity_and_range_equal"]=identities["python"]==identities["rust_release"]
        return result


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--release-exe",type=Path,required=True)
    parser.add_argument("--cbm",type=Path,required=True)
    parser.add_argument("--samples",type=int,default=5)
    parser.add_argument("--output",type=Path,required=True)
    args=parser.parse_args()
    if args.samples<2:
        parser.error("at least two warm samples required")
    result=measure(args.release_exe.resolve(),args.cbm.resolve(),args.samples)
    args.output.write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
    print(json.dumps({count:v["results"]["locate"]["public_identity_and_range_equal"] for count,v in result["sets"].items()}))

