"""Optional macOS native composition of a fixed signed XPC fixture and manual broker."""
import argparse
from contextlib import ExitStack
from dataclasses import dataclass
import importlib.util
import json
import os
from pathlib import Path
import platform
import plistlib
import pty
import secrets
import select
import socket
import stat
import subprocess
import sys
import tempfile
import threading
import time


HERE = Path(__file__).resolve().parent
SCHEMA = "coevon.macos.app-sandbox-xpc-fixture.manual-proposal.v1"
PRIVATE_SCHEMA = "coevon.synthetic.manual-proposal.bridge.v1"
SLOTS = 7
GROUPS = (1, 3, 4, 5, 6, 7)
MAGIC = b"COEVON-PROPOSAL/1\n"
MAX_COPY = len(MAGIC + b"same target in both worktrees\nsynthetic source: A\n") + 33
PRIVATE_LIMIT = 4096
ENTRY_GROUP, ENTRY_NAME, ENTRY_LENGTH = 4, "entered-4", 66
ATEXIT_GROUP, ATEXIT_NAME = 3, "group3-atexit"
ATEXIT_DEFINE = "-DMP_DIAGNOSTIC_GROUP3_ATEXIT=1"
APPKIT_DEFINE = "-DMP_DIAGNOSTIC_BACKGROUND_APPKIT=1"
BOOL_FIELDS = {"wrong_pin_no_fd", "pinned_peer_before_fd", "read_only_input_and_live_controls",
               "finish_closed_before_reply", "stopped_and_stale_controls"}
FIXTURE_SOURCE = HERE / "bridge.m"


def fixed_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ImportError("fixed fixture dependency missing")
    obj = importlib.util.module_from_spec(spec)
    sys.modules[name] = obj
    spec.loader.exec_module(obj)
    return obj


fx = fixed_module("native_proposal_broker", HERE.parent / "fixture.py")
checked = fixed_module("native_proposal_signing", HERE.parents[1] / "xpc_fixture" / "check.py")
independent = fixed_module("native_proposal_oracle", HERE.parent / "test_fixture.py")
diagnostic_schema = fixed_module("native_proposal_diagnostic_schema", HERE / "check_evidence.py")
Phase, LaunchKind, LaunchCase = diagnostic_schema.Phase, diagnostic_schema.LaunchKind, diagnostic_schema.LaunchCase
MainEntry = diagnostic_schema.MainEntry
BridgeObservation = diagnostic_schema.BridgeObservation
Group3AtexitObservation = diagnostic_schema.Group3AtexitObservation
ATEXIT_VARIANT = diagnostic_schema.ATEXIT_VARIANT
BRIDGE_FAULTS = {b"3": Phase.WRONG_PIN, b"4": Phase.HELLO, b"5": Phase.DESCRIPTOR,
                 b"6": Phase.FINISH, b"7": Phase.BRIDGE}
LAUNCH_CASES = {1: LaunchCase.STOP_AND_B, 3: LaunchCase.CANCEL, 4: LaunchCase.STALE_SELECTION,
                5: LaunchCase.CHANGED_ORIGINAL, 6: LaunchCase.EXPIRY, 7: LaunchCase.APPLY_AND_REPLAY}


@dataclass
class Diagnostic:
    phase: Phase = Phase.PREFLIGHT
    launch: tuple[LaunchKind, LaunchCase] | None = None
    main_entry: MainEntry | None = None
    bridge_receipt: BridgeObservation | None = None
    group3_atexit_enabled: bool = False
    group3_atexit: Group3AtexitObservation | None = None
    background_appkit: bool = False  # Only the separate paired Intel diagnostic enables this.


class Refused(Exception):
    """Only a fixed, bounded diagnostic phase is emitted."""


def require(ok, phase):
    if not ok:
        raise Refused(phase)


@dataclass(frozen=True)
class Seed:
    snapshot: object
    copy: bytes
    witness: str


@dataclass
class VerifiedReply:
    slot: int
    body: bytes
    snapshot: object
    used: bool = False

    def claim(self, expected, snapshot):
        require(not self.used and self.slot == expected and self.snapshot is snapshot, "transport_binding")
        self.used = True
        return self.body


