//! token-v1 C and C++ fingerprints. Use the same grammars and token shapes as legacy anchors.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;
use tree_sitter::{Node, Parser};
fn parser(language: &str) -> Result<Parser, String> {
    let lang = match language {
        "c" => tree_sitter_c::LANGUAGE,
        "cpp" => tree_sitter_cpp::LANGUAGE,
        _ => return Err("UNSUPPORTED".into()),
    };
    let mut p = Parser::new();
    p.set_language(&lang.into()).map_err(|e| e.to_string())?;
    Ok(p)
}
fn tokens(node: Node<'_>, src: &[u8]) -> Option<Value> {
    if node.kind() == "comment" {
        static DIRECTIVES: OnceLock<regex::Regex> = OnceLock::new();
        let re=DIRECTIVES.get_or_init(||regex::Regex::new(r"(?i)^(?:type:\s*|noqa\b|fmt:|pragma\b|pylint:|ruff:|pyright:|mypy:|nosec\b|(?:-\*-\s*)?coding[:=]|clang-format\s+(?:on|off)\b|go:|@formatter:(?:on|off)\b)|\b(?:NOLINT(?:NEXTLINE|BEGIN|END)?\b|IWYU\s+pragma:)").unwrap());
        if !re.is_match(
            String::from_utf8_lossy(&src[node.byte_range()]).trim_matches(['/', '*', ' ']),
        ) {
            return None;
        }
    }
    if node.child_count() == 0 {
        let bytes = &src[node.byte_range()];
        let mut hex = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            use std::fmt::Write;
            write!(hex, "{b:02x}").unwrap()
        }
        Some(json!([node.kind(), hex]))
    } else {
        Some(json!([
            node.kind(),
            node.children(&mut node.walk())
                .filter_map(|c| tokens(c, src))
                .collect::<Vec<_>>()
        ]))
    }
}
fn shape(body: &Value, lang: &str) -> String {
    let input = serde_json::to_vec(&json!(["token-v1", lang, body])).unwrap();
    format!("sha256:{:x}", Sha256::digest(input))
}
fn macro_body(body: Node<'_>, src: &[u8], lang: &str) -> Option<Value> {
    let bytes = &src[body.byte_range()];
    if bytes.contains(&b'#') {
        return None;
    }
    let mut wrapped = b"void _m(){".to_vec();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"\\\r\n") {
            i += 3
        } else if bytes[i..].starts_with(b"\\\n") {
            i += 2
        } else {
            wrapped.push(bytes[i]);
            i += 1
        }
    }
    wrapped.extend(b";}");
    let tree = parser(lang).ok()?.parse(&wrapped, None)?;
    let root = tree.root_node();
    if root.has_error() {
        None
    } else {
        tokens(root, &wrapped)
    }
}
fn walk(
    node: Node<'_>,
    src: &[u8],
    lang: &str,
    scope: &[String],
    conditions: &[Value],
    out: &mut Vec<Value>,
) {
    let tag = node.kind();
    let mut scope = scope.to_vec();
    let mut cond = conditions.to_vec();
    if ["preproc_if", "preproc_elif", "preproc_else"]
        .iter()
        .any(|p| tag.starts_with(p))
    {
        if let Some(first) = node.child(0) {
            let expr = node
                .child_by_field_name("condition")
                .or_else(|| node.child_by_field_name("name"));
            cond.push(json!([first.kind(), expr.and_then(|n| tokens(n, src))]));
        }
    }
    if matches!(
        tag,
        "namespace_definition" | "class_specifier" | "struct_specifier"
    ) {
        if let Some(id) = node.child_by_field_name("name") {
            scope.push(String::from_utf8_lossy(&src[id.byte_range()]).to_string());
        }
    }
    if matches!(
        tag,
        "function_definition" | "preproc_def" | "preproc_function_def"
    ) {
        let is_macro = tag != "function_definition";
        let body = node.child_by_field_name(if is_macro { "value" } else { "body" });
        let mut decl = node.child_by_field_name(if is_macro { "name" } else { "declarator" });
        while let Some(n) = decl {
            if matches!(
                n.kind(),
                "identifier"
                    | "field_identifier"
                    | "qualified_identifier"
                    | "destructor_name"
                    | "operator_name"
            ) {
                break;
            }
            decl = n.child_by_field_name("declarator")
        }
        if let Some(id) = decl.filter(|_| !node.has_error()) {
            scope.push(String::from_utf8_lossy(&src[id.byte_range()]).replace("::", "."));
            cond.extend(
                node.children(&mut node.walk())
                    .filter(|c| Some(*c) != body)
                    .filter_map(|c| tokens(c, src)),
            );
            let mut symbol = json!({"qualified_name":scope.join("."),"kind":if is_macro{"macro"}else{"function"},"language":lang,"evidence":"adapter","range":{"start_line":node.start_position().row+1,"end_line":node.end_position().row+usize::from(node.end_position().column!=0)}});
            let b = match body {
                Some(n) if is_macro => macro_body(n, src, lang),
                Some(n) => tokens(n, src),
                None => Some(json!([])),
            };
            if let Some(b) = b {
                symbol["signature_hash"] = shape(&cond.into(), lang).into();
                symbol["body_hash"] = shape(&b, lang).into();
                symbol["hash_version"] = "token-v1".into()
            }
            out.push(symbol)
        }
        return;
    }
    for child in node.named_children(&mut node.walk()) {
        walk(child, src, lang, &scope, &cond, out)
    }
}
pub fn definitions(src: &[u8], lang: &str) -> Result<(Vec<Value>, bool), String> {
    let tree = parser(lang)?.parse(src, None).ok_or("C parser cancelled")?;
    let root = tree.root_node();
    let mut out = vec![];
    walk(root, src, lang, &[], &[], &mut out);
    Ok((out, !root.has_error()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whitespace_is_not_semantic_but_literals_and_conditionals_are() {
        let a = definitions(
            b"#ifdef ENABLE\nint poll(int n){ return n+2; }\n#endif\n",
            "c",
        )
        .unwrap();
        let b = definitions(
            b"#ifdef ENABLE\nint poll( int n) { /* spacing */ return n + 2; }\n#endif\n",
            "c",
        )
        .unwrap();
        let c = definitions(
            b"#ifdef OTHER\nint poll( int n) { return n + 3; }\n#endif\n",
            "c",
        )
        .unwrap();
        assert!(a.1 && b.1 && c.1);
        assert_eq!(a.0.len(), 1);
        for key in ["signature_hash", "body_hash"] {
            assert_eq!(a.0[0][key], b.0[0][key]);
            assert_ne!(a.0[0][key], c.0[0][key])
        }
    }
}
