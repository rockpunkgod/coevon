//! Proposal versions are journal entries. Approval validates one exact version and leaves live map data untouched.
pub mod approval;
use super::{
    activity::{Assignment, Journal},
    map_edit,
};
use crate::i18n::say;
use archmap_core::MapDocument;
use rusqlite::OptionalExtension;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    path::{Component, Path},
};
fn required<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    v[k].as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| say("check-needs-non-empty-text", &[("k", &k)]))
}
fn optional_list<'a>(v: &'a Value, k: &str) -> Result<Vec<&'a str>, String> {
    let Some(list) = v.get(k) else {
        return Ok(vec![]);
    };
    let a = list
        .as_array()
        .ok_or_else(|| say("check-needs-list-text", &[("k", &k)]))?;
    a.iter()
        .map(|v| {
            v.as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| say("check-needs-non-empty-text", &[("k", &k)]))
        })
        .collect()
}
pub fn validate(doc: &MapDocument, items: &Value) -> Result<(), String> {
    let a = items
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or(say("run-proposal-needs-at-least", &[]))?;
    let stages: HashSet<_> = doc.stages.iter().map(|s| s.id.as_str()).collect();
    let steps: HashSet<_> = doc.nodes().map(|n| n.id.as_str()).collect();
    let mut modules: HashSet<_> = doc.modules.iter().map(|m| m.id.as_str()).collect();
    let mut known = stages
        .iter()
        .chain(&steps)
        .chain(&modules)
        .copied()
        .collect::<HashSet<_>>();
    let mut reserved = known.clone();
    if let Some(r) = doc.extra.get("retired").and_then(Value::as_object) {
        reserved.extend(r.keys().map(String::as_str));
    }
    let (mut keys, mut retire, mut slots) = (HashSet::new(), HashSet::new(), HashSet::new());
    for item in a {
        let obj = item
            .as_object()
            .ok_or(say("proposal-each-difference-needs-object", &[]))?;
        let key = required(item, "key")?;
        if item["key"] != key {
            return Err(say("proposal-difference-key-has-spaces", &[]));
        }
        if !keys.insert(key) {
            return Err(say("run-difference-key-used-twice", &[("key", &key)]));
        }
        let op = required(item, "op")?;
        let fields: &[&str] = match op {
            "add_step" => &["id", "stage", "title", "what", "code", "modules"],
            "add_module" => &["id", "name", "kind", "group", "what", "code", "via"],
            "retire" => &["id", "destination"],
            "flow" => &["group", "from", "to", "label", "remove"],
            _ => return Err(say("proposal-map-change-has-operation", &[("key", &key)])),
        };
        if obj.keys().any(|k| {
            !["op", "key", "depends_on"].contains(&k.as_str()) && !fields.contains(&k.as_str())
        }) {
            return Err(say("proposal-map-change-has-operation", &[("key", &key)]));
        }
        match op {
            "add_step" | "add_module" => {
                let id = required(item, "id")?;
                if item["id"] != id {
                    return Err(say("proposal-id-has-spaces-at", &[]));
                }
                if !reserved.insert(id) {
                    return Err(say("proposal-in-use-or-retired", &[("id", &id)]));
                }
                if op == "add_step" {
                    let stage = item["stage"].as_str().unwrap_or("");
                    let suffix = id.strip_prefix(stage).unwrap_or("");
                    let num = suffix.trim_end_matches(|c: char| c.is_ascii_lowercase());
                    if !stages.contains(stage)
                        || num.is_empty()
                        || !num.bytes().all(|v| v.is_ascii_digit())
                        || suffix.len() - num.len() > 1
                    {
                        return Err(say("proposal-isn-t-valid-stage", &[("id", &id)]));
                    }
                    required(item, "title")?;
                    required(item, "what")?;
                    if item["code"].as_array().is_none_or(|v| v.is_empty()) {
                        return Err(say("proposal-new-step-needs-code", &[]));
                    }
                } else {
                    if id.starts_with('-')
                        || !id
                            .bytes()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                    {
                        return Err(say("proposal-not-valid-module-id", &[]));
                    }
                    required(item, "name")?;
                    modules.insert(id);
                }
                for anchor in optional_list(item, "code")? {
                    let f = archmap_core::anchor_text::split_anchor(anchor).0.trim();
                    let p = Path::new(f);
                    if f.is_empty()
                        || p.components().any(|c| {
                            matches!(
                                c,
                                Component::ParentDir | Component::RootDir | Component::Prefix(_)
                            )
                        })
                    {
                        return Err(say("proposal-code-location-must-be", &[]));
                    }
                }
                known.insert(id);
            }
            "retire" => {
                let id = required(item, "id")?;
                if !steps.contains(id) || !retire.insert(id) {
                    return Err(say("proposal-step-can-t-be", &[("id", &id)]));
                }
            }
            "flow" => {
                let group = required(item, "group")?;
                match group {
                    "handoff" => {
                        if !item["from"].as_str().is_some_and(|id| stages.contains(id))
                            || item.get("to").is_some()
                            || item["remove"] == true
                        {
                            return Err(say("proposal-handoff-refers-stage-doesn", &[]));
                        }
                        required(item, "label")?;
                    }
                    "links" | "loops" => {
                        required(item, "from")?;
                        required(item, "to")?;
                        if item.get("remove").is_some_and(|v| !v.is_boolean()) {
                            return Err(say("proposal-remove-needs-true-or", &[]));
                        }
                    }
                    _ => return Err(say("proposal-unknown-kind-flow", &[])),
                }
                let slot = (group, item["from"].as_str(), item["to"].as_str());
                if !slots.insert(slot) {
                    return Err(say(
                        "proposal-several-differences-change-same",
                        &[("slot", &format!("{:?}", slot))],
                    ));
                }
            }
            _ => unreachable!(),
        }
    }
    for i in a {
        if optional_list(i, "depends_on")?
            .iter()
            .any(|k| !keys.contains(k))
        {
            return Err(say("proposal-difference-refers-doesn-t", &[]));
        }
        if i["op"] == "retire"
            && !i["destination"]
                .as_str()
                .is_some_and(|v| known.contains(v) && !retire.contains(v))
        {
            return Err(say("proposal-retirement-destination-doesn-t", &[]));
        }
        if optional_list(i, "via")?
            .iter()
            .chain(optional_list(i, "modules")?.iter())
            .any(|v| !modules.contains(v.split(':').next().unwrap_or("")))
        {
            return Err(say("proposal-interface-module-refers-doesn", &[]));
        }
        if i["op"] == "flow" {
            if ["from", "to"]
                .iter()
                .filter_map(|k| i[k].as_str())
                .any(|id| !known.contains(id) || (i["remove"] != true && retire.contains(id)))
            {
                return Err(say("proposal-flow-refers-something-doesn", &[]));
            }
            if i["remove"] == true
                && !doc
                    .extra
                    .get(i["group"].as_str().unwrap_or(""))
                    .and_then(Value::as_array)
                    .is_some_and(|a| {
                        a.iter()
                            .any(|e| e["from"] == i["from"] && e["to"] == i["to"])
                    })
            {
                return Err(say("proposal-flow-remove-doesn-t", &[]));
            }
        }
    }
    Ok(())
}
impl Journal {
    pub(crate) fn propose(&self, actor: &Assignment, data: Value) -> Result<Value, String> {
        let row=self.record(actor,"proposal",data,true,|tx,d|{
            let query=format!("SELECT COUNT(*) FROM events WHERE json_extract(body,'$.kind')='proposal' AND json_extract(body,'$.data.proposal')=?1 AND {}",crate::activity::WORKSPACE_MATCH);
            let key=d["proposal"].as_str().ok_or(say("proposal-proposal-key-missing", &[]))?;
            let workspace=self.repo.to_str().ok_or(say("proposal-workspace-path-must-be", &[]))?;
            let n:i64=tx.query_row(&query,[key,workspace],|r|r.get(0)).map_err(|e|e.to_string())?;
            d["version"]=(n+1).into(); Ok(())
        })?;
        Ok(json!({"id":row["id"],"recorded":true}))
    }
    pub fn review(&self, args: &Value) -> Result<Value, String> {
        self.review_bound(args, None)
    }
    pub fn review_bound(&self, args: &Value, revision: Option<&str>) -> Result<Value, String> {
        let action = required(args, "action")?;
        if !matches!(action, "approve" | "reject") {
            return Err(say("proposal-needs-approve-or-reject", &[]));
        }
        let proposal = required(args, "proposal")?;
        let expected = required(args, "expected")?;
        let _guard = map_edit::guard(&self.map)?;
        let bytes = fs::read(&self.map).map_err(|e| e.to_string())?;
        let current = map_edit::revision(&self.map, &bytes)?;
        if revision.is_some_and(|expected| expected != current) {
            return Err(say("proposal-map-changed-after-review", &[]));
        }
        let doc: MapDocument = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        self.record(&Assignment::external("human"),action,json!({"proposal":proposal}),false,|tx,record|{
            let query=format!("SELECT body FROM events WHERE json_extract(body,'$.kind') IN ('proposal','approve','reject') AND json_extract(body,'$.data.proposal')=?1 AND {} ORDER BY seq DESC LIMIT 1",crate::activity::WORKSPACE_MATCH);
            let workspace=self.repo.to_str().ok_or(say("proposal-workspace-path-must-be", &[]))?;
            let latest:Option<String>=tx.query_row(&query,[proposal, workspace],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
            let row:Value=serde_json::from_str(latest.as_deref().unwrap_or("null")).map_err(|e|e.to_string())?;
            if row["kind"]!="proposal"||row["id"]!=expected{return Err(say("proposal-proposal-s-version-changed", &[]))}
            if revision.is_some() && (row["map"].as_str().and_then(|path|dunce::canonicalize(path).ok()).as_ref()!=Some(&self.map) ||
                row["workspace"].as_str().and_then(|path|dunce::canonicalize(path).ok()).as_ref()!=Some(&self.repo)) {
                return Err(say("proposal-proposal-doesn-t-belong", &[]))
            }
            let items=args.get("items").unwrap_or(&row["data"]["items"]);
            if action=="approve"{validate(&doc,items)?}
            record["items"]=items.clone();record["version"]=row["data"]["version"].clone();record["steps"]=row["data"]["steps"].clone();Ok(())
        })
    }
}
