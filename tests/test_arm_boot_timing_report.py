"""Offline-only timing report regressions; no QEMU, network or isolation probes."""
import contextlib
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
import warnings
import zipfile


PATH = Path(__file__).resolve().parents[1] / "packaging/unix/report_arm_boot_timing.py"
SPEC = importlib.util.spec_from_file_location("arm_pair_timing_report", PATH)
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)

SERIAL = (b"[  5.000000] systemd[1]: Starting systemd-udev-trigger.service - Coldplug All udev Devices...\r\n"
          b"[  8.125000] BTRFS info (device vda2): first mount of filesystem RAW-IDENTIFIER\r\n"
          b"[ 12.500000] systemd[1]: Stopped initrd-switch-root.service - Switch Root.\n"
          b"\x1b[32m[ 14.750000] systemd[1]: Starting systemd-udev-trigger.service - Coldplug All udev Devices...\x1b[0m\n"
          b"[ TIME ] Timed out waiting for device dev-ttyAMA0.device - /dev/ttyAMA0.\n")


def contents():
    entries = {}
    for n in (3, 4):
        marks = dict.fromkeys(report.HOST_MARKERS)
        marks.update(kernel_banner=12, systemd_started=30)
        if n == 4:
            marks["cloud_init_local"] = 295
        entries[f"arm{n}-timing.json"] = json.dumps({
            "cpus": n, "outcome": "measurement_timeout", "launcher_rc": 1, "bootstrap_guest_init_local_s": 273,
            "measurement": {"schema": 1, "phase": "measurement", "host_elapsed_s": 300,
                            "milestones_host_s": marks, "child_cpu_ms": 650000, "child_block_input_ops": None,
                            "child_block_output_ops": 24}}).encode()
        entries[f"arm{n}/measurement.log"] = SERIAL
        entries[f"arm{n}/inventory.json"] = json.dumps(
            {"measurement.log": {"size": len(SERIAL), "sha256": hashlib.sha256(SERIAL).hexdigest()}}).encode()
    return entries


def zipped(entries, duplicate=None):
    f = io.BytesIO()
    with zipfile.ZipFile(f, "w", zipfile.ZIP_DEFLATED) as z:
        for path, data in entries.items():
            z.writestr(path, data)
        if duplicate:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore", UserWarning)
                z.writestr(duplicate, entries[duplicate])
    f.seek(0)
    return f


