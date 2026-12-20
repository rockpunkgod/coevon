//! Delay route assembly until imports and top-level registrations are known.
//! A dynamic or repeated prefix must not silently become the empty prefix.
use super::{aliases::Aliases, import_file, literal, named, path_literal, Facts, Route};
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
};
use tree_sitter::Node;

#[derive(Default)]
pub(super) struct Mounts {
    declared: HashMap<String, (Option<String>, usize)>,
    registered: BTreeMap<String, Registration>,
    pub handlers: Vec<(String, Route)>,
}

#[derive(Clone)]
struct Registration {
    host: String,
    file: Option<String>,
    prefix: Option<String>,
    replace: bool,
    line: usize,
}

pub(super) struct Evidence {
    pub file: String,
    pub name: String,
    pub line: usize,
    pub target: String,
    pub target_line: usize,
}

fn option(args: Node<'_>, src: &str, key: &str) -> Option<String> {
    let mut cursor = args.walk();
    for arg in args.named_children(&mut cursor) {
        if arg.kind() == "dictionary_splat" {
            return None;
        }
        if arg.kind() == "keyword_argument"
            && &src[arg.child_by_field_name("name")?.byte_range()] == key
        {
            let raw = literal(arg.child_by_field_name("value")?, src)?;
            return (raw.is_empty() || raw.starts_with('/') && !raw.starts_with("//"))
                .then_some(raw);
        }
    }
    Some(String::new())
}

impl Mounts {
    pub(super) fn read(root: Node<'_>, src: &str) -> Self {
        let text = |n: Node<'_>| &src[n.byte_range()];
        let mut mounts = Self::default();
        let mut cursor = root.walk();
        for statement in root.named_children(&mut cursor) {
            let statement = statement
                .child_by_field_name("declaration")
                .unwrap_or(statement);
            let item = match statement.kind() {
                "expression_statement" => statement.named_child(0),
                "lexical_declaration" | "variable_declaration" => {
                    named(statement, "variable_declarator")
                }
                _ => None,
            };
            let Some(item) = item else {
                continue;
            };
            let (name, call) = match item.kind() {
                "assignment" => (
                    item.child_by_field_name("left"),
                    item.child_by_field_name("right"),
                ),
                "variable_declarator" => (
                    item.child_by_field_name("name"),
                    item.child_by_field_name("value"),
                ),
                _ => (None, Some(item)),
            };
            let Some(call) = call.filter(|c| matches!(c.kind(), "call" | "call_expression")) else {
                continue;
            };
            let (Some(func), Some(args)) = (
                call.child_by_field_name("function"),
                call.child_by_field_name("arguments"),
            ) else {
                continue;
            };
            let function = text(func);
            if let Some(id) = name.filter(|n| n.kind() == "identifier") {
                let prefix = match function.rsplit('.').next() {
                    Some("APIRouter") => option(args, src, "prefix"),
                    Some("Blueprint") => option(args, src, "url_prefix"),
                    Some("FastAPI" | "Flask" | "Router" | "express" | "Fastify") => {
                        Some(String::new())
                    }
                    _ => continue,
                };
                mounts
                    .declared
                    .entry(text(id).to_owned())
                    .and_modify(|v| v.0 = None)
                    .or_insert((prefix, id.start_position().row + 1));
                continue;
            }
            let Some((host, method)) = function.rsplit_once('.') else {
                continue;
            };
            if !matches!(host, "app" | "server" | "api") && !mounts.declared.contains_key(host) {
                continue;
            }
            let (router, prefix, replace) = match method {
                "include_router" => (args.named_child(0), option(args, src, "prefix"), false),
                "register_blueprint" => {
                    (args.named_child(0), option(args, src, "url_prefix"), true)
                }
                "use" if args.named_child_count() == 2 => (
                    args.named_child(1),
                    args.named_child(0).and_then(|n| path_literal(n, src)),
                    false,
                ),
                _ => continue,
            };
            if let Some(router) = router.filter(|n| matches!(n.kind(), "identifier" | "attribute"))
            {
                mounts.register(
                    text(router),
                    Registration {
                        host: host.into(),
                        file: None,
                        prefix,
                        replace,
                        line: call.start_position().row + 1,
                    },
                );
            }
        }
        mounts
    }

    fn register(&mut self, name: &str, registration: Registration) {
        self.registered
            .entry(name.to_owned())
            .and_modify(|v| v.prefix = None)
            .or_insert(registration);
    }

    pub(super) fn has(&self, name: &str) -> bool {
        self.declared.contains_key(name) || self.registered.contains_key(name)
    }
}

/// Resolve the innermost router first. Stop on cycles, re-registrations or
/// dynamic prefixes instead of exposing a misleading partial URL.
fn path<'a>(
    parsed: &'a BTreeMap<String, Facts>,
    mut file: &'a str,
    mut name: &'a str,
    raw: &str,
) -> Option<String> {
    let mut seen = Vec::new();
    let mut parts = Vec::new();
    loop {
        if seen.len() >= 32 || seen.contains(&(file, name)) {
            return None;
        }
        seen.push((file, name));
        let mounts = &parsed.get(file)?.mounts;
        let reg = mounts.registered.get(name);
        let outer = reg
            .map_or(Some(""), |r| r.prefix.as_deref())?
            .trim_end_matches('/');
        if outer.is_empty() || !reg.is_some_and(|r| r.replace) {
            if let Some((prefix, _)) = mounts.declared.get(name) {
                parts.push(prefix.as_deref()?.trim_end_matches('/'));
            }
        }
        let Some(reg) = reg else {
            break;
        };
        parts.push(outer);
        file = reg.file.as_deref().unwrap_or(file);
        name = &reg.host;
    }
    let mut path: String = parts.into_iter().rev().collect();
    path.push_str(raw);
    Some(path)
}

