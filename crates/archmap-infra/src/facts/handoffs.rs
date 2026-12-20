//! C calls missed by the indexer and transfers through function values. Only direct
//! calls join the traversal graph. Both kinds use the merged caller's graph identity.
use super::{c_family::TOKEN, Function, Index};
use crate::first_map::{registrations, RegistrationSite};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        LazyLock,
    },
};
use tree_sitter::{Node, Parser};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandoffSite {
    Registrar,
    Argument,
    Value,
    Dispatch,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(tag = "kind", rename = "hands_off")]
pub struct HandoffEdge {
    pub from: String,
    pub to: String,
    pub site: HandoffSite,
    pub evidence: HandoffEvidence,
    pub file: String,
    pub line: u64,
    pub via: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandoffEvidence {
    Adapter,
}

#[derive(Default)]
pub(super) struct Additions {
    pub calls: BTreeSet<(String, String)>,
    /// First call site for a recovered or disputed Rust edge.
    pub rust_sites: HashMap<(String, String), super::rust_calls::Evidence>,
    pub hands_off: Vec<HandoffEdge>,
    pub exports: BTreeMap<String, String>,
}

impl Index {
    pub fn adapter_calls(&self) -> Result<&BTreeSet<(String, String)>, String> {
        Ok(&self.calls()?.additions.calls)
    }
    pub(crate) fn exported_functions(&self) -> Result<&BTreeMap<String, String>, String> {
        Ok(&self.calls()?.additions.exports)
    }
    pub fn hands_off(&self) -> Result<&[HandoffEdge], String> {
        Ok(&self.calls()?.additions.hands_off)
    }
}

fn keyword(s: &str) -> bool {
    matches!(
        s,
        "auto"
            | "break"
            | "case"
            | "char"
            | "const"
            | "continue"
            | "default"
            | "do"
            | "double"
            | "else"
            | "enum"
            | "extern"
            | "float"
            | "for"
            | "goto"
            | "if"
            | "inline"
            | "int"
            | "long"
            | "register"
            | "restrict"
            | "return"
            | "short"
            | "signed"
            | "sizeof"
            | "static"
            | "struct"
            | "switch"
            | "typedef"
            | "typeof"
            | "__typeof__"
            | "union"
            | "unsigned"
            | "void"
            | "volatile"
            | "while"
            | "bool"
            | "_Bool"
            | "_Atomic"
            | "_Alignof"
    )
}
fn excluded(s: &str) -> bool {
    matches!(
        s,
        "container_of"
            | "timer_container_of"
            | "from_timer"
            | "offsetof"
            | "offsetofend"
            | "sizeof_field"
            | "typeof_member"
            | "FIELD_SIZEOF"
            | "list_entry"
            | "list_first_entry"
            | "list_last_entry"
            | "list_next_entry"
            | "list_prev_entry"
            | "list_entry_rcu"
            | "hlist_entry"
            | "hlist_entry_safe"
            | "rb_entry"
            | "rb_entry_safe"
            | "container_of_const"
            | "sizeof"
            | "typeof"
            | "__typeof__"
    ) || s.starts_with("static_call")
        || s.starts_with("DEFINE_STATIC_CALL")
}

fn text<'a>(node: Node<'_>, src: &'a [u8]) -> &'a str {
    node.utf8_text(src).unwrap_or_default()
}

fn callee<'a>(args: Node<'_>, src: &'a [u8]) -> Option<&'a str> {
    let call = args.parent()?;
    if let Some(function) = call.child_by_field_name("function") {
        return Some(text(function, src));
    }
    // C++ direct initialization (std::thread worker(callback)) has an
    // init_declarator in place of a call_expression.
    if call.kind() == "init_declarator" {
        let declaration = call.parent()?;
        if declaration.kind() == "declaration" {
            return std::str::from_utf8(src.get(declaration.start_byte()..args.start_byte())?)
                .ok()
                .map(str::trim);
        }
    }
    None
}

/// An identifier must itself supply the value. A comparison, member selection,
/// subscript or call around it changes the meaning of the enclosing expression.
fn value_site(
    node: Node<'_>,
    src: &[u8],
    c: bool,
    slots: &mut HashMap<String, Option<Vec<usize>>>,
) -> Option<(HandoffSite, String)> {
    let mut child = node;
    let mut result = None;
    for parent in std::iter::successors(node.parent(), |n| n.parent()) {
        match parent.kind() {
            "compound_statement" | "function_definition" => break,
            "sizeof_expression" | "alignof_expression" | "type_descriptor" => return None,
            "argument_list" => {
                let name = callee(parent, src)?;
                if excluded(name) {
                    return None;
                }
                if result.is_none() {
                    let rule = slots
                        .entry(name.to_owned())
                        .or_insert_with(|| crate::scanner::handoff_slots(&format!("{name}(")));
                    let mut cursor = parent.walk();
                    let pos = parent
                        .named_children(&mut cursor)
                        .filter(|n| !n.is_extra())
                        .position(|n| n == child)?;
                    let site = match rule {
                        Some(indices) if indices.contains(&pos) => HandoffSite::Registrar,
                        Some(_) => return None,
                        None if c
                            && parent
                                .parent()
                                .and_then(|p| p.child_by_field_name("function"))
                                .is_some_and(|f| f.kind() == "identifier") =>
                        {
                            HandoffSite::Argument
                        }
                        None if c => HandoffSite::Value,
                        None => return None,
                    };
                    result = Some((
                        site,
                        if site == HandoffSite::Value {
                            String::new()
                        } else {
                            name.to_owned()
                        },
                    ));
                }
            }
            _ if result.is_some() => {}
            "parenthesized_expression" => {}
            "pointer_expression"
                if parent
                    .child_by_field_name("operator")
                    .is_some_and(|op| op.kind() == "&") => {}
            "cast_expression" if parent.child_by_field_name("value") == Some(child) => {}
            "conditional_expression" if parent.child_by_field_name("condition") != Some(child) => {
                if !c {
                    return None;
                }
                result = Some((HandoffSite::Value, String::new()));
            }
            "assignment_expression"
                if parent.child_by_field_name("right") == Some(child)
                    && parent
                        .child_by_field_name("operator")
                        .is_some_and(|op| op.kind() == "=") =>
            {
                if !c
                    || (parent
                        .parent()
                        .is_some_and(|n| n.kind() == "expression_statement")
                        && parent
                            .child_by_field_name("left")
                            .is_some_and(|n| n.kind() == "field_expression")
                        && matches!(child.kind(), "identifier" | "pointer_expression"))
                {
                    return None;
                }
                result = Some((HandoffSite::Value, String::new()));
            }
            "initializer_pair"
                if c && parent.child_by_field_name("value") == Some(child)
                    && !parent
                        .child_by_field_name("designator")
                        .is_some_and(|d| d.kind() == "field_designator") =>
            {
                result = Some((HandoffSite::Value, String::new()));
            }
            "initializer_list" | "return_statement" | "init_declarator" if c => {
                if parent.kind() == "init_declarator"
                    && parent.child_by_field_name("value") != Some(child)
                {
                    return None;
                }
                result = Some((HandoffSite::Value, String::new()));
            }
            _ => return None,
        }
        child = parent;
    }
    result
}

#[derive(Default)]
struct Sites {
    private: HashSet<String>,
    enumerators: HashSet<String>,
    calls: BTreeSet<(usize, String)>,
    values: Vec<(usize, String, u64, HandoffSite, String)>,
    tables: Vec<(String, String, String)>,
    exports: Vec<(String, String)>,
    dispatch: Vec<(usize, String, String, u64)>,
}

fn pointer_type<'a>(node: Node<'_>, name: &str, src: &'a [u8]) -> Option<&'a str> {
    let at = node.start_byte();
    for scope in std::iter::successors(node.parent(), |n| n.parent()) {
        let container = match scope.kind() {
            "compound_statement" | "for_statement" => scope,
            "function_definition" => scope
                .child_by_field_name("declarator")
                .and_then(registrations::declared_name)?
                .parent()?
                .child_by_field_name("parameters")?,
            _ => continue,
        };
        let mut cursor = container.walk();
        for decl in container
            .named_children(&mut cursor)
            .take_while(|n| n.start_byte() < at)
            .filter(|n| matches!(n.kind(), "declaration" | "parameter_declaration"))
        {
            let mut fields = decl.walk();
            for d in decl.children_by_field_name("declarator", &mut fields) {
                if registrations::declared_name(d).is_some_and(|n| text(n, src) == name) {
                    let d = if d.kind() == "init_declarator" {
                        d.child_by_field_name("declarator")?
                    } else {
                        d
                    };
                    let ty = decl.child_by_field_name("type")?;
                    if d.kind() != "pointer_declarator" || ty.kind() != "struct_specifier" {
                        return None;
                    }
                    return Some(text(ty.child_by_field_name("name")?, src));
                }
            }
        }
    }
    None
}

fn dispatch<'a>(node: Node<'_>, src: &'a [u8]) -> Option<(&'a str, &'a str)> {
    let parent = node.parent()?;
    match parent.kind() {
        "call_expression" if parent.child_by_field_name("function") == Some(node) => {}
        "argument_list"
            if parent.named_child(0) == Some(node)
                && callee(parent, src)?.starts_with("INDIRECT_CALL_") => {}
        _ => return None,
    }
    if node.child_by_field_name("operator")?.kind() != "->" {
        return None;
    }
    let receiver = node.child_by_field_name("argument")?;
    if receiver.kind() != "identifier" {
        return None;
    }
    let ty = pointer_type(node, text(receiver, src), src)?;
    if crate::scanner::generic_carrier(ty) {
        return None;
    }
    Some((ty, text(node.child_by_field_name("field")?, src)))
}

