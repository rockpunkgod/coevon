//! Small, deliberately narrow test oracle. Only actual assertion statements
//! with literal arguments and results are used. No eval or test discovery hooks.
use super::{native::Language, plan, scan, Case, Expectation, Target};
use regex::Regex;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::LazyLock,
};
use tree_sitter::Parser;

fn literal(raw: &str) -> Option<Value> {
    let raw = raw.trim();
    let v = match raw {
        "None" => Value::Null,
        "True" => json!(true),
        "False" => json!(false),
        _ if raw.starts_with('\'')
            && raw.ends_with('\'')
            && raw.len() >= 2
            && !raw[1..raw.len() - 1].contains(['\'', '\\']) =>
        {
            json!(&raw[1..raw.len() - 1])
        }
        _ => serde_json::from_str(raw).ok()?,
    };
    plan::scalar(&v).then_some(v)
}

fn integer(raw: &str) -> Option<Value> {
    let raw = raw.trim();
    if matches!(raw, "NULL" | "nullptr" | "None") {
        return Some(Value::Null);
    }
    let raw = raw
        .strip_prefix("Some(")
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(raw);
    let (n, signed) = match raw {
        "INT_MIN" | "INT32_MIN" | "i32::MIN" => return Some(json!(i32::MIN)),
        "INT_MAX" | "INT32_MAX" | "i32::MAX" => return Some(json!(i32::MAX)),
        "UINT_MAX" | "UINT32_MAX" | "u32::MAX" => return Some(json!(u32::MAX)),
        "INT64_MIN" | "i64::MIN" => return Some(json!(i64::MIN)),
        "INT64_MAX" | "i64::MAX" => return Some(json!(i64::MAX)),
        "UINT64_MAX" | "u64::MAX" => return Some(json!(u64::MAX)),
        s => s.strip_prefix('-').map(|n| (n, true)).unwrap_or((s, false)),
    };
    let end = n
        .find(|c: char| !c.is_ascii_digit() && c != '_')
        .unwrap_or(n.len());
    if !matches!(
        &n[end..],
        "" | "U"
            | "L"
            | "LL"
            | "UL"
            | "ULL"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "isize"
            | "usize"
    ) {
        return None;
    }
    let digits = n[..end].replace('_', "");
    if !n.starts_with(|c: char| c.is_ascii_digit()) || (digits.starts_with('0') && digits.len() > 1)
    {
        return None;
    }
    if signed {
        format!("-{digits}").parse::<i64>().ok().map(Value::from)
    } else {
        digits.parse::<u64>().ok().map(Value::from)
    }
}

fn native_expected(raw: &str) -> Option<Value> {
    if let Some(err) = raw.strip_prefix("Err(").and_then(|s| s.strip_suffix(')')) {
        // Compare the error variant only. Do not store the error payload.
        literal(err)?;
        return Some(json!({"kind":"Err"}));
    }
    let value = raw
        .strip_prefix("Ok(")
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(raw);
    Some(json!({"value":integer(value)?}))
}

fn native_assertion(stmt: &str) -> Option<(&str, Vec<Value>, Value)> {
    static ASSERT: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        [
        r"^(?:assert|CHECK|REQUIRE|assert!)\s*\(\s*(?:\w+::)*(\w+)\((.*?)\)\s*==\s*(.+?)\s*\)$",
        r"^(?:assert_eq!|EXPECT_EQ|ASSERT_EQ)\s*\(\s*(?:\w+::)*(\w+)\((.*?)\)\s*,\s*(.+?)\s*\)$",
        r"^KUNIT_(?:ASSERT|EXPECT)_EQ\(\s*\w+\s*,\s*(?:\w+::)*(\w+)\((.*?)\)\s*,\s*(.+?)\s*\)$",
        r"^(?:assert_eq!|EXPECT_EQ|ASSERT_EQ)\s*\(\s*(.+?)\s*,\s*(?:\w+::)*(\w+)\((.*?)\)\s*\)$",
    ].iter().map(|s|Regex::new(s).unwrap()).collect()
    });
    let stmt = stmt.trim().trim_end_matches(';').trim();
    for (i, pattern) in ASSERT.iter().enumerate() {
        let Some(c) = pattern.captures(stmt) else {
            continue;
        };
        let (name, args, want) = if i == 3 { (2, 3, 1) } else { (1, 2, 3) };
        let Some(value) = native_expected(&c[want]) else {
            continue;
        };
        let args = c[args]
            .split(',')
            .map(integer)
            .collect::<Option<Vec<_>>>()?;
        return Some((c.get(name)?.as_str(), args, value));
    }
    None
}

