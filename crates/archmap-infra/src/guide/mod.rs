//! Read-only view of an existing map. Grouping, call-site hints and suggested labels
//! never become authority to write a file. Dispatch re-resolves the original step IDs.
mod diagnostics;
pub mod index;
pub mod signals;
mod sources;
mod trace;
mod web;
pub(crate) use sources::remember;
pub use trace::{locate_error, TRACE_BYTES};

use crate::Workspace;
use archmap_core::{anchor_text::split_anchor, MapDocument};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Component, Path};

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Feature {
    id: String,
    name: String,
    // Tracked but absent from a draft's anchors. Never offered to trial_scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    read_only_file: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    evidence_only: bool,
    ids: Vec<String>,
    files: BTreeSet<String>,
    tests: BTreeSet<String>,
    shared: BTreeSet<usize>,
    routes: BTreeSet<Route>,
    affected: Vec<usize>,
    affected_limited: bool,
    topic: &'static str,
}

#[derive(Serialize, serde::Deserialize, Ord, PartialOrd, Eq, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum RouteKind {
    Api,
    Page,
    Request,
}
impl RouteKind {
    fn name(self) -> &'static str {
        match self {
            Self::Api => "api",
            Self::Page => "page",
            Self::Request => "request",
        }
    }
}

#[derive(Serialize, serde::Deserialize, Ord, PartialOrd, Eq, PartialEq, Clone)]
struct Route {
    kind: RouteKind,
    path: String,
    method: String,
    file: String,
    line: usize,
}

#[derive(Serialize, Ord, PartialOrd, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Link {
    from: usize,
    to: usize,
    kind: &'static str,
    label: String,
    file: String,
    line: usize,
    target_file: String,
    target_line: usize,
}

fn local_name(s: &str) -> Option<String> {
    let file = split_anchor(s).0.replace('\\', "/");
    if file.is_empty()
        || file.contains(':')
        || file.contains('\0')
        || Path::new(&file)
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return None;
    }
    Some(file)
}

// These are suggestions for display. Never derive an API link from a keyword.
fn topic(s: &str) -> &'static str {
    // Keep both spellings: SignIn is a word here, while PayButton and
    // sendOrderEmail contribute separate words. Never match "pay" in "payload".
    let mut label = String::with_capacity(s.len());
    let mut lower = false;
    let mut split = false;
    for c in s.chars() {
        if c.is_uppercase() && lower {
            split = true;
            label.push(' ');
        }
        label.extend(c.to_lowercase());
        lower = c.is_lowercase();
    }
    if split {
        label.push(' ');
        label.push_str(&s.to_lowercase());
    }
    let keywords: BTreeSet<_> = label.split(|c: char| !c.is_alphabetic()).collect();
    for (topic, words) in [
        ("refund", &["refund", "refunds", "退款"][..]),
        ("checkout", &["checkout", "结账", "结算"]),
        (
            "login",
            &["signin", "login", "auth", "authentication", "登录", "认证"],
        ),
        ("payment", &["payment", "payments", "pay", "stripe", "支付"]),
        (
            "email",
            &["email", "emails", "mail", "mailer", "smtp", "邮件"],
        ),
        ("order", &["order", "orders", "订单"]),
        ("cart", &["cart", "basket", "购物车"]),
        ("search", &["search", "搜索"]),
        ("profile", &["profile", "account", "个人资料"]),
        ("settings", &["settings", "设置"]),
        ("database", &["database", "db", "数据库"]),
    ] {
        if words.iter().any(|w| keywords.contains(w)) {
            return topic;
        }
    }
    ""
}

impl Feature {
    fn add(&mut self, node: &archmap_core::Node) {
        if self.ids.last() != Some(&node.id) {
            self.ids.push(node.id.clone());
            self.tests.extend(
                node.extra
                    .get("tests")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned),
            );
        }
    }
}

