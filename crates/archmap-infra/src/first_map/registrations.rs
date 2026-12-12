//! C designated initializers and assignments that hand a named function to an external caller.
use super::{Registration, RegistrationSite};
use crate::facts::Function;
use regex::bytes::Regex;
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    sync::LazyLock,
};
use tree_sitter::{Node, Parser};

fn text<'a>(node: Node<'_>, source: &'a [u8]) -> Option<&'a str> {
    node.utf8_text(source).ok()
}

pub(crate) fn declared_name(mut node: Node<'_>) -> Option<Node<'_>> {
    while !matches!(node.kind(), "identifier" | "type_identifier") {
        node = if node.kind() == "parenthesized_declarator" {
            node.named_child(0)?
        } else {
            node.child_by_field_name("declarator")?
        };
    }
    Some(node)
}

fn identifier<'a>(node: Node<'_>, source: &'a [u8]) -> Option<&'a str> {
    text(declared_name(node)?, source)
}

/// Kernel annotations after a declarator can leave the real declarator in an ERROR
/// sibling and the annotation in the declarator field (including for arrays).
fn object_name<'a>(init: Node<'_>, source: &'a [u8]) -> Option<&'a str> {
    let declarator = init.child_by_field_name("declarator")?;
    let name = identifier(declarator, source)?;
    if let Some(error) = init.prev_named_sibling().filter(|n| n.is_error()) {
        if let Some(original) = error.named_child(0).and_then(|n| identifier(n, source)) {
            if name.starts_with("__") || name.chars().all(|c| !c.is_ascii_lowercase()) {
                return Some(original);
            }
        }
    }
    Some(name)
}

/// The type and object enclosing this initializer. Array elements share their array's declaration.
fn table(node: Node<'_>, source: &[u8], owner: Option<&str>) -> RegistrationSite {
    let mut object = None;
    let mut ty = None;
    for parent in std::iter::successors(node.parent(), |n| n.parent()) {
        match parent.kind() {
            "init_declarator" => {
                object = object_name(parent, source);
            }
            "compound_literal_expression" | "declaration" => {
                ty = parent.child_by_field_name("type").and_then(|mut t| {
                    if t.kind() == "type_descriptor" {
                        t = t.child_by_field_name("type")?;
                    }
                    match t.child_by_field_name("name") {
                        Some(name) => text(name, source),
                        None if matches!(
                            t.kind(),
                            "struct_specifier" | "union_specifier" | "enum_specifier"
                        ) =>
                        {
                            None
                        }
                        None => text(t, source),
                    }
                });
                break;
            }
            "compound_statement" | "translation_unit" => break,
            _ => {}
        }
    }
    RegistrationSite::Table {
        ty: ty.map(str::to_owned),
        object: object.map(str::to_owned),
        owner: owner.map(str::to_owned),
    }
}

/// A pointer to a function is an object. In an actual function declarator the
/// identifier itself is immediately under the function_declarator.
fn variables<'a>(decl: Node<'_>, source: &'a [u8], before: usize) -> Vec<&'a str> {
    let mut cursor = decl.walk();
    decl.children_by_field_name("declarator", &mut cursor)
        .filter_map(declared_name)
        .filter(|id| {
            id.start_byte() < before
                && id
                    .parent()
                    .is_some_and(|p| p.kind() != "function_declarator")
        })
        .filter_map(|id| text(id, source))
        .collect()
}

pub(crate) fn shadowed(target: Node<'_>, source: &[u8], name: &str) -> bool {
    let at = target.start_byte();
    for scope in std::iter::successors(target.parent(), |n| n.parent()) {
        match scope.kind() {
            "compound_statement" | "for_statement" => {
                let mut cursor = scope.walk();
                if scope
                    .named_children(&mut cursor)
                    .take_while(|n| n.start_byte() < at)
                    .filter(|n| n.kind() == "declaration")
                    .any(|n| variables(n, source, at).contains(&name))
                {
                    return true;
                }
            }
            "function_definition" => {
                let parameters = scope
                    .child_by_field_name("declarator")
                    .and_then(declared_name)
                    .and_then(|id| id.parent())
                    .and_then(|p| p.child_by_field_name("parameters"));
                if parameters.is_some_and(|params| {
                    let mut cursor = params.walk();
                    let found = params
                        .named_children(&mut cursor)
                        .filter_map(|p| p.child_by_field_name("declarator"))
                        .any(|d| identifier(d, source) == Some(name));
                    found
                }) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// A bare declaration using a typedef from a header can declare either an object
/// or a function. In a static initializer only the function designator is a
/// valid constant. Explicit pointer variables remain objects even there.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Global {
    Object,
    ImportedType,
}

pub(crate) fn file_globals<'a>(root: Node<'_>, source: &'a [u8]) -> HashMap<&'a str, Global> {
    let mut functions = HashSet::new();
    let mut typedefs = HashMap::new();
    let mut cursor = root.walk();
    for decl in root.named_children(&mut cursor) {
        if decl.kind() == "function_definition" {
            if let Some(name) = decl
                .child_by_field_name("declarator")
                .and_then(|d| identifier(d, source))
            {
                functions.insert(name);
            }
        } else if decl.kind() == "type_definition" {
            let mut fields = decl.walk();
            for id in decl
                .children_by_field_name("declarator", &mut fields)
                .filter_map(declared_name)
            {
                if let Some(name) = text(id, source) {
                    typedefs.insert(
                        name,
                        id.parent()
                            .is_some_and(|p| p.kind() == "function_declarator"),
                    );
                }
            }
        }
    }
    let mut globals = HashMap::new();
    for decl in root
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "declaration")
    {
        let alias = decl
            .child_by_field_name("type")
            .filter(|t| t.kind() == "type_identifier")
            .and_then(|t| text(t, source));
        let mut fields = decl.walk();
        for declarator in decl.children_by_field_name("declarator", &mut fields) {
            let Some(id) = declared_name(declarator) else {
                continue;
            };
            let Some(name) = text(id, source) else {
                continue;
            };
            if functions.contains(name)
                || id
                    .parent()
                    .is_some_and(|p| p.kind() == "function_declarator")
            {
                continue;
            }
            let mut kind = Global::Object;
            if let Some(alias) = alias.filter(|_| id == declarator) {
                match typedefs.get(alias) {
                    Some(true) => continue,
                    Some(false) => {}
                    None => kind = Global::ImportedType,
                }
            }
            globals.insert(name, kind);
        }
    }
    globals
}

fn constant_table(node: Node<'_>, site: &RegistrationSite, source: &[u8]) -> bool {
    match site {
        RegistrationSite::Assignment { .. } => false,
        RegistrationSite::Table { owner: None, .. } => true,
        RegistrationSite::Table { .. } => std::iter::successors(node.parent(), |n| n.parent())
            .take_while(|n| n.kind() != "compound_statement")
            .find(|n| n.kind() == "declaration")
            .is_some_and(|decl| {
                let mut cursor = decl.walk();
                let is_static = decl.named_children(&mut cursor).any(|n| {
                    n.kind() == "storage_class_specifier" && text(n, source) == Some("static")
                });
                is_static
            }),
    }
}

pub(crate) fn binding<'a>(
    node: Node<'_>,
    source: &'a [u8],
    file: &str,
    functions: &[&Function],
    globals: &HashMap<&str, Global>,
) -> Option<(&'a str, Registration)> {
    let line = node.start_position().row as u64 + 1;
    let owner = || {
        functions
            .iter()
            .filter(|f| f.line <= line && line <= f.end_line.max(f.line))
            .min_by_key(|f| f.end_line.saturating_sub(f.line))
            .map(|f| f.name.as_str())
    };
    let (field, value, site) = match node.kind() {
        "initializer_pair" => {
            let des = node.child_by_field_name("designator")?;
            if des.kind() != "field_designator" {
                return None;
            }
            (
                des.named_child(0)?,
                node.child_by_field_name("value")?,
                table(node, source, owner()),
            )
        }
        "assignment_expression" => {
            if node.parent()?.kind() != "expression_statement"
                || node.child_by_field_name("operator")?.kind() != "="
            {
                return None;
            }
            let field = node
                .child_by_field_name("left")?
                .child_by_field_name("field")?;
            (
                field,
                node.child_by_field_name("right")?,
                RegistrationSite::Assignment {
                    owner: owner()?.to_owned(),
                },
            )
        }
        _ => return None,
    };
    let target = if value.kind() == "pointer_expression"
        && value.child_by_field_name("operator")?.kind() == "&"
    {
        value.child_by_field_name("argument")?
    } else {
        value
    };
    if target.kind() != "identifier" {
        return None;
    }
    let name = text(target, source)?;
    if globals
        .get(name)
        .is_some_and(|g| *g == Global::Object || !constant_table(node, &site, source))
        || shadowed(target, source, name)
    {
        return None;
    }
    Some((
        name,
        Registration {
            file: file.to_owned(),
            line,
            field: text(field, source)?.into(),
            site,
        },
    ))
}

/// In initializer lists the C grammar sometimes reads the first designator after
/// #ifdef as a member of the condition. Expose both branches, keeping byte positions.
/// Consume comments and literals as whole tokens so their contents cannot start directives.
pub(crate) fn without_conditions(source: &[u8]) -> Cow<'_, [u8]> {
    static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
        r#"(?mx-u) /\*(?s:.*?)\*/ | //[^\r\n]* | "(?:\\[\s\S]|[^"\\])*" | '(?:\\[\s\S]|[^'\\])*' | "#,
        r"(?P<directive> ^[\t\ ]* \# [\t\ ]* (?:if|ifdef|ifndef|elif|else|endif)\b ",
        r#"(?: \\\r?\n | /\*(?s:.*?)\*/ | "(?:\\[\s\S]|[^"\\\n])*" | [^\r\n] )* )"#,
    )).unwrap()
    });
    let mut view = Cow::Borrowed(source);
    for token in TOKEN.captures_iter(source) {
        if let Some(directive) = token.name("directive") {
            for b in &mut view.to_mut()[directive.range()] {
                if !matches!(b, b'\r' | b'\n') {
                    *b = b' ';
                }
            }
        }
    }
    // Only parenthesized annotations in the run before "= {" need masking.
    // Bare __names can be the object's own declarator.
    static RUN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?m)[\w\]]((?:\s+__\w+(?:\s*\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))?)+)\s*=\s*\{",
        )
        .unwrap()
    });
    static ATTRIBUTE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"__\w+\s*\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)").unwrap());
    let mut attributes = Vec::new();
    for run in RUN.captures_iter(&view) {
        let run = run.get(1).unwrap();
        attributes.extend(
            ATTRIBUTE
                .find_iter(run.as_bytes())
                .map(|m| run.start() + m.start()..run.start() + m.end()),
        );
    }
    // Between an anonymous type and its declarator, bare annotations are also
    // unambiguous: the object name must still follow the captured run.
    static PREFIX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"\}\s*((?:__\w+(?:\s*\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))?\s+)+)[A-Za-z_]\w*\s*(?:\[[^\]]*\]\s*)*=\s*\{"
    ).unwrap()
    });
    attributes.extend(
        PREFIX
            .captures_iter(&view)
            .map(|m| m.get(1).unwrap().range()),
    );
    for range in attributes {
        for b in &mut view.to_mut()[range] {
            if !matches!(b, b'\r' | b'\n') {
                *b = b' ';
            }
        }
    }
    view
}

pub(super) fn collect(
    source: &[u8],
    file: &str,
    functions: &[&Function],
    mut add: impl FnMut(&str, Registration),
) -> Result<(), String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let view = without_conditions(source);
    let tree = parser
        .parse(view.as_ref(), None)
        .ok_or_else(|| format!("Could not parse {file}"))?;
    let globals = file_globals(tree.root_node(), source);
    let mut cursor = tree.walk();
    loop {
        if let Some((symbol, site)) = binding(cursor.node(), source, file, functions, &globals) {
            add(symbol, site);
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return Ok(());
            }
        }
    }
}
