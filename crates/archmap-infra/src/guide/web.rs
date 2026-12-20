//! Static file/line evidence only. Never evaluate the project's JavaScript or Python.
mod aliases;
mod bindings;
mod mounts;
use super::{
    diagnostics::{Report, Site},
    Feature, Link, Route, RouteKind,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    io::Read,
    path::Path,
};
use tree_sitter::{Node, Parser};

const FILE_LIMIT: u64 = 1024 * 1024;
const TOTAL_LIMIT: usize = 64 * 1024 * 1024;
const EXTENSIONS: &[&str] = &["tsx", "ts", "jsx", "js", "mjs", "cjs", "mts", "cts", "py"];
const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"];

pub(super) fn extension(file: &str) -> Option<&str> {
    let (_, ext) = file.rsplit_once('.')?;
    (EXTENSIONS.contains(&ext) && !file.ends_with(".d.ts")).then_some(ext)
}

#[derive(Default, serde::Deserialize, serde::Serialize)]
pub(super) struct Facts {
    mounts: mounts::Mounts,
    routes: BTreeSet<Route>,
    dynamic_requests: BTreeSet<(usize, String)>,
    imports: HashMap<String, (String, String)>,
    exports: HashMap<String, usize>,
    exported_names: HashMap<String, String>,
    forwarded: HashMap<String, (String, String)>,
    uses: BTreeSet<(String, usize, UseKind)>,
}

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq, Ord, PartialOrd)]
enum UseKind {
    Call,
    Component,
}

fn next_path(file: &str) -> Option<(&'static str, String)> {
    let (stem, _) = file.rsplit_once('.')?;
    let parts: Vec<_> = stem.split('/').collect();
    let pos = parts.iter().rposition(|p| matches!(*p, "app" | "pages"))?;
    let parts = &parts[pos..];
    let (kind, tail) = match parts {
        ["app", tail @ .., "page"] => ("page", tail),
        ["app", tail @ .., "route"] => ("api", tail),
        ["pages", "api", .., "index"] => ("pages-api", &parts[1..parts.len() - 1]),
        ["pages", "api", ..] => ("pages-api", &parts[1..]),
        ["pages", tail @ .., "index"] => ("page", tail),
        ["pages", ..] if parts.len() > 1 && !parts.last()?.starts_with('_') => {
            ("page", &parts[1..])
        }
        _ => return None,
    };
    let path = tail
        .iter()
        .copied()
        .filter(|s| !s.starts_with('@') && !(s.starts_with('(') && s.ends_with(')')))
        .collect::<Vec<_>>()
        .join("/");
    Some((kind, format!("/{path}")))
}

fn literal(node: Node<'_>, src: &str) -> Option<String> {
    if !matches!(node.kind(), "string" | "template_string") {
        return None;
    }
    let raw = src.get(node.byte_range())?;
    let quote = raw.chars().next()?;
    if !matches!(quote, '\'' | '"' | '`') || raw.len() > 384 || raw.contains(['\\', '\n', '\r']) {
        return None;
    }
    let mut result = raw.strip_prefix(quote)?.strip_suffix(quote)?.to_owned();
    if quote == '`' {
        let mut cursor = node.walk();
        for c in node
            .named_children(&mut cursor)
            .filter(|c| c.kind() == "template_substitution")
        {
            result = result.replace(&src[c.byte_range()], "{}");
        }
    }
    Some(result)
}

fn path_literal(node: Node<'_>, src: &str) -> Option<String> {
    let s = literal(node, src)?;
    let p = s.split(['?', '#']).next()?;
    // Do not match remote hosts to local handlers or copy query data into a report.
    (p.starts_with('/') && !p.starts_with("//") && !p.chars().any(char::is_control))
        .then(|| p.to_owned())
}

fn named<'a>(n: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = n.walk();
    let result = n.named_children(&mut cursor).find(|c| c.kind() == kind);
    result
}

fn type_only(node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    let found = node.children(&mut cursor).any(|n| {
        matches!(
            n.kind(),
            "type" | "type_alias_declaration" | "interface_declaration" | "ambient_declaration"
        )
    });
    found
}

