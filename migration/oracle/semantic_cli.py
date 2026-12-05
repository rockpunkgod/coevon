"""Capture/replay CLI behavior against a disposable, synthetic two-stage project."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def run_cases(command, *, python_reference=False):
    doc = {
        "schema": 2, "project": "温度控制", "root": ".", "start": "A1",
        "stages": [
            {"id": "A", "name": "采集", "main": True, "nodes": [
                {"id": "A1", "title": "读取", "what": "采集信号", "code": ["app.py:read"]},
                {"id": "A2", "title": "整形", "what": "转换单位", "code": ["app.py:convert"],
                 "modules": ["sensor:读"], "criteria": {"io": "产生温度值"}}]},
            {"id": "B", "name": "显示", "main": True, "nodes": [
                {"id": "B1", "title": "输出", "what": "显示温度", "code": ["app.py:show"]}]}],
        "links": [{"from": "A2", "to": "B1", "label": "温度值"}],
        "modules": [{"id": "sensor", "name": "传感器", "kind": "硬件", "what": "读取温度"}],
        "retired": {"A3": "A2"}, "history": [],
    }
    cases = [
        ("check", ["check"]), ("lookup", ["where", "A1"]),
        ("range", ["where", "A1-A2"]), ("retired", ["where", "A3"]),
        ("unknown", ["where", "X7"]), ("module", ["where", "sensor"]),
        ("search", ["where", "读取"]), ("multi", ["where", "A2", "A2", "B1"]),
        ("up", ["impact", "--up", "B1"]), ("down", ["impact", "A1"]),
        ("both", ["impact", "--both", "sensor"]), ("absent", ["impact", "X7"]),
        ("criteria", ["criteria", "A2"]), ("owners", ["owners", "A1"]),
    ]
    outcomes = []
    with tempfile.TemporaryDirectory() as directory:
        base = Path(directory)
        repo = base / "project"
        (repo / "docs").mkdir(parents=True)
        env = dict(os.environ, LOCALAPPDATA=str(base / "state"), ARCHMAP_ACTIVITY_ROOT=str(base / "events"),
                   ARCHMAP_CBM=str(base / "no-engine"), PYTHONUTF8="1")
        if python_reference:
            env["ARCHMAP_PYTHON_ONLY"] = "1"
        for key in ("ARCHMAP_TASK_MAP", "ARCHMAP_TASK_REPO"):
            env.pop(key, None)
        (repo / "app.py").write_text("def read():\n    return 0\ndef convert(v):\n    return v\ndef show(v):\n    print(v)\n", encoding="utf-8")
        path = repo / "docs/arch-map.json"
        path.write_bytes(json.dumps(doc, ensure_ascii=False).encode())
        def snapshot():
            return {p.relative_to(repo).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
                    for p in repo.rglob("*") if p.is_file()}
        for label, args in cases:
            before = snapshot()
            proc = subprocess.run([*command, "--map", "docs/arch-map.json", *args],
                                  cwd=repo, env=env, capture_output=True, timeout=30)
            def text(stream):
                return stream.decode("utf-8").replace("\r\n","\n").replace(str(repo),"$REPO")
            outcomes.append({"name": label, "args": args, "status": proc.returncode,
                             "stdout": text(proc.stdout), "stderr": text(proc.stderr),
                             "changes": {p: digest for p, digest in snapshot().items() if before.get(p) != digest},
                             "removed": sorted(before.keys() - snapshot().keys())})
    return outcomes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--record", type=Path)
    mode.add_argument("--compare", type=Path)
    parser.add_argument("--exe", type=Path)
    args = parser.parse_args()
    legacy = Path(__file__).resolve().parents[2] / "scripts/archmap.py"
    results = run_cases([str(args.exe.resolve())] if args.exe else [sys.executable, "-X", "utf8", str(legacy)],
                        python_reference=args.exe is None)
    if args.record:
        args.record.write_text(json.dumps(results, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    else:
        expected = json.loads(args.compare.read_text(encoding="utf-8"))
        failures = [r["name"] for r, reference in zip(results, expected) if r != reference]
        if len(results) != len(expected) or failures:
            raise SystemExit(f"CLI oracle mismatch: {failures}")
    print(f"{len(results)} CLI cases {'recorded' if args.record else 'matched'}")


if __name__ == "__main__":
    main()

