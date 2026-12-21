"""Drive the staged AppKit task report with its real, offline Rust sidecar."""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OLD = b"synthetic delivery: missing\n"
NEW = b"refreshed only in the disposable AppKit source fixture\n"
RECEIPT = b"appkit-worktree-transport-ui-stopped-v1\n"
EXPECTED_CASES = {"passed", "stale", "missing", "out-of-scope", "not-applicable", "foreign"}
METHOD = "testReadsAndRefreshesBoundDiff"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def fingerprints(paths):
    require(all(p.is_file() and p.resolve(strict=True) == p for p in paths),
            "The staged bundle must have canonical executables and metadata")
    return {p: hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}


def ignored_output(raw, root, app):
    if isinstance(raw, bytes):
        raw = raw.decode("utf-8", errors="replace")
    raw = (raw or "")[-8000:].replace(str(root), "<fixture>").replace(str(app), "<app>")
    # Captured UI and Xcode text is evidence, never a CI command.
    return "\n".join("  | " + "".join(c for c in line if c.isprintable())
                     .replace("::", ": :").replace("##[", "# #[")
                     for line in raw.splitlines()[-35:])


def require_receipt(root, output, code, app):
    marker = root / "appkit-worktree-transport.ok"
    completed = any("Test Case " in line and METHOD + "]' passed (" in line
                    for line in (output or "").splitlines())
    require(code == 0 and completed and not marker.is_symlink() and marker.is_file()
            and marker.stat().st_size == len(RECEIPT) and marker.read_bytes() == RECEIPT,
            "The exact native XCTest did not complete; no transport pass recorded.\n"
            + ignored_output(output, root, app))


def complete_task_inventory(task_root, manifest):
    require(task_root.is_dir() and task_root.resolve(strict=True) == task_root,
            "The original fixture task directory moved")
    all_cases = {}
    ids = set()
    fixtures = manifest.get("fixtures")
    require(isinstance(fixtures, list) and len(fixtures) == len(EXPECTED_CASES),
            "Expected the complete set of six default ledger fixtures")
    for row in fixtures:
        require(isinstance(row, dict) and set(row) == {"case", "id"}, "Unexpected ledger fixture record")
        case, task = row["case"], row["id"]
        require(isinstance(case, str) and case in EXPECTED_CASES and case not in all_cases,
                "Unexpected or duplicate fixture role")
        require(isinstance(task, str) and task.startswith("run-") and Path(task).name == task
                and task not in ids, "Unexpected or duplicate fixture task identity")
        folder = task_root / task
        worktree = folder / "work"
        journal = folder / "v31.sqlite"
        require(folder.is_dir() and folder.resolve(strict=True) == folder
                and worktree.is_dir() and worktree.resolve(strict=True) == worktree
                and journal.is_file() and journal.resolve(strict=True) == journal,
                "A ledger fixture path moved or escaped its task directory")
        all_cases[case] = (task, worktree)
        ids.add(task)
    require(all_cases.keys() == EXPECTED_CASES and {p.name for p in task_root.iterdir()} == ids,
            "Missing, extra or unaccounted task directories")
    return all_cases


def expected_checkout_delta(before):
    expected = copy.deepcopy(before)
    # Same state oracle as the GTK transport harness. Only XCTest's one source
    # edit is allowed; the original project, Git statuses/refs/index and all
    # logical task/activity journal rows must still equal the prior snapshot.
    checkout, _ledger = expected[-1]["missing"]
    source_files = checkout[-1]
    require(source_files.get(b"missing.txt") == hashlib.sha256(OLD).hexdigest(),
            "Missing fixture did not match its expected initial source bytes")
    source_files[b"missing.txt"] = hashlib.sha256(NEW).hexdigest()
    return expected