def decode_bridge(raw, group, run, session, slot_nonce, expected):
    """Only actual producing slot; an ACK or an otherwise valid B reply is never A."""
    require(type(raw) is bytes and 0 < len(raw) <= PRIVATE_LIMIT, "bridge_size")
    try:
        obj = json.loads(raw, object_pairs_hook=checked.unique_object)
    except (ValueError, UnicodeError, RecursionError):
        raise Refused("bridge_json") from None
    require(type(obj) is dict and set(obj) == (BOOL_FIELDS | {"schema", "run", "group", "session", "producer"})
            and obj["schema"] == PRIVATE_SCHEMA and obj["run"] == run
            and type(obj["group"]) is int and obj["group"] == group and obj["session"] == session
            and all(obj[k] is (group == 1 if k == "stopped_and_stale_controls" else True) for k in BOOL_FIELDS),
            "bridge_identity")
    outcome = obj["producer"]
    slot = 2 if group == 1 else group
    source = "B" if slot == 2 else "A"
    require(type(outcome) is dict and set(outcome) == {"slot", "source", "witness", "attempt", "proposal"}
            and type(outcome["slot"]) is int and outcome["slot"] == slot and outcome["source"] == source
            and outcome["witness"] == expected.witness and outcome["attempt"] == slot_nonce
            and type(outcome["proposal"]) is dict, "bridge_attempt")
    # Serialized bytes come from the authenticated native response, not from
    # the expected witness or a local replacement producer.
    raw_proposal = fx.wire(outcome["proposal"])
    try:
        final = fx.proposal(raw_proposal, fx.digest(expected.snapshot.target.data))
    except fx.Reject:
        raise Refused("bridge_proposal") from None
    require(final == ("reviewed synthetic proposal: " + source + "\n").encode("ascii"), "bridge_proposal")
    return VerifiedReply(slot, raw_proposal, expected.snapshot)


def safe_read(path, mode, limit):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as file:
        f = os.fstat(file.fileno())
        require(stat.S_ISREG(f.st_mode) and f.st_uid == os.getuid() and f.st_nlink == 1
                and stat.S_IMODE(f.st_mode) == mode and 0 < f.st_size <= limit, "private_file")
        raw = file.read(limit + 1)
        require(len(raw) == f.st_size and fx.attributes(f) == fx.attributes(os.fstat(file.fileno()))
                == fx.attributes(path.stat(follow_symlinks=False)), "private_file_changed")
    return raw, fx.identity(f)


def key():
    return secrets.token_hex(16)


def abi(hex_value):
    return "{%dULL,%dULL}" % hex_value


