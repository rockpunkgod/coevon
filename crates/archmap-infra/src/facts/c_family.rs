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
mod conditional;

/// Scan source tokens independently of the parser's ownership. In particular a
/// single-argument iterator can be parsed as a nested function declaration.
pub(super) static TOKEN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(concat!(
        r#"(?mx) /\*(?s:.*?)(?:\*/|\z) | //[^\r\n]* | "(?:\\[\s\S]|[^"\\])*" | '(?:\\[\s\S]|[^'\\])*' | "#,
        r"^[\t\ ]*\#(?:\\\r?\n|[^\r\n])* | [A-Za-z_]\w* | -> | :: | \S"
    )).unwrap()
});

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
// Tree-sitter can treat a parameter or an annotation as the name during recovery.
fn keyword(name: &[u8]) -> bool {
    const WORDS: &str = "alignas alignof and and_eq asm atomic_cancel atomic_commit atomic_noexcept auto \
        bitand bitor bool break case catch char char8_t char16_t char32_t class compl concept const \
        consteval constexpr constinit const_cast continue co_await co_return co_yield decltype default \
        delete do double dynamic_cast else enum explicit export extern false float for friend goto if \
        inline int long mutable namespace new noexcept not not_eq nullptr operator or or_eq private \
        protected public register reinterpret_cast requires restrict return short signed sizeof static \
        static_assert static_cast struct switch template this thread_local throw true try typedef typeid \
        typename typeof typeof_unqual union unsigned using virtual void volatile wchar_t while xor xor_eq \
        _Alignas _Alignof _Atomic _BitInt _Bool _Complex _Decimal32 _Decimal64 _Decimal128 _Generic \
        _Imaginary _Noreturn _Static_assert _Thread_local size_t ssize_t ptrdiff_t intptr_t uintptr_t \
        charptr_t nullptr_t max_align_t int8_t int16_t int32_t int64_t uint8_t uint16_t uint32_t uint64_t char64_t";
    WORDS.split_ascii_whitespace().any(|w| w.as_bytes() == name)
}

struct FunctionName<'a> {
    id: Node<'a>,
    prefix: Option<Node<'a>>,
}

fn declarator_id(mut decl: Node<'_>) -> Option<Node<'_>> {
    loop {
        match decl.kind() {
            "identifier"
            | "field_identifier"
            | "qualified_identifier"
            | "destructor_name"
            | "operator_name" => break,
            // E.g. int (*factory(void))(int). Follow just the declarator, never its parameters.
            "parenthesized_declarator" if decl.named_child_count() == 1 => {
                decl = decl.named_child(0)?
            }
            _ => decl = decl.child_by_field_name("declarator")?,
        }
    }
    if decl.is_missing() || decl.byte_range().is_empty() {
        return None;
    }
    Some(decl)
}

// MACRO T (*name(args))(args) can put T in the name field and name in
// the malformed parameter's type. Only that full shape identifies the factory.
fn pointer_factory_name<'a>(
    outer: Node<'a>,
    inner: Node<'a>,
    id: Node<'a>,
    src: &[u8],
) -> Option<Node<'a>> {
    let params = inner.child_by_field_name("parameters")?;
    let Some(star) = params
        .named_child(0)
        .filter(|n| n.is_error() && src[n.byte_range()].starts_with(b"*"))
    else {
        return Some(id);
    };
    let arg = params.named_child(1)?;
    if &src[star.byte_range()] != b"*"
        || params.named_child_count() != 2
        || inner.parent() != Some(outer)
        || outer.kind() != "function_declarator"
        || arg.kind() != "parameter_declaration"
        || arg.child_by_field_name("declarator")?.kind() != "abstract_function_declarator"
    {
        return None;
    }
    arg.child_by_field_name("type")
        .filter(|n| n.kind() == "type_identifier" && !n.is_missing())
}

// A malformed body can contain the next definition inside an ERROR rather than a
// function_definition. Look for a file-scope closing brace followed by a new header.
fn contains_top_level_header(body: Node<'_>, src: &[u8]) -> bool {
    let mut after_brace = false;
    let mut lines = src[body.byte_range()]
        .split(|&b| b == b'\n')
        .skip(1)
        .peekable();
    while let Some(line) = lines.next() {
        if lines.peek().is_none() {
            break; // The last line belongs to the body's own close.
        }
        let line = line.trim_ascii_end();
        if after_brace {
            let text = line.trim_ascii_start();
            if text.is_empty()
                || [b"/*".as_slice(), b"*", b"//", b"#"]
                    .iter()
                    .any(|p| text.starts_with(p))
            {
                continue;
            }
            if text.len() == line.len() && line.contains(&b'(') && !line.ends_with(b";") {
                return true;
            }
        }
        after_brace = line == b"}";
    }
    false
}

