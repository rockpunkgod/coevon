"""Rebuild the single-unit Rust Anything differential gate from the real baseline."""
import argparse
import json
from pathlib import Path
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("scratch", type=Path, help="A new empty directory for generated artifacts")
    parser.add_argument("--baseline", type=Path, required=True, help="Detached 5f7d383 source tree")
    args = parser.parse_args()
    fixture = args.scratch.resolve()
    fixture.mkdir(parents=True, exist_ok=True)
    if any(fixture.iterdir()):
        parser.error("scratch must be empty")
    baseline = (args.baseline / "scripts").resolve(strict=True)
    source = Path(__file__).resolve().parents[2] / "crates/archmap-core/src/anchor_text.rs"
    (fixture / "anchor.py").write_text(
        f"import sys\nsys.path.insert(0, {str(baseline)!r})\nimport archmap\n\n"
        "def split_anchor(anchor: str) -> list[str]:\n    return list(archmap.split_anchor(anchor))\n",
        encoding="utf8",
    )
    (fixture / "pyproject.toml").write_text("[project]\nname='anchor'\nversion='0.1.0'\n")
    extra = ["win/Views/Graph.cs:Draw", "\x1c脚本.py  :  方法:子类\x1f", "a::b", "", ":",
             "D:\\路径\\程序.cs:Open", "\u00a0\u3000file.py\t", "x:\n:y"]
    (fixture / "inputs.jsonl").write_text(
        "".join(json.dumps({"fn": "split_anchor", "args": [item]}) + "\n" for item in extra),
        encoding="utf8",
    )

    def run(*command):
        subprocess.run(command, cwd=fixture, check=True)

    ra = "rust-anything"
    crate = "rust/archmap-anchor"
    run(ra, "bridge", ".", "anchor.py", "--name", "archmap-anchor", "--end-state", "scaffold")
    run(ra, "record", crate, "--inputs", "inputs.jsonl")
    production = source.read_text(encoding="utf8")
    port = fixture / crate / "src/port.rs"
    # Gate inspects the actual source of the production implementation, compiled
    # together with this conversion from string slices to the generated PyO3 ABI.
    port.write_text("mod production {\n" + production + "\n}\n" +
                    "pub fn split_anchor(value: String) -> Result<Vec<String>, String> {\n"
                    "    let (file, symbol) = production::split_anchor(&value);\n"
                    "    Ok(vec![file.to_owned(), symbol.to_owned()])\n}\n", encoding="utf8")
    run("cargo", "fmt", "--manifest-path", crate + "/Cargo.toml")
    run(ra, "build", crate)
    for action in ("diff", "gate"):
        with (fixture / (action + ".json")).open("wb") as out:
            subprocess.run([ra, action, crate, "--json"], cwd=fixture, stdout=out, check=True)


if __name__ == "__main__":
    main()
