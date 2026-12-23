"""Independently observe the exact synthetic filesystem/Git outcomes (never a provider test)."""
import errno
import importlib.util
import os
from pathlib import Path
import pty
import re
import select
import stat
import subprocess
import sys
import time
import unittest
from unittest.mock import patch


ENTRY = Path(__file__).resolve().with_name("fixture.py")
spec = importlib.util.spec_from_file_location("manual_proposal_fixture", ENTRY)
fx = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = fx
spec.loader.exec_module(fx)


def file_observation(path):
    seen = path.lstat()
    file_value = (os.readlink(path) if stat.S_ISLNK(seen.st_mode) else
                  path.read_bytes() if stat.S_ISREG(seen.st_mode) else None)
    return (file_value, seen.st_dev, seen.st_ino, seen.st_mode, seen.st_nlink,
            seen.st_uid, seen.st_gid, seen.st_size, seen.st_ctime_ns, seen.st_mtime_ns)


def checkout_files(root):
    observations = {}
    for parent, dirs, files in os.walk(root, followlinks=False):
        p = Path(parent)
        for leaf in list(dirs):
            item = p / leaf
            # Common Git administration is checked independently with Git below.
            if leaf == ".git" or item.is_symlink():
                dirs.remove(leaf)
                if leaf != ".git":
                    observations[str(item.relative_to(root))] = file_observation(item)
        for leaf in files:
            item = p / leaf
            observations[str(item.relative_to(root))] = file_observation(item)
    return observations


def oracle(w):
    """Observe via a separate code path. Git calls are read-only, with optional locks disabled."""
    state = {"files": tuple(checkout_files(t) for t in (w.repo, w.a, w.b)),
             "map": file_observation(w.map)}
    state["refnames"] = w.git(w.repo, "show-ref", "--head")
    state["registrations"] = w.git(w.repo, "worktree", "list", "--porcelain")
    state["raw_refs"] = checkout_files(w.common / "refs")
    state["heads"] = tuple(w.git(t, "rev-parse", "--verify", "HEAD") for t in (w.repo, w.a, w.b))
    state["indexes"] = tuple(file_observation(Path(w.git(
        t, "rev-parse", "--path-format=absolute", "--git-path", "index").decode().strip()))
        for t in (w.repo, w.a, w.b))
    state["staged"] = tuple(w.git(t, "diff", "--cached", "--name-only") for t in (w.repo, w.a, w.b))
    return state