fn method_option(n: Node<'_>, src: &str) -> Option<String> {
    if n.kind() != "object" {
        return None;
    }
    let mut cursor = n.walk();
    let mut verb = "GET".to_owned();
    for p in n.named_children(&mut cursor) {
        if p.kind() == "comment" {
            continue;
        }
        if p.kind() != "pair" {
            return None;
        }
        let k = p.child_by_field_name("key")?;
        if k.kind() == "computed_property_name" {
            return None;
        }
        if src[k.byte_range()].trim_matches(['\'', '"']) == "method" {
            verb = literal(p.child_by_field_name("value")?, src)?.to_ascii_uppercase();
        }
    }
    Some(verb)
}

impl Facts {
    fn handler(&mut self, obj: &str, path: String, method: &str, file: &str, n: Node<'_>) {
        self.mounts.handlers.push((
            obj.to_owned(),
            Route {
                kind: RouteKind::Api,
                path,
                method: method.into(),
                file: file.into(),
                line: n.start_position().row + 1,
            },
        ));
    }

    fn record(&mut self, kind: RouteKind, path: String, method: &str, file: &str, n: Node<'_>) {
        self.routes.insert(Route {
            kind,
            path,
            method: method.into(),
            file: file.into(),
            line: n.start_position().row + 1,
        });
    }

