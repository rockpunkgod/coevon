"""Exercise the legacy CLI and compare source inference with a native Rust CLI on synthetic projects."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

REPO = Path(__file__).resolve().parents[2]
LEGACY = [sys.executable, str(REPO / "scripts/archmap.py")]

def fixture():
    stages = []
    for stage, entries in [
        ("A", [("A1", "poll", []), ("A2", "MX_UART_Init", []), ("A3", "callback_step", []),
               ("A4", "message_only", []), ("A5", "boundary", [])]),
        ("B", [("B1", "on_rx", ["uart3:写"]), ("B2", "send_cmd", ["uart3"])]),
    ]:
        stages.append({"id":stage, "name":stage, "system":"sys", "parallel":True, "nodes":[
            {"id":i, "title":label, "what":"执行 " + label, "code":[f"drv.py:{label}"], "modules":manual}
            for i,label,manual in entries]})
    return {
        "schema":2, "project":"ArchMap 离线研究 <温度> & 信号", "root":".",
        "start":"A1", "systems":[{"id":"sys","label":"温度 <em>计数</em> & 显示","note":"来源 <small>系统</small>"}],
        "stages":stages, "modules":[{"id":"uart3","name":"UART3","match":["huart3","u3"]},
                                   {"id":"imu","name":"IMU","via":["uart3"]}],
    }

SOURCE = '''def poll():
    """huart3 read_reg()"""
    log("huart3 read_reg() 异常")
    write_tx(huart3)
    return read_reg(huart3)
def MX_UART_Init():
    read_reg(huart3)
def on_rx():
    return recv(huart3)
def send_cmd():
    write_tx(huart3)
def callback_step():
    return onMessage(huart3)
def message_only():
    log("huart3 unavailable")
    # read_reg(huart3)
def boundary():
    write_tx(huart34)
    write_tx(u3)
'''

def emit(directory, exe):
    project = directory/"project"
    docs = project/"docs"
    docs.mkdir(parents=True)
    path = docs/"arch-map.json"
    path.write_text(json.dumps(fixture(),ensure_ascii=False),encoding="utf8")
    (project/"drv.py").write_text(SOURCE,encoding="utf8")
    env = dict(os.environ, PYTHONUTF8="1",ARCHMAP_DATA_DIR=str(directory/"appdata"),ARCHMAP_TASKS=str(directory/"tasks"))
    def run(command,args,check=True):
        result=subprocess.run(command+["--map",str(path)]+args,cwd=project,env=env,capture_output=True,timeout=75)
        if check and result.returncode:
            raise RuntimeError((result.stdout+result.stderr).decode("utf8","replace"))
        return result
    subprocess.run(["git","init","-q"],cwd=project,check=True)
    subprocess.run(["git","add","."],cwd=project,check=True)
    subprocess.run(["git","-c","user.name=Oracle","-c","user.email=oracle@example.invalid","commit","-qm","fixture"],cwd=project,check=True)
    old=json.loads(run(LEGACY,["export"]).stdout)["resolved"]
    core={k:old[k] for k in ("links","edges","traces")}
    assert core["links"]["A1"]["uart3"]["at"]=="drv.py:5"
    assert core["links"]["A2"]["uart3"]["how"]=="配置"
    assert core["links"]["A3"]["uart3"]["how"]=="收"
    assert "A4" not in core["links"] and "A5" not in core["links"]
    assert "B2" not in core["traces"]["B1"]["down"] and "B2" in core["traces"]["imu"]["down"]
    metadata={"links":core["links"], "edges":len(core["edges"]), "traces":core["traces"]}
    original=run(LEGACY,["build","--html"])
    for ext in ("html","md"):
        data=path.with_suffix("."+ext).read_bytes()
        metadata["legacy_"+ext]={"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
    metadata["legacy_build_stdout"]=original.stdout.decode("utf8").replace(str(docs),"$DOCS").splitlines()
    if exe:
        native=json.loads(run([str(exe)],["export"]).stdout)["resolved"]
        for key in core:
            assert native[key]==core[key], (key,native[key],core[key])
        metadata["native_semantic_contract"]="exact match for links, edges and traces"
    return metadata

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--exe",type=Path)
    parser.add_argument("--output",type=Path)
    parser.add_argument("--keep",type=Path,help="New evidence directory for synthetic documents")
    args=parser.parse_args()
    if args.keep:
        args.keep.mkdir(parents=True,exist_ok=False)
        data=emit(args.keep,args.exe)
    else:
        with tempfile.TemporaryDirectory(prefix="archmap-source-oracle-") as directory:
            data=emit(Path(directory),args.exe)
    text=json.dumps(data,ensure_ascii=False,indent=2)
    if args.output:
        args.output.write_text(text+"\n",encoding="utf8")
    print(text)
if __name__=="__main__":
    main()