class SummaryTests(unittest.TestCase):
    def test_two_clocks_and_no_acceptance(self):
        result = report.summarize(zipped(contents()))
        four, three = result["legs"]
        self.assertEqual({"acceptance": "not_evaluated", "diagnostic_only": True},
                         {k: v for k, v in result.items() if k != "legs"})
        self.assertEqual(four["last_observed_host_markers"], ["cloud_init_local"])
        self.assertEqual(three["last_observed_host_markers"], ["systemd_started"])
        self.assertIsNone(three["host_marker_s"]["cloud_init_local"])
        self.assertEqual(four["host_marker_s"]["cloud_init_local"], 295)
        self.assertEqual(three["guest_kernel_log_s"], {
            "vda2_first_mount": 8.125, "switch_root_service_stopped": 12.5, "post_switch_coldplug_start": 14.75})
        self.assertTrue(three["ttyama0_device_wait_timeout_seen"])
        self.assertNotIn("RAW-IDENTIFIER", json.dumps(result))

    def test_missing_observation_is_not_proof_and_pre_switch_signal_is_ignored(self):
        values = report.guest_sightings(SERIAL.splitlines()[0])
        self.assertEqual(set(values["guest_kernel_log_s"].values()), {None})
        self.assertFalse(values["ttyama0_device_wait_timeout_seen"])

    def test_missing_duplicate_or_changed_input(self):
        files = contents()
        with self.assertRaises(ValueError):
            report.summarize(zipped(files, duplicate="arm4/measurement.log"))
        files["arm3/measurement.log"] += b"\n"
        with self.assertRaises(ValueError):
            report.summarize(zipped(files))
        del files["arm4-timing.json"]
        with self.assertRaises(ValueError):
            report.summarize(zipped(files))

    def test_same_second_markers_unknown_missing_and_bad_host_times(self):
        files = contents()
        key = "arm3-timing.json"
        val = json.loads(files[key])
        marks = val["measurement"]["milestones_host_s"]
        marks["systemd_started"] = marks["kernel_banner"]
        files[key] = json.dumps(val).encode()
        self.assertEqual(report.summarize(zipped(files))["legs"][1]["last_observed_host_markers"],
                         ["kernel_banner", "systemd_started"])
        for k in marks:
            marks[k] = None
        files[key] = json.dumps(val).encode()
        self.assertEqual(report.summarize(zipped(files))["legs"][1]["last_observed_host_markers"], [])
        for bad in (301, -1, True, "12"):
            marks["kernel_banner"] = bad
            files[key] = json.dumps(val).encode()
            with self.assertRaises(ValueError):
                report.summarize(zipped(files))

    def test_json_duplicate_keys_at_multiple_levels(self):
        for key, old, new in (
                ("arm4-timing.json", b'"cpus": 4', b'"cpus": 3, "cpus": 4'),
                ("arm4-timing.json", b'"cloud_final": null', b'"cloud_final": 7, "cloud_final": null'),
                ("arm4/inventory.json", b'"size": ', b'"size": 1, "size": '),
                ("arm4-timing.json", b'"child_block_input_ops": null', b'"child_block_input_ops": NaN')):
            with self.subTest(key=key, old=old):
                files = contents()
                self.assertIn(old, files[key])
                files[key] = files[key].replace(old, new)
                with self.assertRaises(ValueError):
                    report.summarize(zipped(files))

    def test_exact_host_marker_schema_and_counter_types(self):
        files = contents()
        key = "arm4-timing.json"
        base = files[key]
        for section, field, bad in (
                (None, "launcher_rc", True),
                ("measurement", "surprise", None),
                ("measurement", "child_cpu_ms", False),
                ("measurement", "child_block_input_ops", 2 ** 53 + 1),
                ("measurement", "child_block_output_ops", -1),
                ("milestones_host_s", "surprise", None)):
            with self.subTest(section=section, field=field):
                val = json.loads(base)
                entry = (val if section is None else val["measurement"] if section == "measurement"
                         else val["measurement"]["milestones_host_s"])
                entry[field] = bad
                files[key] = json.dumps(val).encode()
                with self.assertRaises(ValueError):
                    report.summarize(zipped(files))
        for section, field in (("measurement", "child_cpu_ms"), ("milestones_host_s", "cloud_final")):
            val = json.loads(base)
            entry = val["measurement"] if section == "measurement" else val["measurement"][section]
            del entry[field]
            files[key] = json.dumps(val).encode()
            with self.assertRaises(ValueError):
                report.summarize(zipped(files))

    def test_host_elapsed_limit_is_not_an_extended_marker_deadline(self):
        files = contents()
        key = "arm4-timing.json"
        val = json.loads(files[key])
        measurement = val["measurement"]
        marks = measurement["milestones_host_s"]
        # Reaping can extend reported elapsed time, never the marker deadline.
        measurement["host_elapsed_s"] = 330
        marks["cloud_init_local"] = 300
        files[key] = json.dumps(val).encode()
        self.assertEqual(report.summarize(zipped(files))["legs"][0]["host_marker_s"]["cloud_init_local"], 300)
        for elapsed, marker in ((330, 301), (320, 317), (298, 299), (331, 300)):
            with self.subTest(elapsed=elapsed, marker=marker):
                measurement["host_elapsed_s"] = elapsed
                marks["fixture_output"] = marker
                files[key] = json.dumps(val).encode()
                with self.assertRaises(ValueError):
                    report.summarize(zipped(files))

    def test_guest_clock_does_not_go_backwards_after_switch_root(self):
        switch = b"[ 20.000000] " + report.SWITCH_ROOT + b"\n"
        old = b"[ 10.000000] " + report.COLDPLUG + b"\n"
        same = b"[ 20.000000] " + report.COLDPLUG + b"\n"
        self.assertIsNone(report.guest_sightings(switch + old)["guest_kernel_log_s"]["post_switch_coldplug_start"])
        self.assertEqual(report.guest_sightings(switch + old + same)["guest_kernel_log_s"]["post_switch_coldplug_start"],
                         20.0)

    def test_cli_refuses_invalid_evidence_no_raw_path(self):
        with tempfile.TemporaryDirectory() as temp:
            bad = Path(temp) / "private-location"
            bad.write_bytes(b"not a zip")
            out, err = io.StringIO(), io.StringIO()
            with patch.object(sys, "argv", ["report", str(bad)]), contextlib.redirect_stdout(out), \
                    contextlib.redirect_stderr(err):
                self.assertEqual(report.main(), 1)
            self.assertEqual(out.getvalue(), "")
            self.assertNotIn(str(bad), err.getvalue())


if __name__ == "__main__":
    unittest.main()
