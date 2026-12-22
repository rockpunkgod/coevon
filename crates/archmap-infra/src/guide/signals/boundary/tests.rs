use super::*;
use std::fs;

fn target(file: &str, name: &str, line: usize) -> Target {
    Target {
        file: file.into(),
        symbol: name.into(),
        line,
    }
}

#[test]
fn matrix_covers_each_parameter_and_keeps_integer_extremes_exact() {
    let t = target("money.py", "sum_price", 2);
    let src =
        "import math\nasync def sum_price(cents: int, qty: int=1) -> int:\n    return cents*qty\n";
    let sig = plan::signature(&t, src, false).unwrap().unwrap();
    assert_eq!(sig.names, ["cents", "qty"]);
    assert_eq!(sig.returns, Some("integer"));
    let cases = plan::generate(3, &sig);
    assert_eq!(cases.len(), 14);
    for i in 0..2 {
        let col = &cases[7 * i..7 * (i + 1)];
        assert_eq!(
            col.iter().map(|c| c.args[i].clone()).collect::<Vec<_>>(),
            vec![
                json!(-1),
                json!(0),
                json!(null),
                json!(i32::MIN),
                json!(i32::MAX),
                json!(i64::MIN),
                json!(i64::MAX)
            ]
        );
        assert!(col.iter().all(|c| c.target == 3 && c.args[1 - i] == 1));
    }
    let js = target("lib.ts", "sum", 1);
    let sig = plan::signature(
        &js,
        "export const sum = (amount: number): number => -amount;",
        false,
    )
    .unwrap()
    .unwrap();
    let values = plan::generate(1, &sig);
    assert_eq!(values[6].args[0], 9_007_199_254_740_991i64);
    assert_eq!(sig.returns, Some("number"));
}

#[test]
fn only_callable_module_bindings_are_eligible_and_old_lines_can_move() {
    for (file, code, line) in [
        ("m.js", "class Cart { save(n){return n} }", 1),
        ("m.ts", "const save=({a})=>a;", 1),
        ("m.py", "def save(*args): return args\n", 1),
        ("m.py", "def save(n): yield n\n", 1),
        ("m.py", "def save(password): return password\n", 1),
        ("m.py", "def f():\n    def save(x): pass\n", 2),
        ("m.py", "def save(x): pass\ndef save(n): pass\n", 1),
    ] {
        assert!(
            plan::signature(&target(file, "save", line), code, false)
                .unwrap()
                .is_none(),
            "{code}"
        );
    }
    let t = target("m.py", "save", 2);
    let code = "@route('/save')\nasync def save(amount): return amount\n";
    assert!(plan::signature(&t, code, false).is_err());
    assert_eq!(plan::signature(&t, code, true).unwrap().unwrap().line, 1);
    let code =
        "def save(n):\n    def generator(): yield n\n    return n\n\ndef unrelated(n): return n\n";
    let sig = plan::signature(&t, code, true).unwrap().unwrap();
    assert_eq!(
        &code[sig.source],
        "def save(n):\n    def generator(): yield n\n    return n"
    );
}

#[test]
fn failed_review_blocked_and_undefined_are_distinct() {
    let sig = Signature {
        names: vec!["n".into()],
        defaults: vec![json!(1)],
        returns: None,
        line: 1,
        source: 0..0,
        javascript: false,
        native: None,
    };
    let mut c = plan::generate(0, &sig).remove(0);
    let actual = json!({"value":1});
    assert_eq!(
        judge(&c, &sig, &actual, &Value::Null, None)["status"],
        "review"
    );
    let out = judge(&c, &sig, &actual, &json!({"value":-1}), Some("previous"));
    assert_eq!(out["status"], "failed");
    assert_eq!(out["expected"]["value"], -1);
    assert_eq!(out["input"]["n"], -1);
    assert_eq!(out["actual"]["value"], 1);
    c.expected = Some(Expectation {
        basis: "test",
        expected: json!({"value":null}),
        evidence: Some("tests/test.py:2".into()),
    });
    for (row, status) in [
        (json!({"value":null}), "passed"),
        (json!({"kind":"undefined"}), "failed"),
        (json!({"exception":"TypeError"}), "failed"),
        (json!({"error":"timeout"}), "blocked"),
    ] {
        assert_eq!(
            judge(&c, &sig, &row, &json!({"value":1}), Some("previous"))["status"],
            status
        );
    }
    assert!(!equivalent(&json!({"value":false}), &json!({"value":0})));
    assert!(equivalent(&json!({"value":3}), &json!({"value":3.0})));
}

fn fixture() -> (tempfile::TempDir, Workspace) {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    git::run(&repo, &["init", "-q"]).unwrap();
    fs::write(repo.join("m.py"), "def save(n): return -n\n").unwrap();
    fs::write(repo.join("test_m.py"),"from m import save\ndef test_save():\n    assert save(-1) == -1\n    assert save(0) == 0\n    assert save(0) == 42\n    # assert save(None) == True\n").unwrap();
    git::run(&repo, &["add", "."]).unwrap();
    git::run(
        &repo,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "-qm",
            "fixture",
        ],
    )
    .unwrap();
    (
        temp,
        Workspace {
            repo: repo.clone(),
            source: repo,
        },
    )
}

