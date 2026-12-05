//! Proposal versions are journal entries. Approval validates one exact version and leaves live map data untouched.
pub mod approval;
use super::{
    activity::{Assignment, Journal},
    map_edit,
};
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
        .ok_or_else(|| format!("{k} 需要非空文字"))
}
fn optional_list<'a>(v: &'a Value, k: &str) -> Result<Vec<&'a str>, String> {
    let Some(list) = v.get(k) else {
        return Ok(vec![]);
    };
    let a = list.as_array().ok_or_else(|| format!("{k} 需要文字列表"))?;
    a.iter()
        .map(|v| {
            v.as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| format!("{k} 需要非空文字"))
        })
        .collect()
}
pub fn validate(doc: &MapDocument, items: &Value) -> Result<(), String> {
    let a = items
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or("提案至少需要一条差异")?;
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
        let obj = item.as_object().ok_or("每条差异需要对象")?;
        let key = required(item, "key")?;
        if item["key"] != key {
            return Err("差异编号含有首尾空格".into());
        }
        if !keys.insert(key) {
            return Err(format!("重复差异编号 {key}"));
        }
        let op = required(item, "op")?;
        let fields: &[&str] = match op {
            "add_step" => &["id", "stage", "title", "what", "code", "modules"],
            "add_module" => &["id", "name", "kind", "group", "what", "code", "via"],
            "retire" => &["id", "destination"],
            "flow" => &["group", "from", "to", "label", "remove"],
            _ => return Err(format!("地图改动 {key} 里有认不出的操作或内容")),
        };
        if obj.keys().any(|k| {
            !["op", "key", "depends_on"].contains(&k.as_str()) && !fields.contains(&k.as_str())
        }) {
            return Err(format!("地图改动 {key} 里有认不出的操作或内容"));
        }
        match op {
            "add_step" | "add_module" => {
                let id = required(item, "id")?;
                if item["id"] != id {
                    return Err("编号含有首尾空格".into());
                }
                if !reserved.insert(id) {
                    return Err(format!("{id} 已使用或已退役"));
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
                        return Err(format!("无效的段或步骤编号 {id}"));
                    }
                    required(item, "title")?;
                    required(item, "what")?;
                    if item["code"].as_array().is_none_or(|v| v.is_empty()) {
                        return Err("新步骤需要代码位置".into());
                    }
                } else {
                    if id.starts_with('-')
                        || !id
                            .bytes()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                    {
                        return Err("无效模块编号".into());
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
                        return Err("代码位置应在源码根内".into());
                    }
                }
                known.insert(id);
            }
            "retire" => {
                let id = required(item, "id")?;
                if !steps.contains(id) || !retire.insert(id) {
                    return Err(format!("步骤不能退役 {id}"));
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
                            return Err("handoff 引用不存在的段".into());
                        }
                        required(item, "label")?;
                    }
                    "links" | "loops" => {
                        required(item, "from")?;
                        required(item, "to")?;
                        if item.get("remove").is_some_and(|v| !v.is_boolean()) {
                            return Err("remove 需要布尔值".into());
                        }
                    }
                    _ => return Err("未知流向类别".into()),
                }
                let slot = (group, item["from"].as_str(), item["to"].as_str());
                if !slots.insert(slot) {
                    return Err(format!("多条差异修改同一流向 {slot:?}"));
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
            return Err("引用的差异不存在".into());
        }
        if i["op"] == "retire"
            && !i["destination"]
                .as_str()
                .is_some_and(|v| known.contains(v) && !retire.contains(v))
        {
            return Err("退役去向不存在或已退役".into());
        }
        if optional_list(i, "via")?
            .iter()
            .chain(optional_list(i, "modules")?.iter())
            .any(|v| !modules.contains(v.split(':').next().unwrap_or("")))
        {
            return Err("引用的接口模块不存在".into());
        }
        if i["op"] == "flow" {
            if ["from", "to"]
                .iter()
                .filter_map(|k| i[k].as_str())
                .any(|id| !known.contains(id) || (i["remove"] != true && retire.contains(id)))
            {
                return Err("流向引用不存在或退役的对象".into());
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
                return Err("要删除的流向不存在".into());
            }
        }
    }
    Ok(())
}
impl Journal {
    pub(crate) fn propose(&self, actor: &Assignment, data: Value) -> Result<Value, String> {
        let row=self.record(actor,"proposal",data,true,|tx,d|{
            let query=format!("SELECT COUNT(*) FROM events WHERE json_extract(body,'$.kind')='proposal' AND json_extract(body,'$.data.proposal')=?1 AND {}",crate::activity::WORKSPACE_MATCH);
            let key=d["proposal"].as_str().ok_or("缺少提案编号")?;
            let workspace=self.repo.to_str().ok_or("工作区路径需要 UTF-8")?;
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
            return Err("需要 approve 或 reject".into());
        }
        let proposal = required(args, "proposal")?;
        let expected = required(args, "expected")?;
        let _guard = map_edit::guard(&self.map)?;
        let bytes = fs::read(&self.map).map_err(|e| e.to_string())?;
        let current = map_edit::revision(&self.map, &bytes)?;
        if revision.is_some_and(|expected| expected != current) {
            return Err("地图自审阅后已变化，请重新核对".into());
        }
        let doc: MapDocument = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        self.record(&Assignment::external("human"),action,json!({"proposal":proposal}),false,|tx,record|{
            let query=format!("SELECT body FROM events WHERE json_extract(body,'$.kind') IN ('proposal','approve','reject') AND json_extract(body,'$.data.proposal')=?1 AND {} ORDER BY seq DESC LIMIT 1",crate::activity::WORKSPACE_MATCH);
            let workspace=self.repo.to_str().ok_or("工作区路径需要 UTF-8")?;
            let latest:Option<String>=tx.query_row(&query,[proposal, workspace],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
            let row:Value=serde_json::from_str(latest.as_deref().unwrap_or("null")).map_err(|e|e.to_string())?;
            if row["kind"]!="proposal"||row["id"]!=expected{return Err("提案版本已变化或已处理".into())}
            if revision.is_some() && (row["map"].as_str().and_then(|path|dunce::canonicalize(path).ok()).as_ref()!=Some(&self.map) ||
                row["workspace"].as_str().and_then(|path|dunce::canonicalize(path).ok()).as_ref()!=Some(&self.repo)) {
                return Err("提案不属于所审阅的项目及工作区".into())
            }
            let items=args.get("items").unwrap_or(&row["data"]["items"]);
            if action=="approve"{validate(&doc,items)?}
            record["items"]=items.clone();record["version"]=row["data"]["version"].clone();record["steps"]=row["data"]["steps"].clone();Ok(())
        })
    }
}
