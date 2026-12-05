"""Read project settings saved by the original app.model in a disposable data directory."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]

def compare(legacy):
    with tempfile.TemporaryDirectory(prefix="archmap-old-state-") as tmp:
        root = Path(tmp)
        project = root / "演示文件夹" / "docs" / "arch-map.json"
        project.parent.mkdir(parents=True)
        nodes = [{"id": name, "title": name} for name in ("A1", "A2")]
        project.write_text(json.dumps({"project":"示例","schema":2,"stages":[{"id":"A","nodes":nodes}]}),encoding="utf-8")
        state = {
            "view":"changes","sel":["A2","missing","A1"],"action":"change","note":"旧草稿","details":False,
            "basket":[{"ids":["A1","A2"],"goals":["更稳"],"note":"核实交接","action":"change"},
                      {"ids":["A1"],"difference":{"key":"proposal-1"},"approval":"historical-id"}],
            "chat_agent":"antigravity","gemini_model":"chosen-model","gemini_efforts":{"chosen-model":"high"},
            "codex_dispatch":{"model":"user-codex","effort":"medium"},"claude_model":"user-claude","claude_efforts":{"user-claude":"xhigh"},
            "role_agents":{"BACKEND":"AGY"},"gemini_dispatch":{"model":"frozen-preference","effort":"medium"}
        }
        payload = root / "state-input.json"
        payload.write_text(json.dumps(state,ensure_ascii=False),encoding="utf8")
        appdata = root / "data"
        native = root / "rust" / "workspace.json"
        env = {**os.environ, "LOCALAPPDATA":str(appdata), "PYTHONUTF8":"1"}
        subprocess.run([sys.executable,"-c",
            "import sys,json;from pathlib import Path;sys.path.insert(0,sys.argv[1]);import model;"
            "p=Path(sys.argv[2]);model.save_state(p,json.loads(Path(sys.argv[3]).read_text(encoding='utf8')));model.remember_map(p)",
            str(legacy/"app"),str(project),str(payload)],env=env,check=True)
        files = list((appdata/"arch-map").rglob("*.json"))
        def digests():
            return {p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
        before = digests()
        env={**os.environ,"ARCHMAP_DESKTOP_STATE":str(native),"ARCHMAP_ORACLE_STATE_MAP":str(project),
             "ARCHMAP_LEGACY_DATA_DIR":str(appdata/"arch-map")}
        subprocess.run(["cargo","test","--locked","-p","archmap-host","reads_the_original_programs_saved_project",
                        "--","--ignored","--test-threads=1"],cwd=ROOT,env=env,check=True)
        assert before == digests() and len(files)==2 and native.is_file()
        return {"oracle":"original Python app.model.save_state/remember_map to Rust desktop preferences",
                "old_files_unchanged":True,"old_file_count":len(files),"new_state_created":True,
                "checked":["recent map","stable selection","multi-target basket","historical approval retained without authority",
                           "saved chat model/effort","role alias and dispatch preference","draft","persisted native reload"]}

if __name__ == "__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--legacy",type=Path,required=True)
    parser.add_argument("--output",type=Path)
    args=parser.parse_args()
    report=json.dumps(compare(args.legacy.resolve()),indent=2,ensure_ascii=False)+"\n"
    if args.output: args.output.write_text(report,encoding="utf8")
    print(report,end="")
