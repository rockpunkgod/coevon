use super::super::{judge, plan};
use super::*;
use serde_json::json;
use std::path::Path;

fn parse(file: &str, symbol: &str, src: &str) -> Option<Signature> {
    let t = Target {
        file: file.into(),
        symbol: symbol.into(),
        line: 1,
    };
    plan::signature(&t, src, false).unwrap()
}

#[test]
fn integer_domains_are_exact_and_nullable_only_when_explicit() {
    for (file, func, min, max, nullable) in [
        (
            "m.c",
            "int f(signed char x){return x;}",
            -128i128,
            127i128,
            false,
        ),
        (
            "m.cpp",
            "int f(std::uint16_t x){return x;}",
            0,
            65535,
            false,
        ),
        (
            "m.hpp",
            "namespace sensor { int f(long long x){return x;} }",
            i64::MIN as i128,
            i64::MAX as i128,
            false,
        ),
        (
            "m.h",
            "int f(const int *x){return *x;}",
            i32::MIN as i128,
            i32::MAX as i128,
            true,
        ),
        (
            "m.rs",
            "pub fn f(n: u64)->u64{n}",
            0,
            u64::MAX as i128,
            false,
        ),
        (
            "m.rs",
            "fn f(n: Option<i16>)->Option<i16>{n}",
            -32768,
            32767,
            true,
        ),
    ] {
        let sig = parse(file, "f", func).unwrap();
        let def = sig.native.as_ref().unwrap();
        let cases = plan::generate(5, &sig);
        assert!(cases
            .iter()
            .all(|c| c.target == 5 && def.accepts(&c.args, &json!({"value":0}))));
        for m in [0, 1, min, max] {
            assert!(cases.iter().any(|c| c.args == [number(m)]), "{file} {m}");
        }
        assert_eq!(cases.iter().any(|c| c.args[0].is_null()), nullable);
        assert_eq!(cases.iter().any(|c| c.args[0] == -1), min < 0);
        for x in [
            json!(true),
            json!(-0.5),
            json!("0); run();"),
            json!({}),
            json!([1]),
        ] {
            assert!(!def.accepts(&[x], &json!({"value":0})));
        }
    }
}

#[test]
fn explicit_native_cases_cannot_overflow_at_the_call_site() {
    let sig = parse("m.rs", "lift", "pub fn lift(x:u8)->i8 { x as i8 }").unwrap();
    let def = sig.native.unwrap();
    assert!(!def.accepts(&[json!(256)], &json!({"value":0})));
    assert!(!def.accepts(&[json!(-1)], &json!({"value":0})));
    assert!(!def.accepts(&[json!(1)], &json!({"value":128})));
    assert!(def.accepts(&[json!(255)], &json!({"value":-1})));
}

#[test]
fn dangerous_combinations_include_both_operand_orders_and_exact_minimum() {
    for (file, code) in [
        (
            "scale.c",
            "static long long scale(long long n, long long d) { return n/d; }",
        ),
        ("scale.rs", "fn scale(n:i64, d:i64) -> i64 { n/d }"),
        (
            "scale.cc",
            "int64_t scale(int64_t n, int64_t d){return n/d;}",
        ),
    ] {
        let sig = parse(file, "scale", code).unwrap();
        let c = plan::generate(0, &sig);
        for pair in [
            [i64::MIN, -1],
            [-1, i64::MIN],
            [i64::MAX, 2],
            [2, i64::MAX],
            [0, 1],
            [1, 0],
            [-1, -1],
        ] {
            assert_eq!(
                c.iter().filter(|v| v.args == pair.map(Value::from)).count(),
                1
            );
        }
        assert!(c.len() <= 32);
    }
}