// Linux's inline dst_input/dst_output wrappers can live outside a scoped
// checkout. Require both the packet type at the call and an actual assignment
// to the corresponding embedded destination. These remain possible dispatches,
// never direct calls. The project supplies the target names.
const ROUTE: &str = "rtable.dst";

fn route_assignment(node: Node<'_>, src: &[u8]) -> Option<()> {
    let lhs = node.child_by_field_name("left")?;
    if lhs.kind() != "field_expression"
        || lhs.child_by_field_name("operator")?.kind() != "."
        || !matches!(
            text(lhs.child_by_field_name("field")?, src),
            "input" | "output"
        )
    {
        return None;
    }
    let dst = lhs.child_by_field_name("argument")?;
    let object = dst.child_by_field_name("argument")?;
    (dst.kind() == "field_expression"
        && dst.child_by_field_name("operator")?.kind() == "->"
        && text(dst.child_by_field_name("field")?, src) == "dst"
        && object.kind() == "identifier"
        && pointer_type(node, text(object, src), src)? == "rtable")
        .then_some(())
}

fn route_dispatch<'a>(node: Node<'_>, src: &'a [u8]) -> Option<(&'a str, &'static str)> {
    let callee = node.child_by_field_name("function")?;
    if callee.kind() != "identifier" {
        return None;
    }
    let name = text(callee, src);
    let (field, arity) = match name {
        "dst_input" => ("input", 1),
        "dst_output" => ("output", 3),
        _ => return None,
    };
    let args = node.child_by_field_name("arguments")?;
    let packet = args.named_child(arity - 1)?;
    (args.named_child_count() == arity
        && packet.kind() == "identifier"
        && pointer_type(node, text(packet, src), src)? == "sk_buff"
        && !registrations::shadowed(callee, src, name))
    .then_some((name, field))
}

