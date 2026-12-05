//! Manual approvals are exact journal events. A basket can select a subset of their items.
use super::validate;
use crate::i18n::say;
use crate::{activity::Journal, check};
use archmap_core::MapDocument;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeSet, HashMap},
    path::Path,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub approval: String,
    pub item: Value,
    pub steps: Vec<String>,
}

fn text_list(v: &Value) -> impl Iterator<Item = &str> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str)
}
fn same(path: &Value, expected: &Path) -> bool {
    path.as_str()
        .and_then(|p| dunce::canonicalize(p).ok())
        .as_deref()
        == Some(expected)
}

fn events(path: &Path, repo: &Path) -> Result<Vec<Value>, String> {
    let journal = Journal::open(path, repo, None)?;
    Ok(journal
        .events(0)?
        .into_iter()
        .filter(|r| {
            matches!(r["kind"].as_str(), Some("proposal" | "approve" | "reject"))
                && same(&r["map"], &journal.map)
                && same(&r["workspace"], &journal.repo)
        })
        .collect())
}

pub fn confirm(
    path: &Path,
    repo: &Path,
    doc: &MapDocument,
    changes: &[Change],
    storage: &Path,
) -> Result<(), String> {
    if changes.is_empty() {
        return Ok(());
    }
    let repo = dunce::canonicalize(repo).map_err(|e| e.to_string())?;
    let project = events(path, &repo)?;
    let mut sources = vec![project];
    if changes
        .iter()
        .any(|c| !sources[0].iter().any(|r| r["id"] == c.approval))
    {
        for task in crate::board::scan_in(path, None, storage)?.tasks {
            if same(&task["main"], &repo) {
                let map = Path::new(
                    task["map"]
                        .as_str()
                        .ok_or(say("proposal-approval-task-map-missing", &[]))?,
                );
                let work = Path::new(
                    task["repo"]
                        .as_str()
                        .ok_or(say("proposal-approval-task-worktree-missing", &[]))?,
                );
                sources.push(events(map, work)?);
            }
        }
    }
    for change in changes {
        let (source, found) = sources
            .iter()
            .find_map(|rows| {
                rows.iter()
                    .find(|r| {
                        r["id"] == change.approval
                            && r["kind"] == "approve"
                            && r["self_report"] == false
                    })
                    .map(|r| (rows, r))
            })
            .ok_or(say("proposal-approval-approval-record-from-current", &[]))?;
        let latest = source
            .iter()
            .rev()
            .find(|r| r["data"]["proposal"] == found["data"]["proposal"]);
        if latest.is_none_or(|r| r["id"] != found["id"]) {
            return Err(say("proposal-approval-proposal-has-newer-version", &[]));
        }
        if !found["data"]["items"]
            .as_array()
            .is_some_and(|a| a.contains(&change.item))
        {
            return Err(say("proposal-approval-do-difference-doesn-t", &[]));
        }
        let mounted: BTreeSet<_> = text_list(&found["data"]["steps"])
            .chain(change.item["id"].as_str())
            .collect();
        let requested: BTreeSet<_> = change.steps.iter().map(String::as_str).collect();
        if requested != mounted || requested.len() != change.steps.len() {
            return Err(say("proposal-approval-do-target-doesn-t", &[]));
        }
    }
    validate(
        doc,
        &Value::Array(changes.iter().map(|c| c.item.clone()).collect()),
    )
}

pub fn verify(map: &Value, source: &Path, changes: &[Change]) -> Result<Vec<Value>, String> {
    let mut rows = Vec::new();
    if changes.is_empty() {
        return Ok(rows);
    }
    let source = source.canonicalize().map_err(|e| e.to_string())?;
    let mut files = HashMap::new();
    for change in changes {
        let item = &change.item;
        let id = item["id"].as_str().unwrap_or("");
        let stages = map["stages"]
            .as_array()
            .ok_or(say("proposal-approval-map-has-no-stages", &[]))?;
        let step = stages.iter().find_map(|s| {
            s["nodes"]
                .as_array()?
                .iter()
                .find(|n| n["id"] == id)
                .map(|n| (s, n))
        });
        let mut issues = Vec::new();
        match item["op"].as_str() {
            Some("add_step" | "add_module") => {
                let object = if item["op"] == "add_step" {
                    step.filter(|(s, _)| s["id"] == item["stage"])
                        .map(|(_, n)| n)
                } else {
                    map["modules"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .find(|n| n["id"] == id)
                };
                let object = object.unwrap_or(&Value::Null);
                if object.is_null() {
                    issues.push(say("proposal-approval-object-or-its-stage", &[]));
                }
                for field in ["title", "what", "name", "kind", "group"] {
                    if item.get(field).is_some() && object[field] != item[field] {
                        issues.push(say(
                            "proposal-approval-differs-from-what-was",
                            &[("field", &field)],
                        ));
                    }
                }
                for field in ["code", "via", "modules"] {
                    for text in text_list(&item[field]) {
                        if !text_list(&object[field]).any(|v| v == text) {
                            issues.push(say(
                                "proposal-approval-approved-relation-missing",
                                &[("field", &field), ("text", &text)],
                            ));
                        }
                    }
                }
                let refs = text_list(&item["code"])
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                check::legacy_refs(id, &refs, &source, &mut files, &mut issues)?;
            }
            Some("retire") => {
                if step.is_some() || map["retired"][id] != item["destination"] {
                    issues.push(say("proposal-approval-step-still-in-use", &[]));
                }
            }
            Some("flow") if item["group"] == "handoff" => {
                if !stages
                    .iter()
                    .any(|s| s["id"] == item["from"] && s["handoff"] == item["label"])
                {
                    issues.push(say("proposal-approval-stage-handoff-doesn-t", &[]));
                }
            }
            Some("flow") => {
                let matches: Vec<_> = map[item["group"].as_str().unwrap_or("")]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|e| e["from"] == item["from"] && e["to"] == item["to"])
                    .collect();
                let applied = if item["remove"] == true {
                    matches.is_empty()
                } else {
                    matches.iter().any(|e| {
                        e["label"].as_str().unwrap_or("") == item["label"].as_str().unwrap_or("")
                    })
                };
                if !applied {
                    issues.push(say("proposal-approval-flow-differs-from-what", &[]));
                }
            }
            _ => return Err(say("proposal-approval-unknown-approval-operation", &[])),
        }
        rows.push(json!({"key":item["key"],"passed":issues.is_empty(),"reason":if issues.is_empty(){say("proposal-approval-checked", &[])}else{issues.join(&say("assembly-warning-sep", &[]))}}));
    }
    Ok(rows)
}