class Runner:
    """The native test app receives only predeclared public synthetic file copies."""

    def __init__(self, root, listener, env, diagnostic=None):
        self.root, self.listener, self.env = root, listener, env
        self.diag = diagnostic if diagnostic is not None else Diagnostic()
        self.diag.phase = Phase.SETUP
        self.nonce = key()
        self.slot_nonces = tuple(key() for _ in range(SLOTS))
        self.group_nonces = tuple(key() for _ in range(SLOTS))
        self.wrong_token = key()
        require(len({self.nonce, self.wrong_token, *self.slot_nonces, *self.group_nonces}) == 2 + 2 * SLOTS,
                "fixture_randomness")
        self.seeds, self.groups = {}, set()
        self.names = tuple(root / ("slot-" + str(n)) for n in range(1, SLOTS + 1))
        self.wrong_path = root / "wrong-readonly"
        for p in (*self.names, self.wrong_path):
            p.touch(mode=0o600, exist_ok=False)
        self.pins = tuple(fx.identity(p.stat(follow_symlinks=False)) for p in self.names)
        self.wrong_pin = fx.identity(self.wrong_path.stat(follow_symlinks=False))
        require(len({*self.pins, self.wrong_pin}) == SLOTS + 1, "fixture_file_identity")
        self.canary = root / "named-canary"
        self.canary.write_bytes(b"public fixture canary\n")
        self.app, self.host, self.service, self.requirement = self.build()
        self.diag.phase = Phase.MATERIAL
        # This inert witness and every real slot witness are minted after final signed-binary checks.
        self.witnesses = set()
        self.wrong_copy = MAGIC + fx.BASE_CONTENT + b"synthetic source: B\n" + self.fresh_witness().encode() + b"\n"
        self.seal(self.wrong_path, self.wrong_pin, self.wrong_copy)

    def build(self):
        root, env = self.root, self.env
        app_id = "io.github.rockpunkgod.Coevon.SandboxFixture.f" + self.nonce
        service_id = app_id + ".Probe"
        app = root / "SandboxFixture.app"
        bundle = app / "Contents/XPCServices/Probe.xpc"
        for item in (app, bundle):
            (item / "Contents/MacOS").mkdir(parents=True)
        host = checked.bundle_info(app, "FixtureHost", app_id, "APPL")
        service = checked.bundle_info(bundle, "Probe", service_id, "XPC!")
        header = root / "ManualFixtureInput.h"
        props = {"MP_ROOT": checked.fixed_c_string(root), "MP_RUN": checked.fixed_c_string(self.nonce),
                 "MP_SERVICE_ID": checked.fixed_c_string(service_id),
                 "MP_PORT": str(self.listener.getsockname()[1]),
                 "MP_IDENTITIES": "{" + ",".join(abi(p) for p in self.pins) + "}",
                 "MP_WRONG_ID": abi(self.wrong_pin),
                 "MP_WRONG_TOKEN": checked.fixed_c_string(self.wrong_token),
                 "MP_SLOT_TOKENS": "{" + ",".join(checked.fixed_c_string(n) for n in self.slot_nonces) + "}",
                 "MP_GROUP_TOKENS": "{" + ",".join(checked.fixed_c_string(n) for n in self.group_nonces) + "}"}
        header.write_text("".join(f"#define {k} {v}\n" for k, v in props.items()), encoding="ascii")
        args = [checked.CLANG, "-fobjc-arc", "-fblocks", "-Wall", "-Wextra", "-Werror", "-O2",
                "-ferror-limit=4", "-fno-caret-diagnostics", "-fno-color-diagnostics",
                "-framework", "Foundation", "-include", header, FIXTURE_SOURCE]
        self.diag.phase = Phase.COMPILE_SERVICE
        checked.compile_fixture([*args, "-DMP_SERVICE=1", "-o", service], "compile XPC service",
                                env, root, FIXTURE_SOURCE, header)
        self.diag.phase = Phase.SIGN_SERVICE
        entitlements = root / "service.plist"
        policy = {"com.apple.security.app-sandbox": True}
        with entitlements.open("xb") as f:
            plistlib.dump(policy, f)
        checked.tool([checked.HOST_CODESIGN, "--sign", "-", "--timestamp=none", "--entitlements",
                      entitlements, bundle], "sign fresh fixture service", env, root)
        checked.verify_entitlements(bundle, policy, root, env)
        raw = checked.tool([checked.HOST_CODESIGN, "-d", "--verbose=4", bundle],
                           "read signed fixture metadata", env, root, capture_stderr=True)
        requirement, wrong = checked.peer_requirements(raw, service_id)
        with header.open("a", encoding="ascii") as f:
            f.write("#define MP_REQUIREMENT " + checked.fixed_c_string(requirement) +
                    "\n#define MP_WRONG_REQUIREMENT " + checked.fixed_c_string(wrong) + "\n")
        self.diag.phase = Phase.COMPILE_HOST
        diagnostic_args = [ATEXIT_DEFINE] if self.diag.group3_atexit_enabled else []
        if self.diag.background_appkit:
            require(not self.diag.group3_atexit_enabled, "mixed_fixture_variants")
            diagnostic_args = [APPKIT_DEFINE, "-framework", "AppKit"]
        checked.compile_fixture([*args, *diagnostic_args, "-lproc", "-o", host], "compile peer-pinning fixture host",
                                env, root, FIXTURE_SOURCE, header)
        self.diag.phase = Phase.SIGN_HOST
        checked.tool([checked.HOST_CODESIGN, "--sign", "-", "--timestamp=none", app],
                     "sign fresh fixture host", env, root)
        checked.verify_entitlements(app, {}, root, env)
        checked.verify_entitlements(bundle, policy, root, env)
        checked.tool([checked.HOST_CODESIGN, "--verify", "--strict", "-R=" + requirement, bundle],
                     "verify final fixture service pin", env, root)
        self.hashes = {"host": fx.digest(host.read_bytes()), "service": fx.digest(service.read_bytes())}
        require(len(set(self.hashes.values())) == 2, "signed_fixture_digests")
        return app, host, service, requirement

    def fresh_witness(self):
        n = key()
        require(n not in self.witnesses and n not in {self.nonce, self.wrong_token,
                                                      *self.slot_nonces, *self.group_nonces}, "fixture_randomness")
        self.witnesses.add(n)
        return n

    def seal(self, path, pin, contents):
        require(len(contents) == MAX_COPY, "frozen_material_size")
        fd = os.open(path, os.O_WRONLY | os.O_NOFOLLOW | os.O_CLOEXEC | os.O_NONBLOCK)
        with os.fdopen(fd, "wb") as f:
            st = os.fstat(f.fileno())
            require(stat.S_ISREG(st.st_mode) and st.st_uid == os.getuid() and st.st_size == 0 and st.st_nlink == 1
                    and stat.S_IMODE(st.st_mode) == 0o600 and fx.identity(st) == pin, "frozen_material_identity")
            require(f.write(contents) == len(contents), "frozen_material_write")
            f.flush()
            os.fsync(f.fileno())
            os.fchmod(f.fileno(), 0o400)
        require(safe_read(path, 0o400, MAX_COPY) == (contents, pin), "frozen_material_readback")

    def add(self, slot, snapshot):
        self.diag.phase = Phase.MATERIAL
        require(type(slot) is int and 1 <= slot <= SLOTS and slot not in self.seeds, "unsupported_slot")
        source = b"B" if slot == 2 else b"A"
        require(snapshot.target.data == fx.BASE_CONTENT
                and snapshot.material.data == b"synthetic source: " + source + b"\n", "input_not_fixture")
        witness = self.fresh_witness()
        copied = MAGIC + snapshot.target.data + snapshot.material.data + witness.encode() + b"\n"
        self.seal(self.names[slot - 1], self.pins[slot - 1], copied)
        self.seeds[slot] = Seed(snapshot, copied, witness)

    def independent_controls(self):
        msg = b"public fixture canary\n"
        require(self.canary.read_bytes() == msg, "unconfined_read_control")
        # Demonstrate the normal account can write at exactly the denied
        # canary name, then remove its own exclusive control before launch.
        path = self.root / "unexpected-write"
        with path.open("xb") as f:
            require(f.write(msg) == len(msg), "unconfined_write_control")
        require(path.read_bytes() == msg, "unconfined_write_control")
        path.unlink()
        with socket.create_connection(self.listener.getsockname(), timeout=2) as client:
            client.sendall(msg)
        conn, addr = self.listener.accept()
        with conn:
            conn.settimeout(2)
            with conn.makefile("rb") as stream:
                require(addr[0] == "127.0.0.1" and stream.read(len(msg) + 1) == msg, "unconfined_loopback")

    def unchanged_copies(self):
        require(safe_read(self.wrong_path, 0o400, MAX_COPY) == (self.wrong_copy, self.wrong_pin),
                "wrong_inert_file_changed")
        for slot, seed in self.seeds.items():
            require(safe_read(self.names[slot - 1], 0o400, MAX_COPY) == (seed.copy, self.pins[slot - 1]),
                    "frozen_material_readback")
        require({"host": fx.digest(self.host.read_bytes()), "service": fx.digest(self.service.read_bytes())}
                == self.hashes, "signed_fixture_changed")

    def record_fault(self, path):
        # Only the harness's existing exact one-byte marker, not process
        # output. A launch error never becomes success or skips verification.
        try:
            marker, _ = safe_read(path, 0o600, 1)
        except (OSError, Refused):
            return
        if marker in BRIDGE_FAULTS:
            self.diag.phase = BRIDGE_FAULTS[marker]

    def entry_was_absent(self):
        try:
            (self.root / ENTRY_NAME).lstat()
        except FileNotFoundError:
            return True
        except (OSError, ValueError):
            pass
        return False

    def observe_main_entry(self, was_absent):
        if was_absent:
            try:
                expected = f"{self.nonce}:{self.group_nonces[ENTRY_GROUP - 1]}\n".encode("ascii")
                raw, _ = safe_read(self.root / ENTRY_NAME, 0o600, ENTRY_LENGTH)
                if len(expected) == ENTRY_LENGTH and raw == expected:
                    return MainEntry.OBSERVED
            except (OSError, Refused, ValueError):
                pass
        # This describes only the private read immediately after opener failure.
        return MainEntry.UNOBSERVED

    def observe_bridge(self, path, group, slot):
        # execute() already required this exact path absent before the one launch.
        # Inspect once, never claim, unlink, retry, or hand the decoded reply to the broker.
        try:
            raw, _ = safe_read(path, 0o600, PRIVATE_LIMIT)
            decode_bridge(raw, group, self.nonce, self.group_nonces[group - 1],
                          self.slot_nonces[slot - 1], self.seeds[slot])
        except (OSError, Refused, ValueError, RecursionError):
            return BridgeObservation.UNOBSERVED
        return BridgeObservation.MATCHED

    def group3_atexit_was_absent(self):
        try:
            (self.root / ATEXIT_NAME).lstat()
        except FileNotFoundError:
            return True
        except (OSError, ValueError):
            pass
        return False

    def observe_group3_atexit(self, was_absent):
        if was_absent:
            session = self.group_nonces[ATEXIT_GROUP - 1]
            attempt = self.slot_nonces[ATEXIT_GROUP - 1]
            expected = f"coevon-group3-atexit-v1:3:{self.nonce}:{session}:3:{attempt}\n".encode("ascii")
            try:
                raw, _ = safe_read(self.root / ATEXIT_NAME, 0o600, len(expected))
                if raw == expected:
                    return Group3AtexitObservation.OBSERVED
            except (OSError, Refused, ValueError):
                pass
        return Group3AtexitObservation.UNOBSERVED

    def open_group(self, group):
        # Same one-shot Apple opener, stdio, environment and deadline as the
        # base fixture. Only a fixed failure enum ever leaves this boundary.
        try:
            out = subprocess.run(
                [checked.OPEN, "-n", "-W", "-a", self.app, "--args", "--group", str(group)],
                cwd=self.root, env=self.env, stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=45,
            )
        except subprocess.TimeoutExpired:
            return LaunchKind.TIMEOUT
        except OSError:
            return LaunchKind.SPAWN
        if out.returncode < 0:
            return LaunchKind.SIGNALED
        if out.returncode != 0:
            return LaunchKind.NONZERO
        return None

    def execute(self, group):
        self.diag.phase = Phase.PRE_LAUNCH
        self.diag.launch = None
        self.diag.main_entry = None
        self.diag.bridge_receipt = None
        self.diag.group3_atexit = None
        require(type(group) is int and group in GROUPS and group not in self.groups, "native_group")
        slot = 2 if group == 1 else group
        required = {1, 2} if group == 1 else {group}
        require(required.issubset(self.seeds), "native_group_unprepared")
        self.groups.add(group)  # No same group, nonce or FD re-send after interruption/failure.
        sent = self.root / f"bridge-{group}.json"
        fault = self.root / f"failure-{group}"
        require(not os.path.lexists(sent) and not os.path.lexists(fault), "receipt_not_fresh")
        self.unchanged_copies()
        self.independent_controls()
        entry_was_absent = group == ENTRY_GROUP and self.entry_was_absent()
        atexit_scoped = self.diag.group3_atexit_enabled and group == ATEXIT_GROUP
        atexit_was_absent = atexit_scoped and self.group3_atexit_was_absent()
        self.diag.phase = Phase.LAUNCH
        open_failure = self.open_group(group)
        if open_failure is not None:
            self.record_fault(fault)
            # A valid existing host marker says more than the opener did.
            if self.diag.phase is Phase.LAUNCH:
                self.diag.launch = (open_failure, LAUNCH_CASES[group])
                if open_failure is LaunchKind.NONZERO:
                    if group == ENTRY_GROUP:
                        self.diag.main_entry = self.observe_main_entry(entry_was_absent)
                    self.diag.bridge_receipt = self.observe_bridge(sent, group, slot)
                    if atexit_scoped and self.diag.bridge_receipt is BridgeObservation.MATCHED:
                        self.diag.group3_atexit = self.observe_group3_atexit(atexit_was_absent)
            raise checked.Failed("launch bounded signed proposal fixture did not pass")
        self.diag.phase = Phase.POST_LAUNCH
        require(not os.path.lexists(self.root / "unexpected-write") and not
                select.select([self.listener], [], [], 0)[0], "sandbox_controls")
        self.independent_controls()
        self.unchanged_copies()
        self.diag.phase = Phase.BRIDGE
        if os.path.lexists(fault):
            self.record_fault(fault)
            raise Refused("native_bridge_failed")
        raw, _ = safe_read(sent, 0o600, PRIVATE_LIMIT)
        reply = decode_bridge(raw, group, self.nonce, self.group_nonces[group - 1],
                              self.slot_nonces[slot - 1], self.seeds[slot])
        sent.unlink()
        self.diag.phase = Phase.BROKER
        return reply

    def producer(self, slot):
        # It is invoked only by Broker._prepare_fixture while that exact
        # selection is locked. Broker rechecks the snapshot before issuing a preview.
        def one(frozen, _):
            self.add(slot, frozen)
            return self.execute(slot).claim(slot, frozen)
        return one