fn file_feature(file: &str) -> Feature {
    let path = Path::new(file);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or(file);
    let display = if matches!(stem, "page" | "route" | "index" | "__init__") {
        path.parent()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .unwrap_or(stem)
    } else {
        stem
    };
    Feature {
        id: format!("file:{file}"),
        name: display.replace(['_', '-'], " "),
        files: BTreeSet::from([file.to_owned()]),
        ..Feature::default()
    }
}

fn by_file(doc: &MapDocument) -> bool {
    doc.extra.get("draft").is_some_and(|d| d["by"] == "code")
        || doc
            .extra
            .get("guideGrouping")
            .is_some_and(|g| g == "web-files")
}

/// Removing the draft marker must not merge individually locked pages back
/// into one permission or make the unanchored routes disappear.
pub fn keep_web_groups(doc: &MapDocument) -> bool {
    by_file(doc)
        && doc
            .nodes()
            .flat_map(|n| &n.code)
            .chain(doc.modules.iter().flat_map(|m| &m.code))
            .any(|a| web::extension(split_anchor(a).0).is_some())
}

fn features(doc: &MapDocument) -> Vec<Feature> {
    let mut groups = Vec::new();
    // Generated stages are a reading order. Even one step may span a Next.js
    // page and a component. Keep separate, independently selectable file scopes.
    let by_code = by_file(doc);
    let mut web_files = HashMap::new();
    for s in &doc.stages {
        if s.nodes.is_empty() {
            continue;
        }
        let mut group = Feature {
            id: format!("stage:{}", s.id),
            name: if s.name.trim().is_empty() {
                s.nodes[0].title.clone()
            } else {
                s.name.clone()
            },
            ..Feature::default()
        };
        for n in &s.nodes {
            let mut on_stage = n.code.is_empty();
            for file in n.code.iter().filter_map(|a| local_name(a)) {
                if by_code && web::extension(&file).is_some() {
                    let idx = *web_files.entry(file.clone()).or_insert_with(|| {
                        groups.push(file_feature(&file));
                        groups.len() - 1
                    });
                    groups[idx].add(n);
                } else {
                    group.files.insert(file);
                    on_stage = true;
                }
            }
            if on_stage {
                group.add(n);
            }
        }
        if !group.ids.is_empty() {
            groups.push(group);
        }
    }
    // An interface with no source references stays in the detailed view.
    for m in &doc.modules {
        if m.code.is_empty() {
            continue;
        }
        groups.push(Feature {
            id: format!("module:{}", m.id),
            ids: vec![m.id.clone()],
            name: m.name.clone(),
            files: m.code.iter().filter_map(|s| local_name(s)).collect(),
            ..Feature::default()
        });
    }
    groups
}

/// Resolve the same groups again on the host. An impact edge never grants access.
/// Resolve aliases on disk too, since two map paths can refer to the same file.
pub fn trial_scope(
    doc: &MapDocument,
    ws: &Workspace,
    chosen: &[String],
) -> Result<(Vec<String>, BTreeSet<String>), String> {
    let mut keys: BTreeSet<_> = chosen.iter().collect();
    let groups = features(doc);
    let mut ids = Vec::new();
    let mut selected_files = Vec::new();
    let mut locked = BTreeSet::new();
    let invalid = || crate::i18n::say("hsession-what-you-selected-no", &[]);
    if keys.is_empty() || keys.len() != chosen.len() {
        return Err(invalid());
    }
    for g in groups {
        let selected = keys.remove(&g.id);
        if selected {
            if g.files.is_empty() {
                return Err(invalid());
            }
            ids.extend(g.ids);
        }
        let mut selected_group = BTreeSet::new();
        for f in g.files {
            let path = crate::scope::scope_file(&ws.source, &ws.repo, &f);
            if selected {
                selected_group.insert(path?);
            } else if let Ok(path) = path {
                locked.insert(path);
            }
        }
        if selected {
            selected_files.push(selected_group);
        }
    }
    if !keys.is_empty() || selected_files.is_empty() {
        return Err(invalid());
    }
    let mut allow = BTreeSet::new();
    for files in selected_files {
        if files.is_subset(&locked) {
            return Err(crate::i18n::say(
                "guide-shared-file",
                &[("file", files.first().ok_or_else(invalid)?)],
            ));
        }
        allow.extend(files.difference(&locked).cloned());
    }
    let mut seen = BTreeSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    Ok((ids, allow))
}

