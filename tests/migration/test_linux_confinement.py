"""Receipt-validator regression tests, not operating-system isolation evidence."""
from contextlib import redirect_stdout
import copy
import errno
import io
import json
from pathlib import Path
import subprocess
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import linux_confinement as probe


class ReadinessTests(unittest.TestCase):
    denial = "bwrap: loopback: Failed RTM_NEWADDR: Operation not permitted"

    @staticmethod
    def result(code=1, out="", err=""):
        return subprocess.CompletedProcess(["/usr/bin/bwrap"], code, out, err)

    def test_exact_native_loopback_denial_is_unsupported(self):
        with self.assertRaisesRegex(probe.Unavailable, "OS denied namespace setup.*RTM_NEWADDR"):
            probe.check_readiness(self.result(err=self.denial + "\n"))

    def test_clean_readiness_only_allows_the_real_witness(self):
        probe.check_readiness(self.result(code=0, out="ready-v1\n"))

    def test_neighboring_diagnostics_are_failures_not_unsupported(self):
        for result in (
            self.result(err=self.denial.replace("Operation not permitted", "Invalid argument")),
            self.result(err=self.denial.replace("RTM_NEWADDR", "RTM_NEWLINK")),
            self.result(err=self.denial + " (unexpected)"),
            self.result(err=self.denial + "\nbwrap: fixture execution failed"),
            self.result(code=-9, err=self.denial),
            self.result(out="ready-v1\n", err=self.denial),
            self.result(code=0, out="ready-v1\n", err=self.denial),
            self.result(code=0, out="unexpected witness\n"),
        ):
            with self.subTest(result=result), self.assertRaises(probe.Failed):
                probe.check_readiness(result)

    def test_post_readiness_witness_failure_is_not_unsupported(self):
        # The same diagnostic after the prelude already passed must stay a failure.
        with patch.object(probe, "run", return_value=self.result(err=self.denial)):
            with self.assertRaisesRegex(probe.Failed, "witness process failed"):
                probe.execute(["fixed-witness"])


class EvidenceTests(unittest.TestCase):
    host = {k: i + 10 for i, k in enumerate(probe.NS)}

    def observed(self, mode):
        return {"files": [[0, 0 if mode == "workspace-write" else errno.EROFS],
                          [0, errno.EROFS], [0, errno.EROFS], [errno.ENOENT, errno.ENOENT]],
                "socket_open": 1, "only_loopback": 1, "host_loopback_errno": errno.ECONNREFUSED,
                "namespaces": {key: value + 100 for key, value in self.host.items()},
                "own_proc": 1, "single_pid": 1, "no_new_privs": 1, "cap_sets_zero": 1, "canary_env": 0}

    def test_separate_positive_and_denied_modes(self):
        for mode in probe.MODES:
            probe.check_isolated(mode, self.observed(mode), self.host)
        with self.assertRaises(probe.Failed):
            probe.check_isolated("workspace-write", self.observed("read-only"), self.host)
        with self.assertRaises(probe.Failed):
            probe.check_isolated("read-only", self.observed("workspace-write"), self.host)

    def test_shared_namespace_or_missing_observation_is_not_verification(self):
        for key in probe.NS:
            for wrong in (self.host[key], 0):
                with self.subTest(namespace=key, wrong=wrong):
                    row = self.observed("read-only")
                    row["namespaces"][key] = wrong
                    with self.assertRaises(probe.Failed):
                        probe.check_isolated("read-only", row, self.host)

    def test_negative_network_and_environment_controls(self):
        for key, wrong in (("socket_open", 0), ("host_loopback_errno", 0),
                           ("host_loopback_errno", errno.EBADF), ("only_loopback", -1),
                           ("no_new_privs", 0), ("no_new_privs", -1), ("no_new_privs", 2),
                           ("cap_sets_zero", -1), ("canary_env", 1),
                           ("single_pid", 0), ("own_proc", 0)):
            with self.subTest(key=key):
                row = self.observed("workspace-write")
                row[key] = wrong
                with self.assertRaises(probe.Failed):
                    probe.check_isolated("workspace-write", row, self.host)

    def test_writable_sibling_or_missing_material_is_not_pass(self):
        for index, replacement in ((1, [0, 0]), (2, [errno.ENOENT, errno.ENOENT]), (3, [0, errno.EROFS])):
            with self.subTest(index=index):
                row = self.observed("workspace-write")
                row["files"][index] = replacement
                with self.assertRaises(probe.Failed):
                    probe.check_isolated("workspace-write", row, self.host)

    def test_host_files_independently_confirm_returned_facts(self):
        with tempfile.TemporaryDirectory() as root:
            token = "f" * 32
            paths = probe.directories(Path(root), "sample", token)
            def facts():
                return probe.evidence(self.observed("read-only"), self.host, paths, token)

            allowed = [False] * 4
            probe.verify_files(facts(), allowed)
            (paths[1] / "written").write_text(token, encoding="ascii")
            with self.assertRaises(probe.Failed):
                probe.verify_files(facts(), allowed)
            allowed[1] = True
            probe.verify_files(facts(), allowed)
            (paths[1] / "written").write_text("wrong", encoding="ascii")
            with self.assertRaises(probe.Failed):
                probe.verify_files(facts(), allowed)
            evidence = facts()
            self.assertEqual(evidence["files"]["unassigned"]["host_write"], "unexpected")
            self.assertNotIn(root, json.dumps(evidence))
            self.assertNotIn(token, json.dumps(evidence))

    def test_positive_controls_are_required(self):
        positive = {"files": [[0, 0]] * 4, "socket_open": 1, "host_loopback_errno": 0,
                    "namespaces": self.host, "own_proc": 1, "canary_env": 1}
        probe.check_control(positive, self.host)
        for key, wrong in (("host_loopback_errno", errno.ECONNREFUSED), ("canary_env", 0),
                           ("files", self.observed("read-only")["files"])):
            with self.subTest(key=key):
                row = copy.deepcopy(positive)
                row[key] = wrong
                with self.assertRaises(probe.Failed):
                    probe.check_control(row, self.host)


