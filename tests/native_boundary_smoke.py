"""Exercise the Windows boundary runner through the shipped CLI, without a model.

Run with clang, rustc, a Windows SDK and the verified MXC environment available.
The optional IIO arguments refer to local Linux source trees. Only the two named
source files are copied, never the real tree's .git directory or build output.
"""

import argparse
import json
from pathlib import Path
import subprocess
import tempfile


def call(repo, *args, request=None, succeeds=True):
    p = subprocess.run(
        args, cwd=repo, input="" if request is None else json.dumps(request),
        capture_output=True, encoding="utf-8", timeout=180,
    )
    if (p.returncode == 0) != succeeds:
        raise RuntimeError(f"Unexpected exit {p.returncode} from {args[0]}: {p.stderr[:500]}")
    return p.stdout


def git(repo, *args):
    return call(repo, "git", "-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid",
                "-c", "commit.gpgSign=false", "-c", "core.autocrlf=false", *args)


def commit(repo, sources):
    for name, text in sources.items():
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    git(repo, "add", ".")
    git(repo, "commit", "-qm", "fixture")


def setup(repo, targets, sources):
    nodes = [dict(id=f"A{i}", title=t, what=t, code=[t]) for i, t in enumerate(targets, 1)]
    doc = dict(schema=2, project="Arithmetic", root=".", repo=str(repo),
               stages=[dict(id="A", name="Sensors", nodes=nodes)])
    git(repo, "init", "-q", "-b", "main")
    commit(repo, {"map.json": json.dumps(doc), **sources})


def analyze(cli, repo, targets):
    args = [cli, "--map", str(repo / "map.json"), "--repo", str(repo)]
    report = json.loads(call(repo, *args, "signals", *(f"--step=A{i+1}" for i in range(len(targets)))))
    picked = [{k: n[k] for k in ("file", "symbol", "line")}
              for n in report["nodes"] if f"{n['file']}:{n['symbol']}" in targets]
    assert len(picked) == len(targets), picked
    request = dict(head=report["head"], targets=picked, compare=True)
    return args + ["signal-boundary", "--confirm", "--expected", report["revision"]], request


def verify(repo, cmd, req, succeeds=True):
    def snapshot():
        return (git(repo, "rev-parse", "HEAD"), git(repo, "status", "--porcelain", "--ignored"),
                git(repo, "worktree", "list", "--porcelain"))

    before = snapshot()
    output = call(repo, *cmd, request=req, succeeds=succeeds)
    assert before == snapshot(), "Leaked checkout, changed HEAD or leftover files"
    if succeeds:
        report = json.loads(output)
        assert report["cleaned"] and report["head"] == req["head"]
        assert report["guardFailed"] == sum(row["basis"] == "checked" and row["status"] == "failed"
                                            for row in report["cases"])
        return report


def cases(req, report, symbol):
    return [row for row in report["cases"] if req["targets"][row["target"]]["symbol"] == symbol]


def mixed(cli):
    with tempfile.TemporaryDirectory(prefix="coevon mixed ") as tmp:
        repo = Path(tmp)
        targets = ["math.c:divide", "math.c:load", "math.c:invert", "math.c:bit",
                   "gain.cpp:times", "gain.cpp:wrap", "sensor.rs:ratio", "sensor.rs:flip", "sensor.rs:high", "sensor.rs:guarded"]
        setup(repo, targets, {
            "math.c": """static int divide(int x,int y) { return x / y; }
int load(const int *p) { return *p; }
int invert(int n) { return -n; }
int bit(int n) { return 1 << n; }
""",
            "math_test.c": "void check(void) { assert(invert(-1) == -1); }",
            "gain.cpp": """#include <cstdint>
namespace sensor {
std::int32_t times(std::int32_t x, int y) {return x*y;}
std::uint32_t wrap(std::uint32_t n) {return n+1;}
}
""",
            "sensor.rs": """fn ratio(n:i64,d:i64)->i64 {n/d}
fn flip(n:Option<i8>)->Option<i8> {n.map(|v|-v)}
fn high(n:u64)->u64 {n+1}
fn guarded(n:i32, d:i32)->Result<i32,&'static str> {n.checked_div(d).ok_or("invalid")}
#[cfg(test)]
mod tests {
    #[test] fn rejects_zero() { assert_eq!(super::guarded(1,0), Err("invalid")); }
    #[test] fn accepts_negative() { assert_eq!(super::guarded(-1,1), Ok(-1)); }
}
""",
        })
        cmd, req = analyze(cli, repo, targets)
        r = verify(repo, cmd, req)
        assert r["blocked"] == 0 and not r["skipped"] and not r["success"], r["skipped"]
        for symbol in ("divide", "ratio"):
            rows = cases(req, r, symbol)
            assert {x["issue"] for x in rows} >= {"divzero", "overflow"}
            assert any(x["actual"] == {"value": 1} for x in rows)
        assert any(x["issue"] == "nullaccess" for x in cases(req, r, "load"))
        assert any(x["issue"] == "sign" and x["basis"] == "test" and
                   x["expected"] == {"value": -1} and x["actual"] == {"value": 1}
                   for x in cases(req, r, "invert"))
        assert any(x["category"] == "product" and x["issue"] == "overflow"
                   for x in cases(req, r, "times"))
        assert any(x["input"]["n"] == -1 and x["issue"] == "shift" and x["status"] == "failed"
                   for x in cases(req, r, "bit"))
        assert any(x["input"]["n"] == 2**32-1 and x["issue"] == "conversion"
                   and x["actual"]["value"] == 0 and x["status"] == "review"
                   for x in cases(req, r, "wrap"))
        assert any(x["category"] == "null" and x["actual"] == {"value": None}
                   for x in cases(req, r, "flip"))
        assert any(x["input"]["n"] == 2**64-1 and x["issue"] == "overflow"
                   for x in cases(req, r, "high"))
        guarded = cases(req, r, "guarded")
        assert guarded and all(x["issue"] is None for x in guarded)
        assert any(x["actual"] == {"kind": "Err"} and x["status"] == "passed" and
                   x["input"]["d"] == 0 for x in guarded)
        assert any(x["actual"] == {"value": -1} and x["status"] == "passed" for x in guarded)
        blocked = verify(repo, cmd, dict(req, clang="relative", rustc="relative"))
        assert blocked["blocked"] == len(blocked["cases"]) > 0
        assert {x["actual"]["error"] for x in blocked["cases"]} == {"clang", "rustc"}
        verify(repo, cmd, dict(req, head="outdated"), succeeds=False)
        verify(repo, cmd[:-1] + ["outdated"], req, succeeds=False)
        verify(repo, [x for x in cmd if x != "--confirm"], req, succeeds=False)
        print("PASS mixed C, C++, Rust, integer limits, faults, missing tools, stale selections and cleanup")