    fn inspect(
        &mut self,
        node: Node<'_>,
        src: &str,
        file: &str,
        next: Option<&(&str, String)>,
    ) -> Option<()> {
        let text = |n: Node<'_>| &src[n.byte_range()];
        match node.kind() {
            "import_from_statement" if node.parent()?.kind() == "module" => {
                mounts::python_import(node, src, &mut self.imports);
            }
            "import_statement" => {
                if type_only(node) {
                    return None;
                }
                let path = literal(node.child_by_field_name("source")?, src)?;
                if path.starts_with('/') || path.contains(':') {
                    return None;
                }
                let clause = named(node, "import_clause")?;
                if let Some(def) = named(clause, "identifier") {
                    self.imports
                        .insert(text(def).into(), (path.clone(), "default".into()));
                }
                if let Some(names) = named(clause, "named_imports") {
                    let mut cursor = names.walk();
                    for item in names
                        .named_children(&mut cursor)
                        .filter(|i| i.kind() == "import_specifier")
                    {
                        let local = item
                            .child_by_field_name("alias")
                            .or_else(|| item.child_by_field_name("name"))?;
                        let original = text(item.child_by_field_name("name")?);
                        if !type_only(item) {
                            self.imports
                                .insert(text(local).into(), (path.clone(), original.to_owned()));
                        }
                    }
                }
            }
            "jsx_opening_element" | "jsx_self_closing_element" => {
                let name = text(node.child_by_field_name("name")?);
                if name.starts_with(char::is_uppercase) {
                    self.uses.insert((
                        name.to_owned(),
                        node.start_position().row + 1,
                        UseKind::Component,
                    ));
                }
                if name == "Route" {
                    let mut cursor = node.walk();
                    for a in node
                        .named_children(&mut cursor)
                        .filter(|a| a.kind() == "jsx_attribute")
                    {
                        if a.named_child(0).map(text) == Some("path") {
                            self.record(
                                RouteKind::Page,
                                path_literal(a.named_child(1)?, src)?,
                                "",
                                file,
                                a,
                            );
                        }
                    }
                }
            }
            "export_statement" => {
                if type_only(node) {
                    return None;
                }
                let line = node.start_position().row + 1;
                let mut cursor = node.walk();
                if node
                    .children(&mut cursor)
                    .any(|item| item.kind() == "default")
                {
                    self.exports.insert("default".into(), line);
                    if let Some(value) = node
                        .child_by_field_name("value")
                        .filter(|v| v.kind() == "identifier")
                    {
                        self.exported_names
                            .insert("default".into(), text(value).into());
                    }
                    match next {
                        Some(("page", path)) => {
                            self.record(RouteKind::Page, path.clone(), "", file, node)
                        }
                        // A Pages handler can dispatch on req.method at run time.
                        // Show the route but never guess which verb it handles.
                        Some(("pages-api", path)) => {
                            self.record(RouteKind::Api, path.clone(), "", file, node)
                        }
                        _ => {}
                    }
                    return Some(());
                }
                if let Some(clause) = named(node, "export_clause") {
                    let mut cursor = clause.walk();
                    for item in clause
                        .named_children(&mut cursor)
                        .filter(|item| item.kind() == "export_specifier" && !type_only(*item))
                    {
                        let original = item.child_by_field_name("name")?;
                        let name = text(item.child_by_field_name("alias").unwrap_or(original));
                        if let Some(source) = node.child_by_field_name("source") {
                            self.forwarded.insert(
                                name.into(),
                                (literal(source, src)?, text(original).into()),
                            );
                        } else {
                            self.exported_names
                                .insert(name.into(), text(original).into());
                        }
                        self.exports
                            .insert(name.into(), item.start_position().row + 1);
                    }
                }
                let decl = node.child_by_field_name("declaration")?;
                let mut cursor = decl.walk();
                let items = if matches!(decl.kind(), "lexical_declaration" | "variable_declaration")
                {
                    decl.named_children(&mut cursor)
                        .filter(|c| c.kind() == "variable_declarator")
                        .collect::<Vec<_>>()
                } else {
                    vec![decl]
                };
                for item in items {
                    let Some(name) = item.child_by_field_name("name") else {
                        continue;
                    };
                    self.exports
                        .insert(text(name).into(), name.start_position().row + 1);
                    if let Some(("api", path)) = next {
                        if METHODS.contains(&text(name)) {
                            self.record(RouteKind::Api, path.clone(), text(name), file, item);
                        }
                    }
                }
            }
            "call" | "call_expression" => {
                let func = text(node.child_by_field_name("function")?);
                if node.kind() == "call_expression" && self.imports.contains_key(func) {
                    self.uses.insert((
                        func.to_owned(),
                        node.start_position().row + 1,
                        UseKind::Call,
                    ));
                    if func == "fetch" {
                        return None;
                    }
                }
                let args = node.child_by_field_name("arguments")?;
                let mut cursor = args.walk();
                let mut values = args
                    .named_children(&mut cursor)
                    .filter(|n| n.kind() != "comment");
                let arg = values.next()?;
                let fetch = matches!(func, "fetch" | "window.fetch");
                let axios = func
                    .strip_prefix("axios.")
                    .filter(|verb| METHODS.contains(&verb.to_ascii_uppercase().as_str()));
                let request = node.kind() == "call_expression" && (fetch || axios.is_some());
                let line = node.start_position().row + 1;
                let Some(path) = path_literal(arg, src) else {
                    // A known remote URL is outside this map. A computed URL
                    // might be local. Never retain the expression or its values.
                    if request
                        && !literal(arg, src).is_some_and(|s| {
                            s.starts_with("//")
                                || s.starts_with("https://")
                                || s.starts_with("http://")
                                || s.starts_with("data:")
                        })
                    {
                        self.dynamic_requests.insert((line, func.into()));
                    }
                    return None;
                };
                if request && fetch {
                    let method = match values.next() {
                        Some(opt) => method_option(opt, src).unwrap_or_default(),
                        None => "GET".into(),
                    };
                    if METHODS.contains(&method.as_str()) {
                        self.record(RouteKind::Request, path, &method, file, node);
                    } else {
                        self.dynamic_requests.insert((line, func.into()));
                    }
                    return Some(());
                }
                let (obj, verb) = func.rsplit_once('.')?;
                let method = verb.to_ascii_uppercase();
                let router = self.mounts.has(obj);
                if node.kind() == "call" {
                    if node.parent()?.kind() != "decorator" {
                        return None;
                    }
                    if verb == "route" && (router || matches!(obj, "app" | "router" | "bp" | "api"))
                    {
                        let mut specified = false;
                        for arg in values.filter(|a| a.kind() == "keyword_argument") {
                            if text(arg.child_by_field_name("name")?) != "methods" {
                                continue;
                            }
                            specified = true;
                            let list = arg.child_by_field_name("value")?;
                            let mut inner = list.walk();
                            for item in list.named_children(&mut inner) {
                                let m = literal(item, src)?.to_ascii_uppercase();
                                if METHODS.contains(&m.as_str()) {
                                    self.handler(obj, path.clone(), &m, file, node);
                                }
                            }
                        }
                        if !specified {
                            self.handler(obj, path, "GET", file, node);
                        }
                    } else if METHODS.contains(&method.as_str())
                        && (router || matches!(obj, "app" | "router" | "api" | "bp"))
                    {
                        self.handler(obj, path, &method, file, node);
                    }
                } else if METHODS.contains(&method.as_str()) {
                    match obj {
                        "axios" => self.record(RouteKind::Request, path, &method, file, node),
                        _ if (router || matches!(obj, "app" | "router" | "server" | "fastify"))
                            && values.next().is_some() =>
                        {
                            self.handler(obj, path, &method, file, node)
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        Some(())
    }
}

fn analyze(file: &str, src: &str, ext: &str) -> Option<Facts> {
    let language = match ext {
        "py" => tree_sitter_python::LANGUAGE,
        "ts" | "mts" | "cts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX,
        _ => tree_sitter_javascript::LANGUAGE,
    };
    let mut parser = Parser::new();
    parser.set_language(&language.into()).ok()?;
    let tree = parser.parse(src, None)?;
    analyze_tree(file, src, ext, &tree)
}

pub(super) fn analyze_tree(
    file: &str,
    src: &str,
    ext: &str,
    tree: &tree_sitter::Tree,
) -> Option<Facts> {
    if tree.root_node().has_error() {
        return None;
    }
    let mut facts = Facts {
        mounts: mounts::Mounts::read(tree.root_node(), src),
        ..Facts::default()
    };
    let next = if matches!(ext, "js" | "jsx" | "ts" | "tsx") {
        next_path(file)
    } else {
        None
    };
    let mut bindings = bindings::Bindings::default();
    let mut uses = Vec::new();
    let mut c = tree.walk();
    'visit: loop {
        let n = c.node();
        match n.kind() {
            "call_expression" | "jsx_opening_element" | "jsx_self_closing_element" => uses.push(n),
            "import_statement" | "import_from_statement" | "export_statement" | "call" => {
                facts.inspect(n, src, file, next.as_ref());
            }
            _ if ext != "py" => bindings.declare(n, src),
            _ => {}
        }
        if c.goto_first_child() {
            continue;
        }
        while !c.goto_next_sibling() {
            if !c.goto_parent() {
                break 'visit;
            }
        }
    }
    for node in uses {
        if !bindings.hides(node, src) {
            facts.inspect(node, src, file, next.as_ref());
        }
    }
    Some(facts)
}

fn import_file<'a>(file: &str, src: &str, known: &'a BTreeMap<String, Facts>) -> Option<&'a str> {
    let mut parts: Vec<_> = file.split('/').collect();
    parts.pop();
    for p in src.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(p),
        }
    }
    let stem = parts.join("/");
    if let Some((found, _)) = known.get_key_value(&stem) {
        return Some(found);
    }
    let mut hits = ["", "/index"]
        .into_iter()
        .flat_map(|suffix| EXTENSIONS[..8].iter().map(move |e| (suffix, e)))
        .filter_map(|(suffix, e)| known.get_key_value(&format!("{stem}{suffix}.{e}")));
    let first = hits.next()?;
    hits.next().is_none().then_some(first.0.as_str())
}