def smoke(root, app, seed):
    offline = runpy.run_path(str(ROOT / "desktop" / "beginner-linux" / "worktree_report_smoke.py"))
    env = offline["fixture_environment"](root, {})
    env.pop("GDK_BACKEND", None)
    env["LC_ALL"] = "C"
    caller = dict(os.environ)
    build_env = {key: env[key] for key in ("PATH", "HOME", "TMPDIR", "LC_ALL")}
    if caller.get("DEVELOPER_DIR"):
        build_env["DEVELOPER_DIR"] = caller["DEVELOPER_DIR"]

    binaries = app / "Contents" / "MacOS"
    executables = [binaries / name for name in ("coevon-desktop", "coevon-host", "coevon")]
    require(all(os.access(p, os.X_OK) for p in executables), "Missing runnable staged sidecar")
    bundle = [*executables, app / "Contents" / "Info.plist"]
    package_before = fingerprints(bundle)
    ledger = root / "ledger"
    manifest = json.loads(offline["command"]([str(seed), str(ledger)], timeout=60, env=env))
    project, map_path, task_root, cases = offline["fixture_paths"](ledger, manifest)
    env["ARCHMAP_TASK_ROOT"] = str(task_root)
    all_cases = complete_task_inventory(task_root, manifest)
    require(all(all_cases[case] == entry for case, entry in cases.items()),
            "The UI controls do not refer to the two canonical fixture tasks")
    foreign = ledger / "foreign"
    foreign_map = foreign / "docs/arch-map.json"

    def check_foreign_paths():
        require(foreign.is_dir() and foreign.resolve(strict=True) == foreign
                and foreign_map.is_file() and foreign_map.resolve(strict=True) == foreign_map,
                "The separate fixture checkout moved or has no canonical map")

    runner = root / "runner"
    runner.mkdir(mode=0o700)
    template = HERE / "workflow_ui" / "WorkflowUITests.xcodeproj"
    project_file = runner / template.name
    shutil.copytree(template, project_file)
    shutil.copyfile(HERE / "beginner_worktree_report_ui" / "WorktreeReportTests.swift",
                    runner / "WorkflowTests.swift")
    (runner / "fixture.json").write_text(json.dumps({
        "app": str(app), "root": str(root), "project": str(project), "map": str(map_path),
        "environment": env,
        "cases": {case: {"id": task, "worktree": str(path), "line": offline["CASES"][case][1]}
                  for case, (task, path) in cases.items()},
    }), encoding="utf-8")
    launch = ["/usr/bin/xcrun", "xcodebuild", "-project", str(project_file),
              "-scheme", "WorkflowUITests", "-configuration", "Debug",
              "-destination", "platform=macOS", "-parallel-testing-enabled", "NO",
              "-only-testing:WorkflowUITests/WorktreeReportTests/" + METHOD,
              "-derivedDataPath", str(root / "derived"), "-resultBundlePath",
              str(root / "AppKitWorktreeReport.xcresult"), "test"]

    os.environ.clear()
    os.environ.update(env)
    try:
        check_foreign_paths()
        expected = expected_checkout_delta(offline["checkpoint"](project, map_path, all_cases))
        untouched_foreign = offline["checkpoint"](foreign, foreign_map, {})
        require(not list(task_root.glob("*/changes-*.diff")), "Unexpected pre-existing fixture export")
        try:
            result = subprocess.run(launch, cwd=runner, env=build_env, stdin=subprocess.DEVNULL,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                    timeout=270, encoding="utf-8", errors="replace")
        except subprocess.TimeoutExpired as error:
            raise ValueError("Native worktree XCTest timed out; no transport pass recorded.\n"
                             + ignored_output(error.stdout, root, app)) from error
        require_receipt(root, result.stdout, result.returncode, app)
        # The UI-stopped receipt does not prove the Rust process was reaped or
        # returned zero. Describe only the following post-XCTest observations.
        check_foreign_paths()
        require(complete_task_inventory(task_root, manifest) == all_cases,
                "The fixture task inventory changed")
        require(offline["checkpoint"](project, map_path, all_cases) == expected,
                "Observed a change beyond the one fixture edit in source, Git metadata or logical journal rows")
        require(offline["checkpoint"](foreign, foreign_map, {}) == untouched_foreign,
                "Observed an unexpected change in the separate fixture checkout")
        require(not list(task_root.glob("*/changes-*.diff")), "A read exported a diff unexpectedly")
        require(fingerprints(bundle) == package_before, "The staged application or a sidecar changed")
    finally:
        os.environ.clear()
        os.environ.update(caller)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--preview", type=Path, required=True)
    p.add_argument("--seed", type=Path, required=True)
    args = p.parse_args()
    try:
        require(sys.platform == "darwin" and os.geteuid() != 0, "Requires a non-root Mac GUI and Xcode")
        app = args.preview.resolve(strict=True) / "Coevon.app"
        seed = args.seed.resolve(strict=True)
        require(app.is_dir() and app.resolve(strict=True) == app, "Expected the original staged AppKit bundle")
        require(seed.is_file() and seed.name == "ledger_seed" and seed.is_relative_to(ROOT)
                and os.access(seed, os.X_OK), "Expected the checkout's built offline ledger seed")
        with tempfile.TemporaryDirectory(prefix="coevon-appkit-worktree-report-") as tmp:
            smoke(Path(tmp).resolve(strict=True), app, seed)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        p.exit(1, f"AppKit worktree report smoke failed: {error}\n")
    print("AppKit real Host: two bound worktrees and a same-round diff refresh observed. "
          "After XCTest stopped the GUI, both fixture checkouts and all six worktrees/task journals "
          "matched their snapshots except the one test-controlled source edit. "
          "Host exit and provider confinement were not independently verified.")


if __name__ == "__main__":
    main()
