"""Deterministic feature-map fixture and CLI/MCP smoke; no editor or agent is started."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

CHECKOUT = "app/checkout/page.tsx"
PAY = "components/Pay.tsx"
ORDERS = "api/orders.py"
REFUNDS = "api/refunds.py"
HELP = "app/help/page.tsx"
UNTRACKED = "app/untracked/page.tsx"
OUTSIDE_SOURCE = "app/outside/page.tsx"

MAPPED = {
    CHECKOUT: "import Pay from '../../components/Pay';\nexport default function Checkout() {return <Pay/>}\n",
    PAY: "export default function Pay() {return fetch('/api/orders', {method:'POST'})}\n",
    ORDERS: "@app.post('/api/orders')\ndef order(): pass\n",
    REFUNDS: "@app.post('/api/refunds')\ndef refund(): pass\n",
}
SRC = "src"
TIMEOUT = 40


def fixture_env(root):
    env = {
        key: value
        for key, value in os.environ.items()
        if not key.startswith(("GIT_", "COEVON_", "ARCHMAP_"))
    }
    env.update(
        GIT_CONFIG_NOSYSTEM="1",
        GIT_CONFIG_GLOBAL=os.devnull,
        GIT_ATTR_NOSYSTEM="1",
        GIT_OPTIONAL_LOCKS="0",
        GIT_AUTHOR_DATE="2026-01-01T00:00:00Z",
        GIT_COMMITTER_DATE="2026-01-01T00:00:00Z",
        ARCHMAP_DATA_DIR=str(root / "isolated-data"),
        ARCHMAP_ACTIVITY_ROOT=str(root / "isolated-activity"),
        ARCHMAP_LEGACY_DATA_DIR=str(root / "isolated-legacy"),
        ARCHMAP_TASK_ROOT=str(root / "isolated-tasks"),
    )
    return env


def run(args, cwd, env, wire=None):
    result = subprocess.run(
        args,
        cwd=cwd,
        env=env,
        input=wire or "",
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        encoding="utf-8",
        timeout=TIMEOUT,
        check=False,
    )
    if result.returncode:
        raise RuntimeError(f"{args[0]} {args[-1]} exited {result.returncode}: {result.stderr}")
    return result.stdout


def git(repo, env, *args):
    return run(["git", "-c", "user.name=Feature Map Smoke", "-c",
                "user.email=feature-map@example.invalid", "-c", "commit.gpgSign=false",
                "-c", "core.autocrlf=false", *args], repo, env)


def repo_file(file):
    return f"{SRC}/{file}"


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(value.encode("utf-8"))


def create_fixture(root):
    """Create, but never reuse, a fixture in a new or empty directory."""
    root = Path(root).resolve()
    root.mkdir(parents=True, exist_ok=True)
    if any(root.iterdir()):
        raise ValueError(f"Fixture directory must be empty: {root}")
    repo = root / "shop project"
    repo.mkdir()
    map_path = root / "shop map.json"
    for file, text in MAPPED.items():
        write(repo / repo_file(file), text)
    write(repo / repo_file(HELP), "export default function Help() {return <p>Help</p>}\n")
    write(repo / OUTSIDE_SOURCE, "export default function Outside() {return <p>Outside</p>}\n")
    env = fixture_env(root)
    git(repo, env, "init", "--quiet", "--initial-branch=main", "--template=")
    git(repo, env, "add", "--", ".")
    git(repo, env, "commit", "--quiet", "--message=synthetic feature-map fixture")
    write(repo / repo_file(UNTRACKED), "export default function Untracked() {return <p>Draft</p>}\n")

    # Intentionally use the same step for two files: it must not couple their grants.
    write(map_path, json.dumps({
        "schema": 2,
        "project": "Shop feature map smoke",
        "repo": str(repo),
        "root": SRC,
        "draft": {"by": "code"},
        "stages": [{
            "id": "A", "main": True, "name": "Checkout",
            "nodes": [
                {"id": "checkout", "title": "Checkout", "what": "Checkout", "code": [CHECKOUT, PAY]},
                {"id": "orders", "title": "Orders", "what": "Orders", "code": [ORDERS]},
                {"id": "refunds", "title": "Refunds", "what": "Refunds", "code": [REFUNDS]},
            ],
        }],
    }) + "\n")
    return repo, map_path


def require(condition, message):
    if not condition:
        raise ValueError(message)


def check_projection(guide):
    """Assert projection facts; a desktop smoke must separately check the UI."""
    require(isinstance(guide["revision"], str) and guide["revision"], "Missing map revision")
    groups = guide["groups"]
    by_id = {group["id"]: group for group in groups}
    expected = {f"file:{file}" for file in [*MAPPED, HELP]}
    require(len(groups) == len(expected) and set(by_id) == expected,
            f"Groups lost isolation: {list(by_id)}")
    for file in MAPPED:
        group = by_id[f"file:{file}"]
        require(group["files"] == [repo_file(file)] and group["ids"] and not group["shared"]
                and not group.get("readOnlyFile"), f"Incorrect independent scope for {file}")
    help_group = by_id[f"file:{HELP}"]
    require(help_group.get("readOnlyFile") == repo_file(HELP)
            and not help_group["ids"] and not help_group["files"],
            "A tracked discovery must remain evidence-only until anchored")

    def group_ids(indices):
        require(all(type(i) is int and 0 <= i < len(groups) for i in indices),
                f"Invalid group indices: {indices}")
        return {groups[i]["id"] for i in indices}

    require(group_ids(by_id[f"file:{ORDERS}"]["affected"]) == {f"file:{CHECKOUT}", f"file:{PAY}"},
            "Orders should affect checkout and Pay only")
    require(not by_id[f"file:{REFUNDS}"]["affected"], "Unrelated refunds acquired an impact")
    for src, target, kind in [(CHECKOUT, PAY, "component"), (PAY, ORDERS, "http")]:
        matches = [link for link in guide["links"]
                   if link["kind"] == kind and group_ids([link["from"]]) == {f"file:{src}"}
                   and group_ids([link["to"]]) == {f"file:{target}"}]
        require(any(link["file"] == repo_file(src) and link["targetFile"] == repo_file(target)
                    and link["line"] > 0 and link["targetLine"] > 0 for link in matches),
                f"Missing Git-relative, line-backed {kind} evidence: {src} to {target}")
    routes = by_id[f"file:{ORDERS}"]["routes"]
    require(any(r["kind"] == "api" and r["method"] == "POST" and r["path"] == "/api/orders"
                and r["file"] == repo_file(ORDERS) and r["line"] > 0 for r in routes),
            "Order route lost its method, path or source")
    coverage = guide["coverage"]
    require(coverage["parsed"] == len(expected) and coverage["limited"] is False
            and coverage["skipped"] == coverage["unmatched"] == 0, f"Unexpected coverage: {coverage}")


def snapshot(repo, map_path, env):
    paths = sorted(p for p in (repo / SRC).rglob("*") if p.is_file())
    paths.extend([repo / OUTSIDE_SOURCE, map_path])
    return (
        git(repo, env, "rev-parse", "HEAD"),
        git(repo, env, "status", "--porcelain=v1", "--untracked-files=all"),
        git(repo, env, "worktree", "list", "--porcelain"),
        [(p, p.read_bytes()) for p in paths],
    )


def smoke(cli, root):
    repo, map_path = create_fixture(root)
    env = fixture_env(map_path.parent)
    common = [str(cli), "--repo", str(repo), "--map", str(map_path)]
    before = snapshot(repo, map_path, env)
    projection = json.loads(run([*common, "guide"], repo, env))
    check_projection(projection)
    require(json.loads(run([*common, "guide"], repo, env)) == projection,
            "Repeated reads of the same fixture disagreed")

    calls = [
        {"id": 0, "method": "initialize", "params": {"protocolVersion": "2025-11-25"}},
        {"id": 1, "method": "tools/call", "params": {"name": "feature_map", "arguments": {}}},
    ]
    wire = "".join(json.dumps({"jsonrpc": "2.0", **call}) + "\n" for call in calls)
    output = run([*common, "mcp", "--read-only"], repo, env, wire)
    replies = {r["id"]: r for r in map(json.loads, output.splitlines())}
    require("result" in replies.get(0, {}), "MCP failed initialization")
    result = replies.get(1, {}).get("result")
    require(result and result.get("isError") is not True, "MCP feature_map failed")
    require(json.loads(result["content"][0]["text"]) == projection,
            "CLI and read-only MCP disagree on the same feature map")
    require(snapshot(repo, map_path, env) == before, "A read changed the fixture")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--prepare", type=Path, metavar="DIR",
                      help="create the fixture in a new/empty directory; output JSON paths")
    mode.add_argument("--cli", type=Path, metavar="COEVON",
                      help="smoke the specified built Coevon CLI against a temporary fixture")
    args = parser.parse_args()
    try:
        if args.prepare is not None:
            repo, map_path = create_fixture(args.prepare)
            print(json.dumps({"repo": str(repo), "map": str(map_path)}))
        else:
            cli = args.cli.resolve(strict=True)
            with tempfile.TemporaryDirectory(prefix="coevon-guide-") as root:
                smoke(cli, root)
            print("PASS: deterministic feature map, scope projection, impact evidence, read-only MCP")
    except (OSError, ValueError, RuntimeError, KeyError, TypeError, IndexError, subprocess.TimeoutExpired) as exc:
        parser.exit(1, f"FAIL: {exc}\n")


if __name__ == "__main__":
    main()
