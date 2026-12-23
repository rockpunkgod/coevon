#!/usr/bin/env python3
"""Summarize a retained Coevon ARM vCPU pair ZIP without extracting or running it.

    python3 packaging/unix/report_arm_boot_timing.py linux-arm-vcpu-pair-attempt-1.zip

Use an existing trusted CI artifact. The archive inventory checks internal
consistency, not provenance. The output is diagnostic, not a receipt. Null
means not observed. Host timings are when serial markers were seen; guest
timings come from kernel log lines. Do not subtract the two clocks or treat
the last message as a root cause. The command emits no raw serial text.
"""
import argparse
import hashlib
import json
import os
import re
import stat
import sys
import zipfile
import zlib


HOST_MARKERS = (
    "kernel_banner", "systemd_started", "cloud_init_local", "cloud_init",
    "cloud_config", "cloud_final", "device_output", "rpm_output",
    "fixture_output", "power_down",
)
KERNEL_LINE = re.compile(rb"^\s*\[\s*(\d{1,6}\.\d{1,6})\]\s+(.*)")
COLOR = re.compile(rb"\x1b\[[0-9;:]*m")
SWITCH_ROOT = b"systemd[1]: Stopped initrd-switch-root.service - Switch Root."
COLDPLUG = b"systemd[1]: Starting systemd-udev-trigger.service - Coldplug All udev Devices"
TTY_WAIT = b"Timed out waiting for device dev-ttyAMA0.device"
MEASUREMENT_SECONDS = 300
HOST_ELAPSED_LIMIT = 330
HOST_COUNTER_LIMIT = 2 ** 53
HOST_COUNTERS = ("child_cpu_ms", "child_block_input_ops", "child_block_output_ops")
TIMING_FIELDS = {"cpus", "outcome", "launcher_rc", "bootstrap_guest_init_local_s", "measurement"}
MEASUREMENT_FIELDS = {"schema", "phase", "host_elapsed_s", "milestones_host_s", *HOST_COUNTERS}
SMALL = 64 * 1024
LOG = 4 * 1024 * 1024
# Cap the ZIP before parsing the central directory; check entry count and
# selected member sizes before decompressing. The artifact contains two
# legs, each with two capped logs and small metadata.
ARCHIVE = 24 * 1024 * 1024


def guest_sightings(log):
    times = dict.fromkeys(("vda2_first_mount", "switch_root_service_stopped", "post_switch_coldplug_start"))
    tty_wait = False
    for line in log.splitlines():
        line = COLOR.sub(b"", line)
        tty_wait |= TTY_WAIT in line
        m = KERNEL_LINE.match(line)
        if not m:
            continue
        raw_stamp, text = m.groups()
        stamp = float(raw_stamp)
        switched = times["switch_root_service_stopped"]
        if text.startswith(b"BTRFS info (device vda2): first mount of filesystem "):
            key = "vda2_first_mount"
        elif text.startswith(SWITCH_ROOT):
            key = "switch_root_service_stopped"
        elif switched is not None and stamp >= switched and text.startswith(COLDPLUG):
            key = "post_switch_coldplug_start"
        else:
            continue
        if times[key] is None:
            times[key] = stamp
    return {"guest_kernel_log_s": times, "ttyama0_device_wait_timeout_seen": tty_wait}


def need(condition):
    if not condition:
        raise ValueError("unsupported or inconsistent evidence")


def unique_keys(pairs):
    value = dict(pairs)
    need(len(value) == len(pairs))
    return value


def reject_nonfinite(_):
    raise ValueError("non-finite JSON number")


def json_object(raw):
    obj = json.loads(raw, object_pairs_hook=unique_keys, parse_constant=reject_nonfinite)
    need(isinstance(obj, dict))
    return obj


def timing_markers(timing, cores):
    # Mirror the retained v1 timing fields and host bounds from the pair
    # producer, not the isolation verifier's acceptance rules.
    need(timing.keys() == TIMING_FIELDS and type(timing.get("cpus")) is int and timing["cpus"] == cores)
    rc = timing["launcher_rc"]
    need(type(rc) is int and rc in (0, 1))
    need(timing["outcome"] == ("verified" if rc == 0 else "measurement_timeout"))
    bootstrap = timing["bootstrap_guest_init_local_s"]
    need(bootstrap is None or type(bootstrap) is int and 0 <= bootstrap <= 9999)
    measurement = timing["measurement"]
    need(isinstance(measurement, dict) and measurement.keys() == MEASUREMENT_FIELDS)
    need(type(measurement["schema"]) is int and measurement["schema"] == 1 and measurement["phase"] == "measurement")
    elapsed, marks = measurement["host_elapsed_s"], measurement["milestones_host_s"]
    need(type(elapsed) is int and 0 <= elapsed <= HOST_ELAPSED_LIMIT)
    need(isinstance(marks, dict) and marks.keys() == set(HOST_MARKERS))
    need(all(value is None or type(value) is int and 0 <= value <= min(elapsed, MEASUREMENT_SECONDS)
             for value in marks.values()))
    need(all(measurement[key] is None or type(measurement[key]) is int and 0 <= measurement[key] <= HOST_COUNTER_LIMIT
             for key in HOST_COUNTERS))
    return elapsed, marks


def leg(archive, names, cores):
    def read(name, limit):
        need(names.count(name) == 1)
        entry = archive.getinfo(name)
        need(0 <= entry.file_size <= limit and entry.compress_type in (zipfile.ZIP_DEFLATED, zipfile.ZIP_STORED))
        with archive.open(entry) as member:
            data = member.read(limit + 1)
        need(len(data) == entry.file_size)
        return data

    prefix = f"arm{cores}"
    timing = json_object(read(f"{prefix}-timing.json", SMALL))
    elapsed, marks = timing_markers(timing, cores)
    inventory = json_object(read(f"{prefix}/inventory.json", SMALL))
    log = read(f"{prefix}/measurement.log", LOG)
    record = inventory.get("measurement.log")
    need(isinstance(record, dict) and type(record.get("size")) is int and record["size"] == len(log)
         and record.get("sha256") == hashlib.sha256(log).hexdigest())
    observed = {k: marks[k] for k in HOST_MARKERS if marks[k] is not None}
    # Equal-second markers remain tied. Input ordering cannot establish order.
    last_time = max(observed.values(), default=None)
    last = [k for k, value in observed.items() if value == last_time]
    return {"cpus": cores, "host_elapsed_s": elapsed, "host_marker_s": {k: marks[k] for k in HOST_MARKERS},
            "last_observed_host_markers": last, **guest_sightings(log)}


def summarize(stream):
    stream.seek(0, os.SEEK_END)
    need(0 < stream.tell() <= ARCHIVE)
    stream.seek(0)
    with zipfile.ZipFile(stream) as archive:
        names = archive.namelist()
        need(len(names) <= 128)
        legs = [leg(archive, names, cores) for cores in (4, 3)]
    return {"diagnostic_only": True, "acceptance": "not_evaluated", "legs": legs}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pair_zip", metavar="PAIR.zip")
    args = parser.parse_args()
    try:
        # Reject special files without blocking on a FIFO.
        fd = os.open(args.pair_zip, os.O_RDONLY | getattr(os, "O_NONBLOCK", 0))
        with os.fdopen(fd, "rb") as stream:
            need(stat.S_ISREG(os.fstat(fd).st_mode))
            result = summarize(stream)
    except (OSError, ValueError, EOFError, RuntimeError, RecursionError, zipfile.BadZipFile, zlib.error):
        print("Could not read a bounded ARM pair diagnostic; no acceptance evaluated.", file=sys.stderr)
        return 1
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
