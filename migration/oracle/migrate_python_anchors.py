"""Create a separately verified Rust-compatible copy of a schema 2 map.

Run from the v3.1 source distribution with the original Git baseline available.
CPython and the baseline normalizer are used only for this explicit migration.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from baseline_files import BASELINE, extract_original


def digest(data):
    return hashlib.sha256(data).hexdigest()


def capture(argv, *, data=None):
    return subprocess.run(list(map(str, argv)), input=data, capture_output=True,
                          check=True, timeout=300).stdout


def old_definitions(original, data):
    code = ("import sys,json; sys.path.insert(0,sys.argv[1]); "
            "from facts.normalize import python_defs; "
            "print(json.dumps(python_defs(sys.stdin.buffer.read())))")
    return json.loads(capture([sys.executable, "-I", "-B", "-c", code, original / "scripts"], data=data))


def diagnostics(exe, repo, path):
    rows = json.loads(capture([exe, "--map", path, "--repo", repo, "anchors", "status"]))
    result = {}
    for row in rows:
        key = (row["owner_id"], row["anchor_id"])
        if key[1] is None:
            continue
        if key in result:
            raise ValueError(f"Duplicate anchor identity: {key}")
        result[key] = row
    return result


def migrate(source, repo, output, exe):
    source, repo, exe = (p.resolve(strict=True) for p in (source, repo, exe))
    output = output.absolute()
    if output.exists() or output.is_symlink():
        raise FileExistsError(f"Choose a new destination: {output}")
    original_map = source.read_bytes()
    document = json.loads(original_map)
    owners = [node for stage in document["stages"] for node in stage["nodes"]]
    owners.extend(document.get("modules", []))
    anchors = [(owner["id"], a) for owner in owners for a in owner.get("anchors", [])
               if (a.get("kind"), a.get("language"), a.get("hash_version")) ==
               ("symbol", "python", "token-v1")]
    if not anchors:
        raise ValueError("No legacy Python symbol anchors in this map")
    def head():
        return capture(["git", "-C", repo, "rev-parse", "--verify", "HEAD"]).decode().strip()
    revision = head()
    definitions, source_hashes = {}, {}
    keys = ("signature_hash", "body_hash", "shape_hash")
    with tempfile.TemporaryDirectory(prefix="archmap-anchor-audit-") as temp:
        original = Path(temp)
        extract_original(original, ["scripts/facts/normalize.py", "scripts/facts/context.py",
                                    "scripts/facts/__init__.py"])
        for owner, anchor in anchors:
            name = anchor["file"]
            relative = Path(name)
            path = (repo / relative).resolve(strict=True)
            if relative.is_absolute() or ".." in relative.parts or not path.is_relative_to(repo):
                raise ValueError(f"{owner}/{anchor['id']}: file outside repository")
            if path not in definitions:
                raw = path.read_bytes()
                source_hashes[path] = digest(raw)
                definitions[path] = old_definitions(original, raw)
            matches = [row for row in definitions[path] if row["qualified_name"] == anchor["symbol"]]
            required = [*keys[:2], *(["shape_hash"] if anchor.get("shape_hash") else [])]
            if len(matches) != 1 or any(matches[0].get(k) != anchor.get(k) for k in required):
                raise ValueError(f"{owner}/{anchor['id']}: original CPython fingerprint differs or is ambiguous")
        rows = diagnostics(exe, repo, source)
        for owner, anchor in anchors:
            key = (owner, anchor["id"])
            row = rows.get(key, {})
            candidate = row.get("candidate") or {}
            identity = ("id", "kind", "file", "symbol", "language")
            if (row.get("status") != "unverified" or row.get("flags") != ["fingerprint_unavailable"]
                or any(candidate.get(k) != anchor.get(k) for k in identity)
                or candidate.get("hash_version") != "rustpython-ast-v1"
                or any(not re.fullmatch(r"sha256:[0-9a-f]{64}", candidate.get(k) or "") for k in keys)
                or (anchor.get("relations_hash") and candidate.get("relations_hash") != anchor["relations_hash"])):
                raise ValueError(f"{owner}/{anchor['id']}: Rust definition or relationships could not be verified")
            for k in (*keys, "hash_version"):
                anchor[k] = candidate[k]
        payload = (json.dumps(document, ensure_ascii=False, indent=2) + "\n").encode()
        with tempfile.NamedTemporaryFile(dir=output.parent, suffix=".json", delete=False) as f:
            staged = Path(f.name)
            try:
                f.write(payload)
                f.flush()
                os.fsync(f.fileno())
            except BaseException:
                f.close()
                staged.unlink(missing_ok=True)
                raise
        try:
            verified = diagnostics(exe, repo, staged)
            if any(verified.get((o, a["id"]), {}).get("status") != "verified" for o, a in anchors):
                raise ValueError("Rust did not verify every migrated anchor")
            if (head() != revision or source.read_bytes() != original_map or staged.read_bytes() != payload
                or any(digest(path.read_bytes()) != h for path, h in source_hashes.items())):
                raise ValueError("Repository, source map, or staged copy changed during migration")
            # Create without replacement. Concurrent writers and existing backup files are preserved.
            os.link(staged, output)
        finally:
            staged.unlink(missing_ok=True)
    return {"baseline": BASELINE, "repo_head": revision, "old_map_sha256": digest(original_map),
            "new_map_sha256": digest(payload), "native_sha256": digest(exe.read_bytes()),
            "anchors": [[o, a["id"]] for o, a in anchors],
            "source_files": {p.relative_to(repo).as_posix(): h for p, h in source_hashes.items()},
            "original_unchanged": True, "relationships_preserved": True}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("source", "repo", "output", "exe"):
        parser.add_argument("--" + key, required=True, type=Path)
    opts = parser.parse_args()
    print(json.dumps(migrate(opts.source, opts.repo, opts.output, opts.exe), ensure_ascii=True, indent=2))