struct Export<'a> {
    file: &'a str,
    local: &'a str,
    line: usize,
    via: Vec<(&'a str, usize)>,
}

enum Miss {
    External,
    Unknown,
}

// Resolve the imported name, not every export of an index file. Stop on
// ambiguous paths, missing symbols, wildcard exports, cycles and long chains.
fn resolve_export<'a>(
    source: &Path,
    mut file: &'a str,
    mut import: &'a (String, String),
    parsed: &'a BTreeMap<String, Facts>,
    aliases: &mut aliases::Aliases,
) -> Result<Export<'a>, Miss> {
    let mut via = Vec::new();
    loop {
        let (src, symbol) = import;
        let target = if src.starts_with("./") || src.starts_with("../") {
            import_file(file, src, parsed)
        } else if let Some((base, relative)) = aliases.mapped(source, file, src) {
            import_file(&base, &relative, parsed)
        } else if via.is_empty() && !src.starts_with("@/") && !src.starts_with("~/") {
            return Err(Miss::External);
        } else {
            None
        }
        .ok_or(Miss::Unknown)?;
        let facts = &parsed[target];
        let line = *facts.exports.get(symbol).ok_or(Miss::Unknown)?;
        let local = facts.exported_names.get(symbol).unwrap_or(symbol);
        let Some(next) = facts
            .forwarded
            .get(symbol)
            .or_else(|| facts.imports.get(local))
        else {
            return Ok(Export {
                file: target,
                local,
                line,
                via,
            });
        };
        if via.len() == 16 || via.contains(&(target, line)) {
            return Err(Miss::Unknown);
        }
        via.push((target, line));
        file = target;
        import = next;
    }
}

