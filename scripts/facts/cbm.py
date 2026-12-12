"""One-shot CBM adapter. Each refresh owns a private, immutable external index."""

import json
import os
import subprocess
import tempfile
import time
from collections import defaultdict, deque
from threading import RLock
from functools import wraps
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from .context import FactError, RepoContext, digest, fingerprint, packed, safe_path
from .normalize import definitions

VERSION = "0.9.0"
EXE_SHA = "9a205fa5ae759fbc866bfe1554f0c05a303be9ae6e0a00f94d875dc0c25e0680"
LABELS = {"Function", "Method", "Class", "Struct", "Type", "Interface", "Enum", "Macro", "Constructor"}
WARN = "Graph coverage is partial. Runtime dispatch and external definitions may be unresolved."


def reply(data=None, snapshot=None, error=None, warnings=(), status=None, ctx=None):
    return dict(
        api_version=1,
        status=status or ("error" if error else "ok"),
        snapshot=snapshot,
        data=data,
        warnings=list(warnings),
        error=dict(code=error.code, message=str(error), retryable=error.retryable) if error else None,
        request=dict(repo_path=str(ctx.repo_path), commit=ctx.commit, root=ctx.root) if ctx else None,
    )


def key(s):
    return (
        os.path.normcase(s["file"]),
        s["qualified_name"],
        s["kind"],
        s.get("signature_hash", ""),
        s.get("range", {}).get("start_line", 0),
    )


def serialized(operation):
    @wraps(operation)
    def invoke(self, *args, **kwargs):
        with self.lock:
            return operation(self, *args, **kwargs)

    return invoke


