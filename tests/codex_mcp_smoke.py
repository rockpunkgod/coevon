"""Offline integration probe. Starts a Codex thread, calls MCP directly, never starts a model turn."""
from contextlib import closing
import itertools
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
import tempfile
from threading import Timer

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/archmap.py"


def main():
    scratch = SCRIPT.parents[1] / "obj"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        base = Path(tmp)
        repo = base / "workspace"
        repo.mkdir()
        path = repo / "map.json"
        doc = dict(schema=2, project="smoke", stages=[dict(id="A", name="test", nodes=[
            dict(id="A1", title="test", what="test", code=["sample.py"])])])
        path.write_text(json.dumps(doc))
        (repo / "sample.py").write_text("pass")
        env = {k: v for k,v in os.environ.items() if not k.startswith("ARCHMAP_TASK_")}
        env["CODEX_HOME"] = str(base / "codex")
        env["LOCALAPPDATA"] = str(base / "app")
        env["ARCHMAP_ACTIVITY_ROOT"] = str(base / "activity")
        Path(env["CODEX_HOME"]).mkdir()
        for args in (["init", "-q"], ["config", "user.name", "ArchMap smoke"], ["config", "user.email", "test@localhost"],
                     ["add", "."], ["commit", "-qm", "test fixture"]):
            subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True)
        task_tool = [sys.executable, "-X", "utf8", str(SCRIPT.with_name("worktask.py"))]
        task = json.loads(subprocess.check_output([*task_tool, "create", "--repo", str(repo), "--map", str(path)], env=env))
        repo, path = Path(task["repo"]), Path(task["map"])
        server_args = ["-I", "-B", "-X", "utf8", str(SCRIPT), "--map", str(path), "--repo", str(repo),
                       "mcp", "--agent", "Codex", "--host-events", "--activity-root", str(base / "activity")]
        cmd = [shutil.which("codex") or "codex", "-a", "never", "-c", 'windows.sandbox="mxc"',
               "-c", "mcp_servers.archmap.command=" + json.dumps(sys.executable),
               "-c", "mcp_servers.archmap.args=" + json.dumps(server_args), "app-server", "--stdio"]
        with subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                              cwd=repo, env=env, text=True, encoding="utf8") as proc:
            serial = itertools.count(1)
            def request(method, params):
                ident = next(serial)
                proc.stdin.write(json.dumps(dict(id=ident, method=method, params=params)) + "\n")
                proc.stdin.flush()
                for line in proc.stdout:
                    row = json.loads(line)
                    if row.get("id") == ident:
                        if "error" in row:
                            raise RuntimeError(str(row["error"]))
                        return row["result"]
                raise RuntimeError("Codex closed the stream during " + method)
            timeout = Timer(55, proc.kill)
            timeout.start()
            try:
                request("initialize", dict(clientInfo=dict(name="archmap-tests", version="1"),
                                           capabilities=dict(experimentalApi=True)))
                proc.stdin.write('{"method":"initialized"}\n')
                proc.stdin.flush()
                thread = request("thread/start", dict(cwd=str(repo), sandbox="workspace-write", approvalPolicy="never",
                                                       ephemeral=True))
                thread_id = thread["thread"]["id"]
                response = request("mcpServer/tool/call", dict(threadId=thread_id, server="archmap", tool="claim",
                                                               arguments=dict(steps=["A1"])))
                if response.get("isError"):
                    raise RuntimeError(str(response))
                result = response.get("result", response)
                packet = result["content"][0]["text"]
                subprocess.run([*task_tool, "agent-event", "--task", str(repo.parent), "--kind", "claim"],
                               input=packet, encoding="utf8", check=True, capture_output=True, env=env)
                db, = (base / "activity").glob("*/events.sqlite")
                with closing(sqlite3.connect(db)) as conn:
                    row = json.loads(conn.execute("SELECT body FROM events").fetchone()[0])
                assert row["kind"] == "claim" and Path(row["workspace"]) == repo and row["data"]["steps"] == ["A1"]
                assert not db.is_relative_to(repo) and not subprocess.check_output(["git","-C",str(repo),"status","--porcelain"])
                print("PASS Codex workspace-write / never, external MCP claim persisted; model turns=0")
            finally:
                timeout.cancel()
                proc.stdin.close()
                proc.kill()


if __name__ == "__main__":
    main()
