//! Resolve explicit child::function() and child::Type::method() calls that
//! the index missed. Never infer a target from a bare method name.
#[cfg(test)]
mod tests;

use super::{handoffs::Additions, safe_file, Function};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
use tree_sitter::{Node, Parser};

type Names<'a> = HashMap<&'a str, Option<&'a Function>>;
type Files<'a> = BTreeMap<&'a str, Names<'a>>;

fn directory(file: &str) -> &str {
    file.rfind('/').map_or("", |i| &file[..=i])
}

fn children_of(file: &str) -> String {
    let parent = directory(file);
    match &file[parent.len()..] {
        "mod.rs" | "lib.rs" | "main.rs" => parent.to_owned(),
        _ => format!("{}/", file.trim_end_matches(".rs")),
    }
}

fn parse<T: Default>(
    repo: &Path,
    file: &str,
    cancel: &AtomicBool,
    read: impl FnOnce(Node<'_>, &str) -> T,
) -> Result<T, String> {
    if cancel.load(Ordering::Acquire) {
        return Err("CANCELLED".into());
    }
    let path = safe_file(repo, file)?;
    if !path.is_file()
        || dunce::canonicalize(&path).as_ref().ok() != Some(&path)
        || path.metadata().map_err(|e| e.to_string())?.len() > 2 * 1024 * 1024
    {
        return Ok(T::default());
    }
    let Ok(src) = std::fs::read_to_string(path) else {
        return Ok(T::default());
    };
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let Some(tree) = parser.parse(&src, None) else {
        return Ok(T::default());
    };
    if tree.root_node().has_error() {
        return Ok(T::default());
    }
    Ok(read(tree.root_node(), &src))
}

// An attribute may change the file, the active definition or the whole item.
fn attributed(n: Node<'_>) -> bool {
    let mut prev = n.prev_named_sibling();
    while let Some(item) = prev {
        if !item.is_extra() {
            return item.kind() == "attribute_item";
        }
        prev = item.prev_named_sibling();
    }
    false
}

fn field<'a>(node: Node<'_>, src: &'a str, key: &str) -> Option<&'a str> {
    Some(&src[node.child_by_field_name(key)?.byte_range()])
}

fn functions<'a>(
    root: Node<'_>,
    src: &str,
    names: &Names<'a>,
    mut visit: impl FnMut(&'a Function, Node<'_>),
) {
    let mut check = |item: Node<'_>, ty: Option<&str>| {
        if item.kind() != "function_item" || attributed(item) {
            return;
        }
        let Some(name) = field(item, src, "name") else {
            return;
        };
        let qualified = ty.map(|t| format!("{t}.{name}"));
        let Some(&Some(f)) = names.get(qualified.as_deref().unwrap_or(name)) else {
            return;
        };
        if f.line == item.start_position().row as u64 + 1 {
            visit(f, item);
        }
    };
    for item in root.named_children(&mut root.walk()) {
        if item.kind() != "impl_item" {
            check(item, None);
            continue;
        }
        if attributed(item) || item.child_by_field_name("trait").is_some() {
            continue;
        }
        let (Some(mut ty), Some(body)) = (
            item.child_by_field_name("type"),
            item.child_by_field_name("body"),
        ) else {
            continue;
        };
        if ty.kind() == "generic_type" {
            let Some(base) = ty.child_by_field_name("type") else {
                continue;
            };
            ty = base;
        }
        if ty.kind() == "type_identifier" {
            for method in body.named_children(&mut body.walk()) {
                check(method, Some(&src[ty.byte_range()]));
            }
        }
    }
}