struct FileReader<'a> {
    defs: &'a [Function],
    linked: &'a HashMap<(&'a str, &'a str), usize>,
    names: &'a HashSet<&'a str>,
}

/// Use the first branch for brace accounting: alternative arms can open the same block.
fn body_span(
    bytes: &str,
    parsed: Option<std::ops::Range<usize>>,
) -> Option<std::ops::Range<usize>> {
    if let Some(body) = &parsed {
        // Conditional branches can form independent braces in the original source.
        if !bytes[body.clone()].contains('#') {
            return Some(body.start + 1..body.end - 1);
        }
    }
    let mut tokens = TOKEN.find_iter(bytes);
    let open = if let Some(body) = parsed {
        tokens.find(|m| m.start() == body.start)?
    } else {
        let (mut parens, mut braces) = (0_usize, 0_usize);
        let (mut parameters, mut members) = (false, false);
        let mut last = "";
        tokens.find(|m| {
            let w = m.as_str();
            if w.starts_with("/*") || w.starts_with("//") || w.trim_start().starts_with('#') {
                return false;
            }
            match w {
                "(" => parens += 1,
                ")" => {
                    parens = parens.saturating_sub(1);
                    parameters |= parens == 0 && braces == 0;
                }
                ":" if parameters && braces == 0 && parens == 0 => members = true,
                "{" if parameters
                    && parens == 0
                    && braces == 0
                    && (!members || matches!(last, ")" | "}")) =>
                {
                    return true
                }
                "{" => braces += 1,
                "}" => braces = braces.saturating_sub(1),
                _ => {}
            }
            last = w;
            false
        })?
    };
    let mut alternatives = Vec::new();
    let mut depth = 1;
    for token in tokens {
        let word = token.as_str().trim_start();
        if let Some(directive) = word.strip_prefix('#') {
            match directive
                .trim_start()
                .split(|c: char| !c.is_ascii_alphabetic())
                .next()
            {
                Some("if" | "ifdef" | "ifndef") => alternatives.push(false),
                Some("else" | "elif") => {
                    if let Some(later) = alternatives.last_mut() {
                        *later = true;
                    }
                }
                Some("endif") => {
                    alternatives.pop();
                }
                _ => {}
            }
        } else if !alternatives.contains(&true) {
            match word {
                "{" => depth += 1,
                "}" => {
                    depth -= 1;
                    if depth == 0 {
                        let end = if alternatives.is_empty() {
                            token.start()
                        } else {
                            bytes.len()
                        };
                        return Some(open.end()..end);
                    }
                }
                _ => {}
            }
        }
    }
    Some(open.end()..bytes.len())
}

