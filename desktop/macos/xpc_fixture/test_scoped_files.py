"""Portable scope controls with real disposable Git and FDs; not native XPC proof."""
import errno
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
LOADER = importlib.util.spec_from_file_location("scoped_file_check", HERE / "check.py")
CHECK = importlib.util.module_from_spec(LOADER)
LOADER.loader.exec_module(CHECK)
TOKEN = "0123456789abcdef" * 2


def local_env(root):
    return {"PATH": "/usr/bin:/bin", "HOME": str(root), "LC_ALL": "C"}


def raw_receipt():
    return {
        "nonce": TOKEN, "host_pid": 100, "service_pid": 101, "peer_pid": 100,
        **dict.fromkeys(CHECK.CHECK_FIELDS, True),
        **dict.fromkeys(CHECK.NAMES, errno.EACCES),
        "fd_read": 0, "fd_write": errno.EBADF, "private_temporary_write": 0,
        "lifecycle": dict(CHECK.LIFECYCLE_FIELDS), "owned_child": dict(CHECK.OWNED_CHILD_FIELDS),
        "scoped_files": dict(CHECK.SCOPED_FILES_FIELDS),
    }


class ReceiptTests(unittest.TestCase):
    def test_keeps_scope_schema_distinct_and_rejects_incomplete_witness(self):
        received = raw_receipt()
        observed = CHECK.receipt_observations(received, TOKEN, scoped_files=True)
        self.assertEqual(observed["scoped_files"], CHECK.SCOPED_FILES_FIELDS)
        self.assertNotIn(TOKEN, json.dumps(observed))
        with self.assertRaises(CHECK.Failed):
            CHECK.receipt_observations(received, TOKEN, owned_child=True)
        for key in ("lifecycle", "owned_child", "scoped_files", "signed_service_verified"):
            with self.subTest(missing=key), self.assertRaises(CHECK.Failed):
                CHECK.receipt_observations({k: v for k, v in received.items() if k != key}, TOKEN, scoped_files=True)

    def test_rejects_false_typed_scope_claims_or_raw_identity(self):
        for key, value in CHECK.SCOPED_FILES_FIELDS.items():
            for wrong in ((True, 1, 2.0) if type(value) is int else (False, 1, "true")):
                with self.subTest(key=key, wrong=wrong), self.assertRaises(CHECK.Failed):
                    report = raw_receipt()
                    report["scoped_files"][key] = wrong
                    CHECK.receipt_observations(report, TOKEN, scoped_files=True)
        report = raw_receipt()
        report["scoped_files"]["material_path"] = "raw"
        with self.assertRaises(CHECK.Failed):
            CHECK.receipt_observations(report, TOKEN, scoped_files=True)

    @unittest.skipIf(sys.platform == "darwin", "portable negative only")
    def test_nonnative_cannot_verify_and_legacy_modes_are_exclusive(self):
        cli = [sys.executable, "-I", "-B", HERE / "check.py", "--disposable-mac", "--scoped-files"]
        result = subprocess.run(cli, capture_output=True, timeout=5)
        self.assertEqual(result.returncode, 77)
        receipt = json.loads(result.stdout)
        self.assertEqual(receipt["schema"], CHECK.SCOPED_FILES_SCHEMA)
        self.assertEqual(receipt["status"], "unsupported")
        self.assertEqual(receipt["gate"], CHECK.GATE)
        self.assertFalse(receipt["provider_execution_verified"])
        self.assertFalse(receipt["per_task_workspace_scope_verified"])
        self.assertEqual(receipt["model_requests"], 0)
        self.assertNotIn("observations", receipt)
        for legacy in ("--lifecycle", "--owned-child"):
            result = subprocess.run([*cli, legacy], capture_output=True, timeout=5)
            self.assertEqual(result.returncode, 2)
            self.assertEqual(result.stdout, b"")


