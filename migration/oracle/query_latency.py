"""Measure process-to-output query latency on one Windows host, with observed parity per query."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from baseline_files import BASELINE, extract_original


def sha(data):
    return hashlib.sha256(data).hexdigest()


def synthetic(directory, count):
    stages = []
    docs = directory / "docs"
    docs.mkdir(parents=True)
    for group in range(count // 20):
        # Fixed alphabetic stage keys keep both business ID resolvers in their supported domain.
        label = "S" + chr(65 + group // 26) + chr(65 + group % 26)
        path = directory / (label + ".py")
        nodes, lines = [], []
        for step in range(1, 21):
            symbol = f"sample_{step}"
            nodes.append({
                "id": label + str(step), "title": f"读取样本 {step}", "what": "获取该通道的采集值",
                "code": [f"{path.name}:{symbol}"], "modules": ["sensors:读"] if step % 4 == 0 else [],
            })
            lines += [f"def {symbol}():", "    return read_value(sensor_bus)", ""]
        path.write_text("\n".join(lines), encoding="utf8")
        stages.append({"id": label, "name": "采集段 " + label, "nodes": nodes})
    start = stages[len(stages)//2]["nodes"][9]["id"]
    data = {"schema": 2, "project": f"{count} 步合成传感器项目", "root": ".",
            "start": stages[0]["nodes"][0]["id"], "stages": stages,
            "modules": [{"id": "sensors", "name": "采集总线", "match": ["sensor_bus"]}]}
    path = docs / "arch-map.json"
    path.write_text(json.dumps(data, ensure_ascii=False), encoding="utf8")
    return path, start


def original_files(directory):
    extract_original(directory, ["scripts", "win", "assets", "docs/arch-map.json"])
    return directory / "docs/arch-map.json", "D3"


def summarise(samples):
    values = sorted(samples)
    return {"samples_ms": samples, "median_ms": round(statistics.median(values), 3),
            "nearest_rank_p95_ms": values[math.ceil(0.95 * len(values)) - 1]}


def measure(exe, samples):
    with tempfile.TemporaryDirectory(prefix="archmap-query-perf-") as temp:
        scratch = Path(temp).resolve()
        pinned = scratch / "archmap.exe"
        shutil.copyfile(exe, pinned)
        original = scratch / "archmap-original"
        real_map, real_id = original_files(original)
        env = dict(os.environ, PYTHONUTF8="1", PYTHONDONTWRITEBYTECODE="1",
                   ARCHMAP_ACTIVITY_ROOT=str(scratch/"activity"), LOCALAPPDATA=str(scratch/"local"),
                   ARCHMAP_TASKS=str(scratch/"tasks"), ARCHMAP_DATA_DIR=str(scratch/"data"))
        for key in ("ARCHMAP_TASK_MAP", "ARCHMAP_TASK_REPO", "ARCHMAP_CBM"):
            env.pop(key, None)
        bins = {"python": [sys.executable, "-X", "utf8", str(original/"scripts/archmap.py")],
                "rust_release": [str(pinned)]}
        report = {"baseline_commit": BASELINE, "release_exe_sha256": sha(pinned.read_bytes()),
                  "python": platform.python_version(), "host": platform.platform(),
                  "measurement": "wall clock from process creation to stdout+exit; fresh process each invocation; first observation and alternating warm-cache repetitions; OS disk cache was not evicted; other desktop activity possible",
                  "datasets": {}}
        for name, path, node in [
            ("repo-map",real_map,real_id), ("synthetic-100",*synthetic(scratch/"map100",100)),
            ("synthetic-1000",*synthetic(scratch/"map1000",1000))]:
            data = json.loads(path.read_bytes())
            group = {"nodes": sum(len(s["nodes"]) for s in data["stages"]),
                     "modules": len(data["modules"]), "stages": len(data["stages"]), "query": node,
                     "map_sha256": sha(path.read_bytes()), "results": {}}
            report["datasets"][name] = group
            for verb in ["where", "impact"]:
                group["results"][verb] = observation = {}
                raw = {"python": [], "rust_release": []}
                hashes = {"python": set(), "rust_release": set()}
                for run in range(samples + 1):
                    order = list(bins) if run % 2 == 0 else list(reversed(bins))
                    for implementation in order:
                        started = time.perf_counter_ns()
                        result = subprocess.run([*bins[implementation],"--map",str(path),verb,node],
                                                cwd=path.parent.parent, env=env, capture_output=True, timeout=90)
                        elapsed = (time.perf_counter_ns() - started) / 1_000_000
                        if result.returncode:
                            raise RuntimeError((implementation,name,verb,result.stderr.decode("utf8","replace")[:250]))
                        raw[implementation].append(round(elapsed, 3))
                        hashes[implementation].add(sha(result.stdout.replace(b"\r\n",b"\n")))
                for implementation, runs in raw.items():
                    observation[implementation] = {"first_observed_ms":runs[0], **summarise(runs[1:]),
                                                   "stdout_sha256_lf":sorted(hashes[implementation])}
                observation["outputs_match"] = (len(hashes["python"]) == 1 and hashes["python"] == hashes["rust_release"])
        return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--release-exe", type=Path, required=True)
    parser.add_argument("--samples", type=int, default=10)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.samples < 2:
        parser.error("at least two measured repetitions are required")
    report = measure(args.release_exe.resolve(), args.samples)
    args.output.write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
    print(json.dumps({k:{op:r["outputs_match"] for op,r in v["results"].items()}
                      for k,v in report["datasets"].items()}))