fn read(source: &Path, file: &str, left: usize) -> Option<String> {
    let path = dunce::canonicalize(source.join(file)).ok()?;
    if !path.starts_with(source) {
        return None;
    }
    let cap = FILE_LIMIT.min(left as u64);
    let metadata = path.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > cap {
        return None;
    }
    let mut text = String::with_capacity(metadata.len() as usize);
    fs::File::open(path)
        .ok()?
        .take(cap + 1)
        .read_to_string(&mut text)
        .ok()?;
    (text.len() as u64 <= cap).then_some(text)
}

pub(super) fn parse_files<T: Send>(
    source: &Path,
    mut files: &[(&str, &str)],
    mut remaining: usize,
    analyze: impl Fn(&str, &str, &str) -> Option<T> + Sync,
) -> BTreeMap<String, T> {
    // Reserve the worst case before dispatch. Reclaim unused bytes after
    // each batch, preserving anchor priority and deterministic skip decisions.
    let mut parsed = BTreeMap::new();
    while !files.is_empty() && remaining > 0 {
        let width = (remaining / FILE_LIMIT as usize).clamp(1, files.len());
        let (batch, rest) = files.split_at(width);
        let reads = crate::parallel::parse(batch, |&(file, ext)| {
            let src = read(source, file, remaining)?;
            Some((src.len(), analyze(file, &src, ext)))
        });
        for ((file, _), result) in batch.iter().zip(reads) {
            if let Some((bytes, facts)) = result {
                remaining -= bytes;
                if let Some(facts) = facts {
                    parsed.insert((*file).to_owned(), facts);
                }
            }
        }
        files = rest;
    }
    parsed
}

