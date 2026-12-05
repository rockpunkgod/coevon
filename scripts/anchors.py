"""Schema 2 durable bindings and read-only drift diagnostics."""

import json
import os
import re
import tempfile
from datetime import datetime, timezone
from pathlib import Path

from facts.cbm import CBM
from facts.context import FactError, RepoContext, digest, git, packed, safe_path
from facts.normalize import definitions

HASH = re.compile(r"sha256:[a-f0-9]{64}\Z")
FIELDS = ("language", "signature_hash", "body_hash", "hash_version", "relations_hash", "shape_hash")
LABEL_CONFIG = {".s", ".asm", ".dts", ".overlay", ".dtsi", ".ld"}
EMPTY_RELATIONS = digest(packed([]))


def owners(doc):
    for stage in doc.get("stages", []):
        yield from stage.get("nodes", [])
    yield from doc.get("modules", [])


def projection(anchor, ctx):
    p = safe_path(ctx.repo_path, anchor["file"])
    try:
        file = p.relative_to(safe_path(ctx.repo_path, ctx.root)).as_posix()
    except ValueError:
        raise FactError("INVALID_ARGUMENT", "Anchor is outside the legacy code root")
    return file + (":" + anchor["symbol"] if anchor.get("symbol") else "")


def validate(a, ctx):
    if (
        not isinstance(a, dict)
        or not isinstance(a.get("id"), str)
        or not a["id"]
        or a.get("kind") not in ("file", "config", "symbol")
    ):
        raise FactError("INVALID_ARGUMENT", "Invalid anchor id or kind")
    safe_path(ctx.repo_path, a.get("file"))
    if a["kind"] == "symbol" and not a.get("symbol") or a["kind"] == "file" and "symbol" in a:
        raise FactError("INVALID_ARGUMENT", "Invalid symbol for anchor kind")
    for k in ("body_hash", "signature_hash", "relations_hash", "shape_hash"):
        if a.get(k) is not None and (
            not isinstance(a[k], str) or not HASH.fullmatch(a[k]) or not a.get("hash_version")
        ):
            raise FactError("INVALID_ARGUMENT", f"Invalid {k} or hash_version")
    if a.get("last_verified_commit") is not None and not re.fullmatch(
        r"(?:[0-9a-f]{40}|[0-9a-f]{64})", str(a["last_verified_commit"])
    ):
        raise FactError("INVALID_ARGUMENT", "Invalid last_verified_commit")


def relation_hash(provider, symbol):
    try:
        graph = provider.graph(symbol, "both", 1, 100001)
    except FactError:
        return None

    def ident(s):
        if s.get("file") == symbol["file"] and s.get("qualified_name") == symbol["qualified_name"]:
            return ["self"]
        return s.get("unresolved") or [s["file"], s["qualified_name"], s["kind"]]

    rows = [[ident(r["from"]), ident(r["to"])] for r in graph["relations"]]
    return digest(packed(sorted(rows, key=packed)))


def binding(a, s, provider):
    b = dict(a)
    for k in FIELDS:
        b.pop(k, None)
    b.update(file=s["file"], symbol=s["qualified_name"])
    b.update({k: s[k] for k in FIELDS if s.get(k)})
    b.pop("overload_count", None)
    if s["language"] == "cpp" and s["file"] in provider.verified_files:
        b["overload_count"] = sum(other["qualified_name"] == s["qualified_name"]
                                  for other in provider.by_file[s["file"]])
    rel = relation_hash(provider, s)
    if rel:
        b.update(relations_hash=rel, hash_version="token-v1")
    return b


def single_cpp_baseline(ctx, a):
    if "overload_count" in a:
        return a["overload_count"] == 1
    # Older anchors can still prove which overloads existed at confirmation.
    rev = a.get("last_verified_commit")
    if not rev:
        return False
    old = git(ctx.repo_path, "show", f'{rev}:{a["file"]}', check=False)
    if old.returncode:
        return False
    try:
        symbols, complete = definitions(a["file"], old.stdout)
    except (ImportError, ValueError, UnicodeError, RecursionError):
        return False
    siblings = [s for s in symbols if s["qualified_name"] == a["symbol"].replace("::", ".")]
    return complete and len(siblings) == 1 and siblings[0].get("signature_hash") == a["signature_hash"]