fn assertion(stmt: &str) -> Option<(&str, Vec<Value>, Value)> {
    static ASSERT: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        [
        r"^assert\s+(?:await\s+)?([\w$]+)\(([^()]*)\)\s*==\s*(.+)$",
        r"^(?:self\.assertEqual|assert\.(?:strictEqual|equal))\(\s*(?:await\s+)?([\w$]+)\(([^()]*)\)\s*,\s*(.+)\)$",
        r"^expect\(\s*(?:await\s+)?([\w$]+)\(([^()]*)\)\s*\)\.to(?:Be|Equal)\((.+)\)$"
    ].iter().map(|s|Regex::new(s).unwrap()).collect()
    });
    let stmt = stmt.trim().trim_end_matches(';').trim();
    if stmt.len() > 512 {
        return None;
    }
    let cap = ASSERT.iter().find_map(|r| r.captures(stmt))?;
    let args = cap[2].split(',').map(literal).collect::<Option<Vec<_>>>()?;
    Some((cap.get(1)?.as_str(), args, literal(&cap[3])?))
}

fn related(file: &str, src: &str, t: &Target) -> bool {
    if file.ends_with(".py") != t.file.ends_with(".py")
        || Language::of(file) != Language::of(&t.file)
    {
        return false;
    }
    let Some(stem) = Path::new(&t.file).file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let test = file.rsplit('/').next().unwrap_or("");
    if Language::of(file).is_some() {
        let test_stem = test.rsplit_once('.').map(|v| v.0).unwrap_or("");
        return file == t.file
            || test_stem == format!("{stem}_test")
            || test_stem == format!("test_{stem}")
            || test_stem == format!("{stem}.test")
            || test_stem == format!("{stem}-test")
            || src.lines().take(100).map(str::trim).any(|l| {
                l.starts_with("#include")
                    && l.split(['"', '/', '<', '>'])
                        .any(|s| s.split_once('.').is_some_and(|(f, _)| f == stem))
            });
    }
    if test.starts_with(&format!("{stem}.test."))
        || test.starts_with(&format!("{stem}.spec."))
        || test == format!("test_{stem}.py")
        || test == format!("{stem}_test.py")
    {
        return true;
    }
    src.lines().take(100).any(|line| {
        let l = line.trim();
        (l.starts_with("import ") || l.starts_with("from ") || l.contains("require("))
            && l.split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|v| v == stem)
            && l.contains(&t.symbol)
    })
}