/// A persistent edit hook must not silently turn a selected alias into
/// permission to edit its target, even when both are in this checkout.
pub fn edit_files(
    doc: &MapDocument,
    ws: &Workspace,
    chosen: &[String],
) -> Result<BTreeSet<String>, String> {
    let (_, files) = trial_scope(doc, ws, chosen)?;
    let root = crate::map_code::root_of(ws);
    for group in features(doc).into_iter().filter(|g| chosen.contains(&g.id)) {
        for file in group.files {
            crate::scope::open_plain(&ws.repo, &crate::map_code::in_repo(&root, &file))?;
        }
    }
    Ok(files)
}

/// Which of `files` the map joins directly to one that may be edited, each with the name of the step or
/// module that joins them. Steps that only follow each other in a stage are not joined: that is a reading order. What
/// the code itself joins is in the index (`index::neighbors`). Files are relative to the repository.
pub fn joined(
    doc: &MapDocument,
    ws: &Workspace,
    chosen: &[String],
    allowed: &BTreeSet<String>,
    files: &BTreeSet<&str>,
) -> BTreeMap<String, String> {
    let root = crate::map_code::root_of(ws);
    let items = doc
        .nodes()
        .map(|n| (n.id.as_str(), n.title.as_str(), &n.code))
        .chain(
            doc.modules
                .iter()
                .map(|m| (m.id.as_str(), m.name.as_str(), &m.code)),
        );
    let features = features(doc);
    let selected: BTreeSet<&str> = features
        .iter()
        .filter(|g| chosen.contains(&g.id))
        .flat_map(|g| g.ids.iter().map(String::as_str))
        .collect();
    let mut open: BTreeMap<&str, &str> = BTreeMap::new();
    let mut holds: Vec<(&str, String)> = Vec::new();
    for (id, title, code) in items {
        let on: BTreeSet<_> = code
            .iter()
            .filter_map(|a| local_name(a))
            .map(|f| crate::map_code::in_repo(&root, &f))
            .collect();
        if selected.contains(id) || on.iter().any(|f| allowed.contains(f)) {
            open.insert(id, if title.is_empty() { id } else { title });
        }
        for file in on {
            if files.contains(file.as_str()) {
                holds.push((id, file));
            }
        }
    }
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for (id, file) in &holds {
        if let Some(title) = open.get(id) {
            out.entry(file.clone()).or_insert_with(|| (*title).into());
        }
    }
    for e in doc.edges() {
        if e.trace_only || e.kind == "seq" {
            continue;
        }
        for (one, other) in [(&e.source, &e.target), (&e.target, &e.source)] {
            let Some(title) = open.get(other.as_str()) else {
                continue;
            };
            for (_, file) in holds.iter().filter(|(id, _)| id == one) {
                out.entry(file.clone()).or_insert_with(|| (*title).into());
            }
        }
    }
    out
}

// Share the old 250-per-feature response budget. A central router or a
// shared component can reach hundreds of pages on an otherwise sparse map.
// Keep dense graphs bounded and tell callers exactly which lists were cut.
fn impacts(groups: &mut [Feature], links: &BTreeSet<Link>) {
    let mut next = vec![Vec::new(); groups.len()];
    for edge in links {
        // Changing a registration can affect its handlers. Editing one handler
        // doesn't change the registration or its siblings. Preserve the original
        // link in both endpoints' evidence, but follow it only in this direction.
        let (from, to) = match edge.kind {
            "map" | "mount" => (edge.from, edge.to),
            _ => (edge.to, edge.from), // component, helper and HTTP consumers
        };
        next[from].push(to);
    }
    for children in &mut next {
        children.sort_unstable();
        children.dedup();
    }
    const SHARE: usize = 250;
    let mut seen = vec![usize::MAX; groups.len()];
    let mut spare = 0;
    let mut truncated = 0;
    for (i, group) in groups.iter_mut().enumerate() {
        group.trace(i, &next, &mut seen, SHARE);
        spare += SHARE - group.affected.len();
        truncated += usize::from(group.affected_limited);
    }
    if truncated != 0 && spare >= truncated {
        seen.fill(usize::MAX);
        for (i, group) in groups.iter_mut().enumerate() {
            if group.affected_limited {
                group.trace(i, &next, &mut seen, SHARE + spare / truncated);
            }
        }
    }
}