static CXX_HEADER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?m)^\s*(?:template\s*<|namespace\s+\w*\s*\{|class\s+\w+[^;(\n]*$|extern\s+"C\+\+")"#,
    )
    .unwrap()
});

fn cxx_header(source: &str, ranges: &[&Function]) -> bool {
    static HEADER_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r#"(?m)/\*(?s:.*?)(?:\*/|\z)|//[^\r\n]*|"(?:\\[\s\S]|[^"\\])*"|"#,
            r#"'(?:\\[^\r\n]|[^'\\\r\n])*'|^[\t ]*#(?:\\\r?\n|[^\r\n])*|"#,
            r"\b[0-9](?:[eEpP][+-]|[\w.]|'[A-Za-z0-9_])*",
        ))
        .unwrap()
    });
    static CXX_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"\w::\w|\bclass\s+\w+\s*[\{:]|\btemplate\s*<|\bnamespace\b|extern\s+"C\+\+""#)
            .unwrap()
    });
    let blank = |bytes: &mut [u8]| {
        for b in bytes {
            if !matches!(b, b'\r' | b'\n') {
                *b = b' ';
            }
        }
    };
    let mut code = source.as_bytes().to_vec();
    let mut literals = Vec::new();
    for token in HEADER_TOKEN.find_iter(source) {
        let word = token.as_str();
        if word.starts_with("//") || word.starts_with("/*") {
            blank(&mut code[token.range()]);
        } else if word.starts_with(['"', '\'']) && word != "\"C++\"" {
            literals.push(token.range());
        }
    }
    if CXX_HEADER.is_match(std::str::from_utf8(&code).unwrap()) {
        return true;
    }
    if !ranges
        .iter()
        .any(|f| f.kind != "function" || f.name.contains('.'))
    {
        return false;
    }
    for literal in literals {
        blank(&mut code[literal]);
    }
    CXX_TOKEN.is_match(std::str::from_utf8(&code).unwrap())
}

