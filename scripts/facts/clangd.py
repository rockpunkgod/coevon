"""Validate one actual embedded TU and query clangd over a short-lived LSP pipe."""

import ctypes
import json
import os
import re
import shlex
import subprocess
import tempfile
import threading
from dataclasses import replace
from pathlib import Path
from .context import FactError, RepoContext, digest, fingerprint, packed, safe_path
from .cbm import reply


def argv(command):
    if os.name != "nt":
        return shlex.split(command)
    import ctypes.wintypes as wt

    split = ctypes.windll.shell32.CommandLineToArgvW
    split.argtypes = (wt.LPCWSTR, ctypes.POINTER(ctypes.c_int))
    split.restype = ctypes.POINTER(wt.LPWSTR)
    count = ctypes.c_int()
    ptr = split(command, ctypes.byref(count))
    if not ptr:
        raise ValueError("Invalid command")
    try:
        return list(ptr[: count.value])
    finally:
        ctypes.windll.kernel32.LocalFree(ctypes.cast(ptr, ctypes.c_void_p))


def lsp(args, repo, tu, position):
    proc = subprocess.Popen(
        args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, cwd=repo
    )
    timer = threading.Timer(40, proc.kill)
    timer.start()

    def send(method, params, id=None):
        obj = dict(jsonrpc="2.0", method=method, params=params)
        if id is not None:
            obj["id"] = id
        body = packed(obj)
        proc.stdin.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
        proc.stdin.flush()

    def wait(id):
        while True:
            length = None
            while True:
                line = proc.stdout.readline()
                if not line:
                    raise FactError("ENGINE_ERROR", "clangd closed LSP stream")
                if line == b"\r\n":
                    break
                if line.lower().startswith(b"content-length:"):
                    length = int(line.split(b":")[1])
            if not length or length > 32_000_000:
                raise FactError("ENGINE_ERROR", "Invalid LSP response")
            obj = json.loads(proc.stdout.read(length))
            if obj.get("id") == id:
                if "error" in obj:
                    raise FactError("ENGINE_ERROR", str(obj["error"]))
                return obj["result"]

    try:
        send("initialize", dict(processId=os.getpid(), rootUri=repo.as_uri(), capabilities={}), 1)
        wait(1)
        send("initialized", {})
        uri = tu.as_uri()
        send(
            "textDocument/didOpen",
            dict(
                textDocument=dict(
                    uri=uri,
                    languageId="c" if tu.suffix == ".c" else "cpp",
                    version=1,
                    text=tu.read_text(encoding="utf-8-sig"),
                )
            ),
        )
        send("textDocument/documentSymbol", dict(textDocument=dict(uri=uri)), 2)
        symbols = wait(2)
        locations = []
        if position:
            send("textDocument/definition", dict(textDocument=dict(uri=uri), position=position), 3)
            locations = wait(3) or []
        send("shutdown", None, 4)
        wait(4)
        send("exit", None)
        return symbols, locations
    finally:
        proc.kill()
        proc.wait()
        timer.cancel()


def source_location(repo, location):
    from urllib.parse import urlsplit
    from urllib.request import url2pathname

    uri = urlsplit(location["uri"])
    if uri.scheme != "file" or uri.netloc:
        return {"unresolved": "external URI"}
    path = Path(url2pathname(uri.path)).resolve()
    if not path.is_relative_to(repo):
        return {"unresolved": "external compiler input: " + path.name}
    start, end = location["range"]["start"], location["range"]["end"]
    return dict(
        file=path.relative_to(repo).as_posix(),
        range=dict(
            start_line=start["line"] + 1,
            start_column=start["character"] + 1,
            end_line=max(start["line"] + 1, end["line"] + bool(end["character"])),
            end_column=end["character"] or None,
        ),
    )