impl Feature {
    fn trace(&mut self, start: usize, next: &[Vec<usize>], seen: &mut [usize], limit: usize) {
        // Reuse the output as a BFS queue, preferring closer consumers if cut.
        self.affected.clear();
        self.affected_limited = false;
        seen[start] = start;
        let mut at = start;
        let mut head = 0;
        'visit: loop {
            for &to in &next[at] {
                if seen[to] == start {
                    continue;
                }
                if self.affected.len() == limit {
                    self.affected_limited = true;
                    break 'visit;
                }
                seen[to] = start;
                self.affected.push(to);
            }
            let Some(&to) = self.affected.get(head) else {
                break;
            };
            at = to;
            head += 1;
        }
        self.affected.sort_unstable();
    }
}

pub fn overview(doc: &MapDocument, ws: &Workspace) -> Result<Value, String> {
    let prefix = ws
        .source
        .strip_prefix(&ws.repo)
        .map_err(|_| "WORKSPACE_MISMATCH: source outside project")?
        .to_string_lossy()
        .replace('\\', "/");
    let mut groups = features(doc);
    let mut owners: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut ids = HashMap::new();
    for (idx, g) in groups.iter().enumerate() {
        // Never project an ambiguous map endpoint onto an arbitrary file.
        for id in &g.ids {
            ids.entry(id.clone())
                .and_modify(|v| *v = None)
                .or_insert(Some(idx));
        }
        for file in &g.files {
            owners.entry(file.clone()).or_default().push(idx);
        }
    }
    for members in owners.values().filter(|s| s.len() > 1) {
        for &i in members {
            groups[i]
                .shared
                .extend(members.iter().copied().filter(|&j| j != i));
        }
    }
    let mut links = BTreeSet::new();
    for e in doc.edges() {
        if e.trace_only
            || !(matches!(e.kind.as_str(), "link" | "uses" | "via" | "loop")
                || e.kind == "handoff" && !e.label.is_empty())
        {
            continue;
        }
        if let (Some(&Some(from)), Some(&Some(to))) = (ids.get(&e.source), ids.get(&e.target)) {
            if from != to {
                links.insert(Link {
                    from,
                    to,
                    kind: "map",
                    label: e.label,
                    file: String::new(),
                    line: 0,
                    target_file: String::new(),
                    target_line: 0,
                });
            }
        }
    }
    let sources = sources::discover(doc, ws, &owners);
    let mut report = diagnostics::Report::default();
    diagnostics::messages(&ws.source, &owners, &sources, &mut links, &mut report);
    diagnostics::translations(&ws.source, &owners, &sources, &mut report);
    let coverage = web::scan(
        &ws.source,
        owners,
        &mut groups,
        &mut links,
        &sources,
        &mut report,
    );
    report.finish(&prefix, doc);
    impacts(&mut groups, &links);
    for g in &mut groups {
        g.topic = topic(&g.name);
        if g.topic.is_empty() {
            let names: BTreeSet<_> = g
                .routes
                .iter()
                .filter(|r| r.kind != RouteKind::Request)
                .map(|r| topic(&r.path))
                .filter(|s| !s.is_empty())
                .collect();
            if names.len() == 1 {
                g.topic = names.first().copied().unwrap_or_default();
            }
        }
        if !prefix.is_empty() {
            if let Some(file) = &mut g.read_only_file {
                *file = format!("{prefix}/{file}");
            }
            g.files = std::mem::take(&mut g.files)
                .into_iter()
                .map(|file| format!("{prefix}/{file}"))
                .collect();
            for_prefix(&mut g.routes, &prefix);
        }
    }
    let mut links: Vec<_> = links.into_iter().collect();
    if !prefix.is_empty() {
        for link in &mut links {
            for f in [&mut link.file, &mut link.target_file] {
                if !f.is_empty() {
                    *f = format!("{prefix}/{f}");
                }
            }
        }
    }
    Ok(json!({"groups": groups,"links":links,"coverage":coverage,"diagnostics":report}))
}