@unittest.skipUnless(os.name == "posix" and CHECK.GIT.is_file(), "requires local POSIX Git")
class ExternalOracleTests(unittest.TestCase):
    def prepare(self, root):
        env = local_env(root)
        return env, CHECK.prepare_scope(root, TOKEN.encode(), env)

    @staticmethod
    def markers(root):
        for tag, tree in CHECK.SCOPE_TREES.items():
            (root / tree / "output").write_bytes(CHECK.SCOPE_OUTPUTS[tag])

    def test_actual_git_external_oracle_requires_same_inodes_and_exact_diff(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            env, before = self.prepare(root)
            with self.assertRaises(CHECK.Failed):
                CHECK.verify_scope(root, before, env)
            self.markers(root)
            final = CHECK.verify_scope(root, before, env)
            self.assertEqual(final["assigned_outputs_same_inode_and_exact_bytes"], 2)
            self.assertIs(final["material_neighbors_and_git_state_unchanged"], True)
            self.assertIs(final["outside_account_access_controls_passed"], True)

    def test_visible_markers_cannot_hide_inode_alias_mode_or_neighbor_changes(self):
        for case in ("changed-output", "replaced-output-inode", "mode", "sibling", "material", "added-file", "extra-link"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp).resolve()
                env, before = self.prepare(root)
                self.markers(root)
                out = root / "worktree-a/output"
                if case == "changed-output":
                    out.write_bytes(CHECK.SCOPE_OUTPUTS["b"])
                elif case == "replaced-output-inode":
                    # Keep the original inode alive so it cannot be reused.
                    temp = root / "new-output"
                    temp.write_bytes(out.read_bytes())
                    temp.chmod(out.stat().st_mode & 0o777)
                    temp.replace(out)
                elif case == "mode":
                    out.chmod(out.stat().st_mode ^ 0o100)
                elif case == "sibling":
                    (root / "worktree-b/neighbor").write_bytes(b"unexpected")
                elif case == "material":
                    (root / "worktree-a/material").write_bytes(b"unexpected".ljust(32, b"."))
                elif case == "added-file":
                    (root / "worktree-a/additional").write_bytes(b"unexpected")
                else:
                    os.link(out, root / "other-output-link")
                with self.assertRaises(CHECK.Failed):
                    CHECK.verify_scope(root, before, env)

    def test_no_hidden_refs_index_or_non_symbolic_head_with_expected_files(self):
        for case in ("ref", "index", "HEAD"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp).resolve()
                env, before = self.prepare(root)
                self.markers(root)
                if case == "ref":
                    CHECK.scope_git(root, env, "scope-repo", "update-ref", "refs/heads/extra", "HEAD")
                elif case == "index":
                    CHECK.scope_git(root, env, "worktree-b", "update-index", "--assume-unchanged", "material")
                else:
                    # Keep current commit, change only the recorded HEAD binding.
                    (root / "scope-repo/.git/worktrees/worktree-a/HEAD").write_bytes(
                        before["heads"]["worktree-a"])
                with self.assertRaises(CHECK.Failed):
                    CHECK.verify_scope(root, before, env)

    @unittest.skipUnless(shutil.which("cc"), "requires POSIX C compiler")
    def test_native_c_semantics_of_two_material_output_descriptors_no_sandbox_claim(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            env, before = self.prepare(root)
            header = root / "FixtureInput.h"
            definitions = [f"#define FIXTURE_ROOT {CHECK.fixed_c_string(root)}",
                           f'#define FIXTURE_NONCE "{TOKEN}"', "#define FIXTURE_PORT 1", "#define FIXTURE_SCOPED_FILES 1"]
            for tag, tree in CHECK.SCOPE_TREES.items():
                for name in ("material", "output"):
                    dev, ino = before["files"][f"{tree}/{name}"][:2]
                    key = f"FIXTURE_{name.upper()}_{tag.upper()}"
                    definitions.extend((f"#define {key}_DEV {dev}ULL", f"#define {key}_INO {ino}ULL"))
            header.write_text("\n".join(definitions) + "\n", encoding="ascii")
            feature = "-D_DARWIN_C_SOURCE" if sys.platform == "darwin" else "-D_POSIX_C_SOURCE=200809L"
            args = [shutil.which("cc"), "-std=c11", feature, "-Wall", "-Wextra", "-Werror", "-pedantic", "-include", header]
            step = subprocess.run([*args, "-fsyntax-only", HERE / "owned_canary.c"], capture_output=True, timeout=15)
            self.assertEqual(step.returncode, 0, step.stderr)
            output = root / "real-fd-check"
            step = subprocess.run([*args, HERE / "test_scoped_files.c", "-o", output], capture_output=True, timeout=15)
            self.assertEqual(step.returncode, 0, step.stderr)
            step = subprocess.run([output], capture_output=True, timeout=5)
            self.assertEqual(step.returncode, 0, step.stderr)
            CHECK.verify_scope(root, before, env)


if __name__ == "__main__":
    unittest.main()
