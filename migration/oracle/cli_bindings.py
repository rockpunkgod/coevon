"""Launch both MCP configurations and compare CBM build identities in a disposable Git project."""
import argparse
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile


def run(argv, cwd, env, *, stdin="", code=0):
    p = subprocess.run(argv, input=stdin, cwd=cwd, env=env, encoding="utf8", capture_output=True, timeout=160)
    assert p.returncode == code, (argv, p.returncode, p.stderr, p.stdout)
    return p.stdout


def wire(server, cwd, env, method, params):
    messages = [{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-11-25"}},
                {"jsonrpc": "2.0", "id": 2, "method": method, "params": params}]
    out = run(server, cwd, env, stdin="".join(json.dumps(m)+"\n" for m in messages))
    init, response = map(json.loads, out.splitlines())
    assert init["result"]["protocolVersion"] == "2025-11-25"
    return response


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verify(old_root, exe, cbm):
    old_root, exe, cbm = (p.resolve(strict=True) for p in (old_root, exe, cbm))
    origin = old_root / "scripts/archmap.py"
    tools = ([sys.executable, "-B", "-X", "utf8", str(origin)], [str(exe)])
    evidence = {"legacy_cli_sha256": digest(origin), "native_sha256": digest(exe), "cbm_sha256": digest(cbm)}
    with tempfile.TemporaryDirectory() as folder:
        base = Path(folder)
        repo = base / "项目 A"
        path = repo / "docs/arch-map.json"
        path.parent.mkdir(parents=True)
        doc = {"schema": 2, "project": "绑定项目", "root": ".", "stages": [
            {"id":"A","name":"test","nodes":[{"id":"A1","title":"唯一项目功能","what":"read","code":["sensor.c:read_value"]}]}]}
        path.write_text(json.dumps(doc, ensure_ascii=False), encoding="utf8")
        (repo/"sensor.c").write_text("int read_value(void){return 3;}\n", encoding="utf8")
        for args in (["init","-q"],["add","."],["-c","user.name=fixture","-c","user.email=x@example.invalid","commit","-qm","sample"]):
            subprocess.run(["git","-C",repo,*args], check=True, capture_output=True)
        journal, other = base/"活动 日志", base/"unrelated cwd"
        other.mkdir()
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", PYTHONUTF8="1",
                   LOCALAPPDATA=str(base/"local"), ARCHMAP_ACTIVITY_ROOT=str(journal), ARCHMAP_CBM=str(cbm))
        for k in ("ARCHMAP_TASK_MAP", "ARCHMAP_TASK_REPO", "ARCHMAP_DATA_DIR"):
            env.pop(k, None)
        launch_env = dict(env, ARCHMAP_ACTIVITY_ROOT=str(other/"wrong-journal"))
        presets = [("external", [], False), ("Cursor", ["--agent", "Cursor", "--read-only"], True),
                   ("Claude Code", ["--agent", "Claude Code", "--read-only"], True),
                   ("Codex", ["--agent", "Codex"], False)]
        expected_rows = []
        for index, tool in enumerate(tools):
            direct = [*tool, "--map", path, "--repo", repo, "mcp"]
            assert "result" in wire(direct, other, env, "tools/list", {})
            for agent, opts, read_only in presets:
                available = list(journal.rglob("*.sqlite"))
                config = json.loads(run([*tool, "--map", path, "--repo", repo, "mcp-config", *opts], repo, env))
                assert list(journal.rglob("*.sqlite")) == available and set(config) == {"mcpServers"}
                binding, = config["mcpServers"].values()
                expected = ["--map", str(path), "--repo", str(repo), "mcp", "--agent", agent, "--activity-root", str(journal)]
                if read_only:
                    expected.append("--read-only")
                assert Path(binding["command"]).is_absolute()
                assert Path(binding["command"]).samefile(sys.executable if index == 0 else exe)
                assert binding["args"] == (["-I", "-B", "-X", "utf8", str(origin)] if index == 0 else []) + expected
                server = [binding["command"], *binding["args"]]
                names = {t["name"] for t in wire(server, other, launch_env, "tools/list", {})["result"]["tools"]}
                assert {"where","owners","criteria","impact"} <= names and ("progress" in names) != read_only
                answer = wire(server, other, launch_env, "tools/call", {"name": "where", "arguments": {"ids": ["A1"]}})
                assert "唯一项目功能" in answer["result"]["content"][0]["text"]
                seen = wire(server, other, launch_env, "tools/call",
                            {"name":"progress","arguments":{"steps":["A1"],"message":"bound"}})
                if read_only:
                    assert "error" in seen
                else:
                    assert json.loads(seen["result"]["content"][0]["text"])["recorded"]
                    expected_rows.append(agent)
        db, = journal.rglob("*.sqlite")
        with closing(sqlite3.connect(db)) as conn:
            rows = [json.loads(r[0]) for r in conn.execute("select body from events order by seq")]
        assert [r["agent"] for r in rows] == expected_rows
        assert all(r["workspace"] == str(repo) and r["map"] == str(path) for r in rows)
        assert not (other/"wrong-journal").exists()
        external = base/"外部地图"/"checkout.json"
        external.parent.mkdir()
        external.write_text(json.dumps(dict(doc,repo=str(repo))), encoding="utf8")
        marker = base/"local/Programs/ArchMap/engine.json"
        marker.parent.mkdir(parents=True)
        store = base/"另选数据目录"
        marker.write_text(json.dumps({"data_dir": str(store)}), encoding="utf8")
        profile_env = dict(env)
        profile_env.pop("ARCHMAP_ACTIVITY_ROOT")
        def private_state():
            return sorted((str(p.relative_to(base)), digest(p) if p.is_file() else None) for p in base.rglob("*"))
        before = private_state()
        for tool in tools:
            for options, cwd, chosen in ((["--map",repo],other,path),([],path.parent,path),(["--map",external],other,external)):
                servers=json.loads(run([*tool,*options,"mcp-config"],cwd,profile_env))["mcpServers"]
                # The legacy Python tool names the server "archmap"; Coevon names it "coevon".
                conf=servers["coevon" if tool==[str(exe)] else "archmap"]
                args=conf["args"]
                assert Path(args[args.index("--map")+1]).samefile(chosen)
                assert Path(args[args.index("--repo")+1]).samefile(repo)
                assert Path(args[args.index("--activity-root")+1])==store/"activity"
                assert before==private_state()
        denied=dict(env,ARCHMAP_TASK_MAP=str(path),ARCHMAP_TASK_REPO=str(repo))
        result=subprocess.run([exe,"--map",external,"--repo",repo,"mcp-config"],cwd=other,env=denied,capture_output=True)
        assert result.returncode==1 and b"WORKSPACE_MISMATCH" in result.stderr
        evidence["mcp"] = {"presets": [r[0] for r in presets], "settings_files_written": 0,
                           "recorded_actors": expected_rows, "wrong_directory_rebind": False,
                           "both_direct_default_handshakes": True, "readonly_write_refused": True,
                           "map_discovery_external_and_profile_data_directory": True,
                           "off_assignment_config_refused":True}
        sdk = base / "工具 链"
        sdk.mkdir()
        compdb, driver = sdk/"compile_commands.json", sdk/"driver fixture.exe"
        compdb.write_bytes(b"[]")
        driver.write_bytes(b"fixture compiler identity only")
        def facts(tool, op, *args, code=0):
            return json.loads(run([*tool, "--repo", repo, "facts", op, *args], other, env, code=code))
        for tool in tools:
            for option, value in (("--database", compdb), ("--driver", driver)):
                fail = facts(tool, "capabilities", option, value, code=1)
                assert fail["error"]["code"] == "INVALID_ARGUMENT" and fail["snapshot"] is None
            assert facts(tool, "capabilities", "--database", compdb, "--driver", driver)["data"]["build_context"] is False
        snapshots = []
        for iteration in range(3):
            if iteration == 1:
                compdb.write_bytes(b"[ ]")
            if iteration == 2:
                driver.write_bytes(b"updated identity")
            projected = []
            for tool in tools:
                out = facts(tool, "locate", "--symbol", "read_value", "--database", compdb, "--driver", driver)
                snapshot = out["snapshot"]
                assert out["data"][0]["qualified_name"] == "read_value"
                projected.append(tuple(snapshot[k] for k in ("commit","root","worktree_fingerprint","build_context_fingerprint")))
            assert projected[0] == projected[1], projected
            snapshots.append(projected[0])
        assert len({s[2] for s in snapshots}) == len({s[3] for s in snapshots}) == 3
        evidence["facts"] = {"engines": 2, "same_symbol": "read_value", "both_partial_inputs_refused": True,
                             "unchanged_commit": len({s[0] for s in snapshots}) == 1,
                             "matched_workspace_and_build_fingerprints": len(snapshots),
                             "database_and_driver_replacements_change_identity": True,
                             "cbm_compiler_context_capability": False}
        plain = base/"无 Git 的源码"
        nested = plain/"source"
        nested.mkdir(parents=True)
        (nested/"sensor.c").write_bytes((repo/"sensor.c").read_bytes())
        scoped = []
        for tool in tools:
            body = json.loads(run([*tool,"--repo",plain,"facts","locate","--root","source","--symbol","read_value"], other, env))
            s = body["snapshot"]
            assert body["data"][0]["qualified_name"] == "read_value" and s["commit"] is None
            scoped.append((s["repo_path"],s["root"],s["worktree_fingerprint"]))
        assert scoped[0] == scoped[1]
        evidence["facts"]["standalone_project_scoped_snapshot_matches"] = True
    return evidence


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--legacy-root", required=True, type=Path)
    args.add_argument("--exe", required=True, type=Path)
    args.add_argument("--cbm", required=True, type=Path)
    args.add_argument("--out", type=Path)
    opts = args.parse_args()
    report = json.dumps(verify(opts.legacy_root, opts.exe, opts.cbm), indent=2, ensure_ascii=False) + "\n"
    if opts.out:
        opts.out.write_text(report, encoding="utf8")
    print(report)
