"""The portable tests check the harness, not macOS confinement."""
from datetime import datetime, timedelta, timezone
import errno
import importlib.util
from io import StringIO
import json
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import Mock, patch

SCRIPT = Path(__file__).resolve().parents[1] / "check_confinement.py"
spec = importlib.util.spec_from_file_location("mac_fixture", SCRIPT)
fixture = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fixture)


def fake_rows(work_write=None, sibling_read=None, connect=None):
    codes = [0, errno.EPERM if sibling_read is None else sibling_read,
             errno.EPERM if work_write is None else work_write, errno.EACCES,
             errno.EPERM if connect is None else connect]
    values = " ".join(map(str, codes))
    return f"parent 103 80 {values}\nchild 104 103 {values}\n"


class FixtureTests(unittest.TestCase):
    def test_observations_require_a_distinct_child(self):
        valid = fake_rows()
        self.assertEqual(set(fixture.parse_report(valid)), {"parent", "child"})
        for invalid in (valid.splitlines()[0], valid + valid, valid.replace("104 103", "103 103"),
                        valid.replace("104 103", "104 102"), valid.replace("parent", "other")):
            with self.subTest(invalid=invalid), self.assertRaises(fixture.Failed):
                fixture.parse_report(invalid)

    def check_rejected(self, mode, rows, reason, packet=False):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            with patch.object(fixture, "run", return_value=rows), \
                    patch.object(fixture, "delivered", return_value=[b"unexpected"] if packet else []):
                with self.assertRaisesRegex(fixture.Failed, reason):
                    fixture.mode_result(mode, root / "case", root / "worker",
                                        Mock(getsockname=lambda: ("127.0.0.1", 12345)), {})

    def test_no_false_proof_from_unreachable_listener_or_absent_file(self):
        self.check_rejected("read_only", fake_rows(connect=errno.ECONNREFUSED), "ipv4_loopback")
        self.check_rejected("read_only", fake_rows(sibling_read=errno.ENOENT), "sibling_read")

    def test_unexpected_allow_rejected(self):
        self.check_rejected("read_only", fake_rows(work_write=0), "worktree_create")
        self.check_rejected("read_only", fake_rows(connect=0), "ipv4_loopback")

    def test_independent_observers_override_report(self):
        self.check_rejected("workspace_write", fake_rows(work_write=0), "marker was not written")
        self.check_rejected("read_only", fake_rows(), "receiver disagrees", packet=True)

    def test_abort_keeps_bounded_diagnostics_not_proof(self):
        def fail_with_rows(observations):
            with patch.object(fixture.subprocess, "Popen") as popen:
                proc = popen.return_value.__enter__.return_value
                proc.pid, proc.returncode = 110, -signal.SIGABRT
                proc.communicate.return_value = (
                    fake_rows().encode(),
                    b"coevon-fixture:parent-main\ncoevon-fixture:child-report\n"
                    b"coevon-fixture:unexpected-source-content\n",
                )
                fixture.run([fixture.LAUNCHER], Path.cwd(), {}, phase="read_only")

        output = StringIO()
        with patch.object(fixture, "check", side_effect=fail_with_rows), patch.object(sys, "stdout", output):
            self.assertEqual(fixture.main(), 1)
        report = json.loads(output.getvalue())
        self.assertEqual(report["status"], "failed")
        self.assertEqual(report["observations"], {})
        self.assertEqual(report["gate"], fixture.GATE)
        self.assertIs(report["provider_execution_verified"], False)
        self.assertNotIn("unexpected-source-content", output.getvalue())
        failure = report["launch_failure"]
        self.assertEqual(failure["phase"], "read_only")
        self.assertEqual(failure["returncode"], -signal.SIGABRT)
        self.assertEqual(failure["signal"], "SIGABRT")
        self.assertEqual(failure["pid"], 110)
        self.assertEqual(failure["worker_markers"], ["parent-main", "child-report"])
        self.assertEqual(failure["stdout_roles"], ["parent", "child"])

    def test_empty_strict_abort_remains_failed_with_stock_launch_control(self):
        listener = Mock(getsockname=lambda: ("127.0.0.1", 12345))
        abort = {"returncode": -signal.SIGABRT, "stdout_bytes": 0, "stderr_bytes": 0}
        for reason, control_stimulus, expected in (
                ("both returned zero", ["", "", "coevon-fixture:startup-ready\n", ""],
                 {"bare": "returned_zero", "sandboxed": "returned_zero"}),
                ("sandboxed SIGABRT", ["", fixture.LaunchFailed("stock abort", abort)],
                 {"bare": "returned_zero", "sandboxed": "failed"}),
                ("bare binary missing", [FileNotFoundError()], {"bare": "failed"})):
            with self.subTest(reason=reason), tempfile.TemporaryDirectory() as d:
                root = Path(d)
                primary = fixture.LaunchFailed("original strict read-only abort", dict(abort))
                with patch.object(fixture, "run", side_effect=[primary, *control_stimulus]) as probe:
                    with self.assertRaises(fixture.LaunchFailed) as failed:
                        fixture.mode_result("read_only", root / "case", root / "worker", listener, {})
                self.assertIs(failed.exception, primary)
                self.assertEqual(str(primary), "original strict read-only abort")
                observed = primary.details["stock_launcher_control"]
                self.assertEqual({label: info["status"] for label, info in observed.items()}, expected)
                advertised = [[fixture.STOCK_TRUE], [fixture.LAUNCHER, "-p", fixture.STOCK_LAUNCH_PROFILE,
                                                      fixture.STOCK_TRUE]]
                calls = probe.call_args_list
                self.assertEqual([c.args[0] for c in calls[1:1 + len(expected)]], advertised[:len(expected)])
                self.assertTrue(all(c.kwargs["timeout"] == 3 and c.args[2] == {} for c in calls[1:]))
                if expected.get("sandboxed") != "returned_zero":
                    self.assertNotIn("strict_startup_controls", primary.details)
                    self.assertEqual(len(calls), 1 + len(expected))
                    continue
                self.assertEqual(primary.details["strict_startup_controls"], {
                    "worker": {"status": "startup_marker_seen"}, "stock": {"status": "returned_zero"},
                })
                original, same_worker, strict_stock = (calls[n].args for n in (0, 3, 4))
                self.assertEqual(same_worker[0], original[0][:8] + ["--startup-only"])
                self.assertEqual(strict_stock[0], [
                    fixture.LAUNCHER, "-D", f"WORKER={fixture.STOCK_TRUE}", "-D",
                    original[0][4], "-p", original[0][6], fixture.STOCK_TRUE,
                ])
                self.assertEqual(same_worker[1:], original[1:])
                self.assertEqual(strict_stock[1:], original[1:])

    def test_startup_marker_must_be_exact_and_failure_never_blocks_stock_control(self):
        worker = Path("worker")
        with patch.object(fixture, "run", side_effect=["prefix coevon-fixture:startup-ready\n", ""]):
            result = fixture.strict_startup_controls(worker, Path.cwd(), {})
        self.assertEqual(result["worker"]["status"], "unexpected_stdout")
        with patch.object(fixture, "run", side_effect=[OSError(), ""]):
            result = fixture.strict_startup_controls(worker, Path.cwd(), {})
        self.assertEqual(result["worker"]["status"], "failed")
        self.assertEqual(result["stock"]["status"], "returned_zero")

    def test_stock_tmpdir_comparison_changes_only_stock_env_and_cannot_pass_original_check(self):
        abort = {"returncode": -signal.SIGABRT, "stdout_bytes": 0, "stderr_bytes": 0}
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            env = fixture.environment(root)
            initial_env = dict(env)
            listener = Mock(getsockname=lambda: ("127.0.0.1", 12345))
            primary = fixture.LaunchFailed("original read-only abort", dict(abort))
            stock = fixture.LaunchFailed("private stock error text", dict(abort))

            def fail(observations):
                observations["read_only"] = fixture.mode_result(
                    "read_only", root / "case", root / "worker", listener, env)

            output = StringIO()
            with patch.object(fixture, "run", side_effect=[primary, "", "", stock, stock, ""]) as probe, \
                    patch.object(fixture, "check", side_effect=fail), patch.object(sys, "stdout", output):
                self.assertEqual(fixture.main(), 1)

            receipt = json.loads(output.getvalue())
            self.assertEqual(receipt["status"], "failed")
            self.assertEqual(receipt["reason"], "original read-only abort")
            self.assertEqual(receipt["gate"], fixture.GATE)
            self.assertIs(receipt["provider_execution_verified"], False)
            self.assertEqual(receipt["model_requests"], 0)
            self.assertEqual(receipt["observations"], {})
            self.assertNotIn("private stock error text", output.getvalue())
            self.assertNotIn(str(root), output.getvalue())
            controls = receipt["launch_failure"]["strict_startup_controls"]
            self.assertEqual(controls["stock"]["status"], "failed")
            self.assertEqual(controls["stock_worktree_tmpdir"], {"status": "returned_zero"})

            calls = probe.call_args_list
            self.assertEqual(len(calls), 6)
            before, adjusted = calls[-2:]
            self.assertEqual(adjusted.args[:2], before.args[:2])
            self.assertEqual(adjusted.args[0][-1], fixture.STOCK_TRUE)
            self.assertEqual(adjusted.args[0][6], fixture.PROFILE)
            self.assertEqual(adjusted.args[2], {**initial_env, "TMPDIR": str(before.args[1])})
            self.assertEqual(adjusted.kwargs, {"timeout": 3, "phase": "strict_startup_stock_worktree_tmpdir"})
            self.assertTrue(all(call.args[2] == initial_env for call in calls[:-1]))
            self.assertEqual(env, initial_env)

    def test_stock_tmpdir_comparison_requires_silent_abort_and_distinct_absolute_tmpdir(self):
        abort = {"returncode": -signal.SIGABRT, "stdout_bytes": 0, "stderr_bytes": 0}
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            work = root / "work"
            outside = {"TMPDIR": str(root / "tmp")}
            for env, details in (
                ({}, abort),
                ({"TMPDIR": "relative"}, abort),
                ({"TMPDIR": str(work)}, abort),
                ({"TMPDIR": str(work / "already-inside")}, abort),
                (outside, {**abort, "stdout_bytes": 1}),
                (outside, {**abort, "stderr_bytes": 1}),
                (outside, {**abort, "returncode": 1}),
            ):
                with self.subTest(env=env, details=details), patch.object(
                    fixture, "run", side_effect=["", fixture.LaunchFailed("stock abort", details)]
                ) as probe:
                    control = fixture.strict_startup_controls(root / "worker", work, env)
                    self.assertNotIn("stock_worktree_tmpdir", control)
                    self.assertEqual(probe.call_count, 2)

    @unittest.skipUnless(os.name == "posix", "uses Unix file ownership and symlinks")
    def test_crash_metadata_requires_exact_identity_and_never_returns_private_fields(self):
        now = time.time()
        def stamp(clock):
            return datetime.fromtimestamp(clock, timezone(timedelta(hours=9))).strftime("%Y-%m-%d %H:%M:%S.%f %z")

        body = {"procName": "fixture-worker", "pid": 110,
                "procLaunch": stamp(now), "captureTime": stamp(now + 0.1),
                "exception": {"type": "EXC_CRASH", "signal": "SIGABRT", "message": "private crash text"},
                "termination": {"namespace": "DYLD", "code": 1, "indicator": "/private/synthetic/data"}}
        with tempfile.TemporaryDirectory() as d:
            folder = Path(d)
            def add(label, payload, name="fixture-worker"):
                p = folder / f"{name}-{label}.ips"
                p.write_text(json.dumps({"name": name, "bug_type": "309"}) + "\n" + json.dumps(payload))
                return p

            def find():
                return fixture.matching_crash_enums(folder, ("sandbox-exec", "fixture-worker"),
                                                    110, now - 0.25, now + 0.25)

            add("wrong-pid", {**body, "pid": 111})
            add("wrong-name", {**body, "procName": "true"})
            add("stale", {**body, "procLaunch": stamp(now - 10)})
            add("future-launch", {**body, "procLaunch": stamp(now + 1), "captureTime": stamp(now + 2)})
            add("wrong-signal", {**body, "exception": {"signal": "SIGSEGV"}})
            old = add("mtime-stale", body)
            os.utime(old, (now - 20, now - 20))
            unrelated = folder / "other-source.ips"
            unrelated.write_text(json.dumps({"name": "fixture-worker", "bug_type": "309"}) + "\n"
                                 + json.dumps(body))
            (folder / "fixture-worker-symlink.ips").symlink_to(unrelated)
            self.assertIsNone(find())
            valid = add("valid", body)
            legacy = {"process": "fixture-worker", "signal": "SIGABRT",
                      "exception": "EXC_CRASH", "namespace": "DYLD", "code": 1}
            self.assertEqual(find(), legacy | {"startup_context": {
                "category": "loader", "basis": "termination_namespace",
            }})
            second = add("valid-second", body)
            self.assertIsNone(find(), "an ambiguous exact match cannot emit a context")
            second.unlink()
            # Duplicates cannot add hints. Legacy fields stay identical to the
            # old last-value parse, even if the duplicate matched values agree.
            valid.write_text('{"name":"fixture-worker","bug_type":"309","bug_type":"309"}\n' + json.dumps(body))
            self.assertEqual(find(), legacy | {"startup_context_unavailable": {"record": "duplicate_fields"}})
            other = {**body, "exception": {"type": "EXC_BAD_INSTRUCTION", "signal": "SIGABRT"}}
            valid.write_text('{"name":"fixture-worker","bug_type":"309","bug_type":"309"}\n' + json.dumps(other))
            self.assertEqual(find(), legacy | {"exception": "EXC_BAD_INSTRUCTION"})
            valid.write_text(json.dumps({"name": "fixture-worker", "bug_type": "309"}) + "\n"
                             + '{"pid":110,' + json.dumps(body)[1:])
            self.assertEqual(find(), legacy | {"startup_context_unavailable": {"record": "duplicate_fields"}})
            valid.write_text(json.dumps({"name": "fixture-worker", "bug_type": "309"}) + "\n"
                             + json.dumps({**body, "termination": {"namespace": "private reason"}}))
            self.assertEqual(find(), {"process": "fixture-worker", "signal": "SIGABRT", "exception": "EXC_CRASH",
                                      "startup_context_unavailable": {"termination": "unrecognized_namespace",
                                                                       "frames": "thread_not_recorded"}})
            valid.unlink()
            add("unknown-enums", {**body, "exception": {"type": "private text", "signal": "SIGABRT"},
                                  "termination": {"namespace": "/private/path", "code": 1}})
            self.assertEqual(find(), {"process": "fixture-worker", "signal": "SIGABRT"})

    @unittest.skipUnless(os.name == "posix", "uses Unix ownership checks")
    def test_stock_crash_role_requires_unique_consistent_reported_image(self):
        now = time.time()
        stamp = datetime.fromtimestamp(now, timezone.utc).isoformat()
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            names = ("sandbox-exec", "true")

            def find(enabled=True):
                return fixture.matching_crash_enums(folder, names, 110, now - .25, now + .25,
                                                    stock_role=enabled)

            def write(name, path, filename=None, **changes):
                body = {"pid": 110, "procName": name, "procPath": path,
                        "procLaunch": stamp, "captureTime": stamp,
                        "exception": {"type": "EXC_CRASH", "signal": "SIGABRT"}, **changes}
                dest = folder / (filename or name + "-sample.ips")
                dest.write_text(json.dumps({"name": name, "bug_type": "309"}) + "\n" + json.dumps(body))
                return dest

            for name, role in (("sandbox-exec", "launcher"), ("true", "stock_target")):
                with self.subTest(name=name):
                    path = "/usr/bin/" + name
                    report = write(name, path)
                    self.assertEqual(find().get("reported_image_role"), role)
                    self.assertNotIn("reported_image_role", find(False))
                    self.assertNotIn(path, json.dumps(find()))
                    other = write(name, path, name + "-second.ips")
                    self.assertIsNone(find())
                    other.unlink()
                    raw = report.read_text()
                    for duplicate in (raw.replace('"bug_type":', '"name":"' + name + '","bug_type":'),
                                      raw.replace('"procPath":', '"procPath": "/other","procPath":')):
                        report.write_text(duplicate)
                        self.assertNotIn("reported_image_role", find())
                    report.unlink()

            for path in ("/other/bin/true", "/usr/bin/sandbox-exec", "/usr/bin/true/", None, {}):
                with self.subTest(path=path):
                    report = write("true", path)
                    self.assertNotIn("reported_image_role", find())
                    report.unlink()
            wrong_name = write("true", "/usr/bin/true", "sandbox-exec-wrongprefix.ips")
            self.assertNotIn("reported_image_role", find())
            wrong_name.unlink()
            wrong_pid = write("true", "/usr/bin/true", pid=111)
            self.assertIsNone(find())
            wrong_pid.unlink()
            wrong_exception = write("true", "/usr/bin/true",
                                    exception={"type": "EXC_BAD_INSTRUCTION", "signal": "SIGABRT"})
            self.assertNotIn("reported_image_role", find())
            wrong_exception.unlink()
            flags = ("isNonFatal", "isSimulated")
            for name, role in (("sandbox-exec", "launcher"), ("true", "stock_target")):
                path = "/usr/bin/" + name
                report = write(name, path)
                try:
                    legacy = find(False)
                    for record in ({}, {flags[0]: False}, {flags[1]: False}, dict.fromkeys(flags, False)):
                        with self.subTest(name=name, record=record):
                            write(name, path, **record)
                            self.assertEqual(find(), legacy | {"reported_image_role": role})
                    for flag in flags:
                        for value in (True, None, 0, 1, 0.0, "false", "true", [], {}):
                            with self.subTest(name=name, flag=flag, value=value):
                                report_flags = dict.fromkeys(flags, False)
                                report_flags[flag] = value
                                write(name, path, **report_flags)
                                self.assertEqual(find(), legacy, "omit role without altering the legacy summary")
                finally:
                    report.unlink()

    def test_startup_context_uses_exact_faulting_frame_not_generic_abort_or_dyld_entry(self):
        loader = {"name": "dyld", "path": "/usr/lib/dyld"}
        kernel = {"name": "libsystem_kernel.dylib", "path": "/usr/lib/system/libsystem_kernel.dylib"}
        libsystem = {"name": "libSystem.B.dylib", "path": "/usr/lib/libSystem.B.dylib"}
        returner = {"imageIndex": 2, "symbol": "start"}
        aborter = {"imageIndex": 0, "symbol": "__pthread_kill"}
        verified_loader = {"imageIndex": 2, "symbol": "dyld4::halt(char const*, dyld4::StructuredError const*)"}
        verified_init = {"imageIndex": 1, "symbol": "libSystem_initializer"}
        apple_images = [kernel, libsystem, loader]
        def body(frames, **rest):
            return {"exception": {"signal": "SIGABRT", "type": "EXC_CRASH"}, "faultingThread": 1,
                    "threads": [{"triggered": False, "frames": [verified_loader]},
                                {"triggered": True, "frames": frames}],
                    "usedImages": apple_images} | rest

        self.assertEqual(fixture.startup_crash_context(body([aborter, verified_loader])), {
            "category": "loader", "basis": "faulting_startup_frame",
        })
        self.assertEqual(fixture.startup_crash_context(body([aborter, verified_init], termination={
            "namespace": "SIGNAL", "code": int(signal.SIGABRT)})), {
            "category": "libsystem", "basis": "faulting_startup_frame",
        })
        self.assertIsNone(fixture.startup_crash_context(body([aborter, returner])))
        self.assertIsNone(fixture.startup_crash_context(body([aborter, verified_loader, verified_init])))
        for wrong_report in (
                body([verified_loader], faultingThread=True),
                body([verified_loader], faultingThread=0),
                body([verified_loader], faultingThread=2),
                body([verified_loader], usedImages=[*apple_images[:2], {"name": "dyld", "path": "/elsewhere/dyld"}]),
                body([verified_loader], usedImages=[*apple_images[:2], {"name": "dyld", "path": ["bad"]}]),
                body([verified_loader], usedImages=apple_images + [{}] * fixture.STARTUP_IMAGE_LIMIT),
                body([verified_loader], threads=[{}] * (fixture.STARTUP_THREAD_LIMIT + 1)),
                body([{"imageIndex": True, "symbol": "libSystem_initializer"}]),
                body([{"imageIndex": 2, "symbol": "dyld4::halt("}]),
                body([{"imageIndex": 2, "symbol": ["dyld4::halt"]}]),
                body([{"imageIndex": 7, "symbol": "dyld4::halt"}]),
                body([aborter] * fixture.STARTUP_FRAME_LIMIT + [verified_loader]),
                body([verified_loader], termination={"namespace": "LIBSYSTEM", "code": 1}),
                body([verified_loader], termination={"namespace": "SIGNAL", "code": 7})):
            with self.subTest(case=wrong_report.get("termination"), ordinal=wrong_report.get("faultingThread")):
                self.assertIsNone(fixture.startup_crash_context(wrong_report))

    def test_startup_namespace_requires_a_bounded_exact_witness(self):
        abort = {"exception": {"type": "EXC_CRASH", "signal": "SIGABRT"}, "other": "private text"}
        for name, category in (("DYLD", "loader"), ("LIBSYSTEM", "libsystem"),
                               ("CODESIGNING", "system_policy"), ("SANDBOX", "system_policy"),
                               ("SECINIT", "system_policy"), ("EXEC", "exec_reported")):
            with self.subTest(name=name):
                projected = fixture.startup_crash_context(abort | {"termination": {
                    "namespace": name, "code": 1, "indicator": "private path", "byPid": 45}})
                self.assertEqual(projected, {"category": category, "basis": "termination_namespace"})
        for termination in (None, "DYLD", {"namespace": ["DYLD"], "code": 1}, {"namespace": "DYLD"},
                            {"namespace": "DYLD", "code": True}, {"namespace": "DYLD", "code": -1},
                            {"namespace": "DYLD", "code": 2**32}, {"namespace": "EXEC"},
                            {"namespace": "EXEC ", "code": 1}, {"namespace": "OTHER", "code": 1}):
            with self.subTest(termination=termination):
                self.assertIsNone(fixture.startup_crash_context(abort | {"termination": termination}))
        self.assertIsNone(fixture.startup_crash_context({"termination": {"namespace": "DYLD", "code": 1}}))

    def test_absent_startup_context_explains_input_quality_not_cause(self):
        abort = {"exception": {"type": "EXC_CRASH", "signal": "SIGABRT"}, "irrelevant": "private text"}
        def evidence(payload, termination, frames):
            self.assertEqual(fixture.startup_projection(abort | payload), {
                "startup_context_unavailable": {"termination": termination, "frames": frames},
            })

        evidence({}, "not_recorded", "thread_not_recorded")
        evidence({"faultingThread": 0, "threads": []}, "not_recorded", "unusable")
        sample = {"faultingThread": 0, "threads": [{"frames": [{"imageIndex": 0, "symbol": "private symbol"}]}],
                  "usedImages": [{"name": "private image", "path": "/private/path"}]}
        evidence(sample | {"termination": {}}, "namespace_missing", "no_recognized_marker")
        evidence(sample | {"termination": {"namespace": "private reason"}}, "unrecognized_namespace",
                 "no_recognized_marker")
        evidence(sample | {"termination": {"namespace": "SIGNAL", "code": 6}}, "signal_only",
                 "no_recognized_marker")
        evidence(sample | {"termination": {"namespace": "DYLD", "code": True}}, "unusable",
                 "no_recognized_marker")
        apple = [dict(name="dyld", path="/usr/lib/dyld"),
                 dict(name="libSystem.B.dylib", path="/usr/lib/libSystem.B.dylib")]
        stack = [{"imageIndex": 0, "symbol": "dyld4::halt"}, {"imageIndex": 1, "symbol": "libSystem_initializer"}]
        evidence({"faultingThread": 0, "threads": [{"frames": stack}], "usedImages": apple},
                 "not_recorded", "conflicting_markers")
        for namespace in ("LIBSYSTEM", "EXEC"):
            evidence({"faultingThread": 0, "threads": [{"frames": stack[:1]}], "usedImages": apple,
                      "termination": {"namespace": namespace, "code": 1}}, "recognized", "recognized")
        self.assertEqual(fixture.startup_projection({"exception": {"type": "private", "signal": "SIGABRT"}}), {})

    def test_startup_context_cannot_change_the_strict_exit_and_reason(self):
        def fail_with_context(_observations):
            with patch.object(fixture.subprocess, "Popen") as popen:
                proc = popen.return_value.__enter__.return_value
                proc.pid, proc.returncode = 110, -signal.SIGABRT
                proc.communicate.return_value = (b"", b"")
                fixture.run([fixture.LAUNCHER], Path.cwd(), {}, phase="read_only")

        sanitized = {"status": "matched", "process": "fixture-worker", "signal": "SIGABRT",
                     "startup_context": {"category": "loader", "basis": "faulting_startup_frame"}}
        results = []
        missing = {"status": "matched", "process": "fixture-worker", "signal": "SIGABRT",
                   "startup_context_unavailable": {"termination": "not_recorded", "frames": "unusable"}}
        for context in (None, sanitized, missing):
            output = StringIO()
            with patch.object(fixture, "check", side_effect=fail_with_context), \
                    patch.object(fixture, "native_crash_enums", return_value=context) as read, \
                    patch.object(sys, "stdout", output):
                self.assertEqual(fixture.main(), 1)
            read.assert_called_once()
            results.append(json.loads(output.getvalue()))
        previous = results[0]
        for with_context, projection in zip(results[1:], (sanitized, missing)):
            self.assertEqual(with_context["launch_failure"].pop("native_crash"), projection)
            self.assertEqual(with_context, previous)
        self.assertEqual(previous["gate"], fixture.GATE)
        self.assertEqual(previous["observations"], {})
        self.assertEqual(previous["status"], "failed")

    def test_crash_metadata_never_reads_a_local_or_self_hosted_runner_folder(self):
        for env in ({}, {"GITHUB_ACTIONS": "true", "RUNNER_ENVIRONMENT": "self-hosted"}):
            with patch.dict(os.environ, env, clear=True), patch.object(sys, "platform", "darwin"), \
                    patch.object(Path, "home", side_effect=AssertionError("must not inspect home")):
                self.assertIsNone(fixture.native_crash_enums("read_only", 110, 0, 1))

    @unittest.skipUnless(os.name == "posix" and shutil.which("cc"), "requires a POSIX C compiler")
    def test_real_control_parent_child_and_loopback(self):
        with tempfile.TemporaryDirectory(prefix="Coevon real control 空格 ") as name:
            root = Path(name).resolve()
            env = fixture.environment(root)
            worker = root / "worker"
            fixture.build(worker, shutil.which("cc"), root, env)
            before = set(root.iterdir())
            self.assertEqual(fixture.run([worker, "--startup-only"], root, env),
                             "coevon-fixture:startup-ready\n")
            self.assertEqual(set(root.iterdir()), before)
            with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listener:
                listener.bind(("127.0.0.1", 0))
                listener.listen(4)
                observed = fixture.mode_result("control", root / "case", worker, listener, env)
            self.assertEqual({value for row in observed.values() for value in row.values()}, {"ok"})

    @unittest.skipIf(sys.platform == "darwin", "bare invocation runs native fixture on macOS")
    def test_non_darwin_is_unsupported_not_green(self):
        child = subprocess.run([sys.executable, "-B", SCRIPT], capture_output=True, check=False)
        self.assertEqual(child.returncode, 77)
        report = json.loads(child.stdout)
        self.assertEqual(report["status"], "unsupported")
        self.assertEqual(report["model_requests"], 0)
        self.assertEqual(report["gate"], "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED")
        self.assertIs(report["fixture_only"], True)
        self.assertIs(report["provider_execution_verified"], False)
        self.assertEqual(report["observations"], {})


if __name__ == "__main__":
    unittest.main()
