"""CLI edges for the facts API and explicit schema-2 baseline updates."""

import json
import subprocess
from dataclasses import replace
from pathlib import Path
from .cbm import CBM, reply
from .context import FactError, RepoContext


def fact_command(args):
    p = CBM()
    repo = getattr(args, "repo", ".")
    ctx = None
    try:
        ctx = RepoContext.open(repo, args.root)
        if args.database or args.driver:
            if not args.database or not args.driver:
                raise FactError(
                    "INVALID_ARGUMENT", "Both --database and --driver are required for build identity"
                )
            ctx = replace(ctx, build_context=(Path(args.database).resolve(strict=True), Path(args.driver).resolve(strict=True)))
        if args.operation == "capabilities":
            result = reply(p.capabilities(), ctx=ctx)
        else:
            result = p.refresh(ctx)
            if p.snapshot and args.operation != "refresh":
                if args.operation == "symbols":
                    result = p.symbols_in_file(p.snapshot, args.file)
                else:
                    query = {"symbol": args.symbol}
                    for field in ("file", "kind", "language", "signature_hash"):
                        if getattr(args, field, None):
                            query[field] = getattr(args, field)
                    if args.operation == "impact":
                        result = p.impact(p.snapshot, query, args.direction, args.depth, args.limit)
                    else:
                        result = getattr(p, args.operation)(p.snapshot, query)
    except (FactError, OSError, ValueError, subprocess.SubprocessError) as e:
        code = "TIMEOUT" if isinstance(e, subprocess.TimeoutExpired) else "INVALID_ARGUMENT"
        result = reply(error=e if isinstance(e, FactError) else FactError(code, str(e)),
                       ctx=ctx or RepoContext.for_error(repo, args.root))
    finally:
        p.close()
    if result["status"] == "error":
        result["snapshot"] = None
    print(json.dumps(result, ensure_ascii=False))
    return 0 if result["status"] == "ok" else 1


def register(add):
    p = add("facts", help="查询代码事实和有界调用图")
    p.add_argument(
        "operation", choices=("capabilities", "refresh", "locate", "symbols", "callers", "callees", "impact")
    )
    p.add_argument("--root", default=".")
    p.add_argument("--database", help="实际选用的 compile_commands.json")
    p.add_argument("--driver", help="构建工具链身份的绝对路径")
    for field in ("symbol", "file", "language", "kind", "signature-hash"):
        p.add_argument("--" + field)
    p.add_argument("--direction", choices=("up", "down", "both"), default="up")
    p.add_argument("--depth", type=int, default=3)
    p.add_argument("--limit", type=int, default=200)
    p.set_defaults(func=lambda args: exit(fact_command(args)))