fn body_name(mut decl: Node<'_>) -> Option<Node<'_>> {
    loop {
        match decl.kind() {
            "identifier" | "type_identifier" | "field_identifier" => return Some(decl),
            "qualified_identifier" => decl = decl.child_by_field_name("name")?,
            "parenthesized_declarator" => decl = decl.named_child(0)?,
            _ => decl = decl.child_by_field_name("declarator")?,
        }
    }
}

/// Match by declarator and source range. Iterator macros parsed as nested functions
/// cannot provide the enclosing function's body.
fn parsed_bodies<'a>(
    root: Node<'_>,
    src: &'a [u8],
) -> HashMap<&'a str, Vec<(usize, std::ops::Range<usize>)>> {
    let mut bodies = HashMap::<_, Vec<_>>::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if node.kind() == "function_definition" {
            if let (Some(name), Some(body)) = (
                node.child_by_field_name("declarator").and_then(body_name),
                node.child_by_field_name("body"),
            ) {
                let span = body.byte_range();
                if body.kind() == "compound_statement"
                    && src.get(span.start) == Some(&b'{')
                    && src.get(span.end.saturating_sub(1)) == Some(&b'}')
                {
                    bodies
                        .entry(text(name, src))
                        .or_default()
                        .push((node.start_byte(), span));
                }
            }
        } else {
            pending.extend(node.named_children(&mut node.walk()));
        }
    }
    bodies
}

