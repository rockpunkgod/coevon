//! Small, deliberately narrow test oracle. Only actual assertion statements
//! with literal arguments and results are used. No eval or test discovery hooks.
use super::{plan, scan, Case, Expectation, Target};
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
    let py = file.ends_with(".py");
    if py != t.file.ends_with(".py") {
        return false;
    }
    let Some(stem) = Path::new(&t.file).file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let test = file.rsplit('/').next().unwrap_or("");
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
    for file in list
        .split(|&b| b == 0)
        .filter_map(|s| std::str::from_utf8(s).ok())
    {
        if count >= 128 || budget == 0 {
            break;
        }
        if !Path::new(file).starts_with(scope)
            || super::super::trace::dependency(file)
            || file.split('/').any(|s| s.starts_with('.'))
            || !file.split('/').any(|s| {
                matches!(s, "test" | "tests" | "__tests__")
                    || s.starts_with("test_")
                    || s.ends_with("_test.py")
                    || s.contains(".test.")
                    || s.contains(".spec.")
            })
        {
            continue;
        }
        let ext = file.rsplit('.').next().unwrap_or("");
        if !matches!(ext, "py" | "js" | "cjs" | "mjs" | "ts" | "mts" | "cts") {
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
        if tree.root_node().has_error() {
            continue;
        }
        let candidates: Vec<_> = targets
            .iter()
            .enumerate()
            .filter(|(_, t)| related(file, &text, t))
            .collect();
        let mut stack = vec![tree.root_node()];
        while let Some(n) = stack.pop() {
            if matches!(n.kind(), "assert_statement" | "expression_statement")
                && n.byte_range().len() <= 512
            {
                if let Some((symbol, args, expected)) = assertion(&text[n.byte_range()]) {
                    let mut ids = candidates
                        .iter()
                        .filter(|(_, t)| t.symbol == symbol)
                        .map(|(i, _)| *i);
                    if let (Some(target), None) = (ids.next(), ids.next()) {
                        if let Some(i) = cases
                            .iter()
                            .position(|c| c.target == target && c.args == args)
                        {
                            let expected = json!({"value":expected});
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
