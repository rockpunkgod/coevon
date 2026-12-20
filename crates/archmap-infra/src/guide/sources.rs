//! A draft samples files for its steps. Remember already indexed local sources
//! that a tracked-file query cannot reproduce, without granting them to a task.
use super::{by_file, web};
use crate::Workspace;
use archmap_core::{anchor_text::split_anchor, MapDocument};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

const LIMIT: usize = 2000;

#[derive(Default)]
pub(super) struct Sources {
    pub web: Vec<String>,
    pub messages: Vec<String>,
    pub translations: Vec<String>,
    pub translations_limited: bool,
    pub untracked: BTreeSet<String>,
    pub web_limited: bool,
    pub messages_limited: bool,
}

fn eligible(file: &str) -> bool {
    !file.is_empty()
        && !file.contains([':', '\\'])
        && !file.chars().any(char::is_control)
        && !file.split('/').any(|p| {
            p.is_empty()
                || p.starts_with('.')
                || matches!(
                    p,
                    "node_modules"
                        | "vendor"
                        | "dist"
                        | "build"
                        | "bin"
                        | "obj"
                        | "target"
                        | "venv"
                        | "__pycache__"
                        | "fixtures"
                        | "__tests__"
                        | "tests"
                        | "test"
                )
        })
        && !file.contains(".test.")
        && !file.contains(".spec.")
        && !file.contains(".min.")
}

fn message(file: &str) -> bool {
    file.ends_with(".cs") || file.ends_with(".rs")
}

fn mixed<'a>(mut names: impl Iterator<Item = &'a str>) -> bool {
    let (mut cs, mut rs) = (false, false);
    names.any(|f| {
        cs |= f.ends_with(".cs");
        rs |= f.ends_with(".rs");
        cs && rs
    })
}

fn paths(list: &[u8]) -> impl Iterator<Item = &str> {
    list.split(|&b| b == 0)
        .filter_map(|s| std::str::from_utf8(s).ok())
        .filter(|s| !s.is_empty())
}

pub(crate) fn remember(map: &mut Value, files: &BTreeSet<String>, source: &Path, checkout: &Path) {
    let ipc = mixed(files.iter().map(String::as_str));
    if !ipc
        && !files
            .iter()
            .any(|f| web::extension(f).is_some() || f.ends_with(".ftl"))
    {
        return;
    }
    let local = if checkout.join(".git").exists() {
        // Intersect with the original snapshot. Never discover arbitrary new
        // untracked files when someone opens a saved map later.
        let Ok(list) = crate::git::run(
            source,
            &["ls-files", "-z", "--others", "--exclude-standard"],
        ) else {
            map["guideSources"] = json!({"limited":true});
            return;
        };
        Some(list)
    } else {
        None
    };
    let local = local
        .as_deref()
        .map(|list| paths(list).collect::<BTreeSet<_>>());
    let anchored: BTreeSet<_> = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        .chain(map["modules"].as_array().into_iter().flatten())
        .flat_map(|n| n["code"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .map(|a| split_anchor(a).0)
        .collect();
    let mut names: Vec<_> = files
        .iter()
        .map(String::as_str)
        .filter(|f| {
            (web::extension(f).is_some() || ipc && message(f) || f.ends_with(".ftl"))
                && eligible(f)
                && !anchored.contains(f)
                // A completed draft can lose the marker that enabled reading
                // tracked locales. They have no function anchors of their own.
                && (f.ends_with(".ftl") || local.as_ref().is_none_or(|set| set.contains(f)))
        })
        .take(LIMIT + 1)
        .collect();
    if !names.is_empty() {
        let limited = names.len() > LIMIT;
        names.truncate(LIMIT);
        map["guideSources"] = json!({"files":names,"limited":limited});
    }
}

pub(super) fn discover(
    doc: &MapDocument,
    ws: &Workspace,
    owners: &BTreeMap<String, Vec<usize>>,
) -> Sources {
    let saved = doc.extra.get("guideSources").unwrap_or(&Value::Null);
    let local = saved["files"]
        .as_array()
        .into_iter()
        .flatten()
        .take(LIMIT)
        .filter_map(Value::as_str)
        .filter(|f| eligible(f) && !owners.contains_key(*f));
    let mut known = owners.keys().map(String::as_str).chain(local.clone());
    let cs = known.clone().any(|f| f.ends_with(".cs"));
    let rs = known.any(|f| f.ends_with(".rs"));
    let mut ipc = cs && rs;
    let web = by_file(doc);
    let fluent = web
        || owners.keys().any(|f| f.ends_with(".ftl"))
        || local.clone().any(|f| f.ends_with(".ftl"));
    let mut limited = saved["limited"] == true
        || saved["files"]
            .as_array()
            .is_some_and(|files| files.len() > LIMIT);
    let mut result = Sources::default();
    let mut tracked = BTreeSet::new();
    if (fluent || ipc) && ws.repo.join(".git").exists() {
        match crate::git::run(
            &ws.source,
            &[
                "ls-files", "-z", "--cached", "--", "*.tsx", "*.ts", "*.jsx", "*.js", "*.mjs",
                "*.cjs", "*.mts", "*.cts", "*.py", "*.cs", "*.rs", "*.ftl",
            ],
        ) {
            Ok(list) => {
                if !ipc && web {
                    let has = |ext: &str| paths(&list).any(|f| f.ends_with(ext) && eligible(f));
                    ipc = (cs || has(".cs")) && (rs || has(".rs"));
                }
                for f in paths(&list).filter(|f| !owners.contains_key(*f) && eligible(f)) {
                    let (set, cut) = if ipc && message(f) {
                        (&mut result.messages, &mut result.messages_limited)
                    } else if fluent && f.ends_with(".ftl") {
                        (&mut result.translations, &mut result.translations_limited)
                    } else if web && web::extension(f).is_some() {
                        (&mut result.web, &mut result.web_limited)
                    } else {
                        continue;
                    };
                    if set.len() >= LIMIT {
                        *cut = true;
                        continue;
                    }
                    if tracked.insert(f.to_owned()) {
                        set.push(f.to_owned());
                    }
                }
            }
            Err(_) => limited = true,
        }
    }
    for f in local {
        if tracked.contains(f) || !result.untracked.insert(f.to_owned()) {
            continue;
        }
        if ipc && message(f) {
            if result.messages.len() < LIMIT {
                result.messages.push(f.into())
            } else {
                result.messages_limited = true
            }
        } else if f.ends_with(".ftl") {
            if result.translations.len() < LIMIT {
                result.translations.push(f.into())
            } else {
                result.translations_limited = true
            }
        } else if web::extension(f).is_some() {
            if result.web.len() < LIMIT {
                result.web.push(f.into())
            } else {
                result.web_limited = true
            }
        }
    }
    result.web_limited |= limited && web;
    result.translations_limited |= limited && fluent;
    result.messages_limited |= limited && ipc;
    result
}