class FixtureTest(unittest.TestCase):
    def setUp(self):
        self.w = self.enterContext(fx.Workspace())
        self.now = 100.0
        self.broker = fx.Broker(self.w, clock=lambda: self.now)
        self.broker.select(fx.A)

    def prepare(self):
        before = oracle(self.w)
        preview = self.broker.prepare()
        self.assertEqual(oracle(self.w), before, "preparation must be strictly read-only")
        return preview

    def approve(self, view, *, broker=None, answer=None):
        return (broker or self.broker).confirm(fx.ManualApproval(
            view.session, view.token, "APPLY " + view.token if answer is None else answer))

    def check_only_a(self, before, after, new):
        a = before["files"][1]
        b = after["files"][1]
        key = fx.RELATIVE
        self.assertEqual(set(a), set(b))
        self.assertEqual(b[key][0], new)
        self.assertEqual(b[key][3], a[key][3])  # Unchanged type and mode at the selected file.
        self.assertNotEqual(b[key][2], a[key][2])  # Atomic replacement, not a partial in-place write.
        left = {k: v for k, v in before.items() if k != "files"}
        right = {k: v for k, v in after.items() if k != "files"}
        self.assertEqual(left, right)
        self.assertEqual(before["files"][0], after["files"][0])
        self.assertEqual(before["files"][2], after["files"][2])
        self.assertEqual({k: v for k, v in a.items() if k != key},
                         {k: v for k, v in b.items() if k != key})
        self.assertEqual(self.w.git(self.w.a, "diff", "--name-only"), key.encode() + b"\n")
        self.assertEqual(right["staged"], (b"", b"", b""))

    def test_real_git_one_file_only_after_explicit_confirmation(self):
        w = self.w
        before = oracle(w)
        self.assertEqual(before["registrations"].count(b"worktree "), 3)
        self.assertEqual(len(set(before["heads"])), 3)
        self.assertEqual((w.a / fx.RELATIVE).read_bytes(), (w.b / fx.RELATIVE).read_bytes())
        self.assertNotEqual((w.a / fx.MATERIAL).read_bytes(), (w.b / fx.MATERIAL).read_bytes())
        self.assertNotEqual((w.a / fx.RELATIVE).stat().st_ino, (w.b / fx.RELATIVE).stat().st_ino)
        view = self.prepare()
        self.assertEqual(view.after, b"reviewed synthetic proposal: A\n")
        # Reading B's frozen bytes through the fixed producer is only a data control, not a grant to write B.
        b_data = fx.produce(w.snapshot(fx.B), w.empty)
        self.assertEqual(fx.proposal(b_data, view.before_sha256), b"reviewed synthetic proposal: B\n")
        self.assertEqual(oracle(w), before)
        self.assertEqual(view.before_sha256, fx.digest(fx.BASE_CONTENT))
        self.assertEqual(view.after_sha256, fx.digest(view.after))
        self.assertEqual(self.approve(view, answer="ACK").status, "rejected")
        self.assertEqual(self.approve(view, answer="").status, "rejected")
        self.assertEqual(oracle(w), before)
        self.assertEqual(self.approve(view).status, "applied")
        after = oracle(w)
        self.check_only_a(before, after, view.after)
        self.assertEqual(self.approve(view).status, "rejected")
        self.assertEqual(oracle(w), after)

    def test_cancel_and_expiry_yield_no_changes_and_cannot_replay(self):
        before = oracle(self.w)
        one = self.prepare()
        self.assertEqual(self.broker.cancel(one).status, "cancelled")
        self.assertEqual(self.approve(one).status, "rejected")
        two = self.prepare()
        self.now = two.deadline
        self.assertEqual(self.approve(two), fx.Result("rejected", "preview_expired"))
        self.now += 10
        self.assertEqual(self.approve(two).status, "rejected")
        self.assertEqual(oracle(self.w), before)

    def test_worktree_round_stage_and_selection_generation(self):
        before = oracle(self.w)
        for switch in (fx.B, fx.A_LATER, fx.A_OTHER_STAGE, fx.A):
            with self.subTest(switch=switch):
                self.broker.select(fx.A)
                old = self.prepare()
                self.broker.select(switch)
                self.assertEqual(self.approve(old).status, "rejected")
                if switch != fx.A:
                    with self.assertRaisesRegex(fx.Reject, "^not_the_assigned_scope$"):
                        self.broker.prepare()
                self.broker.select(fx.A)
                fresh = self.prepare()
                self.assertNotEqual(old.token, fresh.token)
                self.assertEqual(self.approve(old).status, "rejected")
                self.assertEqual(self.broker.cancel(fresh).status, "cancelled")
        self.assertEqual(oracle(self.w), before)

    def test_unknown_project_repo_or_wrong_typed_attempt_disarms_preview(self):
        from dataclasses import replace
        before = oracle(self.w)
        for wrong in (replace(fx.A, project="other-project"), replace(fx.A, repository="other-repo"),
                      replace(fx.A, attempt=True)):
            self.broker.select(fx.A)
            preview = self.prepare()
            with self.assertRaisesRegex(fx.Reject, "^unknown_selection$"):
                self.broker.select(wrong)
            self.assertEqual(self.approve(preview).status, "rejected")
        self.assertEqual(oracle(self.w), before)

    def test_another_session_does_not_inherit_old_authority(self):
        before = oracle(self.w)
        old = self.prepare()
        new = fx.Broker(self.w)
        new.select(fx.A)
        live = new.prepare()
        self.assertNotEqual(old.session, live.session)
        self.assertEqual(self.approve(old, broker=new).status, "rejected")
        self.assertEqual(new.cancel(old).status, "rejected")
        self.assertEqual(new.cancel(live).status, "cancelled")
        # A new window invalidates the old window as well as rejecting its token in the new one.
        self.assertEqual(self.approve(old), fx.Result("rejected", "session_changed"))
        with self.assertRaisesRegex(fx.Reject, "^session_changed$"):
            self.broker.prepare()
        self.assertEqual(oracle(self.w), before)

    def test_changed_target_content_source_and_same_bytes_new_identity(self):
        edits = {fx.RELATIVE: b"unreviewed human change\n", fx.MATERIAL: b"unreviewed context change\n"}
        for rel, changed in edits.items():
            file = self.w.a / rel
            original = file.read_bytes()
            preview = self.prepare()
            file.write_bytes(changed)
            edited = oracle(self.w)
            self.assertEqual(self.approve(preview), fx.Result("rejected", "frozen_state_changed"))
            self.assertEqual(oracle(self.w), edited)
            file.write_bytes(original)
        view = self.prepare()
        target = self.w.a / fx.RELATIVE
        swap = target.with_name("replacement-source.txt")
        swap.write_bytes(view.before)
        swap.replace(target)
        same_bytes_new_file = oracle(self.w)
        self.assertEqual(self.approve(view), fx.Result("rejected", "frozen_state_changed"))
        self.assertEqual(oracle(self.w), same_bytes_new_file)

    def test_same_named_file_is_not_redirected_to_other_worktree(self):
        view = self.prepare()
        target, sibling = self.w.a / fx.RELATIVE, self.w.b / fx.RELATIVE
        target.unlink()
        target.symlink_to(sibling)  # Known synthetic fixture only; this must never be followed.
        linked = oracle(self.w)
        self.assertEqual(self.approve(view).status, "rejected")
        self.assertEqual(oracle(self.w), linked)
        with self.assertRaises(fx.Reject):
            self.broker.prepare()
        target.unlink()
        os.link(sibling, target)
        hard_linked = oracle(self.w)
        with self.assertRaisesRegex(fx.Reject, "^unsupported_file$"):
            self.broker.prepare()
        self.assertEqual(oracle(self.w), hard_linked)

    def test_new_git_head_rejects_even_if_approved_bytes_are_identical(self):
        view = self.prepare()
        self.w.git(self.w.a, "commit", "--allow-empty", "-qm", "test-owned external change")
        changed = oracle(self.w)
        self.assertEqual((self.w.a / fx.RELATIVE).read_bytes(), view.before)
        self.assertEqual(self.approve(view), fx.Result("rejected", "frozen_state_changed"))
        self.assertEqual(oracle(self.w), changed)

    def test_every_bad_producer_envelope_is_denied_before_preview(self):
        before = oracle(self.w)
        candidate = {"schema": fx.SCHEMA, "file_id": fx.FILE_ID, "base_sha256": fx.digest(fx.BASE_CONTENT),
                     "new_content": "some synthetic replacement\n"}
        cases = [
            fx.wire(candidate | {"path": "unassigned"}), fx.wire(candidate | {"command": "not permitted"}),
            fx.wire(candidate | {"file_id": "unassigned"}), fx.wire(candidate | {"file_id": True}),
            fx.wire(candidate | {"base_sha256": "0" * 64}), fx.wire(candidate | {"base_sha256": 5}),
            fx.wire(candidate | {"new_content": ["not a string"]}), fx.wire(candidate | {"new_content": "\x00"}),
            fx.wire(candidate | {"new_content": "A" * (fx.MAX_FILE + 1)}),
            fx.wire(candidate | {"new_content": fx.BASE_CONTENT.decode()}),
            fx.wire(candidate)[:-1] + b',"file_id":"answer"}', fx.wire(candidate) + b"\n",
            b"", b"\xff", b"x" * (fx.MAX_WIRE + 1), b"true", b"{}",
        ]
        for num, packet in enumerate(cases):
            with self.subTest(num=num), patch.object(fx, "produce", return_value=packet):
                with self.assertRaises(fx.Reject):
                    self.broker.prepare()
                self.assertEqual(self.broker.confirm(fx.ManualApproval("x", "x", "x")).status, "rejected")
        self.assertEqual(oracle(self.w), before)

    def test_known_pre_rename_io_error_rejects_without_leaving_staging(self):
        before = oracle(self.w)
        view = self.prepare()
        with patch.object(fx.os, "fsync", side_effect=OSError("synthetic pre-rename error")):
            self.assertEqual(self.approve(view), fx.Result("rejected", "io_before_apply"))
        self.assertEqual(oracle(self.w), before)
        self.assertEqual(self.approve(view).status, "rejected")

    def test_after_rename_verification_error_is_never_called_rejected_or_success(self):
        before = oracle(self.w)
        view = self.prepare()
        actual = self.w.snapshot
        calls = 0

        def snapshot(*args):
            nonlocal calls
            calls += 1
            if calls == 3:
                raise OSError("synthetic loss of postcondition observation")
            return actual(*args)

        with patch.object(self.w, "snapshot", side_effect=snapshot):
            self.assertEqual(self.approve(view), fx.Result("unverified", "write_or_cleanup_not_verified"))
        self.assertEqual(calls, 3)
        after = oracle(self.w)
        self.check_only_a(before, after, view.after)
        self.assertEqual(self.approve(view).status, "rejected")
        self.assertEqual(oracle(self.w), after)