fn swallows_definitions(node: Node<'_>, src: &[u8]) -> bool {
    let Some(body) = node.child_by_field_name("body") else {
        return false;
    };
    if contains_top_level_header(body, src) {
        return true;
    }
    // With a missing final brace, an earlier flush-left close followed by more
    // body tokens can also indicate a swallowed class or global declaration.
    let last = body.child_count().saturating_sub(1);
    let real_end = body
        .child(last)
        .filter(|c| c.is_missing() && c.kind() == "}")
        .and_then(|_| body.child(last.checked_sub(1)?))
        .map(|c| c.end_byte());
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        if n.kind() == "field_declaration_list" {
            continue; // Methods of a local class have their own scope.
        }
        if real_end.is_some_and(|end| n.end_byte() < end)
            && n.kind() == "}"
            && !n.is_missing()
            && n.start_position().column == 0
        {
            return true;
        }
        if n.kind() == "function_definition"
            && (n.start_position().column == 0
                || n.children(&mut n.walk())
                    .any(|c| c.kind() == "storage_class_specifier")
                || n.child_by_field_name("type").is_some_and(|t| {
                    matches!(
                        t.kind(),
                        "primitive_type"
                            | "sized_type_specifier"
                            | "struct_specifier"
                            | "union_specifier"
                            | "enum_specifier"
                    )
                }))
        {
            return true;
        }
        stack.extend(
            n.children(&mut n.walk())
                .filter(|c| c.is_named() || (real_end.is_some() && c.kind() == "}")),
        );
    }
    false
}

fn closed_early(node: Node<'_>, src: &[u8]) -> bool {
    let mut next = node.next_named_sibling();
    while let Some(n) = next {
        match n.kind() {
            "function_definition" | "declaration" | "type_definition" => break,
            k if k.starts_with("preproc_") => break,
            "return_statement" => return true,
            "ERROR" if src[n.byte_range()].trim_ascii() == b"}" => return true,
            _ => next = n.next_named_sibling(),
        }
    }
    false
}

fn function_name<'a>(node: Node<'a>, src: &[u8], mode: ReadMode) -> Option<FunctionName<'a>> {
    let name = resolve_declarator(node, src)?;
    if node.has_error() && !src[name.id.byte_range()].iter().any(u8::is_ascii_lowercase) {
        // A location is useful for navigation, but it cannot prove that
        // every edited line in a malformed body belongs to that function.
        if mode == ReadMode::Diff {
            return None;
        }
        // An uppercase annotation after a declaration can look like a
        // function. Keep a real uppercase function when the header is
        // intact and only the body (e.g. a conditional else) has errors.
        let decl = node.child_by_field_name("declarator")?;
        let body = node.child_by_field_name("body")?;
        if node.child_by_field_name("type")?.kind() != "primitive_type"
            || decl.kind() != "function_declarator"
            || decl.child_by_field_name("declarator") != Some(name.id)
            || !body.has_error()
            || node
                .children(&mut node.walk())
                .any(|n| n != body && n.has_error())
            || body.child(body.child_count().checked_sub(1)?)?.is_missing()
        {
            return None;
        }
    }
    Some(name)
}