def tty_decision(broker, preview, text, before):
    """Exercise the same local human protocol with a test PTY, not an actual human."""
    master, slave = pty.openpty()
    wrote = threading.Event()
    typed = []
    token = preview.token.encode("ascii")

    def operator():
        log = b""
        try:
            for _ in range(30):
                if not select.select([master], [], [], 0.2)[0]:
                    continue
                log += os.read(master, 4096)
                require(len(log) <= 8192, "terminal_size")
                if b"Enter APPLY " + token not in log:
                    continue
                require(all(part in log for part in (preview.before.rstrip(), preview.after.rstrip(),
                                                      fx.RELATIVE.encode(), b"worktree A")), "terminal_preview")
                require(independent.oracle(broker.workspace) == before, "before_human_write")
                typed.append(True)
                os.write(master, text + b"\n")
                wrote.set()
                return
        except (OSError, subprocess.SubprocessError, Refused):
            pass
        try:
            os.write(master, b"\n")  # Unblock, cancel, and fail independently below.
        except OSError:
            pass
        wrote.set()

    t = threading.Thread(target=operator, daemon=True)
    try:
        with os.fdopen(os.dup(slave), "r", encoding="ascii") as user_input, \
                os.fdopen(os.dup(slave), "w", encoding="ascii") as displayed:
            t.start()
            decision = fx.terminal_decision(broker, preview, user_input, displayed, wait_seconds=12)
            require(wrote.wait(timeout=2) and typed == [True], "terminal_not_observed")
        t.join(timeout=2)
        require(not t.is_alive(), "terminal_not_bounded")
        return decision
    finally:
        os.close(slave)
        os.close(master)


