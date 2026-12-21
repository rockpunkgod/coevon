"""Exercise filter/inspection/grant boundaries in the packaged AppKit window."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
CASE = "testFilteringDoesNotRetargetInspectionOrChangeGrants"
XCTEST = f"Test Case '-[WorkflowUITests.FeatureFilterTests {CASE}]' "
DONE = re.compile(re.escape(XCTEST) + r"passed \([0-9]+(?:\.[0-9]+)? seconds?\)\.")


def completed(output, code):
    # A green build, another method, or a skipped/retried test is not a receipt.
    records = [line for line in output.splitlines() if line.startswith(XCTEST)]
    return (code == 0 and len(records) == 2 and records[0] == XCTEST + "started."
            and DONE.fullmatch(records[1]) is not None)


def run(preview, root):
    support = runpy.run_path(str(HERE / "beginner_first_map_smoke.py"))
    env = support["environment"](root)
    app = preview.resolve(strict=True) / "Coevon.app"
    require = support["require"]
    require(app.is_dir() and app.resolve(strict=True) == app, "Not the staged application")
    bundle = [app / "Contents/Info.plist",
              *(app / "Contents/MacOS" / name for name in ("coevon-desktop", "coevon-host", "coevon"))]
    require(all(os.access(path, os.X_OK) for path in bundle[1:]), "Staged binaries are not executable")
    original_bundle = support["bundle_hashes"](bundle)
    fixture = subprocess.run([sys.executable, "-I", "-B", str(HERE.parents[1] / "tests/feature_map_smoke.py"),
                              "--prepare", str(root / "input")], env=env, check=True, capture_output=True,
                             text=True, timeout=45)
    spec = json.loads(fixture.stdout)
    repo, map_file = Path(spec["repo"]), Path(spec["map"])
    require(repo.resolve(strict=True) == repo and map_file.resolve(strict=True) == map_file
            and repo.parent == map_file.parent == root / "input", "Unexpected fixture paths")
    git_dir = repo / ".git"
    ledger = Path(env["ARCHMAP_TASK_ROOT"])

    def checkpoint():
        return (support["snapshot"](repo, env), support["files"](git_dir), map_file.read_bytes(),
                support["files"](ledger), support["bundle_hashes"](bundle))

    before = checkpoint()
    require(before[-1] == original_bundle and not before[-2], "Fixture must start with no tasks")
    runner = root / "runner"
    runner.mkdir(mode=0o700)
    project = runner / "WorkflowUITests.xcodeproj"
    shutil.copytree(HERE / "workflow_ui" / project.name, project)
    shutil.copyfile(HERE / "beginner_feature_filter_ui/FeatureFilterTests.swift", runner / "WorkflowTests.swift")
    (runner / "fixture.json").write_text(json.dumps(
        {"app": str(app), "project": str(repo), "map": str(map_file), "environment": env}), encoding="utf-8")
    build_env = {k: env[k] for k in ("PATH", "HOME", "TMPDIR", "LC_ALL")}
    if os.environ.get("DEVELOPER_DIR"):
        build_env["DEVELOPER_DIR"] = os.environ["DEVELOPER_DIR"]
    cmd = ["/usr/bin/xcrun", "xcodebuild", "-project", str(project), "-scheme", "WorkflowUITests",
           "-configuration", "Debug", "-destination", "platform=macOS", "-parallel-testing-enabled", "NO",
           "-only-testing:WorkflowUITests/FeatureFilterTests/" + CASE,
           "-derivedDataPath", str(root / "derived"), "-resultBundlePath", str(root / "Filter.xcresult"), "test"]
    result = subprocess.run(cmd, cwd=runner, env=build_env, stdin=subprocess.DEVNULL,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=300,
                            encoding="utf-8", errors="replace")
    if not completed(result.stdout, result.returncode):
        raw = result.stdout[-24000:]
        for path, label in ((root, "<fixture>"), (app, "<app>")):
            for spelling in (str(path), str(path).removeprefix("/private")):
                raw = raw.replace(spelling, label)
        lines = raw.splitlines()
        # XCTest can emit a long hierarchy or build footer *after* the assertion.
        # Keep the actual error in addition to the tail, without printing raw logs.
        errors = [s for s in lines[:-24] if re.search(
            r"\berror:|caught error|multiple matching elements|did not observe:", s, re.I)]
        tail = "\n".join("  | " + "".join(ch for ch in s[:800] if ch.isprintable())
                         .replace("::", ": :").replace("##[", "# #[")
                         for s in errors[-3:] + lines[-24:])
        raise ValueError(f"Missing exact AppKit filter XCTest pass (exit {result.returncode}).\n{tail}")
    require(checkpoint() == before, "Filtering changed the fixture source, map, Git, tasks or bundle")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path, required=True)
    args = parser.parse_args()
    try:
        if sys.platform != "darwin" or os.geteuid() == 0:
            raise ValueError("A non-root macOS GUI and Xcode are required; no AppKit pass was recorded")
        with tempfile.TemporaryDirectory(prefix="coevon-appkit-feature-filter-") as tmp:
            run(args.preview, Path(tmp).resolve(strict=True))
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        parser.exit(1, f"AppKit filter smoke failed: {error}\n")
    print("AppKit filter: observed the explicit grant and original goal survive filtering; hiding a card "
          "cleared inspection, including an evidence-only card, without mutating source, map, Git or tasks.")


if __name__ == "__main__":
    main()