fn resolve_declarator<'a>(node: Node<'a>, src: &[u8]) -> Option<FunctionName<'a>> {
    if node.has_error()
        && (swallows_definitions(node, src)
            || closed_early(node, src)
            || node
                .child_by_field_name("type")
                .is_some_and(|t| t.child_by_field_name("body").is_some()))
    {
        return None;
    }
    let decl = node.child_by_field_name("declarator")?;
    if decl.kind() == "parenthesized_declarator"
        && decl
            .named_child(0)
            .is_some_and(|n| n.kind() == "identifier")
    {
        // TYPE ANNOTATION name(void) can split into two siblings at a missing semicolon.
        let ty = node.child_by_field_name("type")?;
        let prev = node.prev_sibling()?;
        let last = prev.child(prev.child_count().checked_sub(1)?)?;
        if ty.kind() == "type_identifier"
            && decl.named_child_count() == 1
            && prev.kind() == "declaration"
            && prev.end_position().row == node.start_position().row
            && last.kind() == ";"
            && last.is_missing()
            && !keyword(&src[ty.byte_range()])
        {
            return Some(FunctionName {
                id: ty,
                prefix: Some(prev),
            });
        }
        return None;
    }
    let mut id = declarator_id(decl)?;
    if node.has_error() {
        let parent = id.parent()?;
        if parent.kind() != "function_declarator"
            || parent.child_by_field_name("declarator") != Some(id)
            || (node.child_by_field_name("type").is_none()
                && !matches!(id.kind(), "qualified_identifier" | "destructor_name"))
        {
            return None;
        }
        id = pointer_factory_name(decl, parent, id, src)?;
        let name = &src[id.byte_range()];
        if keyword(name) {
            return None;
        }
    }
    Some(FunctionName { id, prefix: None })
}

// Check anonymous MISSING tokens too. Nested function nodes are checked even though walk
// only emits the outer function. An explicit stack also works for generated C.
fn trusted_ranges(root: Node<'_>, src: &[u8]) -> bool {
    if !root.has_error() {
        return true;
    }
    let mut stack = vec![(root, false, false)];
    while let Some((node, protected, in_function)) = stack.pop() {
        if (node.is_error() || node.is_missing()) && !protected {
            return false;
        }
        let is_function = node.kind() == "function_definition";
        if is_function {
            // Loop macros can have the shape of a nested function. Their declarator
            // must resolve too, but they never introduce a separate range in walk.
            let named = if in_function {
                node.child_by_field_name("declarator")
                    .and_then(declarator_id)
                    .is_some()
            } else {
                function_name(node, src, ReadMode::Diff).is_some()
            };
            if !named {
                return false;
            }
        }
        let protected =
            protected || is_function || matches!(node.kind(), "declaration" | "type_definition");
        stack.extend(
            node.children(&mut node.walk())
                .filter(|c| c.is_named() || c.is_missing())
                .map(|c| (c, protected, in_function || is_function)),
        );
    }
    true
}

// A trailing attribute of the previous declaration can precede an ERROR semicolon.
fn signature_start<'a>(node: Node<'a>, src: &[u8]) -> Node<'a> {
    if node.kind() == "function_definition" && node.has_error() {
        if let Some(ty) = node.child_by_field_name("type") {
            let mut start = node;
            for child in node
                .children(&mut node.walk())
                .take_while(|c| c.end_byte() <= ty.start_byte())
            {
                if child.is_error() && src[child.byte_range()].ends_with(b";") {
                    start = std::iter::successors(child.next_sibling(), |c| c.next_sibling())
                        .find(|c| c.kind() != "comment")
                        .unwrap_or(ty);
                }
            }
            return start;
        }
    }
    node
}

// Linux can put "static __always_inline __init" on its own line. C recovery
// then puts the prefix in a separate declaration with an inserted semicolon.
fn kernel_attribute_start<'a>(node: Node<'a>, src: &[u8]) -> Option<Node<'a>> {
    let prefix = node.prev_named_sibling()?;
    if prefix.kind() != "declaration"
        || prefix.child_count() != 4
        || prefix.end_position().row + 1 != node.start_position().row
        || !src[prefix.end_byte()..node.start_byte()]
            .iter()
            .all(u8::is_ascii_whitespace)
    {
        return None;
    }
    let storage = prefix.child(0)?;
    let first = prefix.child(1)?;
    let second = prefix.child(2)?;
    let semi = prefix.child(3)?;
    let is_attribute = |n: Node<'_>| {
        matches!(
            &src[n.byte_range()],
            b"__always_inline"
                | b"__cold"
                | b"__exit"
                | b"__init"
                | b"__maybe_unused"
                | b"__meminit"
                | b"__noclone"
                | b"noinline"
                | b"notrace"
        )
    };
    (storage.kind() == "storage_class_specifier"
        && &src[storage.byte_range()] == b"static"
        && first.kind() == "type_identifier"
        && second.kind() == "identifier"
        && semi.kind() == ";"
        && semi.is_missing()
        && is_attribute(first)
        && is_attribute(second))
    .then_some(prefix)
}