pub(super) fn python_import(
    node: Node<'_>,
    src: &str,
    imports: &mut HashMap<String, (String, String)>,
) {
    let text = |n: Node<'_>| &src[n.byte_range()];
    let Some(module) = node.child_by_field_name("module_name") else {
        return;
    };
    for item in node.children_by_field_name("name", &mut node.walk()) {
        let name = item.child_by_field_name("name").unwrap_or(item);
        let local = item.child_by_field_name("alias").unwrap_or(name);
        imports.insert(text(local).into(), (text(module).into(), text(name).into()));
    }
}

// Match files in the bounded set already parsed. Do not search sys.path, run
// package initializers or let a Python module resolve to a JavaScript file.
fn python_file<'a>(
    file: &str,
    module: &str,
    parsed: &'a BTreeMap<String, Facts>,
) -> Option<&'a str> {
    let path = module.trim_start_matches('.');
    let dots = module.len() - path.len();
    let name = path.replace('.', "/");
    if name.is_empty() || path.contains(['/', '\\']) {
        return None;
    }
    let mut dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
    for _ in 1..dots {
        if dir.is_empty() {
            return None;
        }
        dir = dir.rsplit_once('/').map_or("", |(parent, _)| parent);
    }
    let mut stems = vec![if dir.is_empty() {
        name.clone()
    } else {
        format!("{dir}/{name}")
    }];
    if dots == 0 && !dir.is_empty() {
        stems.push(name);
    }
    let mut hits = stems
        .iter()
        .flat_map(|stem| [format!("{stem}.py"), format!("{stem}/__init__.py")])
        .filter_map(|key| parsed.get_key_value(&key).map(|(file, _)| file.as_str()));
    let found = hits.next()?;
    hits.next().is_none().then_some(found)
}

fn imported<'a>(
    source: &Path,
    file: &str,
    local: &str,
    facts: &'a Facts,
    parsed: &'a BTreeMap<String, Facts>,
    aliases: &mut Aliases,
) -> Option<(&'a str, &'a str)> {
    let (base, member) = local
        .split_once('.')
        .map_or((local, None), |(base, rest)| (base, Some(rest)));
    let (module, symbol) = facts.imports.get(base)?;
    if file.ends_with(".py") {
        let (module, name) = if let Some(member) = member {
            let sep = if module.ends_with('.') { "" } else { "." };
            (format!("{module}{sep}{symbol}"), member)
        } else {
            (module.to_owned(), symbol.as_str())
        };
        let target = python_file(file, &module, parsed)?;
        let (key, _) = parsed[target].mounts.declared.get_key_value(name)?;
        return Some((target, key.as_str()));
    }
    let target = if module.starts_with("./") || module.starts_with("../") {
        import_file(file, module, parsed)?
    } else {
        let (config, mapped) = aliases.mapped(source, file, module)?;
        import_file(&config, &mapped, parsed)?
    };
    let other = &parsed[target];
    other.exports.get(symbol)?;
    Some((target, other.exported_names.get(symbol).unwrap_or(symbol)))
}

pub(super) fn resolve(
    source: &Path,
    parsed: &mut BTreeMap<String, Facts>,
    aliases: &mut Aliases,
    limited: &mut bool,
) -> Vec<Evidence> {
    let mut registrations = Vec::new();
    for (file, facts) in parsed.iter() {
        for (name, reg) in &facts.mounts.registered {
            if facts.mounts.declared.contains_key(name) {
                continue;
            }
            let Some((target, symbol)) = imported(source, file, name, facts, parsed, aliases)
            else {
                if facts.imports.contains_key(name) {
                    *limited = true;
                }
                continue;
            };
            let Some((_, line)) = parsed[target].mounts.declared.get(symbol) else {
                continue;
            };
            let link = Evidence {
                file: file.clone(),
                name: name.clone(),
                line: reg.line,
                target: target.into(),
                target_line: *line,
            };
            registrations.push((link, symbol.to_owned(), reg.clone()));
        }
    }
    let mut evidence = Vec::new();
    for (link, symbol, mut reg) in registrations {
        if let Some(facts) = parsed.get_mut(&link.target) {
            reg.file = Some(link.file.clone());
            facts.mounts.register(&symbol, reg);
            evidence.push(link);
        }
    }
    let pending: Vec<_> = parsed
        .values_mut()
        .flat_map(|facts| std::mem::take(&mut facts.mounts.handlers))
        .collect();
    for (obj, mut route) in pending {
        if let Some(url) = path(parsed, &route.file, &obj, &route.path) {
            route.path = url;
            if let Some(facts) = parsed.get_mut(&route.file) {
                facts.routes.insert(route);
            }
        } else {
            *limited = true;
        }
    }
    evidence
}
