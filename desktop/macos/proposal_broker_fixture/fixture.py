"""Optional, offline synthetic manual-proposal fixture, not Coevon product code."""
from contextlib import contextmanager
from dataclasses import dataclass
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import select
import selectors
import shutil
import stat
import subprocess
import sys
import tempfile
import threading
import time


SCHEMA = "coevon.fixture.proposal.v1"
GATE = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED"  # Descriptive only; no product wiring.
PRODUCER = Path(__file__).resolve().with_name("producer.py")
FILES = ("answer.txt", "material.txt")
RELATIVE = "lesson/nested/" + FILES[0]
MATERIAL = "lesson/nested/" + FILES[1]
FILE_ID = "answer"                           # From the fixture plan, never resolved from a reply.
BASE_CONTENT = b"same target in both worktrees\n"
MAX_WIRE = 512
MAX_FILE = 128
TTL = 60.0
FCHARS = re.compile(r"[\x20-\x7e\n]+\Z", re.ASCII)
HEX = re.compile(r"[0-9a-f]{64}\Z", re.ASCII)


class Reject(Exception):
    """Fixed reason code; never print raw producer or file contents as errors."""


def require(condition, reason):
    if not condition:
        raise Reject(reason)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def wire(value):
    return json.dumps(value, ensure_ascii=True, sort_keys=True, separators=(",", ":")).encode("ascii")


def unique_pairs(pairs):
    out = {}
    for key, value in pairs:
        require(key not in out, "proposal_duplicate_key")
        out[key] = value
    return out


def proposal(data, base):
    require(type(data) is bytes and 0 < len(data) <= MAX_WIRE, "proposal_size")
    try:
        obj = json.loads(data.decode("ascii"), object_pairs_hook=unique_pairs)
        require(type(obj) is dict and set(obj) == {"schema", "file_id", "base_sha256", "new_content"}
                and all(type(v) is str for v in obj.values()) and data == wire(obj)
                and obj["schema"] == SCHEMA and obj["file_id"] == FILE_ID, "proposal_shape")
    except (ValueError, RecursionError):
        raise Reject("proposal_shape") from None
    require(bool(HEX.fullmatch(obj["base_sha256"])) and obj["base_sha256"] == base,
            "proposal_base_mismatch")
    new = obj["new_content"]
    require(0 < len(new) <= MAX_FILE and bool(FCHARS.fullmatch(new)), "proposal_content")
    require(digest(new.encode("ascii")) != base, "proposal_no_change")
    return new.encode("ascii")


def produce(frozen, empty_cwd):
    """Only data crosses the inherited read-side pipe; no task token, path or command."""
    packet = wire({"schema": "coevon.fixture.frozen-input.v1",
                   "target": frozen.target.data.decode("ascii"), "material": frozen.material.data.decode("ascii")})
    require(0 < len(packet) <= MAX_WIRE, "input_size")
    binary = str(Path(sys.executable).resolve(strict=True))
    until = time.monotonic() + 5
    with subprocess.Popen([binary, "-I", "-S", "-B", str(PRODUCER)], cwd=empty_cwd,
                          env={"LC_ALL": "C"}, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, close_fds=True) as child:
        try:
            # A single bounded packet fits the documented pipe atomic-size bound.
            require(len(packet) <= os.fpathconf(child.stdin.fileno(), "PC_PIPE_BUF"), "input_size")
            child.stdin.write(packet)
            child.stdin.close()
            fd = child.stdout.fileno()
            os.set_blocking(fd, False)
            data = bytearray()
            with selectors.DefaultSelector() as select:
                select.register(fd, selectors.EVENT_READ)
                while True:
                    remaining = until - time.monotonic()
                    require(remaining > 0 and bool(select.select(remaining)), "producer_timeout")
                    try:
                        part = os.read(fd, MAX_WIRE + 1 - len(data))
                    except BlockingIOError:
                        continue
                    if not part:
                        break
                    data.extend(part)
                    require(len(data) <= MAX_WIRE, "proposal_size")
            remaining = until - time.monotonic()
            require(remaining > 0 and child.wait(timeout=remaining) == 0, "producer_failed")
            return bytes(data)
        except subprocess.TimeoutExpired:
            raise Reject("producer_timeout") from None
        finally:
            if child.poll() is None:
                try:
                    child.kill()  # Only the unexited fixed direct child we own.
                except ProcessLookupError:
                    pass
                child.wait()