def unchanged(workspace, expected):
    require(independent.oracle(workspace) == expected, "independent_unchanged")


def verify_only_a(w, before, after, new):
    old_files, new_files = before["files"], after["files"]
    require({k: v for k, v in before.items() if k != "files"}
            == {k: v for k, v in after.items() if k != "files"}, "independent_git_and_map")
    require(old_files[0] == new_files[0] and old_files[2] == new_files[2]
            and set(old_files[1]) == set(new_files[1]), "independent_worktrees")
    filepath = fx.RELATIVE
    target_old, target_new = old_files[1][filepath], new_files[1][filepath]
    require({k: v for k, v in old_files[1].items() if k != filepath}
            == {k: v for k, v in new_files[1].items() if k != filepath} and target_new[0] == new
            and target_old[2] != target_new[2] and target_old[3] == target_new[3]
            and w.git(w.a, "diff", "--name-only") == filepath.encode() + b"\n"
            and after["staged"] == (b"", b"", b""), "independent_single_file")


def compose(w, run, diagnostic=None):
    diag = diagnostic if diagnostic is not None else Diagnostic()
    diag.phase = Phase.BROKER
    # Only this disposable test advances a private clock offset. The native
    # RPC watchdog still uses actual time; no product clock is involved.
    offset = 0.0
    b = fx.Broker(w, clock=lambda: time.monotonic() + offset)
    before = independent.oracle(w)
    b.select(fx.A)
    a_copy, b_copy = w.snapshot(fx.A), w.snapshot(fx.B)
    require(a_copy.target.data == b_copy.target.data and a_copy.material.data != b_copy.material.data
            and a_copy.dirs != b_copy.dirs, "fixture_worktree_controls")
    run.add(1, a_copy)
    run.add(2, b_copy)
    control = run.execute(1)
    # Even a correct producing slot must refuse the equal-old-digest A snapshot.
    for claimed_slot in (3, 2):
        try:
            control.claim(claimed_slot, a_copy)
        except Refused:
            pass
        else:
            raise Refused("b_arm_a")
    b.select(fx.B)
    try:
        b._prepare_fixture(lambda f, _: control.claim(2, f))
    except fx.Reject as exc:
        require(str(exc) == "not_the_assigned_scope", "b_arm_b")
    else:
        raise Refused("b_arm_b")
    control.used = True  # The B result was deliberately discarded, not an approval.
    unchanged(w, before)

    b.select(fx.A)
    view = b._prepare_fixture(run.producer(3))
    require(tty_decision(b, view, b"", before).status == "cancelled", "manual_cancel")
    unchanged(w, before)

    view = b._prepare_fixture(run.producer(4))
    b.select(fx.B)
    b.select(fx.A)
    require(tty_decision(b, view, ("APPLY " + view.token).encode(), before).status == "rejected", "manual_stale")
    unchanged(w, before)

    view = b._prepare_fixture(run.producer(5))
    target = w.a / fx.RELATIVE
    target.write_bytes(b"deliberate synthetic operator edit\n")
    edited = independent.oracle(w)
    require(tty_decision(b, view, ("APPLY " + view.token).encode(), edited)
            == fx.Result("rejected", "frozen_state_changed"), "manual_changed_original")
    unchanged(w, edited)
    target.write_bytes(fx.BASE_CONTENT)  # Only the test actor resets its own unrelated stimulus.
    clean = independent.oracle(w)
    require({k: v for k, v in clean.items() if k != "files"} ==
            {k: v for k, v in before.items() if k != "files"}, "fixture_reset_controls")
    require(clean["files"][0] == before["files"][0] and clean["files"][2] == before["files"][2]
            and {k: v for k, v in clean["files"][1].items() if k != fx.RELATIVE} ==
            {k: v for k, v in before["files"][1].items() if k != fx.RELATIVE}, "fixture_reset_controls")

    expired = b._prepare_fixture(run.producer(6))
    offset += fx.TTL + 1
    require(tty_decision(b, expired, ("APPLY " + expired.token).encode(), clean)
            == fx.Result("rejected", "preview_expired"), "manual_expiry")
    unchanged(w, clean)

    view = b._prepare_fixture(run.producer(7))
    require(tty_decision(b, view, b"ACK", clean).status == "rejected", "manual_ack_only")
    unchanged(w, clean)
    require(tty_decision(b, view, ("APPLY " + view.token).encode(), clean).status == "applied", "manual_exact_apply")
    diag.phase = Phase.ORACLE
    landed = independent.oracle(w)
    verify_only_a(w, clean, landed, view.after)
    diag.phase = Phase.BROKER
    require(tty_decision(b, view, ("APPLY " + view.token).encode(), landed).status == "rejected", "manual_replay")
    unchanged(w, landed)
    return {"native_stop_and_close_before_reply": True, "native_a_b_distinct_receipts": True,
            "wrong_pin_without_fd_and_live_controls": True, "producer_sent_no_output_or_directory_fds": True,
            "b_and_stale_attempts_did_not_arm": True, "cancel_stale_and_changed_original_rejected": True,
            "ack_only_rejected": True, "native_preview_expiry_no_write": True, "explicit_test_pty_apply": 1, "replay_rejected": True,
            "independent_git_and_file_oracle_passed": True}