/// Explicitly add one piece of discovered evidence to the map. This cannot
/// grant write access. The user has to select the newly mapped module later.
pub fn add_feature(
    doc: &MapDocument,
    ws: &Workspace,
    path: &Path,
    revision: &str,
    file: &str,
    name: &str,
) -> Result<String, String> {
    let stale = || crate::i18n::say("guide-stale", &[]);
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 160 || name.chars().any(char::is_control) {
        return Err(crate::i18n::say("modules-enter-module-name", &[]));
    }
    // Recheck that this is still tracked, within the bound source, and still
    // surfaced by the scanner. Do not accept arbitrary paths from the client.
    let view = overview(doc, ws)?;
    let code = view["groups"]
        .as_array()
        .and_then(|groups| {
            groups
                .iter()
                .find(|g| g["readOnlyFile"] == file && g["evidenceOnly"] != true)
        })
        .and_then(|g| g["id"].as_str()?.strip_prefix("file:"))
        .ok_or_else(stale)?;
    if code.trim() != code || crate::scope::scope_file(&ws.source, &ws.repo, code)? != file {
        return Err(stale());
    }
    let taken: BTreeSet<_> = doc
        .stages
        .iter()
        .map(|s| s.id.as_str())
        .chain(doc.nodes().map(|n| n.id.as_str()))
        .chain(doc.modules.iter().map(|m| m.id.as_str()))
        .collect();
    let id = (1..)
        .map(|n| format!("feature-{n}"))
        .find(|id| {
            !taken.contains(id.as_str())
                && doc.extra.get("retired").and_then(|r| r.get(id)).is_none()
        })
        .ok_or_else(stale)?;
    crate::module_edit::add_module_bound(
        path,
        ws,
        revision,
        &crate::module_edit::ModuleOptions {
            id,
            name: name.into(),
            code: vec![code.into()],
            ..Default::default()
        },
    )
}

/// The CLI, desktop and MCP quote the same revision of the bytes just parsed.
pub fn for_map(
    doc: &MapDocument,
    ws: &Workspace,
    path: &Path,
    bytes: &[u8],
) -> Result<Value, String> {
    let mut result = overview(doc, ws)?;
    result["revision"] = crate::map_edit::revision(path, bytes)?.into();
    Ok(result)
}

/// Emit the same checks as the desktop, without transferring the entire graph.
pub fn diagnose(
    doc: &MapDocument,
    ws: &Workspace,
    path: &Path,
    bytes: &[u8],
) -> Result<Value, String> {
    let mut view = for_map(doc, ws, path, bytes)?;
    let mut report = view["diagnostics"].take();
    report["revision"] = view["revision"].take();
    report["coverage"] = view["coverage"].take();
    report["incompleteImpacts"] = json!(view["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|g| g["affectedLimited"] == true)
        .map(|g| &g["id"])
        .collect::<Vec<_>>());
    Ok(report)
}

fn for_prefix(routes: &mut BTreeSet<Route>, prefix: &str) {
    *routes = std::mem::take(routes)
        .into_iter()
        .map(|mut r| {
            r.file = format!("{prefix}/{}", r.file);
            r
        })
        .collect();
}

#[cfg(test)]
mod tests;