@dataclass(frozen=True)
class Binding:
    project: str
    repository: str
    task: str
    attempt: int
    stage: str


A = Binding("synthetic-project", "synthetic-repository", "task-A", 1, "revision")
B = Binding(A.project, A.repository, "task-B", 1, A.stage)
A_LATER = Binding(A.project, A.repository, A.task, 2, A.stage)
A_OTHER_STAGE = Binding(A.project, A.repository, A.task, A.attempt, "other-stage")


def identity(info):
    return info.st_dev, info.st_ino


def owned(info):
    return info.st_uid == os.geteuid()


def attributes(info):
    return (identity(info), info.st_mode, info.st_nlink, info.st_uid, info.st_gid,
            info.st_size, info.st_mtime_ns, info.st_ctime_ns)


@dataclass(frozen=True)
class File:
    attributes: tuple
    data: bytes

    @property
    def mode(self):
        return self.attributes[1]


@dataclass(frozen=True)
class Snapshot:
    dirs: tuple
    git_state: tuple
    target: File
    material: File


@contextmanager
def dirs_at(root, registered):
    """Open only the known component chain; never follow links."""
    fds = []
    try:
        for name in (root, "lesson", "nested"):
            fd = os.open(name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC,
                         **({"dir_fd": fds[-1]} if fds else {}))
            fds.append(fd)
        seen = tuple(identity(os.fstat(fd)) for fd in fds)
        require(seen[0] == registered and all(seen[0][0] == dev for dev, _ in seen)
                and all(owned(os.fstat(fd)) for fd in fds), "worktree_identity_changed")
        yield fds[-1], seen
    finally:
        for fd in reversed(fds):
            os.close(fd)


def read_at(parent, name):
    fd = os.open(name, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW | os.O_CLOEXEC, dir_fd=parent)
    try:
        info = os.fstat(fd)
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1 and owned(info)
                and not stat.S_IMODE(info.st_mode) & 0o7000 and info.st_dev == os.fstat(parent).st_dev and 0 < info.st_size <= MAX_FILE,
                "unsupported_file")
        with open(fd, "rb", closefd=False) as file:
            data = file.read(MAX_FILE + 1)
        observed = attributes(info)
        require(len(data) == info.st_size and observed == attributes(os.fstat(fd))
                == attributes(os.stat(name, dir_fd=parent, follow_symlinks=False)), "file_changed")
        try:
            require(bool(FCHARS.fullmatch(data.decode("ascii"))), "unsupported_file")
        except UnicodeError:
            raise Reject("unsupported_file") from None
        return File(observed, data)
    finally:
        os.close(fd)