pub(super) fn route_key(p: &str) -> String {
    p.split('/')
        .map(|s| {
            if (s.starts_with('{') && s.ends_with('}'))
                || s.starts_with(':')
                || (s.starts_with('[') && s.ends_with(']'))
                || (s.starts_with('<') && s.ends_with('>'))
            {
                "{}"
            } else {
                s
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

pub(super) fn scan(
    source: &Path,
    owners: BTreeMap<String, Vec<usize>>,
    groups: &mut Vec<Feature>,
    links: &mut BTreeSet<Link>,
    sources: &super::sources::Sources,
    report: &mut Report,
) -> Value {
    let files: Vec<_> = owners
        .keys()
        .chain(&sources.web)
        .filter_map(|file| Some((file.as_str(), extension(file)?)))
        .collect();
    let parsed = parse_files(source, &files, TOTAL_LIMIT, analyze);
    let skipped = files.len() - parsed.len();
    for (file, _) in &files {
        if !parsed.contains_key(*file) {
            report.gap("skippedFile", String::new(), Site::at(file, 0), vec![]);
        }
    }
    let (count, unmatched, limited) =
        relate(source, owners, groups, links, sources, report, parsed);
    json!({"parsed":count,"skipped":skipped,"unmatched":unmatched,"limited":limited})
}

/// The regular guide and the incremental index must resolve the same imports,
/// prefixes and endpoints. Re-link the whole set after any edit: one new
/// handler, alias or re-export can change the meaning of an unchanged caller.
fn relate(
    source: &Path,
    mut owners: BTreeMap<String, Vec<usize>>,
    groups: &mut Vec<Feature>,
    links: &mut BTreeSet<Link>,
    sources: &super::sources::Sources,
    report: &mut Report,
    mut parsed: BTreeMap<String, Facts>,
) -> (usize, usize, bool) {
    let mut endpoints: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut requests = Vec::new();
    let (mut unmatched, mut limited) = (0, sources.web_limited);
    let mut related = BTreeSet::new();
    let mut uses = Vec::new();
    let mut aliases = aliases::Aliases::default();
    let mounts = mounts::resolve(source, &mut parsed, &mut aliases, &mut limited);
    for m in &mounts {
        related.insert(m.file.as_str());
        related.insert(m.target.as_str());
        uses.push((
            &m.file,
            m.line,
            &m.name,
            "mount",
            m.target.as_str(),
            m.target_line,
        ));
    }
    for (file, facts) in &parsed {
        if !facts.routes.is_empty() {
            related.insert(file.as_str());
        }
        for (name, line, kind) in &facts.uses {
            let Some(import) = facts.imports.get(name) else {
                continue;
            };
            let export = match resolve_export(source, file, import, &parsed, &mut aliases) {
                Ok(export) => export,
                Err(Miss::External) => continue,
                Err(Miss::Unknown) => {
                    unmatched += 1;
                    report.gap(
                        "unresolvedImport",
                        name.clone(),
                        Site::at(file, *line),
                        vec![],
                    );
                    continue;
                }
            };
            related.insert(file.as_str());
            related.insert(export.file);
            let kind = match kind {
                UseKind::Call => "call",
                UseKind::Component => "component",
            };
            uses.push((file, *line, name, kind, export.file, export.line));
            // Editing a barrel may affect all its consumers, but changing one
            // exported component must not propagate through unrelated exports.
            for (via, at) in export.via {
                related.insert(via);
                uses.push((file, *line, name, "reexport", via, at));
            }
        }
    }
    for file in related {
        if !owners.contains_key(file) {
            let mut evidence = super::file_feature(file);
            evidence.files.clear();
            evidence.read_only_file = Some(file.to_owned());
            evidence.evidence_only = sources.untracked.contains(file);
            owners.insert(file.to_owned(), vec![groups.len()]);
            groups.push(evidence);
        }
    }
    for (file, line, name, kind, target, target_line) in uses {
        for &from in &owners[file] {
            for &to in &owners[target] {
                links.insert(Link {
                    from,
                    to,
                    kind,
                    label: name.clone(),
                    file: file.clone(),
                    line,
                    target_file: target.to_owned(),
                    target_line,
                });
            }
        }
    }
    let count = parsed.len();
    for (file, facts) in parsed {
        for (line, name) in facts.dynamic_requests {
            report.gap("dynamicRequest", name, Site::at(&file, line), vec![]);
        }
        for r in facts.routes {
            for &id in &owners[&file] {
                groups[id].routes.insert(r.clone());
            }
            match r.kind {
                RouteKind::Api => endpoints
                    .entry((r.method.clone(), route_key(&r.path)))
                    .or_default()
                    .push(r),
                RouteKind::Request => requests.push(r),
                _ => {}
            }
        }
    }
    for call in requests {
        let key = (call.method.clone(), route_key(&call.path));
        let matches = endpoints.get(&key).map(Vec::as_slice).unwrap_or_default();
        let [handler] = matches else {
            unmatched += 1;
            if matches.is_empty() {
                let others: Vec<_> = METHODS
                    .iter()
                    .filter_map(|method| endpoints.get(&(method.to_string(), key.1.clone())))
                    .flatten()
                    .take(8)
                    .collect();
                if !others.is_empty() {
                    report.other_methods(&call, &others);
                    continue;
                }
            }
            report.gap(
                if matches.is_empty() {
                    "unmatchedRequest"
                } else {
                    "ambiguousRequest"
                },
                format!("{} {}", call.method, call.path),
                Site::at(&call.file, call.line),
                matches
                    .iter()
                    .take(8)
                    .map(|r| Site::at(&r.file, r.line))
                    .collect(),
            );
            continue;
        };
        report.matched_http += 1;
        for &from in &owners[&call.file] {
            for &to in &owners[&handler.file] {
                links.insert(Link {
                    from,
                    to,
                    kind: "http",
                    label: format!("{} {}", call.method, call.path),
                    file: call.file.clone(),
                    line: call.line,
                    target_file: handler.file.clone(),
                    target_line: handler.line,
                });
            }
        }
    }
    (count, unmatched, limited)
}

pub(super) fn indexed_links(
    source: &Path,
    parsed: BTreeMap<String, Facts>,
) -> (BTreeSet<Link>, bool) {
    let mut links = BTreeSet::new();
    let (_, _, limited) = relate(
        source,
        BTreeMap::new(),
        &mut Vec::new(),
        &mut links,
        &super::sources::Sources::default(),
        &mut Report::default(),
        parsed,
    );
    (links, limited)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_readable_parse_error_costs_bytes_but_a_skipped_file_does_not() {
        let dir = tempfile::tempdir().unwrap();
        let source = dunce::canonicalize(dir.path()).unwrap();
        let files = [
            ("missing.ts", "ts"),
            ("bad.ts", "ts"),
            ("large.ts", "ts"),
            ("small.ts", "ts"),
            ("later.ts", "ts"),
        ];
        fs::write(source.join("bad.ts"), "const =").unwrap();
        fs::write(source.join("large.ts"), "hello").unwrap();
        fs::write(source.join("small.ts"), "x()").unwrap();
        fs::write(source.join("later.ts"), "a").unwrap();
        let parsed = parse_files(&source, &files, 10, analyze);
        assert_eq!(parsed.keys().collect::<Vec<_>>(), ["small.ts"]);
    }
}