fn modules<'a>(
    repo: &Path,
    file: &str,
    root: Node<'_>,
    src: &str,
    files: &'a Files<'a>,
) -> HashMap<String, &'a Names<'a>> {
    let base = children_of(file);
    let mut result = HashMap::new();
    let mut seen = HashSet::new();
    for item in root
        .named_children(&mut root.walk())
        .filter(|n| n.kind() == "mod_item")
    {
        let Some(name) = field(item, src, "name") else {
            continue;
        };
        if !seen.insert(name) {
            result.remove(name);
            continue;
        }
        if attributed(item) || item.child_by_field_name("body").is_some() {
            continue;
        }
        let flat = format!("{base}{name}.rs");
        let nested = format!("{base}{name}/mod.rs");
        let (target, other) = match (files.get(flat.as_str()), files.get(nested.as_str())) {
            (Some(target), None) => (target, nested),
            (None, Some(target)) => (target, flat),
            _ => continue,
        };
        // Even a file not in the index makes this declaration ambiguous.
        if matches!(repo.join(other).try_exists(), Ok(false)) {
            result.insert(name.to_owned(), target);
        }
    }
    result
}

struct Site<'a> {
    from: &'a Function,
    to: &'a Function,
    line: u64,
    reason: Option<&'static str>,
}