def renamed(ctx, a):
    rev = a.get("last_verified_commit")
    if not ctx.commit or not rev:
        return None
    for opts in ((), ("--cached",)):
        r = git(ctx.repo_path, "diff", *opts, "--name-status", "-z", "-M", rev, "--", check=False)
        if r.returncode:
            continue
        fields = iter(r.stdout.rstrip(bytes(1)).split(bytes(1))) if r.stdout else iter(())
        for tag in fields:
            old = os.fsdecode(next(fields))
            if tag.startswith((b"R", b"C")):
                new = os.fsdecode(next(fields))
                if tag.startswith(b"R") and old == a["file"]:
                    return new
    return None


def diagnose(owner, a, p):
    ctx = p.ctx

    def row(status, reason, candidate=None, flags=(), evidence="adapter"):
        return dict(
            owner_id=owner,
            anchor_id=a["id"],
            status=status,
            reason=reason,
            candidate=candidate,
            flags=list(flags),
            evidence=evidence,
            snapshot=p.snapshot,
        )

    validate(a, ctx)
    if not p.snapshot:
        return row("unverified", "索引不可用")
    f = a["file"]
    path = safe_path(ctx.repo_path, f)
    if not path.is_relative_to(safe_path(ctx.repo_path, ctx.root)) or f in p.snapshot["unreadable"]:
        return row("unverified", "文件超出已核对范围")
    if a["kind"] in ("config", "file"):
        new = renamed(ctx, a) if not path.exists() else None
        if new:
            path = safe_path(ctx.repo_path, new)
        if not path.is_file():
            return row(
                "missing"
                if f in p.manifest and p.manifest[f] is None and not path.exists()
                else "unverified",
                "源码复核未找到文件",
            )
        if (new or f) not in p.manifest:
            return row("unverified", "文件未纳入本次内容快照")
        if a["kind"] == "config" and a.get("symbol"):
            symbol = re.escape(a["symbol"])
            if path.suffix.lower() == ".ioc":
                pattern = rf"^\s*{symbol}\s*="
            elif path.suffix.lower() in LABEL_CONFIG:
                pattern = rf"^\s*{symbol}\s*[:=]"
            else:
                return row("unverified", "配置格式缺少适配器")
            hits = re.findall(pattern, path.read_text(encoding="utf-8-sig", errors="replace"), re.M)
            if len(hits) != 1:
                return row("ambiguous" if hits else "missing", "配置项重复或不存在")
        return row(
            "relocated" if new else "verified",
            "已核对文件位置或配置键",
            dict(a, file=new or f),
            ["moved"] if new else ["fingerprint_unavailable"],
        )
    name = a["symbol"]

    def exact(items):
        return [s for s in items if s["qualified_name"] == name.replace("::", ".")]

    candidates = exact(p.find(dict(symbol=name, file=f)))
    moved = False
    dest = None
    if not candidates:
        moved = True
        candidates = exact(p.find(dict(symbol=name)))
        dest = renamed(ctx, a)
        if dest:
            at_dest = [s for s in candidates if s["file"] == dest]
            candidates = at_dest or candidates
        if not candidates and a.get("body_hash"):
            candidates = [
                s
                for group in p.by_file.values()
                for s in group
                if s.get("body_hash") == a["body_hash"] and s.get("language") == a.get("language")
            ]
        if len(candidates) == 1:
            s = candidates[0]
            same_name = s["qualified_name"] == name.replace("::", ".")
            proof = any(a.get(k) and s.get(k) == a[k] for k in ("signature_hash", "body_hash"))
            shape = bool(a.get("shape_hash") and a["shape_hash"] == s.get("shape_hash"))
            if not (
                (same_name and (proof or dest == s["file"]))
                or (proof and (dest == s["file"] or (shape and s["file"] == f)))
            ):
                return row("ambiguous", "候选缺少独立移动或重命名证据", candidates)
    if len(candidates) > 1 and a.get("signature_hash"):
        filtered = [s for s in candidates if s.get("signature_hash") == a["signature_hash"]]
        candidates = filtered or candidates
    if len(candidates) > 1:
        return row("ambiguous", "多个定义符合条件", candidates)
    if (len(candidates) == 1 and a.get("language") == "cpp" and a.get("signature_hash")
            and candidates[0].get("qualified_name") == name.replace("::", ".")
            and candidates[0].get("signature_hash") != a["signature_hash"]
            and (candidates[0]["file"] not in (f, dest) or not single_cpp_baseline(ctx, a))):
        return row("ambiguous", "原签名已消失，需要确认重载身份", candidates)
    if not candidates:
        context = a.get("relations_hash")
        if context and context != EMPTY_RELATIONS and a.get("hash_version") == "token-v1":
            matches = [s for file in sorted(p.by_file) for s in p.by_file[file]
                       if s.get("language") == a.get("language") and relation_hash(p, s) == context]
            if matches:
                return row("ambiguous", "调用上下文相同，请确认重命名候选", matches, evidence="graph")
        suffix = path.suffix.lower()
        covered = (
            suffix in (".py", ".pyw", ".pyi")
            and all(
                f in p.verified_files
                for f, v in p.manifest.items()
                if v and Path(f).suffix.lower() in (".py", ".pyw", ".pyi")
            )
            and not p.snapshot["unreadable"]
        )
        return row(
            "missing" if covered and (not path.exists() or f in p.verified_files) else "unverified",
            "已逐文件复核 Python 定义" if covered else "覆盖不足，未能确认定义",
        )
    s = candidates[0]
    b = binding(a, s, p)
    flags = ["moved"] if moved else []
    if (
        a.get("language")
        and s.get("language") != a["language"]
        or a.get("hash_version")
        and a["hash_version"] != b.get("hash_version")
    ):
        return row("unverified", "语言或指纹版本不一致", b, flags + ["fingerprint_unavailable"])
    for k, flag in [
        ("body_hash", "body_changed"),
        ("signature_hash", "signature_changed"),
        ("relations_hash", "relations_changed"),
    ]:
        if a.get(k) and not b.get(k):
            return row("unverified", "缺少基线使用的指纹", b, flags + ["fingerprint_unavailable"])
        if a.get(k) and a[k] != b[k]:
            flags.append(flag)
    if not a.get("body_hash"):
        flags.append("fingerprint_unavailable")
    status = (
        "changed"
        if any(flag.endswith("_changed") for flag in flags)
        else "relocated"
        if moved
        else "verified"
    )
    result = row(
        status,
        "已按定义和可用指纹核对" if a.get("body_hash") else "仅定位定义，未确认实现一致",
        b,
        flags,
        s["evidence"],
    )
    result["source"] = dict(
        file=s["file"],
        range=s.get("range"),
        engine=p.snapshot["engine"],
        version=p.snapshot["engine_version"],
    )
    return result