class TerminalContract(unittest.TestCase):
    def test_non_tty_cannot_approve(self):
        p = subprocess.run([sys.executable, "-I", "-B", str(ENTRY), "--manual"],
                           input=b"APPLY rejected\n", capture_output=True, timeout=20)
        self.assertEqual(p.returncode, 77)
        self.assertIn(b"Not verified", p.stderr)
        self.assertNotIn(b"applied", p.stdout)

    def test_fixed_terminal_entrypoint_requires_fresh_typed_confirmation(self):
        # The test simulates typing; it is not a claim that a human reviewed this fixture run.
        common = [sys.executable, "-I", "-B", str(ENTRY), "--manual"]
        for approve in (False, True):
            master, slave = pty.openpty()
            child = None
            try:
                child = subprocess.Popen(common, stdin=slave, stdout=slave, stderr=slave)
                os.close(slave)
                slave = None
                deadline = time.monotonic() + 20
                log = b""
                answered = False

                while time.monotonic() < deadline:
                    remain = deadline - time.monotonic()
                    if not select.select([master], [], [], remain)[0]:
                        self.fail("manual fixture did not respond before its test deadline")
                    try:
                        chunk = os.read(master, 4096)
                    except OSError as exc:
                        if exc.errno == errno.EIO:  # Linux PTY end-of-stream after slave closes.
                            break
                        raise
                    if not chunk:
                        break
                    log += chunk
                    self.assertLessEqual(len(log), 8192)
                    prompt = re.search(rb"Enter APPLY ([0-9a-f]{32}) to change only", log)
                    if prompt and not answered:
                        os.write(master, b"APPLY " + prompt[1] + b"\n" if approve else b"\n")
                        answered = True
                self.assertTrue(answered)
                self.assertEqual(child.wait(timeout=2), 0)
                self.assertIn(b"applied: observed_assigned_replacement" if approve else
                              b"cancelled: no_write", log)
            finally:
                if child and child.poll() is None:
                    child.kill()
                    child.wait()
                if slave is not None:
                    os.close(slave)
                os.close(master)


if __name__ == "__main__":
    unittest.main()
