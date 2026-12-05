"""Inventory actual old/new command help, then exercise ordinary project entrypoints in isolation."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def invoke(argv, cwd, env, stdin=""):
    r = subprocess.run(argv, cwd=cwd, env=env, input=stdin, capture_output=True, encoding="utf8", timeout=60)
    assert r.returncode == 0, (argv, r.returncode, r.stdout, r.stderr)
    return r.stdout


def help_names(output, legacy):
    if legacy:
        return re.search(r"\{([\w,-]+)\}", output)[1].split(",")
    section = output.split("Commands:")[1].split("Options:")[0]
    return re.findall(r"^  ([\w-]+)(?:\s|$)", section, re.M)


def serialize(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf8")


def audit(legacy_root, exe, out):
    legacy_root, exe = legacy_root.resolve(strict=True), exe.resolve(strict=True)
    src = legacy_root/"scripts"
    old = [sys.executable, "-B", "-X", "utf8", str(src/"archmap.py")]
    worktask = [*old[:-1], str(src/"worktask.py")]
    native = [str(exe)]
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        base = Path(temp)
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", PYTHONUTF8="1", LOCALAPPDATA=str(base/"local"),
                   ARCHMAP_DATA_DIR=str(base/"data"), ARCHMAP_ACTIVITY_ROOT=str(base/"activity"), ARCHMAP_TASKS=str(base/"tasks"))
        for name in ("ARCHMAP_TASK_MAP", "ARCHMAP_TASK_REPO"):
            env.pop(name, None)
        interfaces = []
        for legacy, entry, task, binary in [(True, old, worktask, src/"archmap.py"), (False, native, [*native,"worktask"], exe)]:
            helptext, taskhelp = (invoke([*cmd, "--help"], base, env) for cmd in (entry, task))
            names, actions = (help_names(s, legacy) for s in (helptext, taskhelp))
            flags = {}
            for name in names:
                details = invoke([*entry, "help"] if name == "help" else [*entry, name, "--help"], base, env)
                flags[name] = sorted(set(re.findall(r"(?<!\w)--[\w-]+", details)))
            with binary.open("rb") as f:
                checksum = hashlib.file_digest(f, "sha256").hexdigest()
            label = "legacy" if legacy else "native"
            record = {"entry": binary.name, "entry_sha256": checksum, "top_level": names, "help": helptext,
                      "worktask": actions, "worktask_help": taskhelp, "options": flags}
            serialize(out/f"cli-help-{label}.json", record)
            interfaces.append(record)
        left, right = interfaces
        missing = sorted(set(left["top_level"]) - set(right["top_level"]))
        flags = {k: sorted(set(v) - set(right["options"].get(k, []))) for k,v in left["options"].items()}
        flags = {k:v for k,v in flags.items() if v}
        withheld = sorted(set(left["worktask"]) - set(right["worktask"]))
        assert not missing and flags == {"open":["--qt"]} and withheld == ["agent-event","event"], (missing,flags,withheld)
        repo = base/"模拟项目"
        path = repo/"docs/arch-map.json"
        path.parent.mkdir(parents=True)
        doc = {"schema":2,"project":"sample","root":".","stages":[{"id":"A","name":"服务","main":True,
               "nodes":[{"id":"A1","title":"分析","what":"处理请求","code":["source.py:run"]}]}], "history":[]}
        path.write_text(json.dumps(doc, ensure_ascii=False), encoding="utf8")
        (repo/"source.py").write_text("def run():\n    return 1\n", encoding="utf8")
        (repo/"fixture.ioc").write_text("Mcu.Name=STM32F103\nMcu.IP0=USART1\nUSART1.BaudRate=9600\n", encoding="utf8")
        for args in (["init","-q"],["add","."],["-c","user.name=fixture","-c","user.email=x@example.invalid","commit","-qm","sample"]):
            subprocess.run(["git","-C",repo,*args], check=True, capture_output=True)
        checks = []
        for entry, task in [(old,worktask),(native,[*native,"worktask"])]:
            cli = [*entry,"--map",path]
            invoke([*cli, "check"], repo, env)
            invoke([*cli, "build", "--html"], repo, env)
            html = path.with_suffix(".html")
            assert 'id="arch-data"' in html.read_text(encoding="utf8")
            html.unlink()
            owners = json.loads(invoke([*cli, "owners","A1"], repo, env))
            overlay = json.loads(invoke([*cli, "overlay"], repo, env))
            imported = invoke([*cli,"import","fixture.ioc","--json"], repo, env)
            assert "usart1" in imported.lower()
            board = json.loads(invoke([*task,"board","--map",path,"--repo",repo], repo, env))
            assert board == []
            checks.append({"owners": owners, "overlay_keys": sorted(overlay), "ioc_module_present":True,
                           "map_check_passing":True, "fresh_html_contains_embedded_map":True, "board_empty":True})
        assert checks[0] == checks[1], checks
        report = {"legacy_sha256":left["entry_sha256"],"native_sha256":right["entry_sha256"],
                  "legacy_top_level":len(left["top_level"]), "missing_top_level":missing,
                  "replaced_options":flags,"host_authority_replaced_actions":withheld,
                  "additional_top_level":sorted(set(right["top_level"]) - set(left["top_level"])),
                  "isolated_results_match":checks[0]}
        serialize(out/"cli-inventory.json", report)
        print(json.dumps(report, ensure_ascii=False))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("legacy-root","exe","out"):
        parser.add_argument("--"+flag, required=True, type=Path)
    opts = parser.parse_args()
    audit(opts.legacy_root, opts.exe, opts.out)