def run_native(diag):
    machine = platform.machine()
    major = platform.mac_ver()[0].partition(".")[0]
    if sys.platform != "darwin" or machine not in ("arm64", "x86_64") or major != "15":
        raise checked.Unavailable("requires native macOS 15 arm64 or x86_64")
    if diag.background_appkit and (machine != "x86_64" or diag.group3_atexit_enabled):
        raise checked.Unavailable("background AppKit variant requires its own native Intel pair")
    if diag.group3_atexit_enabled and machine != "x86_64":
        raise checked.Unavailable("the separate Group 3 diagnostic requires native Intel macOS 15")
    if os.getuid() == 0 or os.getuid() != os.geteuid():
        raise checked.Unavailable("requires a standard disposable macOS account")
    import pwd

    for tool in (checked.HOST_CODESIGN, checked.OPEN, checked.CLANG, checked.XCODE_SELECT, checked.GIT):
        if not tool.is_file() or not os.access(tool, os.X_OK):
            raise checked.Unavailable("missing one preinstalled standard macOS tool")
    home = Path(pwd.getpwuid(os.getuid()).pw_dir).resolve(strict=True)
    env = {"PATH": "/usr/bin:/bin", "HOME": str(home), "LC_ALL": "C"}
    checked.tool([checked.XCODE_SELECT, "-p"], "verify selected Apple toolchain", env, home)
    diag.phase = Phase.WORKSPACE
    with ExitStack() as owned:
        root = Path(owned.enter_context(tempfile.TemporaryDirectory(prefix="coevon-native-proposal-", dir=home))).resolve()
        require(root.parent == home, "disposable_root")
        listener = owned.enter_context(socket.socket(socket.AF_INET, socket.SOCK_STREAM))
        listener.bind(("127.0.0.1", 0))
        listener.listen(4)
        listener.settimeout(2)
        workspace = owned.enter_context(fx.Workspace(native_git=True))
        require(Path(workspace.git_bin) == checked.GIT and workspace.env["PATH"] == env["PATH"],
                "native_git_pin")
        run = Runner(root, listener, env, diag)
        result = compose(workspace, run, diag)
        require(run.groups == set(GROUPS), "native_matrix")
        diag.phase = Phase.CLEANUP
        return result, run.hashes


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--disposable-mac", action="store_true", required=True)
    p.add_argument("--manual-proposal", action="store_true", required=True)
    p.add_argument("--observe-group3-atexit", action="store_true",
                   help="separately instrumented Intel fixture; never substitutes for the ordinary run")
    args = p.parse_args()
    base = {"schema": SCHEMA, "fixture_only": True, "platform": sys.platform, "arch": platform.machine(),
            "os_version": platform.mac_ver()[0] or None, "backend": "apple-app-sandbox-xpc",
            "gate": fx.GATE, "model_requests": 0, "provider_execution_verified": False,
            "per_task_workspace_scope_verified": False, "outgoing_fd_confidentiality_verified": False,
            "consent": "test-pty-not-actual-human"}
    diagnostic = Diagnostic(group3_atexit_enabled=args.observe_group3_atexit)
    if diagnostic.group3_atexit_enabled:
        base["diagnostic_variant"] = ATEXIT_VARIANT
    try:
        verified, hashes = run_native(diagnostic)
    except checked.Unavailable:
        base["status"] = "unsupported"
        code = 77
    except checked.CompilerFailed as exc:
        base.update(status="failed", phase=diagnostic.phase.value, compiler=exc.diagnostics)
        code = 1
    except Exception:
        # Never derive a public phase from exception text, payload or paths.
        base.update(status="failed", phase=diagnostic.phase.value)
        if diagnostic.phase is Phase.LAUNCH and diagnostic.launch is not None:
            kind, group = diagnostic.launch
            base["launch"] = {"kind": kind.value, "case": group.value}
            if diagnostic.main_entry is not None:
                base["launch"]["main_entry"] = diagnostic.main_entry.value
            if diagnostic.bridge_receipt is not None:
                base["launch"]["bridge_receipt"] = diagnostic.bridge_receipt.value
            if diagnostic.group3_atexit is not None:
                base["launch"]["group3_atexit"] = diagnostic.group3_atexit.value
        code = 1
    else:
        status = "diagnostic-completed" if diagnostic.group3_atexit_enabled else "verified"
        base.update(status=status, observations=verified, binary_sha256=hashes)
        code = 0
    print(json.dumps(base, sort_keys=True))
    return code


if __name__ == "__main__":
    sys.exit(main())
