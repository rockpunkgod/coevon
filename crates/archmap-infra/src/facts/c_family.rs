//! token-v1 C and C++ fingerprints. Use the same grammars and token shapes as legacy anchors.
//!
//! A fingerprint is the SHA-256 of a JSON array of the syntax tree's tokens. The JSON is written straight into bytes
//! with an explicit stack, walking the tree with a cursor, so a deeply nested file (generated code, long `else if`
//! chains, template-heavy headers) can't overflow the stack; the bytes are the ones `serde_json` wrote for the same
//! tree before, so fingerprints already on maps stay the same.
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
/// Whether a node counts: every node does, except comments that aren't tool directives.
fn kept(node: Node<'_>, src: &[u8]) -> bool {
    if node.kind() != "comment" {
        return true;
    }
    static DIRECTIVES: OnceLock<regex::Regex> = OnceLock::new();
    let re=DIRECTIVES.get_or_init(||regex::Regex::new(r"(?i)^(?:type:\s*|noqa\b|fmt:|pragma\b|pylint:|ruff:|pyright:|mypy:|nosec\b|(?:-\*-\s*)?coding[:=]|clang-format\s+(?:on|off)\b|go:|@formatter:(?:on|off)\b)|\b(?:NOLINT(?:NEXTLINE|BEGIN|END)?\b|IWYU\s+pragma:)").unwrap());
    re.is_match(String::from_utf8_lossy(&src[node.byte_range()]).trim_matches(['/', '*', ' ']))
}
/// Writes a node's start: a leaf whole (`["kind","hex"]`), an inner node up to its children (`["kind",[`).
fn start(out: &mut Vec<u8>, node: Node<'_>, src: &[u8]) -> bool {
    out.push(b'[');
    serde_json::to_writer(&mut *out, node.kind()).expect("a string writes");
    out.push(b',');
    if node.child_count() == 0 {
        out.push(b'"');
        for b in &src[node.byte_range()] {
            const HEX: &[u8; 16] = b"0123456789abcdef";
            out.push(HEX[usize::from(b >> 4)]);
            out.push(HEX[usize::from(b & 15)]);
        }
        out.extend_from_slice(b"\"]");
        false
    } else {
        out.push(b'[');
        true
    }
}
/// The tokens of a node as JSON bytes: a leaf is `[kind, hex of its text]`, an inner node `[kind, [its tokens…]]`.
fn tokens(node: Node<'_>, src: &[u8]) -> Option<Vec<u8>> {
    if !kept(node, src) {
        return None;
    }
    let mut out = Vec::new();
    if !start(&mut out, node, src) {
        return Some(out);
    }
    // One entry per inner node still open: whether a child has been written in it yet.
    let mut open = vec![false];
    let mut cursor = node.walk();
    let mut on_child = cursor.goto_first_child();
    loop {
        if on_child {
            let child = cursor.node();
            if kept(child, src) {
                let written = open.last_mut().expect("an open node");
                if *written {
                    out.push(b',');
                }
                *written = true;
                if start(&mut out, child, src) {
                    open.push(false);
                    on_child = cursor.goto_first_child();
                    continue;
                }
            }
            on_child = cursor.goto_next_sibling();
            continue;
        }
        // No more children here: close the innermost open node and go on after it.
        out.extend_from_slice(b"]]");
        open.pop();
        if open.is_empty() || !cursor.goto_parent() {
            return Some(out);
        }
        on_child = cursor.goto_next_sibling();
    }
}
/// The hash of a token array, as `serde_json` wrote `["token-v1", lang, body]`.
fn shape(body: &[u8], lang: &str) -> String {
    let mut input = b"[\"token-v1\",".to_vec();
    serde_json::to_writer(&mut input, lang).expect("a string writes");
    input.push(b',');
    input.extend_from_slice(body);
    input.push(b']');
    format!("sha256:{:x}", Sha256::digest(input))
}
/// A JSON array of token arrays already written.
fn array(items: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![b'['];
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(b',');
        }
        out.extend_from_slice(item);
    }
    out.push(b']');
    out
}
fn macro_body(body: Node<'_>, src: &[u8], lang: &str) -> Option<Vec<u8>> {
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
/// One node of the file to look at, with the names it is inside and the conditions it is under.
struct Place<'a> {
    node: Node<'a>,
    scope: std::rc::Rc<Vec<String>>,
    conditions: std::rc::Rc<Vec<Vec<u8>>>,
}
/// The functions and macros of a file, in order, with an explicit stack instead of recursion.
fn walk(root: Node<'_>, src: &[u8], lang: &str, out: &mut Vec<Value>) {
    let mut stack = vec![Place {
        node: root,
        scope: Default::default(),
        conditions: Default::default(),
    }];
    while let Some(Place {
        node,
        scope,
        conditions,
    }) = stack.pop()
    {
        let tag = node.kind();
        let mut scope = scope;
        let mut cond = conditions;
        if ["preproc_if", "preproc_elif", "preproc_else"]
            .iter()
            .any(|p| tag.starts_with(p))
        {
            if let Some(first) = node.child(0) {
                let expr = node
                    .child_by_field_name("condition")
                    .or_else(|| node.child_by_field_name("name"));
                let mut item = vec![b'['];
                serde_json::to_writer(&mut item, first.kind()).expect("a string writes");
                item.push(b',');
                match expr.and_then(|n| tokens(n, src)) {
                    Some(t) => item.extend_from_slice(&t),
                    None => item.extend_from_slice(b"null"),
                }
                item.push(b']');
                std::rc::Rc::make_mut(&mut cond).push(item);
            }
        }
        if matches!(
            tag,
            "namespace_definition" | "class_specifier" | "struct_specifier"
        ) {
            if let Some(id) = node.child_by_field_name("name") {
                std::rc::Rc::make_mut(&mut scope)
                    .push(String::from_utf8_lossy(&src[id.byte_range()]).to_string());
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
                let mut scope = (*scope).clone();
                scope.push(String::from_utf8_lossy(&src[id.byte_range()]).replace("::", "."));
                let mut cond = (*cond).clone();
                cond.extend(
                    node.children(&mut node.walk())
                        .filter(|c| Some(*c) != body)
                        .filter_map(|c| tokens(c, src)),
                );
                let mut symbol = json!({"qualified_name":scope.join("."),"kind":if is_macro{"macro"}else{"function"},"language":lang,"evidence":"adapter","range":{"start_line":node.start_position().row+1,"end_line":node.end_position().row+usize::from(node.end_position().column!=0)}});
                let b = match body {
                    Some(n) if is_macro => macro_body(n, src, lang),
                    Some(n) => tokens(n, src),
                    None => Some(b"[]".to_vec()),
                };
                if let Some(b) = b {
                    symbol["signature_hash"] = shape(&array(&cond), lang).into();
                    symbol["body_hash"] = shape(&b, lang).into();
                    symbol["hash_version"] = "token-v1".into()
                }
                out.push(symbol)
            }
            continue;
        }
        let children: Vec<Node<'_>> = node.named_children(&mut node.walk()).collect();
        for child in children.into_iter().rev() {
            stack.push(Place {
                node: child,
                scope: scope.clone(),
                conditions: cond.clone(),
            });
        }
    }
}
pub fn definitions(src: &[u8], lang: &str) -> Result<(Vec<Value>, bool), String> {
    let tree = parser(lang)?.parse(src, None).ok_or("C parser cancelled")?;
    let root = tree.root_node();
    let mut out = vec![];
    walk(root, src, lang, &mut out);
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

    /// The tokens as `serde_json` values, the way they were made before; the bytes written now must be the same.
    fn reference(node: Node<'_>, src: &[u8]) -> Option<Value> {
        if !kept(node, src) {
            return None;
        }
        if node.child_count() == 0 {
            let hex: String = src[node.byte_range()]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            Some(json!([node.kind(), hex]))
        } else {
            Some(json!([
                node.kind(),
                node.children(&mut node.walk())
                    .filter_map(|c| reference(c, src))
                    .collect::<Vec<_>>()
            ]))
        }
    }

    #[test]
    fn fingerprints_are_the_bytes_they_were_and_deep_code_does_not_overflow() {
        let samples: [(&str, &[u8]); 4] = [
            ("c", b"#if A\n#define SQ(x) ((x)*(x))\n#endif\n/* note */ int f(int a) { // NOLINT\n  if (a) { return \"q\\\"\"[0]; } else if (a > 1) { return 2; } return SQ(a); }\n"),
            ("cpp", b"namespace n { struct S { int a, b; }; template<class T> T g(T t) { auto [x, y] = S{}; return t + x; } }\n"),
            ("cpp", b"class C { public: C(); ~C(); int operator()(int) const; };\nC::C() {}\nint C::operator()(int v) const { return v; }\n"),
            ("c", b"static const char *s = \"tab\\t\";\nvoid h(void) { char c = '\\\\'; (void)c; }\n"),
        ];
        for (lang, src) in samples {
            let tree = parser(lang).unwrap().parse(src, None).unwrap();
            let root = tree.root_node();
            let mut stack = vec![root];
            while let Some(node) = stack.pop() {
                let before = reference(node, src).map(|v| serde_json::to_vec(&v).unwrap());
                assert_eq!(tokens(node, src), before, "{}", node.kind());
                stack.extend(node.children(&mut node.walk()));
            }
        }
        // Ten thousand nested else-ifs: deeper than any stack would take recursively.
        let mut deep = b"int f(int a) {\n".to_vec();
        for i in 0..10_000 {
            deep.extend(format!("  if (a == {i}) return {i}; else\n").bytes());
        }
        deep.extend(b"  return -1;\n}\n");
        let found = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(move || definitions(&deep, "c").map(|(d, _)| d.len()))
            .unwrap()
            .join()
            .unwrap()
            .unwrap();
        assert_eq!(found, 1);
    }

    /// Every C and C++ file under ARCHMAP_FINGERPRINT_TREE: the whole file's tokens are the bytes they were. Only runs
    /// when asked, on a big stack for the old, recursive way.
    #[test]
    #[ignore]
    fn fingerprints_are_the_bytes_they_were_on_a_real_tree() {
        let dir = std::path::PathBuf::from(std::env::var("ARCHMAP_FINGERPRINT_TREE").unwrap());
        let checked = std::thread::Builder::new()
            .stack_size(1 << 30)
            .spawn(move || {
                let mut folders = vec![dir];
                let mut checked = 0;
                while let Some(folder) = folders.pop() {
                    for entry in std::fs::read_dir(&folder).unwrap().flatten() {
                        let path = entry.path();
                        if path.is_dir() {
                            folders.push(path);
                            continue;
                        }
                        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                        let lang = match ext {
                            "c" | "h" => "c",
                            "cc" | "cpp" | "hpp" | "cxx" | "hxx" => "cpp",
                            _ => continue,
                        };
                        let src = std::fs::read(&path).unwrap();
                        let tree = parser(lang).unwrap().parse(&src, None).unwrap();
                        let before = reference(tree.root_node(), &src)
                            .map(|v| serde_json::to_vec(&v).unwrap());
                        assert_eq!(tokens(tree.root_node(), &src), before, "{}", path.display());
                        checked += 1;
                    }
                }
                checked
            })
            .unwrap()
            .join()
            .unwrap();
        eprintln!("{checked} files have the same fingerprints");
        assert!(checked > 0);
    }
}
