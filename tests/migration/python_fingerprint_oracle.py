"""Compare version-independent Python fingerprint invariants on original and native adapters."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--baseline", type=Path, required=True)
    p.add_argument("--native", type=Path, required=True)
    opts = p.parse_args()
    sys.path.insert(0, str((opts.baseline / "scripts").resolve()))
    from facts.normalize import definitions
    base = "@deco\nasync def action(value: int=1) -> int:\n    result = value + 1\n    return result\n"
    cases = {
        "base": base,
        "layout": base.replace("value: int=1", "value : int = 1").replace("result = value + 1", "# ordinary comment\n\n    result=(value+0x1)"),
        "directive": base.replace(" + 1", " + 1  # noqa: E123"),
        "moved_directive": base.replace("return result", "return result  # noqa: E123"),
        "decorator": base.replace("@deco", "@other"),
        "rename": base.replace("action(", "other("),
        "signature": base.replace("int=1", "int=2"),
        "body": base.replace("value + 1", "value - 1"),
        "indent_a": "def run(x):\n    if x:\n        x=0\n    return x\n",
        "indent_b": "def run(x):\n    if x:\n        x=0\n        return x\n",
        "quoted_a": "def run():\n    return 'a'\n",
        "quoted_b": 'def run():\n    return "a"\n',
        "nested": "class 工厂:\n    @staticmethod\n    def create():\n        def helper():\n            return 1\n        return helper()\n",
        "duplicates": "def a(x):\n    return x\n\ndef b(x):\n    return x\n",
        "no_defs": "a=0\n",
        "invalid": "def run(:\n",
        "latin1": b"# coding: latin-1\ndef f():\n    return 'caf\xe9'\n",
        "bom": b"\xef\xbb\xbf"+base.encode(),
    }
    original = {}
    with tempfile.TemporaryDirectory() as tmp:
        paths = []
        for key, src in cases.items():
            data = src if isinstance(src, bytes) else src.encode()
            target = Path(tmp) / (key+".py")
            target.write_bytes(data)
            paths.append(str(target))
            try:
                rows, ok = definitions(target.name, data)
            except (SyntaxError, UnicodeError):
                rows, ok = [], False
            original[key] = dict(complete=ok, definitions=rows)
        native = dict(zip(cases, (json.loads(line) for line in subprocess.check_output(
            [opts.native.resolve(), *paths], encoding="utf8").splitlines()), strict=True))
    def projection(d):
        return [(r["qualified_name"], r["kind"], r["range"], r["evidence"]) for r in d["definitions"]]
    for key in cases:
        assert native[key]["complete"] == original[key]["complete"], key
        assert projection(native[key]) == projection(original[key]), key
    pairs = [(key,"base") for key in ["layout","directive","decorator","rename","signature","body","bom"]]
    pairs += [("directive","moved_directive"),("indent_a","indent_b"),("quoted_a","quoted_b")]
    keys = ("signature_hash","shape_hash","body_hash")
    for left,right in pairs:
        for field in keys:
            def same(dataset):
                return dataset[left]["definitions"][0][field] == dataset[right]["definitions"][0][field]
            assert same(original) == same(native), (left,right,field)
    for dataset in (original, native):
        a,b = dataset["duplicates"]["definitions"]
        assert a["shape_hash"] == b["shape_hash"] and a["body_hash"] == b["body_hash"]
        assert a["signature_hash"] != b["signature_hash"]
    assert native["base"]["definitions"][0]["hash_version"] != original["base"]["definitions"][0]["hash_version"]
    print(json.dumps({"files":len(cases),"pairwise_assertions":len(pairs)*len(keys),
                      "duplicate_move_candidates":2,"original_hash_version":"token-v1",
                      "native_hash_version":native["base"]["definitions"][0]["hash_version"]}))


if __name__ == "__main__":
    main()