def legacy_row(owner, code):
    return dict(
        owner_id=owner,
        anchor_id=None,
        status="unverified",
        candidate=None,
        flags=["legacy"],
        reason=code + " · 旧版代码位置，尚未迁移",
        evidence="adapter",
        snapshot=None,
    )


def diagnostics(doc, repo, root, provider=None):
    items = list(owners(doc))
    legacy = [legacy_row(o["id"], c) for o in items if "anchors" not in o for c in o.get("code", [])]
    modern = [o for o in items if "anchors" in o]
    if not modern:
        return legacy
    p = provider or CBM()
    try:
        ctx = RepoContext.open(repo, root)
        error = None if provider else p.refresh(ctx)["error"]
        rows = []
        for o in modern:
            try:
                aa = o["anchors"]
                if not isinstance(aa, list):
                    raise FactError("INVALID_ARGUMENT", "anchors 必须是数组")
                for a in aa:
                    validate(a, ctx)
                if len({a["id"] for a in aa}) != len(aa) or [projection(a, ctx) for a in aa] != o.get(
                    "code", []
                ):
                    raise FactError("INVALID_ARGUMENT", "重复锚点或 code 与 anchors 投影冲突")
                for a in aa:
                    r = diagnose(o["id"], a, p)
                    if error:
                        r["reason"] = error["code"] + " · " + error["message"]
                    rows.append(r)
            except (FactError, OSError, ValueError, KeyError) as e:
                rows.append(
                    dict(
                        owner_id=o["id"],
                        anchor_id=None,
                        status="unverified",
                        candidate=None,
                        flags=["conflict"],
                        reason=str(e),
                        snapshot=None,
                        evidence="adapter",
                    )
                )
        if p.snapshot:
            p.ensure_fresh()
        return legacy + rows
    finally:
        if not provider:
            p.close()


