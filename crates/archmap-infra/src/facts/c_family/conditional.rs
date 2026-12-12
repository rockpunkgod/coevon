//! Some conditional blocks split an expression or supply two alternatives for
//! one opening brace. In that case the C grammar can put the declarator and
//! the opening brace directly under a file-scope ERROR, dropping the function.
use super::{array, declarator_id, keyword, parser, shape, tokens, ReadMode, TOKEN};
use serde_json::{json, Value};
use tree_sitter::Node;

// All explicit alternatives must agree on the depth they leave behind.
// Single-arm conditionals can open and close a block in separate #ifs.
// Require an actual file-scope close outside all directives, and never
// cross another flush-left opening brace in search of one.
fn conditional_body(text: &str) -> Option<&str> {
    let mut depth = 0usize;
    let mut arms = Vec::new();
    let mut conditional = false;
    for token in TOKEN.find_iter(text) {
        let word = token.as_str().trim_start();
        if let Some(rest) = word.strip_prefix('#') {
            match rest
                .trim_start()
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()?
            {
                "if" | "ifdef" | "ifndef" => {
                    conditional = true;
                    arms.push((depth, None));
                }
                "else" | "elif" => {
                    let (base, first) = arms.last_mut()?;
                    if *first.get_or_insert(depth) != depth {
                        return None;
                    }
                    depth = *base;
                }
                "endif" => {
                    let (_, first) = arms.pop()?;
                    if first.is_some_and(|d| d != depth) {
                        return None;
                    }
                }
                _ => {}
            }
        } else if word == "{" {
            if token.start() != 0 && text.as_bytes()[token.start() - 1] == b'\n' {
                return None;
            }
            depth += 1;
        } else if word == "}" {
            depth = depth.checked_sub(1)?;
            let flush = text.as_bytes()[token.start() - 1] == b'\n';
            if depth == 0 || flush {
                return (depth == 0 && flush && conditional && arms.is_empty())
                    .then(|| &text[..token.end()]);
            }
        }
    }
    None
}

fn header<'a>(decl: Node<'a>, src: &[u8]) -> Option<Vec<Node<'a>>> {
    let mut parts = vec![decl];
    let mut prev = decl.prev_sibling()?;
    // A return-type annotation can be an error token in its own right.
    if prev.is_error() {
        let attr = &src[prev.byte_range()];
        if !attr.starts_with(b"__") || !attr.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            return None;
        }
        parts.push(prev);
        prev = prev.prev_sibling()?;
    }
    if !matches!(
        prev.kind(),
        "primitive_type" | "type_identifier" | "sized_type_specifier"
    ) {
        return None;
    }
    loop {
        parts.push(prev);
        if prev.start_position().column == 0 {
            break;
        }
        prev = prev.prev_sibling()?;
        if !matches!(prev.kind(), "storage_class_specifier" | "type_qualifier") {
            return None;
        }
    }
    parts.reverse();
    Some(parts)
}