#[test]
fn unsupported_receivers_types_or_overloads_are_never_invoked() {
    for (file, src) in [
        ("m.c", "int f(int **a) { return **a; }"),
        ("m.cpp", "int f(int *p, int i) {return p[i];}"),
        ("m.c", "int f(int *p) {return *(p+1);}"),
        ("m.h", "int f(int *p) {return helper(p);}"),
        ("m.c", "int f(char *secret) { return 1; }"),
        ("m.c", "int f(int n, ...) {return n;}"),
        ("m.c", "int f(struct sensor *n){return n->offset;}"),
        ("m.cpp", "struct Sensor { int f(int x){return x;} };"),
        ("m.cpp", "int f(short x){return x;} int f(int x){return x;}"),
        ("m.rs", "fn f<T>(x:T)->T {x}"),
        ("m.rs", "unsafe fn f(x:i32)->i32{x}"),
        ("m.rs", "impl Sensor{fn f(x:i32)->i32{x}}"),
        ("m.rs", "fn f(password:u8)->u8{password}"),
    ] {
        assert!(parse(file, "f", src).is_none(), "{src}");
    }
}

#[test]
fn handles_guarded_deref_and_explicit_rust_errors() {
    for (file, src) in [
        ("m.c", "int f(int *p){return p ? *p : 0;}"),
        (
            "m.cpp",
            "int f(const int *p){ if (!p) return 0; return *p;}",
        ),
    ] {
        assert!(parse(file, "f", src).is_some(), "{src}");
    }
    let sig = parse(
        "m.rs",
        "f",
        "fn f(n:i32)->Result<Option<i32>, &'static str>{ Ok(Some(n)) }",
    )
    .unwrap();
    let def = sig.native.as_ref().unwrap();
    assert!(def.fallible && def.result.nullable);
    let err = json!({"kind":"Err"});
    let c = &plan::generate(0, &sig)[0];
    assert!(def.accepts(&c.args, &err));
    assert!(!def.accepts(&c.args, &json!({"kind":"undefined"})));
    let guarded = judge(c, &sig, &err, &err, Some("before"));
    assert_eq!(guarded["status"], "passed");
    assert!(guarded["issue"].is_null());
    let plain = parse("m.rs", "f", "fn f(n:i32)->i32{n}").unwrap();
    assert!(!plain.native.unwrap().accepts(&c.args, &err));
}

#[test]
fn arithmetic_failures_are_not_approved_by_the_same_fault_on_the_parent() {
    let sig = parse("m.c", "q", "int q(int a,int b) { return a/b; }").unwrap();
    let cases = plan::generate(0, &sig);
    let div = cases
        .iter()
        .find(|c| c.args == [json!(1), json!(0)])
        .unwrap();
    for (error, issue) in [
        ("DivisionByZero", "divzero"),
        ("IntegerOverflow", "overflow"),
        ("InvalidShift", "shift"),
        ("Panic", "panic"),
        ("NullDereference", "nullaccess"),
    ] {
        let actual = json!({"exception":error});
        let row = judge(div, &sig, &actual, &actual, Some("base"));
        assert_eq!(row["basis"], "checked");
        assert_eq!(row["expected"]["kind"], "guarded");
        assert_eq!(row["issue"], issue);
        assert_eq!(row["status"], "failed");
    }
    let before = json!({"value":-1});
    let row = judge(div, &sig, &json!({"value":1}), &before, Some("base"));
    assert_eq!(row["issue"], "sign");
    assert_eq!(row["status"], "failed");
    let row = judge(
        div,
        &sig,
        &json!({"value":-1,"warning":"conversion"}),
        &before,
        Some("base"),
    );
    assert_eq!(row["status"], "review");
    assert_eq!(row["issue"], "conversion");
    let row = judge(div, &sig, &json!({"value":1}), &Value::Null, None);
    assert_eq!(row["status"], "review");
    assert!(row["expected"].is_null());
}