#[test]
fn existing_test_oracles_ignore_comments_and_contradictions() {
    let (_d, ws) = fixture();
    let t = target("m.py", "save", 1);
    let sig = plan::signature(&t, "def save(n): return -n\n", false)
        .unwrap()
        .unwrap();
    let mut cases = plan::generate(0, &sig);
    assertions::infer(&ws.repo, Path::new(""), &[t], &mut cases);
    assert_eq!(
        cases[0].expected.as_ref().unwrap().expected,
        json!({"value":-1})
    );
    assert_eq!(
        cases[0].expected.as_ref().unwrap().evidence.as_deref(),
        Some("test_m.py:3")
    );
    assert!(cases[1].expected.is_none());
    assert!(cases[2].expected.is_none());
}

#[test]
fn stale_duplicate_outside_and_failed_generation_leave_original_untouched() {
    let (_d, ws) = fixture();
    let head = isolated::head(&ws).unwrap();
    let t = target("m.py", "save", 1);
    let before = git::run(&ws.repo, &["worktree", "list", "--porcelain"]).unwrap();
    let input = json!({"head":head,"targets":[t]});
    for request in [
        json!({"head":"stale","targets":[t]}),
        json!({"head":head,"targets":[t,t]}),
        json!({"head":head,"targets":[target("../m.py","save",1)]}),
        json!({"head":head,"targets":[target("m.py","save",20)]}),
        json!({"head":head,"entry":"custom.py","targets":[t]}),
    ] {
        assert!(run(&ws, &request.to_string()).is_err());
    }
    let aborted: Result<(), _> = isolated::checkout(&ws, &head, |dir| {
        fs::write(dir.join("generated.py"), "pass").unwrap();
        Err("cancelled".to_owned())
    });
    assert_eq!(aborted.unwrap_err(), "cancelled");
    let panic = std::panic::catch_unwind(|| {
        let _: Result<(), _> = isolated::checkout(&ws, &head, |_dir| panic!("test unwind"));
    });
    assert!(panic.is_err());
    let missing: Result<(), _> = isolated::checkout(&ws, "no-such-commit", |_| Ok(()));
    assert!(missing.is_err());
    assert_eq!(
        before,
        git::run(&ws.repo, &["worktree", "list", "--porcelain"]).unwrap()
    );
    worktree::clean(&ws.repo).unwrap();
    fs::write(ws.repo.join("m.py"), "dirty").unwrap();
    assert!(run(&ws, &input.to_string()).is_err());
    assert_eq!(fs::read_to_string(ws.repo.join("m.py")).unwrap(), "dirty");
}

#[test]
#[ignore = "uses Codex's sandbox, Python, Node.js, Clang and rustc installed on this computer, without a model call"]
fn installed_tools_find_the_same_boundary_faults_in_every_language() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(dir.path()).unwrap();
    let files = [
        ("m.py", "def ratio(a: int, b: int) -> int:\n    return a // b\n"),
        ("m.js", "function ratio(a, b) { if (b === 0) throw new RangeError('zero'); return a / b }\nmodule.exports = { ratio }\n"),
        ("m.c", "static int ratio(int a, int b) { return a / b; }\n"),
        ("wide.c", "static long wide(long a) { return a + 1; }\n"),
        ("sign.c", "static int sign(unsigned a) { return a; }\n"),
        ("m.cpp", "namespace shop { int ratio(int a, int b) { if (b == 7) throw 1; return a / b; } }\n"),
        ("m.rs", "fn ratio(a: i32, b: i32) -> i32 {\n    a / b\n}\n"),
    ];
    for (file, text) in files {
        fs::write(repo.join(file), text).unwrap();
    }
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-qm",
            "x",
        ],
    ] {
        git::run(&repo, args).unwrap();
    }
    let ws = Workspace {
        repo: repo.clone(),
        source: repo.clone(),
    };
    let targets: Vec<_> = files
        .iter()
        .map(|(file, _)| {
            let name = match *file {
                "wide.c" => "wide",
                "sign.c" => "sign",
                _ => "ratio",
            };
            target(file, name, 1)
        })
        .collect();
    let head = isolated::head(&ws).unwrap();
    let report = run(&ws, &json!({"head":head,"targets":targets}).to_string()).unwrap();
    assert_eq!(report["skipped"], json!([]), "{report:#}");
    assert_eq!(report["blocked"], 0, "{report:#}");
    assert_eq!(report["cleaned"], true);
    let seen = |index: usize, what: &str| {
        report["cases"].as_array().unwrap().iter().any(|c| {
            let actual = &c["actual"];
            c["target"] == index
                && (actual["exception"] == what || what == "value" && actual["value"].is_number())
        })
    };
    for (index, faults) in [
        (0, &["ZeroDivisionError", "value"][..]),
        (1, &["RangeError", "value"]),
        (2, &["DivisionByZero", "IntegerOverflow", "value"]),
        (3, &["IntegerOverflow", "value"]),
        (4, &["value"]),
        (5, &["DivisionByZero", "IntegerOverflow", "value"]),
        (6, &["DivisionByZero", "IntegerOverflow", "value"]),
    ] {
        for fault in faults {
            assert!(seen(index, fault), "{} {fault}: {report:#}", files[index].0);
        }
    }
    let changed = |c: &Value| c["target"] == 4 && c["issue"] == "conversion";
    assert!(
        report["cases"].as_array().unwrap().iter().any(changed),
        "{report:#}"
    );
    assert_eq!(git::text(&repo, &["status", "--porcelain"]).unwrap(), "");
    assert_eq!(
        git::text(&repo, &["worktree", "list"])
            .unwrap()
            .lines()
            .count(),
        1
    );
}