pub(super) fn append(
    error: Node<'_>,
    src: &[u8],
    cond: &[Vec<u8>],
    mode: ReadMode,
    out: &mut Vec<Value>,
) {
    if !error
        .parent()
        .is_some_and(|n| n.kind() == "translation_unit")
    {
        return;
    }
    let Ok(fragment) = error.utf8_text(src) else {
        return;
    };
    let mut cursor = error.walk();
    for decl in error
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "function_declarator" && !n.has_error())
    {
        let Some(open) = decl
            .next_sibling()
            .filter(|n| n.kind() == "{" && n.start_position().column == 0)
        else {
            continue;
        };
        let Some(id) = declarator_id(decl).filter(|n| n.parent() == Some(decl)) else {
            continue;
        };
        let name = &src[id.byte_range()];
        if keyword(name) || !name.iter().any(u8::is_ascii_lowercase) {
            continue;
        }
        let Some(parts) = header(decl, src) else {
            continue;
        };
        let Some(body) = conditional_body(&fragment[open.start_byte() - error.start_byte()..])
        else {
            continue;
        };
        // Hash the original body, including inactive arms. A masked reparse
        // would hide changes made under #else.
        let Some(tree) = parser("c").ok().and_then(|mut p| p.parse(body, None)) else {
            continue;
        };
        let Some(body_tokens) = tokens(tree.root_node(), body.as_bytes()) else {
            continue;
        };
        let mut signature = cond.to_vec();
        signature.extend(parts.iter().filter_map(|n| tokens(*n, src)));
        let mut symbol = json!({
            "qualified_name": String::from_utf8_lossy(name),
            "kind": "function", "language": "c", "evidence": "adapter",
            "range": {
                "start_line": parts[0].start_position().row + 1,
                "end_line": open.start_position().row + body.lines().count(),
            },
            "signature_hash": shape(&array(&signature), "c"),
            "body_hash": shape(&body_tokens, "c"),
            "hash_version": "token-v1",
        });
        if mode == ReadMode::Index {
            symbol["branch"] = shape(&array(cond), "c").into();
            symbol["conditional_body"] = true.into();
        }
        out.push(symbol);
    }
}

#[cfg(test)]
mod tests {
    use super::conditional_body;
    use crate::facts::c_family::{definitions, definitions_for_diff, definitions_for_index};

    const SPLIT: &str = "static int __init prepare(void)\n{\n#ifdef FEATURE\n    if (x) {\n#else\n    if (0) {\n#endif\n        act();\n    }\n    return 0;\n}\nstatic void tail(void) { finish(); }\n";

    #[test]
    fn recovers_a_split_opening_brace_and_keeps_the_next_definition() {
        for source in [SPLIT.to_owned(), SPLIT.replace('\n', "\r\n")] {
            let (defs, complete) = definitions(source.as_bytes(), "c").unwrap();
            assert!(!complete);
            assert_eq!(defs.len(), 2);
            assert_eq!(defs[0]["qualified_name"], "prepare");
            assert_eq!(
                defs[0]["range"],
                serde_json::json!({"start_line":1,"end_line":11})
            );
            assert_eq!(defs[1]["qualified_name"], "tail");
            assert_eq!(defs[1]["range"]["start_line"], 12);
            assert!(defs[0].get("conditional_body").is_none());
            let indexed = definitions_for_index(source.as_bytes(), "c").unwrap().0;
            assert_eq!(indexed[0]["body_hash"], defs[0]["body_hash"]);
            assert!(!definitions_for_diff(source.as_bytes(), "c").unwrap().1);
        }
    }

    #[test]
    fn fingerprints_include_both_conditional_arms() {
        let hash = |s: &str| definitions(s.as_bytes(), "c").unwrap().0[0]["body_hash"].clone();
        let base = hash(SPLIT);
        assert!(base.is_string());
        assert_ne!(base, hash(&SPLIT.replace("if (0)", "if (1)")));
        assert_ne!(base, hash(&SPLIT.replace("if (x)", "if (y)")));
        assert_eq!(base, hash(&SPLIT.replace("act();", "act( ); /* } */")));
    }

    #[test]
    fn require_complete_conditional_ranges() {
        let wrapped = "{\n#if ENABLED(X)\n  if (flag) {\n#endif\n  log(\"}\"); /* { */\n#if ENABLED(X)\n  }\n#endif\n}";
        assert_eq!(conditional_body(wrapped), Some(wrapped));
        for bad in [
            "{\n#if FLAG\n  x();\n}",
            "{\n#ifdef FLAG\n  if (a) {\n#else\n  act();\n#endif\n  }\n}",
            "{\n#ifdef FLAG\n  if (a) {\n#endif\n}\nint next(void)\n{\n}\n",
            "{\n  if (x) { /* #if */\n}\n",
            "{\n  call();\n}",
        ] {
            assert!(conditional_body(bad).is_none(), "{bad}");
        }
    }
}