class Workspace:
    """Creates all trusted state from scratch; never opens a caller's Git repository."""

    def __init__(self, *, native_git=False):
        require(type(native_git) is bool, "invalid_fixture_git_mode")
        self.native_git = native_git
        self.session_lock = threading.RLock()
        self.current_session = None
        self.temporary = tempfile.TemporaryDirectory(prefix="coevon-proposal-")
        try:
            self._seed()
        except BaseException:
            self.temporary.cleanup()
            raise

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.temporary.cleanup()

    def _seed(self):
        self.root = Path(self.temporary.name).resolve(strict=True)
        self.repo = self.root / "seed repository"
        self.a = self.root / "task A tree"
        self.b = self.root / "task B tree"
        self.map = self.root / "external map.json"
        self.empty = self.root / "producer empty cwd"
        self.empty.mkdir(mode=0o700)
        home = self.root / "git home"
        home.mkdir(mode=0o700)
        self.git_bin = "/usr/bin/git" if self.native_git else shutil.which("git")
        require(bool(self.git_bin), "missing_git")
        self.env = {"PATH": "/usr/bin:/bin" if self.native_git else os.defpath, "HOME": str(home), "LC_ALL": "C", "GIT_OPTIONAL_LOCKS": "0",
                    "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
                    "GIT_AUTHOR_NAME": "Synthetic Fixture", "GIT_AUTHOR_EMAIL": "fixture@invalid.example",
                    "GIT_COMMITTER_NAME": "Synthetic Fixture", "GIT_COMMITTER_EMAIL": "fixture@invalid.example"}
        self.repo.mkdir()
        self.git(self.repo, "init", "-q", "-b", "main")
        leaf = self.repo / "lesson" / "nested"
        leaf.mkdir(parents=True)
        (leaf / FILES[0]).write_bytes(BASE_CONTENT)
        (leaf / FILES[1]).write_bytes(b"synthetic source: seed\n")
        (leaf / "untouched.txt").write_bytes(b"unselected tracked file\n")
        (self.repo / ".gitignore").write_bytes(b"ignored.txt\n")
        self.git(self.repo, "add", "--", ".gitignore", "lesson")
        self.git(self.repo, "commit", "-qm", "synthetic base")
        for tree, letter in ((self.a, "A"), (self.b, "B")):
            self.git(self.repo, "worktree", "add", "-q", "-b", "task-" + letter, "--", str(tree), "main")
            (tree / MATERIAL).write_bytes(("synthetic source: " + letter + "\n").encode("ascii"))
            (tree / "lesson" / "nested" / "ignored.txt").write_bytes(b"unselected ignored file\n")
            self.git(tree, "add", "--", MATERIAL)
            self.git(tree, "commit", "-qm", "synthetic material " + letter)
        self.map.write_bytes(b'{"synthetic":"external map not assigned"}\n')
        self.common = self.repo / ".git"
        self.common_identity = identity(self.common.stat(follow_symlinks=False))
        self.bindings = {A: self.a, B: self.b, A_LATER: self.a, A_OTHER_STAGE: self.a}
        self.registered = {worktree: identity(worktree.stat(follow_symlinks=False))
                           for worktree in (self.a, self.b)}
        self.admin_registered = {w: self.git_registration(w)[:2] for w in (self.a, self.b)}

    def git(self, worktree, *fixed_args):
        return subprocess.run([self.git_bin, "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgSign=false",
                               "-C", str(worktree), *fixed_args],
                              env=self.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                              stderr=subprocess.DEVNULL, timeout=10, check=True).stdout

    def git_registration(self, worktree):
        # Standard read-only Git metadata. All names belong to fixture-created worktrees.
        out = self.git(worktree, "rev-parse", "--path-format=absolute", "--show-toplevel",
                       "--git-common-dir", "--absolute-git-dir", "HEAD").decode("utf-8").splitlines()
        require(len(out) == 4 and Path(out[0]) == worktree and Path(out[1]) == self.common
                and identity(self.common.stat(follow_symlinks=False)) == self.common_identity,
                "repository_changed")
        admin = Path(out[2])
        require(admin.parent == self.common / "worktrees" and admin.name not in ("", ".", ".."),
                "worktree_identity_changed")
        admin_info = admin.stat(follow_symlinks=False)
        require(stat.S_ISDIR(admin_info.st_mode) and owned(admin_info), "worktree_identity_changed")
        return admin, identity(admin_info), out[3]

    def git_stamp(self, worktree):
        admin, ident, head = self.git_registration(worktree)
        require((admin, ident) == self.admin_registered[worktree], "worktree_identity_changed")
        # These are the raw index and branch selection files of the known synthetic checkout.
        flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC | os.O_NONBLOCK
        rows = []
        directory = os.open(admin, flags | os.O_DIRECTORY)
        try:
            require(identity(os.fstat(directory)) == ident, "worktree_identity_changed")
            for name in ("HEAD", "index"):
                fd = os.open(name, flags, dir_fd=directory)
                with open(fd, "rb") as f:
                    info = os.fstat(f.fileno())
                    require(stat.S_ISREG(info.st_mode) and owned(info) and info.st_nlink == 1
                            and 0 < info.st_size <= 65536, "repository_changed")
                    raw = f.read(65537)
                    require(len(raw) == info.st_size and attributes(info) == attributes(os.fstat(f.fileno())),
                            "repository_changed")
                    rows.append(digest(raw))
        finally:
            os.close(directory)
        return (worktree, self.common_identity, admin, ident, head, *rows)

    def snapshot(self, binding):
        selected = self.bindings[binding]
        git_state = self.git_stamp(selected)
        with dirs_at(selected, self.registered[selected]) as (parent, anchors):
            return Snapshot(anchors, git_state, read_at(parent, FILES[0]), read_at(parent, FILES[1]))