impl FileReader<'_> {
    fn read(&self, file: &str, source: &str, ids: &[usize]) -> Result<Sites, String> {
        let mut sites = Sites::default();
        let mut owners = vec![None; source.lines().count() + 1];
        let mut shared_line = HashSet::new();
        let mut ranges = ids
            .iter()
            .map(|&i| &self.defs[i])
            .filter(|f| matches!(f.kind.as_str(), "function" | "method" | "constructor"))
            .collect::<Vec<_>>();
        let c = file.ends_with(".c") || (file.ends_with(".h") && !cxx_header(source, &ranges));
        let scan = c || crate::scanner::has_handoff_registrar(source);
        let src = source.as_bytes();
        let tree = if scan {
            let view = registrations::without_conditions(src);
            let mut parser = Parser::new();
            parser
                .set_language(
                    &if c {
                        tree_sitter_c::LANGUAGE
                    } else {
                        tree_sitter_cpp::LANGUAGE
                    }
                    .into(),
                )
                .map_err(|e| e.to_string())?;
            Some(
                parser
                    .parse(view.as_ref(), None)
                    .ok_or_else(|| format!("Could not parse {file}"))?,
            )
        } else {
            None
        };
        let bodies = tree
            .as_ref()
            .map(|t| parsed_bodies(t.root_node(), src))
            .unwrap_or_default();
        ranges.sort_by_key(|f| std::cmp::Reverse(f.end_line.saturating_sub(f.line)));
        let mut starts = vec![0];
        starts.extend(source.match_indices('\n').map(|(i, _)| i + 1));
        for f in &ranges {
            let name = f.name.as_str();
            let Some(&id) = self.linked.get(&(file, name)) else {
                continue;
            };
            let start = f.line as usize;
            if start == 0 || start >= owners.len() {
                continue;
            }
            let end = (f.end_line.max(f.line) as usize).min(owners.len() - 1);
            let bytes =
                &source[starts[start - 1]..starts.get(end).copied().unwrap_or(source.len())];
            let offset = starts[start - 1];
            let parsed = bodies
                .get(name.rsplit('.').next().unwrap_or(name))
                .and_then(|list| {
                    list.iter()
                        .filter(|(at, body)| *at >= offset && body.end <= offset + bytes.len())
                        .min_by_key(|(at, _)| *at)
                        .map(|(_, body)| body.start - offset..body.end - offset)
                });
            let span = body_span(bytes, parsed);
            let header = &bytes[..span.as_ref().map_or(bytes.len(), |r| r.start)];
            if TOKEN
                .find_iter(header)
                .any(|token| matches!(token.as_str(), "static" | "STATIC"))
            {
                sites.private.insert(name.to_owned());
            }
            let Some(span) = span else { continue };
            let head = starts[start - 1] + span.start;
            let tail = starts[start - 1] + span.end;
            let end = starts.partition_point(|&offset| offset <= tail).min(end);
            for (line, owner) in owners[start..=end].iter_mut().enumerate() {
                if owner.is_some_and(|(prior, _, _)| prior != id) {
                    shared_line.insert(start + line);
                }
                *owner = Some((id, head, tail));
            }
        }
        let Some(tree) = tree else { return Ok(sites) };
        let root = tree.root_node();
        let owner_at = |node: Node<'_>, line: usize, start: usize, end: usize| {
            let &(id, head, tail) = owners.get(line)?.as_ref()?;
            if shared_line.contains(&line) {
                for def in std::iter::successors(Some(node), |n| n.parent())
                    .filter(|n| n.kind() == "function_definition")
                {
                    let Some(name) = def
                        .child_by_field_name("declarator")
                        .and_then(registrations::declared_name)
                    else {
                        continue;
                    };
                    if let Some(&id) = self.linked.get(&(file, text(name, src))) {
                        let body = def.child_by_field_name("body")?;
                        return (start > body.start_byte() && end <= body.end_byte()).then_some(id);
                    }
                }
            }
            (start >= head && end <= tail).then_some(id)
        };
        let globals = registrations::file_globals(root, src);
        let mut blocked = HashSet::new();
        let mut cursor = tree.walk();
        loop {
            let n = cursor.node();
            match n.kind() {
                "enumerator" if c => {
                    if let Some(name) = n.child_by_field_name("name") {
                        sites.enumerators.insert(text(name, src).to_owned());
                    }
                }
                "field_declaration" | "preproc_def" | "preproc_function_def" => {
                    let mut fields = n.walk();
                    for d in n.children_by_field_name("declarator", &mut fields) {
                        let id =
                            std::iter::successors(Some(d), |n| n.child_by_field_name("declarator"))
                                .last()
                                .unwrap();
                        blocked.insert(text(id, src));
                    }
                    if let Some(id) = n.child_by_field_name("name") {
                        blocked.insert(text(id, src));
                    }
                }
                "assignment_expression" if c && route_assignment(n, src).is_some() => {
                    if let Some((name, reg)) =
                        registrations::binding(n, src, file, &ranges, &globals)
                    {
                        sites.tables.push((ROUTE.into(), reg.field, name.into()));
                    }
                }
                "call_expression" if c => {
                    if let Some((name, field)) = route_dispatch(n, src) {
                        let line = n.start_position().row + 1;
                        if !self.linked.contains_key(&(file, name)) && !globals.contains_key(name) {
                            if let Some(id) = owner_at(n, line, n.start_byte(), n.end_byte()) {
                                sites
                                    .dispatch
                                    .push((id, ROUTE.into(), field.into(), line as u64));
                            }
                        }
                    }
                }
                "initializer_pair" if c => {
                    if let Some((name, reg)) =
                        registrations::binding(n, src, file, &ranges, &globals)
                    {
                        if let RegistrationSite::Table { ty: Some(ty), .. } = reg.site {
                            sites.tables.push((ty, reg.field, name.to_owned()));
                        }
                    }
                }
                "field_expression" if c => {
                    let line = n.start_position().row + 1;
                    if let Some(id) = owner_at(n, line, n.start_byte(), n.end_byte()) {
                        if let Some((ty, field)) = dispatch(n, src) {
                            sites
                                .dispatch
                                .push((id, ty.into(), field.into(), line as u64));
                        }
                    }
                }
                _ => {}
            }
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    break;
                }
            }
            if cursor.node() == root {
                break;
            }
        }

        let mut slots = HashMap::new();
        let mut line = 1;
        let mut tokens = TOKEN
            .find_iter(source)
            .filter(|m| {
                let s = m.as_str().trim_start();
                !(s.starts_with('#') || s.starts_with("//") || s.starts_with("/*"))
            })
            .peekable();
        let mut prev = "";
        while let Some(token) = tokens.next() {
            let before = prev;
            let w = token.as_str();
            prev = w;
            if c && matches!(w, "EXPORT_SYMBOL" | "EXPORT_SYMBOL_GPL") {
                static SYMBOL: LazyLock<Regex> =
                    LazyLock::new(|| Regex::new(r"^\s*\(\s*(\w+)\s*\)\s*;").unwrap());
                let line = starts.partition_point(|&offset| offset <= token.start());
                if owners.get(line) == Some(&None) {
                    if let Some(name) = SYMBOL
                        .captures(&source[token.end()..])
                        .and_then(|m| m.get(1))
                    {
                        if self.linked.contains_key(&(file, name.as_str())) {
                            sites.exports.push((name.as_str().into(), w.into()));
                        }
                    }
                }
            }
            if !self.names.contains(w)
                || keyword(w)
                || matches!(before, "." | "->" | "::" | "struct" | "union" | "enum")
            {
                continue;
            }
            while line < starts.len() && starts[line] <= token.start() {
                line += 1;
            }
            let Some(n) = root.descendant_for_byte_range(token.start(), token.end()) else {
                continue;
            };
            let Some(id) = owner_at(n, line, token.start(), token.end()) else {
                continue;
            };
            if self.defs[id].name.rsplit('.').next() == Some(w) {
                continue;
            }
            if tokens.peek().is_some_and(|m| m.as_str() == "(") {
                if c && (!blocked.contains(w) || self.linked.contains_key(&(file, w)))
                    && globals.get(w) != Some(&registrations::Global::Object)
                    && !registrations::shadowed(n, src, w)
                {
                    sites.calls.insert((id, w.to_owned()));
                }
                continue;
            }
            if blocked.contains(w) || globals.contains_key(w) {
                continue;
            }
            if n.kind() != "identifier" || registrations::shadowed(n, src, w) {
                continue;
            }
            if let Some((site, via)) = value_site(n, src, c, &mut slots) {
                sites
                    .values
                    .push((id, w.to_owned(), line as u64, site, via));
            }
        }
        Ok(sites)
    }
}