#[test]
fn iio_profile_uses_fixed_point_sign_and_checks_invalid_signs_independently() {
    let src = r#"int rescale_process_offset(struct rescale *rescale, int scale_type,
        int scale, int scale2, int schan_off, int *val, int *val2){
        *val=0;return IIO_VAL_INT;
    }"#;
    let sig = parse("iio-rescale.c", "rescale_process_offset", src).unwrap();
    assert_eq!(
        sig.names,
        ["offset", "scale_type", "scale", "scale2", "schan_off"]
    );
    let cases = plan::generate(0, &sig);
    for (tag, frac) in [(2, 500_000), (3, 500_000_000)] {
        for (whole, fraction, expected) in [
            (-1, frac, json!({"value":-3})),
            (0, -frac, json!({"value":-11})),
            (1, -frac, json!({"exception":"EINVAL"})),
        ] {
            let c = cases
                .iter()
                .find(|c| c.args == [6, tag, whole, fraction, 1].map(Value::from))
                .unwrap();
            let exp = c.expected.as_ref().unwrap();
            assert_eq!(exp.expected, expected);
            let row = judge(c, &sig, &expected, &Value::Null, None);
            assert_eq!(row["status"], "passed");
            if whole == -1 {
                let row = judge(c, &sig, &json!({"value":-11}), &Value::Null, None);
                assert_eq!(row["status"], "failed");
                assert_eq!(row["input"]["scale2"], frac);
                assert_eq!(row["basis"], "iio");
            }
        }
    }
    assert!(cases
        .iter()
        .filter(|c| c.category == "divzero")
        .all(|c| c.expected.is_none()));
}

#[test]
fn scale_sign_uses_both_fields_and_excludes_zero() {
    let sign = super::super::opposite_sign;
    let scale = iio::scale_outcome;
    assert!(sign(&scale(2, 0, -500_000), &scale(2, 0, 500_000)));
    assert!(sign(&scale(3, -1, 500_000_000), &scale(3, 1, 500_000_000)));
    assert!(sign(&scale(10, 1, -3), &scale(10, 1, 3)));
    assert!(!sign(&scale(10, -1, -3), &scale(10, 1, 3)));
    assert!(!sign(&scale(2, 0, 0), &scale(2, -1, 0)));
}

#[test]
fn scale_oracle_encodes_integer_and_zero_whole_negative_scales() {
    for (values, a, b) in [
        ([1, 1, 2, -1, 500000], -1, 500000),
        ([1, 2, 2, -1, 0], 0, -500000),
        ([-1, 1, 3, 0, -500000000], 0, 500000000),
    ] {
        let exp = iio::oracle(Profile::IioScale, &values.map(Value::from)).unwrap();
        assert_eq!(exp.expected["value"]["val"], a);
        assert_eq!(exp.expected["value"]["val2"], b);
    }
    assert!(iio::oracle(Profile::IioScale, &[1, 0, 2, 1, 0].map(Value::from)).is_none());
}

#[test]
fn missing_compilers_are_not_marked_as_executed_and_leave_no_files() {
    let temp = tempfile::tempdir().unwrap();
    let workspace = temp.path();
    let mut targets = vec![];
    let mut signatures = vec![];
    let mut cases = vec![];
    for (file, src) in [
        ("m.c", "int f(int n){return -n;}"),
        ("m.rs", "fn f(n:i32)->i32{-n}"),
    ] {
        let sig = parse(file, "f", src).unwrap();
        cases.extend(plan::generate(targets.len(), &sig));
        signatures.push(Some(sig));
        targets.push(Target {
            file: file.into(),
            line: 1,
            symbol: "f".into(),
        });
    }
    let tools = Compilers::new(
        workspace,
        Some(Path::new("relative-clang.exe")),
        Some(Path::new("rustc.exe")),
    );
    let mut results = vec![Value::Null; cases.len()];
    execute(
        workspace,
        &targets,
        &signatures,
        &cases,
        &tools,
        &mut results,
    )
    .unwrap();
    for (row, case) in results.iter().zip(cases) {
        assert_eq!(
            row["error"],
            if case.target == 0 { "clang" } else { "rustc" }
        );
    }
    assert_eq!(workspace.read_dir().unwrap().count(), 0);
}
