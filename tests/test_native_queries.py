import io
import os
from contextlib import redirect_stdout
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import archmap
import native_queries as native
from map_runtime import query_details


class NativeQueries(unittest.TestCase):
    def test_engine_uses_only_trusted_absolute_locations(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(os, "environ", {}):
            root = Path(directory)
            name = "archmap.exe" if os.name == "nt" else "archmap"
            (root / name).touch()
            with patch.dict(os.environ, ARCHMAP_CLI=name, PATH=str(root)):
                self.assertIsNone(native.engine(root))
            release = root / "target" / "release" / name
            release.parent.mkdir(parents=True)
            release.touch()
            manifest = root / "crates" / "archmap-cli" / "Cargo.toml"
            manifest.parent.mkdir(parents=True)
            manifest.touch()
            self.assertEqual(native.engine(root), [release])
            current = release.with_name("coevon" + release.suffix)
            current.touch()
            self.assertEqual(native.engine(root), [current])
            with patch.dict(os.environ, ARCHMAP_CLI=str(root / name)):
                self.assertEqual(native.engine(root), [root / name])
                with patch.dict(os.environ, ARCHMAP_PYTHON_ONLY="1"):
                    self.assertIsNone(native.engine(root))

    def test_scan_resolves_the_root_and_falls_back_once(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(os, "environ", {}):
            root = Path(directory)
            argv = ["scan", "--map", "missing", "--root", str(root), "--all"]
            with patch.object(native, "execute", return_value=False) as execute, \
                    patch("archscan.scan") as legacy, patch("archscan.print_scan"):
                self.assertTrue(native.run(argv, root, None, None))
                execute.assert_called_once_with(root, ["scan", "--root", root.resolve(), "--legacy-output", "--all"])
                legacy.assert_called_once_with(root.resolve(), include_vendor=True)
            # An implicit root selected by a map needs the full CLI's repository binding.
            with patch.object(native, "execute") as execute:
                self.assertFalse(native.run(["scan", "--map", str(root)], root, Path, None))
                execute.assert_not_called()
            self.assertIsNone(native.parse_query(["scan", "--help"]))
            self.assertIsNone(native.parse_query(["scan", "--root"]))

    def test_only_complete_graph_queries_reach_the_native_process(self):
        for argv in (["where", "--help"], ["impact"], ["where", "A1", "--bogus"],
                     ["--map", "where", "record", "--ids", "A1", "--note", "impact"],
                     ["impact", "A1", "--up", "A2"]):
            with self.subTest(argv=argv):
                self.assertIsNone(native.parse_query(argv))
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "docs/arch-map.json"
            argv = ["--map", "old", "impact", "A1", "--both", "--repo", str(root), "--map", str(path)]
            with patch.object(os, "environ", {"ARCHMAP_CLI": sys.executable}), \
                    patch.object(subprocess, "run") as spawn:
                spawn.return_value = subprocess.CompletedProcess([], 0, "结果\n".encode(), b"")
                with redirect_stdout(io.StringIO()) as output:
                    self.assertTrue(native.run(argv, root, Path, None))
                self.assertEqual(output.getvalue(), "结果\n")
                self.assertEqual(spawn.call_args.args[0], [
                    Path(sys.executable), "--map", path, "--repo", str(root), "impact", "--both", "--", "A1"])
                spawn.reset_mock()
                with patch.dict(os.environ, ARCHMAP_TASK_REPO=str(root / "other")):
                    self.assertFalse(native.run(argv, root, Path, None))
                    spawn.assert_not_called()
                for query_argv in (["where", "\x1cA1\x1f"], ["impact", "A1\x1f-A2"]):
                    self.assertFalse(native.run(query_argv, root, None, None))
                    spawn.assert_not_called()
                # The legacy renderer diagnoses missing 'what' when this node is selected.
                self.assertFalse(native.run(["--map", str(path), "where", "A1"], root, Path,
                    lambda _: {"stages": [{"name": "Test", "nodes": [{"id": "A1", "code": []}]}]}))
                spawn.assert_not_called()
                for outcome in (OSError("cannot start"), subprocess.CompletedProcess([], 1, b"", b"error")):
                    spawn.side_effect = outcome if isinstance(outcome, OSError) else None
                    spawn.return_value = outcome
                    with redirect_stdout(io.StringIO()) as output:
                        self.assertFalse(native.run(argv, root, Path, None))
                    self.assertEqual(output.getvalue(), "")

    def test_where_keeps_legacy_presentation_of_module_config(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(
            os, "environ", {"ARCHMAP_CLI": sys.executable}
        ), patch.object(native, "_execute", return_value=True) as execute:
            root = Path(directory)
            path = root / "arch-map.json"
            module = {"id": "sensor", "name": "Sensor"}
            data = {
                "stages": [{"name": "Main", "nodes": [{"id": "A1", "what": "Read", "code": []}]}],
                "modules": [module, {"id": "uart", "name": "UART"}],
            }

            def where(*query):
                return native.run(["--map", str(path), "where", *query], root, Path, lambda _: data)

            for value in (["I2C", None], {"DMA": True}, 0.00001, 2 ** 64):
                with self.subTest(value=value):
                    module["config"] = {"channel": value}
                    self.assertFalse(where("sensor"))
                    self.assertFalse(where("Sensor"))
                    execute.assert_not_called()

            self.assertTrue(where("A1", "uart"))
            execute.assert_called_once()
            execute.reset_mock()
            module["config"] = {"channel": "I2C", "rate": 100_000, "DMA": True, "fallback": None}
            self.assertTrue(where("sensor"))
            execute.assert_called_once()


class LegacyCriteria(unittest.TestCase):
    def test_groups_decisions_in_history_and_map_order(self):
        first = {"memo": "验收", "kind": "decision", "ids": ["A1", "A2", 12, "A1", {"id": "A3"}]}
        last = {"kind": "decision", "ids": ["A2", "A1", "unknown"], "budget": 2 ** 80}
        criteria = {"float": 1e-7, "big": -(2 ** 80), "negative_zero": -0.0}
        doc = {
            "stages": [
                {"nodes": [
                    {"id": "A2", "criteria": "superseded"},
                    {"id": "A1"},
                    {"id": 12},
                    {"id": "12", "criteria": None},
                ]},
                {"nodes": [{"id": "A2", "criteria": criteria}]},
            ],
            "history": [{"kind": "note", "ids": ["A1"]}, first, first, last],
        }
        expected = {
            "A2": {"criteria": criteria, "decisions": [first, first, last]},
            "A1": {"criteria": {}, "decisions": [first, first, last]},
            "12": {"criteria": None, "decisions": []},
        }
        ids = ["12", "A1", "unknown", "A2", "A2", "missing"]
        result = query_details(archmap, None, doc, "criteria", ids)
        self.assertEqual(list(result), list(expected))
        self.assertEqual(result, expected)

    def test_keeps_legacy_membership_rules_and_invalid_history_errors(self):
        doc = {"stages": [{"nodes": [{"id": "A1"}, {"id": "A2"}]}]}
        text = {"kind": "decision", "ids": "A10:A2"}
        obj = {"kind": "decision", "ids": {"A1": False}}
        doc["history"] = [text, obj]
        other_ids = ["absent", "unknown", "missing", "gone", "unlisted"]
        self.assertEqual(query_details(archmap, None, doc, "criteria", ["A2", "A1", *other_ids]), {
            "A1": {"criteria": {}, "decisions": [text, obj]},
            "A2": {"criteria": {}, "decisions": [text]},
        })

        for event, error in (({"kind": "decision"}, KeyError), ({"kind": "decision", "ids": 1}, TypeError)):
            with self.subTest(event=event):
                doc["history"] = [event]
                with self.assertRaises(error):
                    query_details(archmap, None, doc, "criteria", ["A1", *other_ids])
                self.assertEqual(query_details(archmap, None, doc, "criteria", other_ids), {})

        doc["history"] = [None]
        with self.assertRaises(AttributeError):
            query_details(archmap, None, doc, "criteria", other_ids)


if __name__ == "__main__":
    unittest.main()
