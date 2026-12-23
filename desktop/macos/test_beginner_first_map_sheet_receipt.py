"""Portable, read-only receipt-format tests; they do not exercise AppKit."""
from pathlib import Path
import importlib.util
import json
import unittest


SPEC = importlib.util.spec_from_file_location(
    "beginner_first_map_smoke", Path(__file__).with_name("beginner_first_map_smoke.py")
)
PROBE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PROBE)


def frame(phase, **fields):
    return {"version": 1, "dialog": 1, "phase": phase, **fields}


def wire(*frames):
    return b"".join(json.dumps(item).encode("utf-8") + b"\n" for item in frames)


OBSERVED = {
    "key_window": "sheet", "sheet_first_responder": "cancel", "key_first_responder": "cancel",
    "default_button": "cancel", "cancel_key": "escape", "create_key": "none",
    "cancel_plain": True, "create_plain": True, "app_active": True,
}
ARMED = frame("armed", monitor_armed=True, tmpdir_relation="same-canonical")
UNARMED = frame("armed", monitor_armed=False, tmpdir_relation="same-noncanonical")
PRESENTED = frame("presented", **OBSERVED, monitor_armed=True)
NO_MONITOR = frame("presented", **OBSERVED, monitor_armed=False)
RETURNED = frame("return-observed", **OBSERVED, event_window="sheet")


def completed(*, shown, returned, outcome="cancel"):
    return frame("completion", outcome=outcome, presented=shown, return_observed=returned)


class ReceiptTests(unittest.TestCase):
    def test_an_empty_sink_is_not_capture(self):
        self.assertEqual(PROBE.parse_sheet_records(b""), {})

    def test_armed_only_is_useful_but_not_presentation_or_a_key(self):
        self.assertEqual(PROBE.parse_sheet_records(wire(ARMED)), {"armed": ARMED})
        self.assertEqual(PROBE.parse_sheet_records(wire(UNARMED)), {"armed": UNARMED})

    def test_relation_is_diagnostic_only_and_all_fixed_values_are_known(self):
        for relation in ("same-canonical", "same-noncanonical", "different", "missing", "unresolved"):
            with self.subTest(relation=relation):
                arm = dict(ARMED, tmpdir_relation=relation)
                self.assertEqual(PROBE.parse_sheet_records(wire(arm)), {"armed": arm})

    def test_ui_can_be_presented_without_an_active_monitor(self):
        for arm in (ARMED, UNARMED):
            with self.subTest(armed=arm["monitor_armed"]):
                self.assertEqual(tuple(PROBE.parse_sheet_records(wire(arm, NO_MONITOR))),
                                 ("armed", "presented"))

    def test_modal_can_complete_before_a_presentation_is_captured(self):
        end = completed(shown=False, returned=False)
        self.assertEqual(tuple(PROBE.parse_sheet_records(wire(ARMED, end))), ("armed", "completion"))

    def test_completion_does_not_imply_a_key_capture(self):
        end = completed(shown=True, returned=False, outcome="other")
        self.assertEqual(tuple(PROBE.parse_sheet_records(wire(ARMED, PRESENTED, end))),
                         ("armed", "presented", "completion"))

    def test_full_sequence_and_partial_return(self):
        end = completed(shown=True, returned=True)
        self.assertEqual(tuple(PROBE.parse_sheet_records(wire(ARMED, PRESENTED, RETURNED, end))),
                         ("armed", "presented", "return-observed", "completion"))
        self.assertEqual(tuple(PROBE.parse_sheet_records(wire(ARMED, PRESENTED, RETURNED))),
                         ("armed", "presented", "return-observed"))

    def test_required_order_schema_and_causal_evidence(self):
        end = completed(shown=False, returned=False)
        bad = (
            wire(PRESENTED), wire(end), wire(PRESENTED, ARMED), wire(ARMED, ARMED),
            wire(ARMED, end, PRESENTED), wire(ARMED, RETURNED),
            wire(UNARMED, PRESENTED), wire(ARMED, NO_MONITOR, RETURNED),
            wire(ARMED, PRESENTED, end),
            wire(ARMED, PRESENTED, completed(shown=True, returned=True)),
            wire(ARMED, PRESENTED, RETURNED, completed(shown=True, returned=False)),
            wire(dict(ARMED, monitor_armed=1)), wire(dict(ARMED, path="not-allowed")),
            wire(dict(ARMED, tmpdir_relation="/not/a/category")),
            wire(dict(ARMED, tmpdir_relation=True)),
            wire(frame("armed", monitor_armed=True)),
            wire(dict(ARMED, version=True)), wire(dict(ARMED, dialog=2)),
            wire(ARMED).rstrip(b"\n"), wire(ARMED, frame("bogus")), wire(ARMED) + b"x" * 4096,
            b'{"version":1,"dialog":1,"phase":"armed","tmpdir_relation":"different",'
            b'"monitor_armed":true,"monitor_armed":false}\n',
        )
        for i, raw in enumerate(bad):
            with self.subTest(index=i), self.assertRaises(ValueError):
                PROBE.parse_sheet_records(raw)


if __name__ == "__main__":
    unittest.main()
