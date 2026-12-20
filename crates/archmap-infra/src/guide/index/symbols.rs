//! Syntax sites, deliberately not a second call graph. Matching a name alone
//! is not proof of dispatch, so callers must label such sites as candidates.
use super::super::signals::scan;
use super::super::web;
use std::collections::BTreeSet;
use tree_sitter::{Node, Parser};

#[derive(Default)]
pub(super) struct Parsed {
    pub web: Option<web::Facts>,
    pub sites: BTreeSet<(String, usize, usize, &'static str)>,
    pub partial: bool,
}

fn callee<'a>(n: Node, src: &'a str) -> Option<&'a str> {
    let mut f = match n.kind() {
        "call_expression" | "call" | "invocation_expression" => {
            n.child_by_field_name("function")?
        }
        "jsx_opening_element" | "jsx_self_closing_element" => n.child_by_field_name("name")?,
        _ => return None,
    };
    for _ in 0..4 {
        if let Some(id) = ["property", "field", "attribute", "name", "function"]
            .into_iter()
            .find_map(|key| f.child_by_field_name(key))
        {
            f = id;
        } else {
            break;
        }
    }
    let name = src.get(f.byte_range())?;
    (!name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '$'))
    .then_some(name)
}

pub(super) fn parse(file: &str, src: &str) -> Option<Parsed> {
    let ext = file.rsplit_once('.')?.1;
    let mut parser = Parser::new();
    parser.set_language(&scan::language(ext)?).ok()?;
    let tree = parser.parse(src, None)?;
    let mut result = Parsed {
        web: web::extension(file).and_then(|ext| web::analyze_tree(file, src, ext, &tree)),
        partial: tree.root_node().has_error(),
        ..Default::default()
    };
    let family = match ext {
        "c" | "h" => Some("c"),
        "cpp" | "hpp" | "cc" | "cxx" => Some("cpp"),
        _ => None,
    };
    if let Some(lang) = family {
        for (name, start, end) in
            crate::facts::c_family::locations(tree.root_node(), src.as_bytes(), lang)
        {
            if result.sites.len() >= 8192 {
                result.partial = true;
                return Some(result);
            }
            if let Some(short) = name
                .rsplit('.')
                .next()
                .filter(|s| !s.is_empty() && s.len() <= 128)
            {
                result.sites.insert((short.into(), start, end, "def"));
            }
        }
    }
    let mut cur = tree.walk();
    'walk: loop {
        let n = cur.node();
        let start = n.start_position().row + 1;
        if let Some(name) = family.is_none().then(|| scan::name(n, src)).flatten() {
            result
                .sites
                .insert((name.into(), start, n.end_position().row + 1, "def"));
        } else if let Some(name) = callee(n, src) {
            result.sites.insert((name.into(), start, start, "ref?"));
        }
        if result.sites.len() >= 8192 {
            result.partial = true;
            break;
        }
        if cur.goto_first_child() {
            continue;
        }
        while !cur.goto_next_sibling() {
            if !cur.goto_parent() {
                break 'walk;
            }
        }
    }
    Some(result)
}
