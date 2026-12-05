//! Manual approvals are exact journal events. A basket can select a subset of their items.
use super::validate;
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
                let map = Path::new(task["map"].as_str().ok_or("任务地图缺失")?);
                let work = Path::new(task["repo"].as_str().ok_or("任务工作树缺失")?);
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
            .ok_or("找不到当前工作区签发的批准记录")?;
        let latest = source
            .iter()
            .rev()
            .find(|r| r["data"]["proposal"] == found["data"]["proposal"]);
        if latest.is_none_or(|r| r["id"] != found["id"]) {
            return Err("提案已有新版或已撤回，请重新审阅".into());
        }
        if !found["data"]["items"]
            .as_array()
            .is_some_and(|a| a.contains(&change.item))
        {
            return Err("待办差异与原批准条目不符".into());
        }
        let mounted: BTreeSet<_> = text_list(&found["data"]["steps"])
            .chain(change.item["id"].as_str())
            .collect();
        let requested: BTreeSet<_> = change.steps.iter().map(String::as_str).collect();
        if requested != mounted || requested.len() != change.steps.len() {
            return Err("待办目标与批准范围不符".into());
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
        let stages = map["stages"].as_array().ok_or("地图缺少 stages")?;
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
                    issues.push("对象或所在段不符".into());
                }
                for field in ["title", "what", "name", "kind", "group"] {
                    if item.get(field).is_some() && object[field] != item[field] {
                        issues.push(format!("{field} 与批准内容不同"));
                    }
                }
                for field in ["code", "via", "modules"] {
                    for text in text_list(&item[field]) {
                        if !text_list(&object[field]).any(|v| v == text) {
                            issues.push(format!("缺少批准的 {field} 关系 {text}"));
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
                    issues.push("步骤仍在使用或退役去向不符".into());
                }
            }
            Some("flow") if item["group"] == "handoff" => {
                if !stages
                    .iter()
                    .any(|s| s["id"] == item["from"] && s["handoff"] == item["label"])
                {
                    issues.push("段交接内容不符".into());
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
                    issues.push("流向与批准内容不同".into());
                }
            }
            _ => return Err("未知批准操作".into()),
        }
        rows.push(json!({"key":item["key"],"passed":issues.is_empty(),"reason":if issues.is_empty(){"已核对".into()}else{issues.join("；")}}));
    }
    Ok(rows)
}
