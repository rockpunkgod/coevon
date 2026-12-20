//! Read-only view of an existing map. Grouping, call-site hints and suggested labels
//! never become authority to write a file. Dispatch re-resolves the original step IDs.
pub mod signals;
mod trace;
mod web;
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
    ids: Vec<String>,
    files: BTreeSet<String>,
    tests: BTreeSet<String>,
    shared: BTreeSet<usize>,
    routes: BTreeSet<Route>,
    affected: BTreeSet<usize>,
    topic: &'static str,
}

#[derive(Serialize, Ord, PartialOrd, Eq, PartialEq, Clone)]
struct Route {
    kind: &'static str,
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
    let keywords: BTreeSet<_> = s.split(|c: char| !c.is_alphanumeric()).collect();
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
    let discover = by_file(doc) && ws.repo.join(".git").exists();
    let mut coverage = web::scan(&ws.source, owners, &mut groups, &mut links, discover);
    // Trace consumers back from a handler to the component and page that depend on it.
    // Map flow edges point forward. Sequential layout alone is not evidence of a call.
    let mut consumers = vec![BTreeSet::new(); groups.len()];
    for edge in &links {
        // A mount can affect its handlers. Following it backwards would
        // bring unrelated siblings into a selected handler's impact set.
        if matches!(edge.kind, "map" | "mount") {
            consumers[edge.from].insert(edge.to);
        } else {
            consumers[edge.to].insert(edge.from);
        }
    }
    for (idx, g) in groups.iter_mut().enumerate() {
        let mut pending = std::collections::VecDeque::from([idx]);
        'visit: while let Some(next) = pending.pop_front() {
            for &caller in &consumers[next] {
                if g.affected.len() >= 250 {
                    coverage["limited"] = true.into();
                    break 'visit;
                }
                if caller != idx && g.affected.insert(caller) {
                    pending.push_back(caller);
                }
            }
        }
    }
    for g in &mut groups {
        g.topic = topic(&g.name.to_lowercase());
        if g.topic.is_empty() {
            let names: BTreeSet<_> = g
                .routes
                .iter()
                .filter(|r| r.kind != "request")
                .map(|r| topic(&r.path.to_lowercase()))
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
    Ok(json!({"groups": groups,"links":links,"coverage":coverage}))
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
        .and_then(|groups| groups.iter().find(|g| g["readOnlyFile"] == file))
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