class CBM:
    def __init__(self, exe=None, timeout=120, cancel=None):
        self.lock = RLock()
        self.cancel = cancel
        relative = Path("ArchMap/tools/cbm-0.9.0/codebase-memory-mcp.exe")
        configured = exe or os.getenv("COEVON_CBM") or os.getenv("ARCHMAP_CBM")
        self.exe = Path(configured) if configured else Path(os.getenv("LOCALAPPDATA") or Path.home()) / relative
        if not configured and os.name == "nt" and not self.exe.is_file():
            # MXC uses private LocalAppData but can read the user's installed engine.
            self.exe = Path.home() / "AppData/Local" / relative
        self.timeout = timeout
        self.snapshot = self.ctx = self.temp = None

    @serialized
    def close(self):
        self.snapshot = None
        if self.temp:
            # A terminated Windows child can briefly retain its working-directory handle.
            deadline = time.monotonic() + 2
            while True:
                try:
                    self.temp.cleanup()
                    break
                except PermissionError as exc:
                    if getattr(exc, "winerror", None) not in (32, 33) or time.monotonic() >= deadline:
                        raise
                    time.sleep(0.05)
            self.temp = None

    def capabilities(self):
        return dict(
            api_version=1,
            engine_version=VERSION,
            languages=["python", "c", "cpp", "csharp", "javascript", "typescript", "go", "rust", "java"],
            operations=["refresh", "locate", "symbols_in_file", "callers", "callees", "impact"],
            fingerprints=["python", "c", "cpp"],
            normalizer="token-v1",
            build_context=False,
            coverage_report=True,
        )

    def cli(self, operation, **args):
        if self.cancel and self.cancel.is_set():
            raise FactError("CANCELLED", "CBM request cancelled", True)
        try:
            # On Windows the 0.9.0 argv parser uses the ANSI code page.
            # Pass the validated checkout path in UTF-8 JSON, never through the shell.
            request_file = Path(self.temp.name, "request.json")
            request_file.write_text(json.dumps(args, ensure_ascii=False), encoding="utf-8")
            # A cancelled Windows process can retain its cwd after exit. Use the stable
            # cache parent as cwd and keep the request and index in the private directory.
            cache_parent = request_file.parent.parent
            argv = [str(self.exe), "cli", operation, "--args-file",
                    str(request_file.relative_to(cache_parent)), "--format", "json"]
            env = {**os.environ, "CBM_CACHE_DIR": self.temp.name}
            if os.name == "nt" and operation == "index_repository":
                # ArchMap already supervises this one-shot CLI; MXC cannot initialize its nested worker.
                env["CBM_INDEX_SUPERVISOR"] = "0"
            with subprocess.Popen(
                argv,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                cwd=cache_parent,
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
                env=env,
            ) as proc:
                deadline = time.monotonic() + self.timeout
                try:
                    while True:
                        if self.cancel and self.cancel.is_set():
                            raise FactError("CANCELLED", "CBM request cancelled", True)
                        left = deadline - time.monotonic()
                        if left <= 0:
                            raise FactError("TIMEOUT", f"CBM {operation} timed out", True)
                        try:
                            stdout, stderr = proc.communicate(timeout=min(left, 0.25))
                            break
                        except subprocess.TimeoutExpired:
                            continue
                finally:
                    if proc.poll() is None:
                        if os.name == "nt":
                            subprocess.run(
                                ["taskkill", "/pid", str(proc.pid), "/t", "/f"], capture_output=True,
                                creationflags=subprocess.CREATE_NO_WINDOW,
                            )
                        proc.kill()
                        proc.communicate()
                exit_code = proc.returncode
        except FileNotFoundError:
            raise FactError("ENGINE_UNAVAILABLE", "Pinned CBM executable unavailable")
        try:
            obj = json.loads(stdout)
        except (ValueError, UnicodeError):
            obj = {}
        if (
            exit_code
            or not isinstance(obj, dict)
            or not obj
            or obj.get("error")
            or obj.get("isError")
            or obj.get("status") == "error"
        ):
            # Capture diagnostic category without echoing source text, arguments or secrets.
            detail = next(
                (
                    term
                    for term in ("permission denied", "not found", "unknown tool", "locked", "out of memory")
                    if term in stderr.decode(errors="replace").lower()
                ),
                "invalid or unsuccessful engine response",
            )
            raise FactError("ENGINE_ERROR", f"{operation}: {detail} (exit {exit_code})", True)
        return obj

    def rows(self, query, columns):
        obj = self.cli("query_graph", project=self.project, query=query, max_rows=100000)
        rows = obj.get("rows")
        if (
            obj.get("columns") != columns
            or not isinstance(rows, list)
            or any(len(r) != len(columns) for r in rows)
        ):
            raise FactError("ENGINE_ERROR", "Unexpected CBM query result schema")
        if len(rows) >= 100000 or obj.get("total") != len(rows):
            raise FactError("INCOMPLETE_COVERAGE", "Graph export reached row limit")
        return rows

    @serialized
    def refresh(self, ctx):
        self.close()
        self.ctx = ctx
        try:
            if (
                not self.exe.is_absolute()
                or not self.exe.is_file()
                or digest(self.exe.read_bytes()) != "sha256:" + EXE_SHA
            ):
                raise FactError("ENGINE_UNAVAILABLE", "Expected the pinned CBM Windows amd64 0.9.0 binary")
            self.identity, self.manifest, gaps, build = fingerprint(ctx)
            self.project = "archmap-" + digest(packed([os.path.normcase(str(ctx.repo_path)), ctx.root]))[7:31]
            scope = safe_path(ctx.repo_path, ctx.root)
            if (scope / ".codebase-memory" / "graph.db.zst").exists():
                raise FactError("INDEX_STALE", "Existing shared index has no verified worktree identity")
            cache = Path(tempfile.gettempdir()).resolve()
            if cache.is_relative_to(ctx.repo_path):
                cache = (Path(os.getenv("LOCALAPPDATA") or Path.home()) / "ArchMap/fact-cache").resolve()
                if cache.is_relative_to(ctx.repo_path):
                    raise FactError("INVALID_ARGUMENT", "Index cache must be outside the checkout")
                cache.mkdir(parents=True, exist_ok=True)
            self.temp = tempfile.TemporaryDirectory(prefix=self.project + "-", dir=cache)
            summary = self.cli(
                "index_repository", repo_path=scope.as_posix(), name=self.project, persistence=False
            )
            state = self.cli("index_status", project=self.project)
            if (
                summary.get("status") != "indexed"
                or summary.get("project") != self.project
                or state.get("status") != "ready"
            ):
                raise FactError("INDEX_NOT_READY", "CBM did not publish a ready index")
            if (
                state.get("project") != self.project
                or Path(state["root_path"]).resolve() != scope
                or summary.get("artifact_present")
            ):
                raise FactError("WORKSPACE_MISMATCH", "CBM project, source path or persistence mismatch")
            self.index_graph(scope)
            self.ensure_fresh()
            self.snapshot = dict(
                repo_path=str(ctx.repo_path),
                root=ctx.root,
                commit=ctx.commit,
                worktree_fingerprint=self.identity,
                index_id=uuid4().hex,
                engine="cbm",
                engine_version=VERSION,
                normalizer="token-v1",
                indexed_at=datetime.now(timezone.utc).isoformat(),
                coverage="partial",
                build_context_fingerprint=build,
                excluded=summary.get("excluded"),
                skipped_count=summary.get("skipped_count"),
                unreadable=gaps,
                file_count=len(self.manifest),
                scope_policy="tracked + unignored files, including ancestor ignore files; excludes binary/build products, caches and generated map views",
            )
            return reply(self.snapshot, self.snapshot, warnings=[WARN], ctx=ctx)
        except (OSError, KeyError, ValueError, subprocess.SubprocessError, FactError) as exc:
            self.close()
            return reply(
                error=exc if isinstance(exc, FactError) else FactError("ENGINE_ERROR", str(exc)), ctx=ctx
            )

    def ensure_fresh(self):
        current = RepoContext.open(self.ctx.repo_path, self.ctx.root, self.ctx.build_context)
        if current.commit != self.ctx.commit or fingerprint(current)[0] != self.identity:
            raise FactError("SOURCE_CHANGED", "HEAD or analyzed content changed during this snapshot", True)

    def index_graph(self, scope):
        fields = ["n.qualified_name", "n.name", "n.file_path", "n.start_line", "n.end_line", "labels(n)"]
        nodes = self.rows("MATCH (n) RETURN " + ",".join(fields), fields)
        self.by_file, self.verified_files = defaultdict(list), set()
        self.by_id = defaultdict(list)
        self.graph_id = {}
        for f, sha in self.manifest.items():
            if not sha or not f.lower().endswith(
                (".py", ".pyi", ".pyw", ".c", ".cpp", ".cc", ".h", ".hpp", ".cxx", ".hxx")
            ):
                continue
            try:
                defs, complete = definitions(f, safe_path(self.ctx.repo_path, f).read_bytes())
            except (SyntaxError, UnicodeError, ImportError, ValueError, RecursionError):
                continue
            self.by_file[f] = [dict(s, file=f) for s in defs]
            if complete:
                self.verified_files.add(f)
        for qn, name, rel, begin, end, labels in nodes:
            if not rel or not name or not qn:
                continue
            label = next((k for k in json.loads(labels) if k in LABELS), None)
            if not label:
                continue
            f = safe_path(scope, rel.replace("\\", "/")).relative_to(self.ctx.repo_path).as_posix()
            if not self.manifest.get(f):
                continue
            line = int(begin or 0)
            matches = [
                s
                for s in self.by_file[f]
                if s["qualified_name"].split(".")[-1] == name
                and s["range"]["start_line"] <= line <= s["range"]["end_line"]
            ]
            if not matches:
                prefix = (
                    self.project
                    + "."
                    + str(Path(rel).with_suffix("")).replace("\\", ".").replace("/", ".")
                    + "."
                )
                qual = qn.removeprefix(prefix)
                if qual == qn:
                    qual = name
                ext = Path(f).suffix.lower()
                lang = {
                    ".cs": "csharp",
                    ".js": "javascript",
                    ".ts": "typescript",
                    ".rs": "rust",
                    ".py": "python",
                    ".h": "c",
                    ".cc": "cpp",
                }.get(ext, ext.lstrip(".") or "unknown")
                s = dict(file=f, qualified_name=qual, kind=label.lower(), language=lang, evidence="graph")
                if line > 0 and int(end or 0) >= line:
                    s["range"] = dict(start_line=line, end_line=int(end))
                self.by_file[f].append(s)
                matches = [s]
            self.by_id[qn].extend(matches)
            for s in matches:
                self.graph_id[key(s)] = qn
        self.outgoing, self.incoming = defaultdict(set), defaultdict(set)
        fields = ["a.qualified_name", "b.qualified_name"]
        for a, b in self.rows("MATCH (a)-[:CALLS]->(b) RETURN " + ",".join(fields), fields):
            self.outgoing[a].add(b)
            self.incoming[b].add(a)

    def validate(self, snapshot):
        if not self.snapshot or snapshot != self.snapshot:
            raise FactError("INDEX_STALE", "Snapshot is not bound to this provider", True)
        self.ensure_fresh()

    @serialized
    def query(self, snapshot, fn):
        try:
            self.validate(snapshot)
            data = fn()
            self.ensure_fresh()
            return reply(data, snapshot, warnings=[WARN], ctx=self.ctx)
        except (FactError, OSError, ValueError, subprocess.SubprocessError) as e:
            return reply(
                error=e if isinstance(e, FactError) else FactError("SOURCE_CHANGED", str(e), True),
                ctx=self.ctx,
            )

    def find(self, query):
        file = query.get("file")
        name = query.get("symbol", query.get("qualified_name"))
        if not isinstance(name, str) or not name:
            raise FactError("INVALID_ARGUMENT", "Expected a symbol name")
        if file:
            path = safe_path(self.ctx.repo_path, file)
            files = [f for f in self.by_file if self.ctx.repo_path / f == path]
        else:
            files = self.by_file
        items = [
            s
            for f in files
            for s in self.by_file[f]
            if all(s.get(k) == query[k] for k in ("kind", "language", "signature_hash") if query.get(k))
        ]
        name = name.replace("::", ".")
        hits = [
            s
            for s in items
            if s["qualified_name"] == name or ("." not in name and s["qualified_name"].split(".")[-1] == name)
        ]
        return sorted(hits, key=key)

    @serialized
    def locate(self, snapshot, query):
        r = self.query(snapshot, lambda: self.find(query))
        if (
            r["status"] == "ok"
            and not r["data"]
            and query.get("file") in self.verified_files
            and not query.get("signature_hash")
            and query["file"].endswith((".py", ".pyi", ".pyw"))
        ):
            return reply(
                [],
                snapshot,
                FactError("NOT_FOUND", "Direct source parse found no matching definition in this file"),
                ctx=self.ctx,
            )
        if r["status"] == "ok" and len(r["data"]) != 1:
            ambiguous = bool(r["data"])
            err = FactError(
                "AMBIGUOUS" if ambiguous else "INCOMPLETE_COVERAGE",
                "Multiple candidates" if ambiguous else "No indexed candidate",
            )
            return reply(r["data"], snapshot, err, [WARN], "partial", self.ctx)
        return r

    def symbols_in_file(self, snapshot, file):
        def read():
            path = safe_path(self.ctx.repo_path, file)
            return sorted(
                (s for f, entries in self.by_file.items() if self.ctx.repo_path / f == path for s in entries),
                key=key,
            )

        r = self.query(snapshot, read)
        if r["status"] == "ok" and not r["data"]:
            r["status"] = "partial"
        return r

    def graph(self, symbol, direction, depth, limit):
        if direction not in ("up", "down", "both") or depth < 1 or limit < 1:
            raise FactError("INVALID_ARGUMENT", "Invalid graph direction, depth or limit")
        matches = self.find(symbol)
        if len(matches) != 1:
            raise FactError("AMBIGUOUS" if matches else "INCOMPLETE_COVERAGE", "Seed is not unique in index")
        start = self.graph_id.get(key(matches[0]))
        if not start or len(self.by_id[start]) != 1:
            raise FactError("INCOMPLETE_COVERAGE", "No unique graph identity for this definition")

        def ref(q):
            hits = self.by_id.get(q, [])
            return hits[0] if len(hits) == 1 else dict(unresolved=q.removeprefix(self.project + "."))

        visited, edges, todo = {start}, set(), deque([(start, 0)])
        truncated = False
        while todo:
            here, level = todo.popleft()
            if level >= depth:
                continue
            pairs = set()
            if direction in ("up", "both"):
                pairs.update((other, here, other) for other in self.incoming[here])
            if direction in ("down", "both"):
                pairs.update((here, other, other) for other in self.outgoing[here])
            for a, b, other in sorted(pairs):
                if other not in visited:
                    if len(visited) >= limit:
                        truncated = True
                        continue
                    visited.add(other)
                    if len(self.by_id.get(other, [])) == 1:
                        todo.append((other, level + 1))
                edges.add((a, b))
        relations = [
            {"from": ref(a), "to": ref(b), "kind": "calls", "evidence": "graph", "certainty": "inferred"}
            for a, b in sorted(edges)
        ]
        return dict(
            seeds=matches,
            symbols=[ref(q) for q in sorted(visited)],
            relations=relations,
            direction=direction,
            depth=depth,
            truncated=truncated,
        )

    @serialized
    def impact(self, snapshot, symbol, direction="up", depth=3, limit=200):
        located = self.locate(
            snapshot,
            dict(
                symbol=symbol.get("qualified_name") or symbol.get("symbol"),
                **{k: symbol[k] for k in ("file", "signature_hash", "language", "kind") if symbol.get(k)},
            ),
        )
        if located["status"] != "ok":
            return located
        return self.query(snapshot, lambda: self.graph(symbol, direction, depth, limit))

    def one_hop(self, snapshot, symbol, direction):
        result = self.impact(snapshot, symbol, direction, depth=1, limit=100001)
        if result["status"] == "ok":
            result["data"] = result["data"]["relations"]
        return result

    def callers(self, snapshot, symbol):
        return self.one_hop(snapshot, symbol, "up")

    def callees(self, snapshot, symbol):
        return self.one_hop(snapshot, symbol, "down")