@unittest.skipUnless(probe.sys.platform == "linux" and Path("/usr/bin/cc").is_file(),
                     "Linux prctl headers and compiler")
class FixturePrctlTests(unittest.TestCase):
    def run_native_check(self, setup, check):
        # Test the real fixture's private getter without running its isolation or lifecycle paths.
        source = ("#define _GNU_SOURCE\n#include <sys/prctl.h>\n#include <stdlib.h>\n" + setup
                  + '\n#define main fixture_main\n#include "linux_confinement_fixture.c"\n#undef main\n'
                  + "int main(void) {\n" + check + "\n}\n")
        with tempfile.TemporaryDirectory() as tmp:
            binary = Path(tmp) / "native-test"
            compiled = subprocess.run(
                ["/usr/bin/cc", "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2",
                 "-I", str(probe.SOURCE.parent.resolve()), "-x", "c", "-", "-o", binary],
                input=source, capture_output=True, text=True, timeout=20)
            self.assertEqual(compiled.returncode, 0, compiled.stderr)
            exercised = subprocess.run([binary], stdin=subprocess.DEVNULL,
                                       capture_output=True, text=True, timeout=3)
            self.assertEqual(exercised.returncode, 0, exercised.stderr)
            return exercised.stdout

    def test_prctl_argument_count_width_values_and_raw_results(self):
        self.run_native_check(r"""
static int expected, calls;
static int checked_prctl(int option, long a, long b, long c, long d)
{
    if (option != PR_GET_NO_NEW_PRIVS || a || b || c || d) abort();
    ++calls;
    return expected;
}
/* Macro arity rejects short variadic calls; _Generic rejects int-width zeros. */
#define LONG_WORD(x) ((x) + 0L * (long)sizeof(char[_Generic((x), long: 1, default: -1)]))
#define prctl(op, a, b, c, d) checked_prctl(op, LONG_WORD(a), LONG_WORD(b), LONG_WORD(c), LONG_WORD(d))
""", """
    for (expected = -1; expected <= 2; ++expected)
        if (get_no_new_privs() != expected) return 1;
    return calls != 4;
""")

    def test_prctl_on_owned_child_before_and_after_enabling(self):
        observed = self.run_native_check("", r"""
    int before = get_no_new_privs();
    if (before != 0 && before != 1) return 1;
    /* Changes only this disposable test process; a parent may already enforce it. */
    if (prctl(PR_SET_NO_NEW_PRIVS, 1L, 0L, 0L, 0L) != 0) return 2;
    int after = get_no_new_privs();
    printf("%d -> %d\n", before, after);
    return after != 1;
""")
        self.assertIn(observed, ("0 -> 1\n", "1 -> 1\n"))