def compare(cli):
    with tempfile.TemporaryDirectory(prefix="coevon-parent-") as tmp:
        repo = Path(tmp)
        targets = ["trim.c:trim", "broken.cpp:broken"]
        setup(repo, targets, {
            "trim.c": "int trim(int n){return n;}",
            "broken.cpp": '#include "fixture_missing_header.h"\nint broken(int n){return n;}',
        })
        commit(repo, {"trim.c": "\nint trim(int n){return -n;}"})
        cmd, req = analyze(cli, repo, targets)
        r = verify(repo, cmd, req)
        assert r["previous"] and r["blocked"] > 0
        assert all(x["actual"]["error"] == "compile" for x in cases(req, r, "broken"))
        assert any(x["basis"] == "previous" and x["issue"] == "sign" and
                   x["input"]["n"] == -1 and x["expected"]["value"] == -1 and x["actual"]["value"] == 1
                   for x in cases(req, r, "trim"))
        print("PASS changed sign and isolated compile failure across two revisions")


def iio(cli, tree, fixed):
    driver = "drivers/iio/afe/iio-rescale.c"
    tests = "drivers/iio/test/iio-test-rescale.c"
    with tempfile.TemporaryDirectory(prefix="coevon-iio-") as tmp:
        repo = Path(tmp)
        targets = [f"{driver}:{name}" for name in
                   ("rescale_process_scale", "rescale_process_offset", "rescale_read_raw")]
        setup(repo, targets, {f: (tree / f).read_text(encoding="utf-8") for f in (driver, tests)})
        cmd, req = analyze(cli, repo, targets)
        r = verify(repo, cmd, req)
        assert r["blocked"] == 0
        assert 0 < r["guardFailed"] <= r["failed"]
        if fixed:
            # INT_MIN at unity gain has an exact mathematical result even
            # though taking its absolute value overflows the C intermediate.
            exact_faults = [row for row in r["cases"] if row["status"] == "failed"
                            and row["basis"] != "checked"]
            assert {row["input"]["scale_type"] for row in exact_faults} == {2, 3}
            assert all(row["issue"] == "overflow" and row["basis"] == "iio" and
                       row["expected"]["value"]["val"] == -(2**31) for row in exact_faults)
        assert [req["targets"][i]["symbol"] for i in r["skipped"]] == ["rescale_read_raw"]
        rows = cases(req, r, "rescale_process_offset")
        for kind, fraction in [(2, 500000), (3, 500000000)]:
            row = next(c for c in rows if c["input"] == dict(
                offset=6, scale_type=kind, scale=-1, scale2=fraction, schan_off=1))
            assert row["expected"] == {"value": -3}
            assert row["actual"] == {"value": -3 if fixed else -11}
            assert row["status"] == ("passed" if fixed else "failed")
            if fixed:
                assert row["basis"] == "test" and row["evidence"].startswith(tests + ":")
        assert {x["issue"] for x in cases(req, r, "rescale_process_scale")} >= {"divzero", "overflow"}
        print("PASS Linux IIO fixed-point MICRO and NANO", "v4" if fixed else "before fix")


def timeout(cli):
    with tempfile.TemporaryDirectory(prefix="coevon-timeout-") as tmp:
        repo = Path(tmp)
        targets = ["timing.rs:slow", "valid.cpp:echo"]
        setup(repo, targets, {
            "timing.rs": """fn slow(n:i32)->i32 {
    if n == -1 { std::thread::sleep(std::time::Duration::from_secs(45)); }
    n
}""",
            "valid.cpp": "int echo(int y){return y;}",
        })
        cmd, req = analyze(cli, repo, targets)
        result = verify(repo, cmd, req)
        slow = cases(req, result, "slow")
        fast = cases(req, result, "echo")
        assert len(slow) == len(fast) == 5
        assert all(x["actual"] == {"error": "timeout"} and x["status"] == "blocked" for x in slow)
        assert all(x["actual"]["value"] == x["input"]["y"] for x in fast)
        print("PASS timed-out Rust unit, independent C++ results and cleanup")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--iio-before", type=Path)
    parser.add_argument("--iio-after", type=Path)
    parser.add_argument("--timeout-test", action="store_true", help="Exercise the 30-second deadline")
    args = parser.parse_args()
    cli = str(args.cli.resolve(strict=True))
    mixed(cli)
    compare(cli)
    if args.timeout_test:
        timeout(cli)
    if args.iio_before:
        iio(cli, args.iio_before, False)
    if args.iio_after:
        iio(cli, args.iio_after, True)


if __name__ == "__main__":
    main()