pub(super) fn infer(root: &Path, scope: &Path, targets: &[Target], cases: &mut [Case]) {
    let Ok(list) = crate::git::run(root, &["ls-files", "--cached", "-z"]) else {
        return;
    };
    let mut matches: BTreeMap<usize, Expectation> = BTreeMap::new();
    let mut conflicts = BTreeSet::new();
    let mut budget = 4 * 1024 * 1024;
    let mut count = 0;
    let has_native = targets.iter().any(|t| Language::of(&t.file).is_some());
    let mut files = list
        .split(|&b| b == 0)
        .filter_map(|s| std::str::from_utf8(s).ok())
        .filter(|file| !file.is_empty())
        .collect::<Vec<_>>();
    let in_source =
        |file: &str| Language::of(file).is_some() && targets.iter().any(|t| t.file == file);
    if has_native {
        files.sort_by_key(|f| !in_source(f));
    }
    for file in files {
        if count >= 128 || budget == 0 {
            break;
        }
        if !Path::new(file).starts_with(scope)
            || super::super::trace::dependency(file)
            || file.split('/').any(|s| s.starts_with('.'))
            || !(in_source(file)
                || file.split('/').any(|s| {
                    matches!(s, "test" | "tests" | "__tests__")
                        || s.starts_with("test_")
                        || s.ends_with("_test.py")
                        || s.contains("_test.")
                        || s.contains("-test.")
                        || s.contains(".test.")
                        || s.contains(".spec.")
                }))
        {
            continue;
        }
        let ext = file.rsplit('.').next().unwrap_or("");
        let native = Language::of(file).is_some();
        if native && !has_native {
            continue;
        }
        if !native && !matches!(ext, "py" | "js" | "cjs" | "mjs" | "ts" | "mts" | "cts") {
            continue;
        }
        count += 1;
        let Some(text) = super::source(root, file) else {
            continue;
        };
        if text.len() > budget {
            break;
        }
        budget -= text.len();
        let Some(lang) = scan::language(ext) else {
            continue;
        };
        let mut parser = Parser::new();
        if parser.set_language(&lang).is_err() {
            continue;
        }
        let Some(tree) = parser.parse(&text, None) else {
            continue;
        };
        if tree.root_node().has_error() && !native {
            continue;
        }
        let candidates: Vec<_> = targets
            .iter()
            .enumerate()
            .filter(|(_, t)| related(file, &text, t))
            .collect();
        let mut stack = vec![tree.root_node()];
        while let Some(n) = stack.pop() {
            if matches!(
                n.kind(),
                "assert_statement" | "expression_statement" | "macro_invocation"
            ) && !n.has_error()
                && n.byte_range().len() <= 512
            {
                let stmt = &text[n.byte_range()];
                if let Some((symbol, args, expected)) = if native {
                    native_assertion(stmt)
                } else {
                    assertion(stmt)
                } {
                    let mut ids = candidates
                        .iter()
                        .filter(|(_, t)| t.symbol == symbol)
                        .map(|(i, _)| *i);
                    if let (Some(target), None) = (ids.next(), ids.next()) {
                        if let Some(i) = cases
                            .iter()
                            .position(|c| c.target == target && c.args == args)
                        {
                            let expected = if native {
                                expected
                            } else {
                                json!({"value":expected})
                            };
                            if matches.get(&i).is_some_and(|old| old.expected != expected) {
                                conflicts.insert(i);
                            }
                            matches.insert(
                                i,
                                Expectation {
                                    basis: "test",
                                    expected,
                                    evidence: Some(format!(
                                        "{file}:{}",
                                        n.start_position().row + 1
                                    )),
                                },
                            );
                        }
                    }
                }
            }
            stack.extend(n.named_children(&mut n.walk()));
        }
    }
    for (i, e) in matches {
        if !conflicts.contains(&i) {
            cases[i].expected = Some(e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_assertions_require_literal_inputs_and_results() {
        for (s, expected) in [
            ("assert(f(-1) == -2);", json!({"value":-2})),
            (
                "EXPECT_EQ(INT_MAX, sensor::f(-1));",
                json!({"value":i32::MAX}),
            ),
            ("KUNIT_EXPECT_EQ(test, f(-1), -1);", json!({"value":-1})),
            (
                "assert_eq!(super::f(-1_i32), Ok(Some(42)));",
                json!({"value":42}),
            ),
            (
                "assert_eq!(f(-1), Err(\"invalid\"));",
                json!({"kind":"Err"}),
            ),
        ] {
            let (name, inputs, outcome) = native_assertion(s).unwrap();
            assert_eq!(name, "f");
            assert_eq!(inputs, [json!(-1)]);
            assert_eq!(outcome, expected);
        }
        for s in [
            "assert(f(x) == 1);",
            "assert(f(0) == g(0));",
            "assert_eq!(f(0), Err(reason()));",
            "assert_eq!(f(0), Ok(MY_CONSTANT));",
            "assert(f(012) == 12);",
        ] {
            assert!(native_assertion(s).is_none(), "{s}");
        }
    }

    #[test]
    fn extracts_only_literal_assertions() {
        assert_eq!(assertion("assert await f(-1, 1) == 2").unwrap().2, json!(2));
        assert_eq!(
            assertion("self.assertEqual(f(None), False)").unwrap().2,
            json!(false)
        );
        assert_eq!(
            assertion("expect(f(0)).toBe(null);").unwrap().2,
            Value::Null
        );
        assert_eq!(
            assertion("assert.strictEqual(f(-1), -1);").unwrap().2,
            json!(-1)
        );
        for s in [
            "# assert f(0) == 1",
            "assert f(-1) == variable",
            "assert f(x) == 1",
            "assert f(1) == f(1)",
        ] {
            assert!(assertion(s).is_none());
        }
    }
}