pub(super) fn collect(
    repo: &Path,
    defs: &[Function],
    rows: &[Value],
    cancel: &AtomicBool,
) -> Result<Additions, String> {
    let mut files = BTreeMap::<&str, Vec<usize>>::new();
    let mut linked = HashMap::new();
    let mut names = HashSet::new();
    let mut ambiguous = HashSet::new();
    for (i, f) in defs.iter().enumerate() {
        if !matches!(
            f.file.rsplit('.').next(),
            Some("c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hxx")
        ) {
            continue;
        }
        files.entry(&f.file).or_default().push(i);
        if f.line > 0
            && f.linked
            && !keyword(&f.name)
            && matches!(f.kind.as_str(), "function" | "method" | "constructor")
        {
            let key = (f.file.as_str(), f.name.as_str());
            if linked.insert(key, i).is_some() {
                ambiguous.insert(key);
            }
            names.insert(f.name.as_str());
        }
    }
    linked.retain(|key, _| !ambiguous.contains(key));
    let reader = FileReader {
        defs,
        linked: &linked,
        names: &names,
    };
    let files = files.into_iter().collect::<Vec<_>>();
    let read = crate::parallel::map(&files, |(file, ids)| {
        if cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".to_owned());
        }
        let path = super::safe_file(repo, file)?;
        if !path.is_file() || dunce::canonicalize(&path).map_err(|e| e.to_string())? != path {
            return Ok(Sites::default());
        }
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        reader.read(file, &String::from_utf8_lossy(&bytes), ids)
    });
    let sites = read.into_iter().collect::<Result<Vec<_>, _>>()?;
    let enumerators: HashSet<&str> = sites
        .iter()
        .flat_map(|s| s.enumerators.iter().map(String::as_str))
        .collect();
    let mut public = HashMap::<&str, Option<usize>>::new();
    for ((file, ids), s) in files.iter().zip(&sites) {
        for &id in ids {
            let f = &defs[id];
            if linked.get(&(*file, f.name.as_str())) == Some(&id) && !s.private.contains(&f.name) {
                public
                    .entry(&f.name)
                    .and_modify(|id| *id = None)
                    .or_insert(Some(id));
            }
        }
    }
    let resolve = |file: &str, name: &str| {
        linked
            .get(&(file, name))
            .copied()
            .or_else(|| public.get(name).copied().flatten())
    };
    let mut tables = HashMap::<(&str, &str), BTreeSet<usize>>::new();
    for ((file, _), s) in files.iter().zip(&sites) {
        for (ty, field, name) in &s.tables {
            if let Some(id) = resolve(file, name) {
                tables.entry((ty, field)).or_default().insert(id);
            }
        }
    }
    let short_names: HashMap<_, _> = defs
        .iter()
        .map(|f| (f.key.as_str(), f.name.rsplit('.').next().unwrap_or(&f.name)))
        .collect();
    let cbm: HashSet<_> = rows
        .iter()
        .filter_map(|row| Some((row[0].as_str()?, *short_names.get(row[1].as_str()?)?)))
        .collect();
    let mut added = Additions::default();
    let mut transfers = BTreeSet::new();
    for ((file, _), s) in files.iter().zip(&sites) {
        for (name, api) in &s.exports {
            if let Some(id) = resolve(file, name) {
                added.exports.insert(defs[id].key.clone(), api.clone());
            }
        }
        for (id, w) in &s.calls {
            if let Some(to) = resolve(file, w) {
                let from = &defs[*id].key;
                if !cbm.contains(&(from.as_str(), w.as_str())) {
                    added.calls.insert((from.clone(), defs[to].key.clone()));
                }
            }
        }
        let mut add = |from: usize, to: usize, line: u64, site: HandoffSite, via: &str| {
            if from != to {
                transfers.insert(HandoffEdge {
                    from: defs[from].key.clone(),
                    to: defs[to].key.clone(),
                    file: (*file).into(),
                    line,
                    site,
                    evidence: HandoffEvidence::Adapter,
                    via: via.into(),
                });
            }
        };
        let mut prototypes = None;
        for (from, w, line, site, via) in &s.values {
            let Some(to) = resolve(file, w) else { continue };
            if matches!(site, HandoffSite::Value | HandoffSite::Argument)
                && enumerators.contains(w.as_str())
                && !linked.contains_key(&(*file, w.as_str()))
                && (s.enumerators.contains(w)
                    || !prototypes
                        .get_or_insert_with(|| prototypes::visible(repo, file))
                        .contains(w))
            {
                continue;
            }
            add(*from, to, *line, *site, via);
        }
        for (id, ty, field, line) in &s.dispatch {
            for &to in tables.get(&(ty, field)).into_iter().flatten() {
                add(
                    *id,
                    to,
                    *line,
                    HandoffSite::Dispatch,
                    &format!("{ty}.{field}"),
                );
            }
        }
    }
    added.hands_off = transfers.into_iter().collect();
    Ok(added)
}

mod prototypes;

#[cfg(test)]
mod tests;