def compiler_facts(repo, tu, position, outline, definitions):
    kinds = {
        5: "class",
        6: "method",
        10: "enum",
        11: "interface",
        12: "function",
        13: "variable",
        14: "constant",
        23: "struct",
    }
    language = "c" if tu.suffix.lower() == ".c" else "cpp"
    symbols = []
    for item in outline:
        where = source_location(repo, item["location"])
        if "file" in where:
            symbols.append(
                dict(
                    **where,
                    qualified_name=".".join(filter(None, (item.get("containerName"), item["name"]))),
                    kind=kinds.get(item["kind"], "symbol"),
                    language=language,
                    evidence="compiler",
                )
            )
    targets = [source_location(repo, l) for l in definitions]
    relations = []
    if position:
        line = position["line"] + 1
        candidates = [s for s in symbols if s["range"]["start_line"] <= line <= s["range"]["end_line"]]
        caller = min(
            candidates,
            key=lambda s: s["range"]["end_line"] - s["range"]["start_line"],
            default={"unresolved": "source position"},
        )
        for target in targets:
            ref = {"unresolved": "definition outside checkout"}
            if "file" in target:
                span = target["range"]
                ref = {"unresolved": "definition at compiler location", **target}
                if span["start_line"] == span["end_line"] and span["end_column"]:
                    raw = (
                        (repo / target["file"])
                        .read_text(encoding="utf-8-sig")
                        .splitlines()[span["start_line"] - 1]
                        .encode("utf-16-le")
                    )
                    spelling = raw[(span["start_column"] - 1) * 2 : span["end_column"] * 2].decode(
                        "utf-16-le"
                    )
                    if language == "c" and spelling.isidentifier():
                        ref = dict(**target, qualified_name=spelling, kind="symbol", language=language)
            relations.append(
                {
                    "from": caller,
                    "to": ref,
                    "kind": "references",
                    "evidence": "compiler",
                    "certainty": "resolved" if len(targets) == 1 and "unresolved" not in ref else "unknown",
                    "source": tu.relative_to(repo).as_posix(),
                    "line": line,
                }
            )
    return symbols, targets, relations


