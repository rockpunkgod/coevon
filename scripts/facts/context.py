"""Content identity of the actual checkout, independent of index timestamps."""

import hashlib
import json
import os
import subprocess
from dataclasses import dataclass
from pathlib import Path, PureWindowsPath


class FactError(Exception):
    def __init__(self, code, message, retryable=False):
        super().__init__(message)
        self.code, self.retryable = code, retryable


def digest(value):
    return "sha256:" + hashlib.sha256(value).hexdigest()


def packed(obj):
    return json.dumps(obj, ensure_ascii=True, separators=(",", ":"), sort_keys=True).encode()


def git(repo, *args, check=True):
    p = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, timeout=60)
    if p.returncode and check:
        raise FactError("ENGINE_ERROR", f"git {args[0]} exited {p.returncode}")
    return p


def safe_path(base, value):
    if (
        not isinstance(value, str)
        or not value
        or "\\" in value
        or PureWindowsPath(value).drive
        or ".." in Path(value).parts
        or Path(value).is_absolute()
    ):
        raise FactError("INVALID_ARGUMENT", f"Invalid relative path: {value!r}")
    path = (base / value).resolve()
    if not path.is_relative_to(base):
        raise FactError("WORKSPACE_MISMATCH", f"Path escapes workspace: {value}")
    return path


@dataclass(frozen=True)
class RepoContext:
    repo_path: Path
    root: str = "."
    commit: str | None = None
    build_context: tuple = ()

    @classmethod
    def open(cls, repo_path, root=".", build_context=()):
        base = Path(repo_path).resolve(strict=True)
        scope = safe_path(base, root)
        if not scope.is_dir():
            raise FactError("INVALID_ARGUMENT", "Source directory does not exist")
        top = git(base, "rev-parse", "--show-toplevel", check=False)
        if top.returncode:
            if any((p / ".git").exists() for p in (base, *base.parents)):
                raise FactError("WORKSPACE_MISMATCH", "Git checkout cannot be inspected")
            return cls(base, root, None, tuple(build_context))
        actual = Path(top.stdout.decode().strip()).resolve(strict=True)
        head = git(actual, "rev-parse", "--verify", "HEAD", check=False)
        return cls(
            actual,
            scope.relative_to(actual).as_posix(),
            head.stdout.decode().strip() or None,
            tuple(build_context),
        )

    @classmethod
    def for_error(cls, repo_path, root="."):
        """Describe a failed request even when its root or build inputs did not validate."""
        path = Path(repo_path).absolute()
        try:
            ctx = cls.open(path)
        except (OSError, ValueError, subprocess.SubprocessError, FactError):
            return cls(path, root)
        return cls(ctx.repo_path, (Path(ctx.root) / root).as_posix(), ctx.commit)


IGNORE = {
    ".git",
    "__pycache__",
    ".venv",
    "node_modules",
    ".vs",
    ".codebase-memory",
    ".pytest_cache",
    ".mypy_cache",
}
OUTPUT = {"docs/arch-map.md", "docs/arch-map.html"}
# Unrecognized source/config formats still affect the upstream graph. Exclude only
# known transient/binary products, and keep explicitly selected build inputs below.
PRODUCTS = {
    ".log",
    ".pyc",
    ".o",
    ".obj",
    ".elf",
    ".exe",
    ".dll",
    ".pdb",
    ".zip",
    ".png",
    ".jpg",
    ".jpeg",
    ".ico",
    ".pdf",
    ".a",
    ".so",
    ".lib",
    ".db",
    ".sqlite",
    ".su",
    ".d",
    ".cyclo",
}


def fingerprint(ctx):
    repo = ctx.repo_path
    scope = safe_path(repo, ctx.root)
    if ctx.commit or (repo / ".git").exists():
        paths = {
            os.fsdecode(s)
            for s in git(
                repo, "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", ctx.root
            ).stdout.split(b"\0")
            if s
        }
    else:
        paths = set()

        def fail(e):
            raise e

        for base, dirs, files in os.walk(scope, onerror=fail):
            dirs[:] = [d for d in dirs if d not in IGNORE and d not in ("bin", "obj", "build")]
            paths.update((Path(base) / f).relative_to(repo).as_posix() for f in files)
    for ancestor in (scope, *scope.parents):
        if not ancestor.is_relative_to(repo):
            break
        for name in (".gitignore", ".cbmignore"):
            config_file = ancestor / name
            if config_file.is_file():
                paths.add(config_file.relative_to(repo).as_posix())
    manifest, gaps = {}, []
    for name in sorted(paths):
        p = Path(name)
        if set(p.parts) & IGNORE or name in OUTPUT or p.suffix.lower() in PRODUCTS:
            continue
        try:
            f = safe_path(repo, name)
            if f != (repo / name) or f.is_dir():
                gaps.append(name)
                continue
            if f.is_file():
                with f.open("rb") as stream:
                    manifest[name] = "sha256:" + hashlib.file_digest(stream, "sha256").hexdigest()
            else:
                manifest[name] = None
        except (OSError, FactError):
            gaps.append(name)
    extra = [(str(Path(f).resolve()), digest(Path(f).read_bytes())) for f in ctx.build_context]
    config = digest(packed(extra)) if extra else None
    return digest(packed([manifest, gaps, config])), manifest, gaps, config