def selected_binding(provider, anchor, query):
    if (
        not isinstance(query, dict)
        or not query.get("file")
        or not query.get("symbol")
        or anchor["kind"] != "symbol"
    ):
        raise FactError("INVALID_ARGUMENT", "Explicit selection needs a file and a symbol")
    hits = provider.find(query)
    if len(hits) != 1:
        raise FactError("AMBIGUOUS", "Selection must identify a single current definition")
    return binding(anchor, hits[0], provider)


def confirm(doc, owner_id, p, mode, choices=None):
    choices = dict(choices or {})
    ctx = p.ctx
    o = next((o for o in owners(doc) if o["id"] == owner_id), None)
    if not o:
        raise FactError("INVALID_ARGUMENT", "Unknown owner")
    clean = (
        ctx.commit
        and not git(ctx.repo_path, "status", "--porcelain=v1", "-z", "--untracked-files=all").stdout
    )
    if mode == "migrate":
        if "anchors" in o or not o.get("code"):
            raise FactError("INVALID_ARGUMENT", "Expected an unmigrated owner with code")
        aa = []
        for i, code in enumerate(o["code"], 1):
            rel, _, name = code.partition(":")
            path = safe_path(safe_path(ctx.repo_path, ctx.root), rel)
            f = path.relative_to(ctx.repo_path).as_posix()
            kind = (
                "file"
                if not name
                else "config"
                if path.suffix.lower() == ".ioc" or path.suffix.lower() in LABEL_CONFIG
                else "symbol"
            )
            a = dict(id="a" + str(i), kind=kind, file=f)
            if name:
                a["symbol"] = name
            if a["id"] in choices:
                a = selected_binding(p, a, choices.pop(a["id"]))
            elif kind == "symbol":
                hits = p.find(dict(symbol=name, file=f))
                if len(hits) != 1:
                    raise FactError(
                        "AMBIGUOUS" if hits else "INCOMPLETE_COVERAGE", f"Cannot uniquely migrate {code}"
                    )
                a = binding(a, hits[0], p)
            if diagnose(owner_id, a, p)["status"] != "verified":
                raise FactError("INCOMPLETE_COVERAGE", f"Unverified binding: {code}")
            aa.append(a)
    else:
        rows = [r for r in diagnostics(doc, ctx.repo_path, ctx.root, p) if r["owner_id"] == owner_id]
        aa = []
        for r in rows:
            aid = r["anchor_id"]
            if aid in choices and "conflict" not in r["flags"]:
                original = next(a for a in o["anchors"] if a["id"] == aid)
                aa.append(selected_binding(p, original, choices.pop(aid)))
            elif r["status"] in ("verified", "changed", "relocated"):
                aa.append(r["candidate"])
            else:
                raise FactError("AMBIGUOUS", "Resolve conflicting or uncertain candidates before accepting")
        if not aa:
            raise FactError("INVALID_ARGUMENT", "Owner has no migrated anchors")
    if choices:
        raise FactError("INVALID_ARGUMENT", "Unknown anchor selection")
    for a in aa:
        a["last_verified_commit"] = ctx.commit if clean else None
    o["code"] = [projection(a, ctx) for a in aa]
    o["anchors"] = aa
    doc.setdefault("history", []).append(
        dict(
            at=datetime.now(timezone.utc).isoformat(),
            ids=[owner_id],
            note="anchors " + mode,
            rev=ctx.commit if clean else None,
            worktree_fingerprint=p.identity,
        )
    )
    p.ensure_fresh()


def atomic_save(path, doc):
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", newline="\n", delete=False, dir=path.parent) as f:
        temp = Path(f.name)
        try:
            json.dump(doc, f, ensure_ascii=False, indent=2)
            f.write("\n")
            f.flush()
            os.fsync(f.fileno())
        except BaseException:
            f.close()
            temp.unlink(missing_ok=True)
            raise
    try:
        os.replace(temp, path)
    finally:
        temp.unlink(missing_ok=True)