def check(args, ctx=None):
    ctx = ctx or RepoContext.open(getattr(args, "repo", "."))
    repo = safe_path(ctx.repo_path, ctx.root)
    tu = safe_path(repo, args.file)
    db = Path(args.database).resolve(strict=True)
    clangd = Path(args.clangd)
    driver = Path(args.driver)
    for tool in (clangd, driver):
        if (
            not tool.is_absolute()
            or not tool.is_file()
            or tool.resolve().is_relative_to(repo)
            or any(x in str(tool) for x in "*?[],")
        ):
            raise FactError("INVALID_ARGUMENT", "Expected an explicitly trusted external tool path")
    if driver.name not in (
        "arm-none-eabi-gcc.exe",
        "arm-none-eabi-g++.exe",
        "arm-none-eabi-gcc",
        "arm-none-eabi-g++",
    ):
        raise FactError("INVALID_ARGUMENT", "Unexpected embedded driver")
    ctx = replace(ctx, build_context=(db, driver, clangd))
    before, _, gaps, build = fingerprint(ctx)
    entries = []
    for item in json.loads(db.read_bytes()):
        cwd = Path(item["directory"]).resolve()
        if (cwd / item["file"]).resolve() == tu:
            entries.append((cwd, item))
    if len(entries) != 1 or not entries[0][0].is_relative_to(repo):
        raise FactError("WORKSPACE_MISMATCH", "Select a unique TU in the current build context")
    cwd, item = entries[0]
    flags = item.get("arguments") or argv(item["command"])
    if Path(flags[0]) != driver:
        raise FactError("WORKSPACE_MISMATCH", "Compile database driver differs from trusted driver")
    sources = [
        (cwd / f).resolve()
        for f in flags[1:]
        if not f.startswith("-") and Path(f).suffix.lower() in (".c", ".cc", ".cpp", ".cxx", ".s")
    ]
    if sources != [tu]:
        raise FactError("WORKSPACE_MISMATCH", "Compile command input differs from the selected TU")
    # The compiler may load plugins or external response/config files. Only the audited TU enters this temporary database.
    if any(
        f.startswith(
            (
                "@",
                "-Xclang",
                "-Xpreprocessor",
                "-Xassembler",
                "-Wp,",
                "--config",
                "-fplugin",
                "-fpass-plugin",
                "-fmodule",
                "-ivfsoverlay",
                "-B",
                "-wrapper",
                "--gcc-toolchain",
                "-resource-dir",
                "-load",
                "-specs",
                "--specs",
            )
        )
        and f != "--specs=nano.specs"
        for f in flags[1:]
    ):
        raise FactError("UNSUPPORTED", "Compile command needs an audited compiler option")
    for i, arg in enumerate(flags[1:], 1):
        for opt in ("-I", "-isystem", "-iquote", "-include", "-imacros", "--sysroot="):
            if arg.startswith(opt):
                target = (cwd / (arg[len(opt) :] or flags[i + 1])).resolve()
                if not target.exists() or not (
                    target.is_relative_to(repo) or target.is_relative_to(driver.resolve().parent.parent)
                ):
                    raise FactError("WORKSPACE_MISMATCH", "Missing or external compile input: " + str(target))
                break
    omitted = [f for f in flags if f == "-fcyclomatic-complexity"]
    flags = [f for f in flags if f not in omitted]
    with tempfile.TemporaryDirectory(prefix="archmap-clangd-") as tmp:
        Path(tmp, "compile_commands.json").write_bytes(
            packed([dict(directory=str(cwd), file=str(tu), arguments=flags)])
        )
        opts = [
            str(clangd),
            "--enable-config=0",
            "--background-index=0",
            "--clang-tidy=0",
            "--compile-commands-dir=" + tmp,
            "--query-driver=" + str(driver),
        ]
        checked = subprocess.run([*opts, "--check=" + str(tu)], capture_output=True, timeout=60)
        log = checked.stderr.decode(errors="replace")
        real = "Compile command from CDB" in log and "Generic fallback command" not in log
        diagnostics = [line for line in log.splitlines() if re.match(r"^E\[", line)]
        if not real:
            raise FactError("INCOMPLETE_COVERAGE", "clangd did not use the selected compile command")
        if args.line and (args.line < 1 or args.column < 1):
            raise FactError("INVALID_ARGUMENT", "LSP input line and column start at one")
        pos = dict(line=args.line - 1, character=args.column - 1) if args.line else None
        outline, definitions = lsp(opts, repo, tu, pos)
        symbols, locations, relations = compiler_facts(repo, tu, pos, outline, definitions)
    version = (
        lambda tool: subprocess.check_output([str(tool), "--version"], timeout=10)
        .decode(errors="replace")
        .splitlines()[0]
    )
    if RepoContext.open(repo).commit != ctx.commit or fingerprint(ctx)[0] != before:
        raise FactError("SOURCE_CHANGED", "Compile inputs changed during check", True)
    from datetime import datetime, timezone

    snap = dict(
        repo_path=str(ctx.repo_path),
        root=ctx.root,
        commit=ctx.commit,
        worktree_fingerprint=before,
        build_context_fingerprint=build,
        engine="clangd",
        engine_version=version(clangd),
        index_id=digest(packed([before, build, str(tu)])),
        indexed_at=datetime.now(timezone.utc).isoformat(),
        coverage="partial",
    )
    result = dict(
        file=args.file,
        driver_version=version(driver),
        target=[f for f in flags if f.startswith(("-mcpu=", "--target="))],
        omitted_gcc_reporting_flags=omitted,
        diagnostics=diagnostics,
        exit_code=checked.returncode,
        missing_headers=sum("file not found" in line for line in diagnostics),
        symbols=symbols,
        definitions=locations,
        relations=relations,
        evidence="compiler",
        certainty="resolved" if locations else "unknown",
        uncovered=gaps,
    )
    return reply(
        result,
        snap,
        ctx=ctx,
        status="partial" if diagnostics or checked.returncode else "ok",
        warnings=[
            "Only this translation unit and build configuration were checked. Dynamic calls are not resolved by this probe."
        ],
    )


def command(args):
    repo = getattr(args, "repo", ".")
    ctx = None
    try:
        ctx = RepoContext.open(repo)
        r = check(args, ctx)
    except (OSError, ValueError, IndexError, KeyError, TypeError, subprocess.SubprocessError, FactError) as e:
        r = reply(
            error=e
            if isinstance(e, FactError)
            else FactError("TIMEOUT" if isinstance(e, subprocess.TimeoutExpired) else "ENGINE_ERROR", str(e)),
            ctx=ctx or RepoContext.for_error(repo),
        )
    print(json.dumps(r, ensure_ascii=False))
    raise SystemExit(0 if r["status"] == "ok" else 1)


def register(add):
    p = add("clangd-check", help="核对一个嵌入式翻译单元和可选的定义位置")
    for k in ("database", "driver", "clangd", "file"):
        p.add_argument("--" + k, required=True)
    p.add_argument("--line", type=int)
    p.add_argument("--column", type=int, default=1)
    p.set_defaults(func=command)