fn calls<'a>(
    item: Node<'_>,
    src: &str,
    from: &'a Function,
    modules: &HashMap<String, &Names<'a>>,
    sites: &mut Vec<Site<'a>>,
) {
    let Some(body) = item.child_by_field_name("body") else {
        return;
    };
    let start = sites.len();
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        match n.kind() {
            // Local imports and items can shadow module names even before
            // their declaration. Leave the entire caller to the index.
            "attribute_item"
            | "mod_item"
            | "use_declaration"
            | "type_item"
            | "struct_item"
            | "enum_item"
            | "extern_crate_declaration" => {
                sites.truncate(start);
                return;
            }
            "function_item" | "impl_item" | "closure_expression" | "macro_invocation" => continue,
            _ => {}
        }
        stack.extend(n.named_children(&mut n.walk()));
        if n.kind() != "call_expression" {
            continue;
        }
        let Some(path) = n
            .child_by_field_name("function")
            .filter(|s| s.kind() == "scoped_identifier")
        else {
            continue;
        };
        let mut parts = src[path.byte_range()].split("::").map(str::trim);
        let Some(names) = parts.next().and_then(|key| modules.get(key)) else {
            continue;
        };
        let Some(name) = parts.next() else { continue };
        let qualified = parts.next().map(|method| format!("{name}.{method}"));
        if parts.next().is_some() {
            continue;
        }
        if let Some(&Some(to)) = names.get(qualified.as_deref().unwrap_or(name)) {
            sites.push(Site {
                from,
                to,
                line: path.start_position().row as u64 + 1,
                reason: None,
            });
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Evidence {
    pub(super) line: u64,
    pub(super) reason: Option<&'static str>,
}

fn conflict(n: Node<'_>) -> Option<&'static str> {
    let parent = n.parent()?;
    match parent.kind() {
        "macro_invocation" if parent.child_by_field_name("macro") == Some(n) => Some("rust_macro"),
        "field_expression"
            if parent.child_by_field_name("field") == Some(n)
                && parent.parent()?.child_by_field_name("function") == Some(parent) =>
        {
            Some("rust_method")
        }
        _ => None,
    }
}

// Only flag a name if *every* invocation in this caller has incompatible syntax.
// For example, obj.clone() cannot call a free-standing git::clone function.
// A real clone(...) alongside it, even inside a macro, cancels this inference.
fn conflicts<'a>(
    item: Node<'_>,
    src: &str,
    from: &'a Function,
    targets: &[&'a Function],
    sites: &mut Vec<Site<'a>>,
) {
    let Some(body) = item.child_by_field_name("body") else {
        return;
    };
    let mut uses = HashMap::new();
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        if !matches!(n.kind(), "identifier" | "field_identifier") {
            stack.extend(n.named_children(&mut n.walk()));
            continue;
        }
        // A binding, index or argument named like a macro isn't a call to it.
        // Keep identifiers in token trees, which can include whole calls.
        if n.parent().is_some_and(|p| {
            matches!(p.kind(), "index_expression" | "arguments")
                || (p.kind() == "let_declaration" && p.child_by_field_name("pattern") == Some(n))
        }) {
            continue;
        }
        let reason = conflict(n);
        let line = n.start_position().row as u64 + 1;
        let entry = uses.entry(&src[n.byte_range()]).or_insert((reason, line));
        if entry.0 != reason {
            entry.0 = None;
        }
        entry.1 = entry.1.min(line);
    }
    for &to in targets {
        let name = to.name.rsplit('.').next().unwrap();
        if let Some(&(Some(reason), line)) = uses.get(name) {
            if reason == "rust_macro" || (to.kind == "function" && !to.name.contains('.')) {
                sites.push(Site {
                    from,
                    to,
                    line,
                    reason: Some(reason),
                });
            }
        }
    }
}

pub(super) fn collect(
    repo: &Path,
    defs: &[Function],
    rows: &[Value],
    cancel: &AtomicBool,
    added: &mut Additions,
) -> Result<(), String> {
    let mut files = Files::new();
    let mut keys = HashMap::new();
    for f in defs.iter().filter(|f| f.file.ends_with(".rs") && f.linked) {
        keys.entry(f.key.as_str())
            .and_modify(|v| *v = None)
            .or_insert(Some(f));
        if f.line > 0 && matches!(f.kind.as_str(), "method" | "function") {
            files
                .entry(&f.file)
                .or_default()
                .entry(&f.name)
                .and_modify(|v| *v = None)
                .or_insert(Some(f));
        }
    }
    if files.is_empty() {
        return Ok(());
    }
    let mut outgoing = HashMap::<_, Vec<_>>::new();
    for row in rows {
        let endpoint = |i: usize| keys.get(row[i].as_str()?).copied().flatten();
        if let (Some(from), Some(to)) = (endpoint(0), endpoint(1)) {
            outgoing.entry(&from.key).or_default().push(to);
        }
    }

    // One parse per file for both ends. Keep only names and source positions.
    let indexed: Vec<_> = files.keys().copied().collect();
    let parsed = crate::parallel::map(&indexed, |&file| {
        parse(repo, file, cancel, |root, src| {
            let modules = modules(repo, file, root, src, &files);
            let mut declarations = Vec::new();
            let mut sites = Vec::new();
            functions(root, src, &files[file], |from, n| {
                if keys[from.key.as_str()].is_none() {
                    return;
                }
                let visible = n
                    .named_child(0)
                    .is_some_and(|c| c.kind() == "visibility_modifier");
                declarations.push((&from.key, visible));
                if !modules.is_empty() {
                    calls(n, src, from, &modules, &mut sites);
                }
                if let Some(targets) = outgoing.get(&from.key) {
                    conflicts(n, src, from, targets, &mut sites);
                }
            });
            (declarations, sites)
        })
    });
    let mut declarations = HashMap::new();
    let mut candidates = Vec::new();
    for batch in parsed {
        let (names, sites) = batch?;
        declarations.extend(names);
        candidates.extend(sites);
    }
    for site in candidates {
        // An attributed, ambiguous, trait or nested definition was never admitted.
        let Some(&visible) = declarations.get(&site.to.key) else {
            continue;
        };
        let edge = (site.from.key.clone(), site.to.key.clone());
        if site.reason.is_none() {
            if !visible
                || outgoing
                    .get(&site.from.key)
                    .is_some_and(|targets| targets.iter().any(|to| to.key == site.to.key))
            {
                continue;
            }
            added.calls.insert(edge.clone());
        }
        added
            .rust_sites
            .entry(edge)
            .and_modify(|ev| ev.line = ev.line.min(site.line))
            .or_insert(Evidence {
                line: site.line,
                reason: site.reason,
            });
    }
    Ok(())
}