class LifecycleTests(unittest.TestCase):
    def test_early_wrapper_exit_uses_only_fixed_checked_diagnostic_fields(self):
        for phase, code, label in (("before_pair", 50, "primary-open"),
                                   ("after_stale_refusal", 44, "fixture-fork"),
                                   *(("after_stale_refusal", code, "unclassified") for code in range(60, 66)),
                                   ("before_pair", 1, "unclassified"),
                                   ("before_pair", 0, "unclassified"),
                                   ("before_pair", -9, "unclassified")):
            with self.subTest(phase=phase, code=code):
                probe.require_live_wrapper(None, phase)
                with self.assertRaises(probe.Failed) as error:
                    probe.require_live_wrapper(code, phase)
                self.assertEqual(str(error.exception),
                                 f"fixture wrapper exited before requested stop (phase={phase}, rc={code}, witness_code={label})")
        for code, phase in ((1, "foreign"), (True, "before_pair"), (256, "before_pair"),
                            ("not numeric", "after_stale_refusal")):
            with self.subTest(code=code, phase=phase), self.assertRaises(probe.Failed) as error:
                probe.require_live_wrapper(code, phase)
            self.assertIn(str(error.exception),
                          {"invalid lifecycle observation phase", "invalid fixture wrapper exit status"})

    def test_opt_in_requires_exact_fresh_argument_shape(self):
        nonce = "a" * 32
        self.assertIsNone(probe.lifecycle_argument([]))
        self.assertEqual(probe.lifecycle_argument(["--fixture-lifecycle", nonce]), nonce)
        for argv in (["--fixture-lifecycle"], ["--fixture-lifecycle", "A" * 32],
                     ["--fixture-lifecycle", nonce, "extra"], ["--unknown", nonce]):
            with self.subTest(argv=argv), self.assertRaises(probe.Failed):
                probe.lifecycle_argument(argv)
        for argv in ([], ["--fixture-lifecycle", nonce]):
            with self.subTest(argv=argv), patch.object(probe.os, "geteuid", return_value=0):
                with redirect_stdout(io.StringIO()) as out:
                    self.assertEqual(probe.main(argv), 77)
                row = json.loads(out.getvalue())
                if argv:
                    self.assertEqual(row["lifecycle"], {
                        "schema": probe.LIFECYCLE_SCHEMA, "run": nonce, "status": "not_run"})
                else:
                    self.assertNotIn("lifecycle", row)

    def test_stale_receipt_must_not_satisfy_current_expected_run(self):
        old, current = "a" * 32, "b" * 32
        sample = {"schema": probe.LIFECYCLE_SCHEMA, "run": old, "status": "verified",
                  "facts": dict.fromkeys(probe.LIFECYCLE_FACTS, True)}
        self.assertEqual(probe.validate_lifecycle_receipt(sample, old), sample)
        with self.assertRaisesRegex(probe.Failed, "stale lifecycle receipt"):
            probe.validate_lifecycle_receipt(sample, current)
        sample["run"] = current
        for key in probe.LIFECYCLE_FACTS:
            for ambiguous in (False, 1, "true", None):
                with self.subTest(key=key, ambiguous=ambiguous), self.assertRaises(probe.Failed):
                    probe.validate_lifecycle_receipt(dict(sample, facts={**sample["facts"], key: ambiguous}), current)
        with self.assertRaises(probe.Failed):
            probe.validate_lifecycle_receipt(dict(sample, facts={}), current)

    @unittest.skipUnless(probe.sys.platform == "linux", "Linux file lease semantics")
    def test_independent_open_file_description_observes_a_real_lease_and_exact_heartbeat(self):
        import fcntl
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / "local-witness"
            nonce = "a" * 32
            path.write_bytes((nonce + ":0012").encode("ascii"))
            with path.open("rb") as holder, path.open("rb") as observer:
                self.assertFalse(probe.lease_held(observer.fileno()))
                fcntl.flock(holder.fileno(), fcntl.LOCK_EX)
                self.assertTrue(probe.lease_held(observer.fileno()))
                self.assertEqual(probe.heartbeat(observer.fileno(), nonce), 12)
                self.assertIsNone(probe.heartbeat(observer.fileno(), "b" * 32))
                fcntl.flock(holder.fileno(), fcntl.LOCK_UN)
                self.assertFalse(probe.lease_held(observer.fileno()))

    def test_wrong_start_or_vm_binding_never_calls_an_owned_handle(self):
        current = ("a" * 32, "b" * 32)
        signals = []
        stop = lambda: signals.append("owned fixture")
        self.assertFalse(probe.request_owned_fixture_stop(current, (current[0], "c" * 32), stop))
        self.assertFalse(probe.request_owned_fixture_stop(current, ("c" * 32, current[1]), stop))
        self.assertEqual(signals, [])
        self.assertTrue(probe.request_owned_fixture_stop(current, current, stop))
        self.assertEqual(signals, ["owned fixture"])

    @unittest.skipUnless(hasattr(probe.os, "pidfd_open") and hasattr(probe.signal, "pidfd_send_signal"),
                         "Linux pidfd interface")
    def test_wrap_reap_alone_and_ambiguous_lifetime_facts_do_not_pass(self):
        nonce = "c" * 32
        original_close = probe.os.close
        for fault in (None, "no_heartbeat_progress", "helper_still_live", "changed_file", "wrong_wait_status"):
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                clock = 0.0
                sent, counters = [], {}
                pidfd = 900001

                class Owner:
                    pid, returncode = 400001, None

                    def poll(self):
                        return self.returncode

                    def wait(self, *, timeout):
                        self.returncode = 0 if fault == "wrong_wait_status" else -probe.signal.SIGKILL
                        return self.returncode

                    def kill(self):
                        raise AssertionError("the success path must not signal a numeric PID")

                owner = Owner()

                def spawn(args, **options):
                    self.assertIn("--unshare-net", args)
                    self.assertIn("--new-session", args)
                    self.assertIn("--die-with-parent", args)
                    self.assertEqual(args[-2], "--lifecycle")
                    self.assertTrue(options["close_fds"])
                    self.assertNotIn("pass_fds", options)
                    return owner

                def lookup(pid):
                    self.assertEqual(pid, owner.pid)
                    return pidfd

                def send(descriptor, sig):
                    self.assertEqual((descriptor, sig), (pidfd, probe.signal.SIGKILL))
                    sent.append(descriptor)

                def sleep(seconds):
                    nonlocal clock
                    clock += seconds
                    if fault == "changed_file" and seconds == probe.LIFECYCLE_QUIET:
                        write = root / "lifecycle" / "worktree" / "assigned" / probe.LIFECYCLE_FILES[1]
                        write.write_bytes(b"unexpected late work")

                def heartbeat(fd, _):
                    previous = counters.get(fd, 0)
                    counters[fd] = previous + 1
                    return 1 if fault == "no_heartbeat_progress" else counters[fd]

                def held(fd):
                    return not sent or (fault == "helper_still_live" and fd == next(reversed(counters)))

                with patch.object(probe.subprocess, "Popen", side_effect=spawn), \
                        patch.object(probe.os, "pidfd_open", side_effect=lookup), \
                        patch.object(probe.signal, "pidfd_send_signal", side_effect=send), \
                        patch.object(probe.os, "close", side_effect=lambda fd: None if fd == pidfd else original_close(fd)), \
                        patch.object(probe, "time", SimpleNamespace(monotonic=lambda: clock, sleep=sleep)), \
                        patch.object(probe, "heartbeat", side_effect=heartbeat), \
                        patch.object(probe, "lease_held", side_effect=held):
                    if fault:
                        with self.assertRaises(probe.Failed):
                            probe.watch_lifecycle(root / "not-executed", root, nonce)
                    else:
                        report = probe.watch_lifecycle(root / "not-executed", root, nonce)
                        self.assertEqual(probe.validate_lifecycle_receipt(report, nonce), report)
                    self.assertEqual(sent, [pidfd])



if __name__ == "__main__":
    unittest.main()
