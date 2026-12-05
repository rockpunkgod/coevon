"""Record original graph CLI scenarios twice and replay the release binary."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("scratch", type=Path, help="New empty disposable project")
    parser.add_argument("--baseline", type=Path, required=True)
    parser.add_argument("--build", type=Path, required=True)
    args = parser.parse_args()
    workspace = args.scratch.resolve()
    workspace.mkdir(parents=True, exist_ok=True)
    if any(workspace.iterdir()):
        parser.error("scratch must be empty")
    baseline = args.baseline.resolve()
    (workspace / "docs").mkdir()
    shutil.copy2(baseline / "docs/arch-map.json", workspace / "docs/arch-map.json")
    extra = {
        "criteria-one": ["criteria", "A1"],
        "criteria-multiple": ["criteria", "A1", "B2"],
        "criteria-unknown": ["criteria", "absent"],
        "impact-up": ["impact", "B2", "--up"],
        "impact-down": ["impact", "A1"],
        "impact-both": ["impact", "B2", "--both"],
    }
    inputs = workspace / "inputs.jsonl"
    inputs.write_text("".join(json.dumps({"name": name, "args": ["--map", "docs/arch-map.json", *argv],
                                          "env": {"PYTHONUTF8": "1", "PYTHONDONTWRITEBYTECODE": "1"}}) + "\n"
                              for name, argv in extra.items()), encoding="utf8")
    command = ["rust-anything", "app", "record", ".", "--no-traps", "--inputs", str(inputs),
               "--fresh", "docs", "--json", "--", sys.executable, "-X", "utf8", str(baseline / "scripts/archmap.py")]
    with (workspace / "record.json").open("wb") as result:
        subprocess.run(command, check=True, cwd=workspace, stdout=result)
    with (workspace / "replay.json").open("wb") as result:
        subprocess.run(["rust-anything", "app", "replay", ".", "--build", str(args.build.resolve(strict=True)),
                        "--json"], cwd=workspace, stdout=result, check=True)


if __name__ == "__main__":
    main()