/// The functions and macros of a file, in order, with an explicit stack instead of recursion.
fn walk(root: Node<'_>, src: &[u8], lang: &str, out: &mut Vec<Value>, mode: ReadMode) {
    let mut recovered = false;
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
        if node.is_error() && lang == "c" && mode != ReadMode::Diff {
            let before = out.len();
            conditional::append(node, src, &cond, mode, out);
            recovered |= out.len() > before;
        }
        if mode != ReadMode::Locations
            && ["preproc_if", "preproc_elif", "preproc_else"]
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
        // Projected map anchors can refer to a type. Only its definition owns
        // lines, not declarations of variables that happen to use the type.
        if mode == ReadMode::Diff
            && matches!(
                tag,
                "class_specifier" | "struct_specifier" | "union_specifier" | "enum_specifier"
            )
        {
            if let (Some(name), Some(body)) = (
                node.child_by_field_name("name"),
                node.child_by_field_name("body"),
            ) {
                out.push(json!({
                    "kind": "type",
                    "qualified_name": String::from_utf8_lossy(&src[name.byte_range()]),
                    "range": {
                        "start_line": node.start_position().row + 1,
                        "end_line": body.end_position().row + 1,
                    },
                }));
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
            if is_macro && mode == ReadMode::Locations {
                continue;
            }
            let body = node.child_by_field_name(if is_macro { "value" } else { "body" });
            let named = if is_macro {
                node.child_by_field_name("name")
                    .filter(|_| !node.has_error())
                    .map(|id| FunctionName { id, prefix: None })
            } else {
                function_name(node, src, mode)
            };
            if let Some(FunctionName { id, prefix }) = named {
                let mut scope = (*scope).clone();
                scope.push(String::from_utf8_lossy(&src[id.byte_range()]).replace("::", "."));
                let mut cond = (*cond).clone();
                let branch = (mode == ReadMode::Index).then(|| shape(&array(&cond), lang));
                let start = signature_start(node, src);
                // Expand the location without changing fingerprints already stored in maps.
                let range_start = prefix.unwrap_or_else(|| {
                    if lang == "c" && !is_macro && start == node {
                        kernel_attribute_start(node, src).unwrap_or(start)
                    } else {
                        start
                    }
                });
                let mut symbol = json!({"qualified_name":scope.join("."),"kind":if is_macro{"macro"}else{"function"},"language":lang,"evidence":"adapter","range":{"start_line":range_start.start_position().row+1,"end_line":node.end_position().row+usize::from(node.end_position().column!=0)}});
                if mode == ReadMode::Locations {
                    out.push(symbol);
                    continue;
                }
                cond.extend(prefix.and_then(|n| tokens(n, src)));
                cond.extend(
                    node.children(&mut node.walk())
                        .filter(|c| Some(*c) != body && c.start_byte() >= start.start_byte())
                        .filter_map(|c| tokens(c, src)),
                );
                if let Some(branch) = branch {
                    symbol["branch"] = branch.into();
                    let node_start = node.start_position().row;
                    if range_start.start_position().row != node_start {
                        symbol["node_start"] = (node_start + 1).into();
                    }
                }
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
    if recovered {
        out.sort_by_key(|s| s["range"]["start_line"].as_u64());
    }
}
pub fn definitions(src: &[u8], lang: &str) -> Result<(Vec<Value>, bool), String> {
    read(src, lang, ReadMode::Definitions)
}

pub(crate) fn definitions_for_diff(src: &[u8], lang: &str) -> Result<(Vec<Value>, bool), String> {
    read(src, lang, ReadMode::Diff)
}

pub(super) fn definitions_for_index(src: &[u8], lang: &str) -> Result<(Vec<Value>, bool), String> {
    read(src, lang, ReadMode::Index)
}

/// Reuse the caller's syntax tree and the same declarator checks and
/// conditional recovery as the map, without fingerprinting every body.
pub(crate) fn locations(
    root: Node<'_>,
    src: &[u8],
    lang: &str,
) -> impl Iterator<Item = (String, usize, usize)> {
    let mut functions = vec![];
    walk(root, src, lang, &mut functions, ReadMode::Locations);
    functions.into_iter().filter_map(|f| {
        let name = f["qualified_name"].as_str()?;
        let range = &f["range"];
        Some((
            name.to_owned(),
            range["start_line"].as_u64()? as usize,
            range["end_line"].as_u64()? as usize,
        ))
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadMode {
    Definitions,
    Diff,
    Index,
    Locations,
}

fn read(src: &[u8], lang: &str, mode: ReadMode) -> Result<(Vec<Value>, bool), String> {
    let tree = parser(lang)?.parse(src, None).ok_or("C parser cancelled")?;
    let root = tree.root_node();
    let complete = !root.has_error();
    if mode == ReadMode::Diff && !trusted_ranges(root, src) {
        return Ok((Vec::new(), false));
    }
    let mut out = vec![];
    walk(root, src, lang, &mut out, mode);
    Ok((out, complete || mode == ReadMode::Diff))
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

    #[test]
    fn split_kernel_attributes_own_the_first_line_of_the_function() {
        // Shape used by align_mod in arch/mips/kernel/r4k-bugs64.c.
        let source = b"static __always_inline __init\nvoid align_mod(const int align, const int mod)\n{\n\tasm volatile(\"nop\");\n}\n";
        let plain = &source["static __always_inline __init\n".len()..];
        let legacy = definitions(plain, "c").unwrap().0;
        for mode in [ReadMode::Definitions, ReadMode::Index, ReadMode::Diff] {
            let (defs, trusted) = read(source, "c", mode).unwrap();
            assert_eq!(defs.len(), 1);
            assert_eq!(defs[0]["qualified_name"], "align_mod");
            assert_eq!(defs[0]["range"], json!({"start_line":1,"end_line":5}));
            assert_eq!(defs[0]["signature_hash"], legacy[0]["signature_hash"]);
            assert_eq!(defs[0]["body_hash"], legacy[0]["body_hash"]);
            if mode == ReadMode::Diff {
                assert!(trusted);
            }
            if mode == ReadMode::Index {
                assert_eq!(defs[0]["node_start"], 2);
            }
        }
        for (before, line) in [
            ("static state_t previous\n", 2),
            ("static __always_inline __init;\n", 2),
            (
                "static __always_inline __init\n/* another declaration */\n",
                3,
            ),
            ("static __always_inline __init\n\n", 3),
            ("static __always_inline __init\n#ifdef OTHER\n", 3),
        ] {
            let end = if before.contains("#ifdef") {
                "#endif\n"
            } else {
                ""
            };
            let source = format!("{before}void align_mod(void) {{}}\n{end}");
            let defs = definitions(source.as_bytes(), "c").unwrap().0;
            assert_eq!(defs.len(), 1, "{source}");
            assert_eq!(
                defs[0]["range"],
                json!({"start_line":line,"end_line":line}),
                "{source}"
            );
        }
    }

    #[test]
    fn recovers_annotated_and_pointer_returning_functions_without_naming_macros() {
        let src = b"static int (*pick_slot(void))(int) { return slot; }\nvoid BOARD_ATTR boot_queue(void)\n{\n\tlist_for_each_entry(p, q, link) { handle(p); }\n}\n";
        let (defs, _) = definitions(src, "c").unwrap();
        assert_eq!(defs.len(), 2);
        assert_eq!(defs[0]["qualified_name"], "pick_slot");
        assert_eq!(defs[1]["qualified_name"], "boot_queue");
        assert_eq!(defs[1]["range"], json!({"start_line":2,"end_line":5}));
        assert!(defs
            .iter()
            .all(|s| s["body_hash"].is_string() && s["signature_hash"].is_string()));
        let cpp = b"class Queue { public: int size() const API_NOEXCEPT { return 0; } };\n";
        assert_eq!(
            definitions(cpp, "cpp")
                .unwrap()
                .0
                .iter()
                .map(|d| &d["qualified_name"])
                .collect::<Vec<_>>(),
            ["Queue.size"]
        );
    }

    fn names(src: &[u8], lang: &str) -> Vec<String> {
        definitions(src, lang)
            .unwrap()
            .0
            .into_iter()
            .filter(|d| d["kind"] == "function")
            .map(|d| d["qualified_name"].as_str().unwrap().into())
            .collect()
    }

    #[test]
    fn incomplete_body_cannot_swallow_the_next_definition() {
        for (head, following) in [
            ("int drain(int n)", "static int depth(void)"),
            ("void QUEUE_FLASH_ATTR drain(void)", "slot_t depth(void)"),
            ("int drain(int n)", "    unsigned long depth(void)"),
        ] {
            let src = format!("{head}\n{{\n\tif (ready) {{\n\t\tstep();\n\treturn;\n}}\n{following}\n{{\n\treturn 1;\n}}\nstatic int tail(void) {{ return 2; }}\n");
            assert!(names(src.as_bytes(), "c").is_empty(), "{head}, {following}");
            assert!(!definitions_for_diff(src.as_bytes(), "c").unwrap().1);
        }
        let local = b"void Ring::advance() DECL_OVERRIDE\n{\n\tstruct Local { int next() { return 2; } };\n\tLocal s;\n\tvisit(s.next());\n}\n";
        assert_eq!(names(local, "cpp"), ["Ring.advance"]);
        assert!(definitions_for_diff(local, "cpp").unwrap().1);
    }

    #[test]
    fn clipped_body_leaves_statements_at_file_scope() {
        let src = b"QUEUE_API int update(void) {\n\tint n;\n\tTRY_SLOT {\n\t\tn = poll();\n\t}\n\tCATCH_SLOT(n = recover();)\n\treturn n;\n}\nint after(void) { return 1; }\n";
        assert_eq!(names(src, "c"), ["after"]);
        assert!(!definitions_for_diff(src, "c").unwrap().1);
    }

    #[test]
    fn a_stray_file_scope_brace_rejects_only_a_recovered_body() {
        let src = "int peek_slot(int n) { return lookup(n, struct slot, key); }\n";
        assert_eq!(names(src.as_bytes(), "c"), ["peek_slot"]);
        let stray = format!("{src}}}\n");
        assert!(names(stray.as_bytes(), "c").is_empty());
        assert!(!definitions_for_diff(stray.as_bytes(), "c").unwrap().1);
        assert_eq!(
            names(b"int peek_slot(void) { return 0; }\n}\n", "c"),
            ["peek_slot"]
        );
    }

    #[test]
    fn broken_bodies_cannot_claim_the_next_top_level_header() {
        let cases = [
            ("c", r"static int gather(int n)
{
#ifdef SLOT_LIMIT
    check(n); {
#else
    if (n) {
#endif
        ++n;
    }
}
** Note that if a slot is pending, it can still be read
void seal(int n)
{
    record(n);
}
"),
            ("c", "int tally(int n)\n{\n\tif (n) {\n\t\tmark(n);\n\treturn n;\n}\n/* another entry */\n#define LOCAL_NR 1\nSYSCALL_DEFINE1(take_slot, int, slot)\n{\n\treturn slot;\n}\n"),
            ("cpp", "int tally(int n)\n{\n\twhile (n) {\n\t\t--n;\n\treturn n;\n}\nclass Queue {\npublic:\n\tint size() { return 2; }\n};\n"),
            ("c", "int tally(int n)\n{\n\tif (n) {\n\t\tmark(n);\n\treturn n;\n}\nslot_t next_slot(void) { return head; }\n"),
        ];
        for (lang, src) in cases {
            assert!(names(src.as_bytes(), lang).is_empty(), "{src}");
            assert_eq!(
                definitions_for_diff(src.as_bytes(), lang).unwrap(),
                (vec![], false)
            );
        }
    }

    #[test]
    fn comments_after_a_global_attribute_belong_to_neither_range_nor_signature() {
        for comment in ["/* flush pending slots */", "// NOLINTNEXTLINE(slot-check)"] {
            let parse = |attr: &str| {
                let src = format!("static int slot{attr};\n{comment}\nint flush_slot(void)\n{{\n\treturn slot;\n}}\n");
                definitions(src.as_bytes(), "c").unwrap().0
            };
            let defs = parse(" __attribute__((unused))");
            assert_eq!(defs.len(), 1);
            assert_eq!(defs[0]["range"], json!({"start_line":3,"end_line":6}));
            assert_eq!(defs, parse(""));
        }
    }

    #[test]
    fn uppercase_function_with_conditional_else_keeps_its_whole_body() {
        let src = b"static void TRACE(int mode)\n{\n#if ENABLED > 1\n if (mode == 1) { emit(); }\n#if IS_ENABLED(EXTRA)\n else if (mode == 2) { alternate(); }\n#endif\n#endif\n}\nvoid after(void) {}\n";
        let (functions, complete) = definitions(src, "c").unwrap();
        assert!(!complete);
        assert_eq!(functions.len(), 2, "{functions:?}");
        assert_eq!(functions[0]["qualified_name"], "TRACE");
        assert_eq!(functions[0]["range"], json!({"start_line":1,"end_line":9}));
        assert_eq!(functions[1]["qualified_name"], "after");
        assert!(!definitions_for_diff(src, "c").unwrap().1);
        assert_eq!(
            definitions_for_index(src, "c").unwrap().0[0]["qualified_name"],
            "TRACE"
        );
        let tree = parser("c").unwrap().parse(src, None).unwrap();
        let found: Vec<_> = locations(tree.root_node(), src, "c").collect();
        assert_eq!(found, [("TRACE".into(), 1, 9), ("after".into(), 10, 10)]);
    }

    #[test]
    fn uppercase_annotations_are_not_recovered_as_functions() {
        let src =
            b"static Guard guard SLOT_GUARDED_BY(slot_lock) {};\nint UPPER(void) { return 1; }\n";
        assert_eq!(names(src, "c"), ["UPPER"]);
    }

    #[test]
    fn exported_pointer_factories_are_named_by_the_inner_declarator() {
        for ty in ["handle_t", "size_t", "uint32_t", "int"] {
            let src =
                format!("SLOT_API {ty} (*pick_slot(int index))(int) {{ return slots[index]; }}\n");
            assert_eq!(names(src.as_bytes(), "c"), ["pick_slot"], "{ty}");
        }
    }

    #[test]
    fn previous_attributes_are_outside_the_function_range_and_signature() {
        let parse = |attr: &str, name: &str| {
            let src = format!("static u8 {name}[8] __attribute__(({attr}));\n\nvoid flush_slot(void)\n{{\n\tdrain();\n}}\n");
            definitions(src.as_bytes(), "c").unwrap().0
        };
        let a = parse("used", "slot_a");
        let b = parse("aligned(8)", "slot_b");
        assert_eq!(a.len(), 1);
        assert_eq!(a, b);
        assert_eq!(a[0]["range"], json!({"start_line":3,"end_line":6}));
        assert!(a[0]["signature_hash"].is_string());
    }

    #[test]
    fn a_type_body_absorbed_from_a_previous_declaration_invalidates_the_range() {
        let src = b"struct context {\n\tint slot;\n}\nstatic int load(struct context *c)\n{\n\treturn c->slot;\n}\n";
        assert!(names(src, "c").is_empty());
        assert!(!definitions_for_diff(src, "c").unwrap().1);
    }

    #[test]
    fn recovery_requires_a_type_and_a_non_keyword_name() {
        let untyped = b"class Queue {\n\tdeclare_slots()\npublic:\n\tSLOT_METHOD(Ready)\n\tvoid wake() { count++; }\n};\n";
        let tree = parser("cpp").unwrap().parse(untyped, None).unwrap();
        let mut nodes = vec![tree.root_node()];
        let mut found_untyped = false;
        while let Some(n) = nodes.pop() {
            if n.kind() == "function_definition"
                && n.has_error()
                && n.child_by_field_name("type").is_none()
            {
                found_untyped = true;
            }
            nodes.extend(n.named_children(&mut n.walk()));
        }
        assert!(found_untyped);
        assert!(names(untyped, "cpp").is_empty());
        let kw = b"else if(slot == 0 && ready(slot)) { release(); }\n";
        let tree = parser("c").unwrap().parse(kw, None).unwrap();
        let candidate = tree.root_node().named_child(0).unwrap();
        assert_eq!(
            candidate.kind(),
            "function_definition",
            "{}",
            tree.root_node().to_sexp()
        );
        assert!(candidate.has_error());
        let id = declarator_id(candidate.child_by_field_name("declarator").unwrap()).unwrap();
        assert_eq!(&kw[id.byte_range()], b"if");
        assert!(names(kw, "c").is_empty());
        assert!(keyword(b"if") && keyword(b"size_t"));
        assert_eq!(
            names(b"void QUEUE_FLASH_ATTR boot(void) { start(); }\n", "c"),
            ["boot"]
        );
        let split = b"void QUEUE_FLASH_ATTR boot(void)\n{\n\tstart();\n}\nvoid QUEUE_FLASH_ATTR\nlater(void)\n{\n\tstop();\n}\n";
        let defs = definitions(split, "c").unwrap().0;
        assert_eq!(
            defs.iter()
                .map(|d| (&d["qualified_name"], &d["range"]))
                .collect::<Vec<_>>(),
            [(&json!("boot"), &json!({"start_line":1,"end_line":4}))]
        );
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