@dataclass(frozen=True)
class Preview:
    session: str
    token: str
    binding: Binding
    generation: int
    deadline: float
    before_sha256: str
    after_sha256: str
    before: bytes
    after: bytes


@dataclass(frozen=True)
class ManualApproval:
    session: str
    token: str
    answer: str


@dataclass(frozen=True)
class Result:
    status: str
    reason: str


def rejected(reason):
    return Result("rejected", reason)


IO_ERRORS = (OSError, subprocess.SubprocessError, UnicodeError)


class Broker:
    """One owned window/session. Producer output cannot select, confirm or write."""

    def __init__(self, workspace, *, clock=time.monotonic):
        self.workspace = workspace
        self.clock = clock
        self.session = secrets.token_hex(16)
        self.lock = workspace.session_lock
        with self.lock:
            workspace.current_session = self.session
        self.binding = None
        self.generation = 0
        self.live = None

    def select(self, binding):
        with self.lock:
            require(self.workspace.current_session == self.session, "session_changed")
            self.live = None
            self.generation += 1
            self.binding = None
            require(type(binding) is Binding and type(binding.attempt) is int
                    and all(type(word) is str for word in (binding.project, binding.repository,
                                                            binding.task, binding.stage))
                    and binding in self.workspace.bindings, "unknown_selection")
            self.binding = binding

    def prepare(self):
        return self._prepare_fixture(produce)

    def _prepare_fixture(self, fixed_transport):
        # The offline fixtures have exactly two trusted caller paths: the
        # standalone pipe and the separately verified native XPC adapter.
        # Neither is selectable by a worker result or exposed to Coevon.
        with self.lock:
            require(self.workspace.current_session == self.session, "session_changed")
            self.live = None
            require(self.binding == A, "not_the_assigned_scope")  # B is an intentionally read-only control.
            try:
                frozen = self.workspace.snapshot(self.binding)
                base = digest(frozen.target.data)
                replacement = proposal(fixed_transport(frozen, self.workspace.empty), base)
                require(self.workspace.snapshot(self.binding) == frozen, "frozen_state_changed")
            except IO_ERRORS:
                raise Reject("input_or_producer_io") from None
            preview = Preview(self.session, secrets.token_hex(16), self.binding, self.generation,
                              self.clock() + TTL, base, digest(replacement), frozen.target.data, replacement)
            self.live = preview, frozen
            return preview

    def cancel(self, preview):
        with self.lock:
            if self.workspace.current_session != self.session:
                self.live = None
                return rejected("session_changed")
            if self.live is None or preview is not self.live[0]:
                return rejected("no_matching_preview")
            self.live = None
            return Result("cancelled", "no_write")

    def confirm(self, manual):
        with self.lock:
            if self.workspace.current_session != self.session:
                self.live = None
                return rejected("session_changed")
            if self.live is None or type(manual) is not ManualApproval:
                return rejected("no_matching_preview")
            preview, frozen = self.live
            if (not all(type(word) is str for word in (manual.session, manual.token, manual.answer))
                    or manual.session != self.session or manual.token != preview.token
                    or manual.answer != "APPLY " + preview.token):
                return rejected("manual_confirmation_required")
            # The confirmation is consumed even if a subsequent validation or write fails.
            self.live = None
            if self.binding != preview.binding or self.generation != preview.generation:
                return rejected("selection_changed")
            if not self.clock() < preview.deadline:
                return rejected("preview_expired")
            attempted = False
            staged = None
            cleanup_uncertain = False
            try:
                current = self.workspace.snapshot(preview.binding)
                require(current == frozen, "frozen_state_changed")
                worktree = self.workspace.bindings[preview.binding]
                with dirs_at(worktree, self.workspace.registered[worktree]) as (parent, ancestors):
                    require(ancestors == frozen.dirs and read_at(parent, FILES[0]) == frozen.target
                            and read_at(parent, FILES[1]) == frozen.material
                            and self.clock() < preview.deadline, "frozen_state_changed")
                    candidate = ".coevon-proposal-" + secrets.token_hex(12)
                    fd = os.open(candidate, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
                                 | os.O_CLOEXEC, mode=0o600, dir_fd=parent)
                    staged = candidate  # Own it only after O_EXCL succeeds.
                    try:
                        with open(fd, "wb") as output:
                            info = os.fstat(output.fileno())
                            require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1 and owned(info),
                                    "staging_identity")
                            os.fchmod(output.fileno(), stat.S_IMODE(frozen.target.mode))
                            output.write(preview.after)
                            output.flush()
                            os.fsync(output.fileno())
                            staged_file = attributes(os.fstat(output.fileno()))
                        # This is a deliberately serial, private fixture, not an atomic compare-and-swap
                        # against arbitrary writers. Validate immediately before the one atomic rename.
                        require(self.workspace.snapshot(preview.binding) == frozen,
                                "frozen_state_changed")
                        require(self.clock() < preview.deadline, "preview_expired")
                        require(attributes(os.stat(staged, follow_symlinks=False, dir_fd=parent))
                                == staged_file, "staging_identity")
                        attempted = True
                        os.replace(staged, FILES[0], src_dir_fd=parent, dst_dir_fd=parent)
                        staged = None
                    finally:
                        if staged is not None:
                            try:
                                os.unlink(staged, dir_fd=parent)
                            except OSError:
                                cleanup_uncertain = True
                after = self.workspace.snapshot(preview.binding)
                require(after.target.data == preview.after and after.target.mode == frozen.target.mode
                        and after.material == frozen.material and after.git_state == frozen.git_state
                        and after.dirs == frozen.dirs, "postcondition_failed")
            except (Reject, *IO_ERRORS) as exc:
                if attempted or cleanup_uncertain:
                    return Result("unverified", "write_or_cleanup_not_verified")
                return rejected(str(exc) if isinstance(exc, Reject) else "io_before_apply")
            return Result("applied", "observed_assigned_replacement")


