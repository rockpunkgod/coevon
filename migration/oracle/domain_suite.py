"""Replay the complementary domain oracles against one immutable native executable."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    opts = parser.parse_args()
    exe = opts.exe.resolve(strict=True)
    identity = hashlib.sha256(exe.read_bytes()).hexdigest()
    cases = {name: ["--exe", exe] for name in ("activity_evidence", "activity_mcp", "approved_dispatch", "map_edits",
             "export_inference", "fact_worktrees", "workbench_cli", "config_import")}
    cases.update({name: [exe] for name in ("publishing", "discovery", "anchor_lifecycle")})
    cases["semantic_cli"] = ["--compare", HERE/"semantic-cli.json", "--exe", exe]
    def execute(item):
        name, args = item
        started = time.monotonic()
        result = subprocess.run([sys.executable, "-X", "utf8", HERE/(name+".py"), *args],
                cwd=HERE.parents[1], env={**os.environ,"PYTHONUTF8":"1"}, capture_output=True, timeout=1500)
        row = {"name":name,"exit":result.returncode,"seconds":round(time.monotonic()-started,3),
               "stdout_sha256":hashlib.sha256(result.stdout).hexdigest()}
        if result.returncode:
            row["error"] = result.stderr.decode("utf8",errors="replace")[-1600:]
        print(f"{name} exit {result.returncode}", flush=True)
        return row
    with ThreadPoolExecutor(max_workers=3) as pool:
        rows=list(pool.map(execute, cases.items()))
    if hashlib.sha256(exe.read_bytes()).hexdigest()!=identity:
        raise ValueError("Candidate changed during the comparison")
    opts.output.write_text(json.dumps({"native_sha256":identity,"domains":rows},indent=2,ensure_ascii=False)+"\n",encoding="utf8")
    return int(any(row["exit"] for row in rows))

if __name__=="__main__":
    sys.exit(main())