def terminal_decision(broker, preview, stdin, stdout, *, wait_seconds=None):
    if not (stdin.isatty() and stdout.isatty()):
        return rejected("terminal_required")
    print("Synthetic project / repository, task A, worktree A, attempt 1 / revision. No provider.", file=stdout)
    print(f"One file: {RELATIVE}. Not staged or committed.", file=stdout)
    print("Before:", preview.before.decode("ascii").rstrip(), file=stdout)
    print("Proposed:", preview.after.decode("ascii").rstrip(), file=stdout)
    print(f"Enter APPLY {preview.token} to change only this temporary file; blank cancels.",
          file=stdout, flush=True)
    if wait_seconds is not None and not select.select([stdin], [], [], wait_seconds)[0]:
        broker.cancel(preview)
        return rejected("terminal_input_timeout")
    answer = stdin.readline(80).rstrip("\n")
    return (broker.confirm(ManualApproval(preview.session, preview.token, answer))
            if answer else broker.cancel(preview))


def manual_demo():
    if not (sys.stdin.isatty() and sys.stdout.isatty()):
        print("Not verified: this manual fixture needs an interactive terminal.", file=sys.stderr)
        return 77
    with Workspace() as workspace:
        broker = Broker(workspace)
        broker.select(A)
        preview = broker.prepare()
        result = terminal_decision(broker, preview, sys.stdin, sys.stdout)
    print(f"{result.status}: {result.reason}. Production gate unchanged: {GATE}.")
    return 0 if result.status in ("applied", "cancelled") else 1


if __name__ == "__main__":
    if sys.argv[1:] != ["--manual"]:
        print("Only --manual is supported; it creates and discards its own synthetic Git repository.",
              file=sys.stderr)
        raise SystemExit(2)
    try:
        raise SystemExit(manual_demo())
    except (Reject, *IO_ERRORS):
        print("Not verified: local synthetic fixture setup failed.", file=sys.stderr)
        raise SystemExit(1)
