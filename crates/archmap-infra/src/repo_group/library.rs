//! The module library: every stage, step and interface of a group's maps as one list to search, by name, description,
//! and the files and functions a step names, in Chinese or English. Matching is fuzzy and ranked (the `nucleo-matcher`
//! the Helix editor uses), with no model: "has this been written before" is answered from the maps.
use archmap_core::anchor_text::split_anchor;
use nucleo_matcher::{
    pattern::{CaseMatching, Normalization, Pattern},
    Config, Matcher, Utf32Str,
};
use serde_json::{json, Value};

/// One thing that can be found: a stage, a step or an interface of a repository.
#[derive(Clone, Debug)]
pub struct Entry {
    pub repo: String,
    /// "段", "步骤" or "接口".
    pub kind: &'static str,
    pub id: String,
    pub title: String,
    /// The stage a step is in.
    pub place: String,
    pub what: String,
    /// A step's code locations, as its map writes them.
    pub code: Vec<String>,
    /// What it is searched by: its words, and for a step the files and functions it names.
    text: String,
}

/// Everything a repository's map holds that can be found.
pub fn entries(repo: &str, map: &Value) -> Vec<Entry> {
    let s = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let mut out = Vec::new();
    for stage in map["stages"].as_array().into_iter().flatten() {
        let stage_name = s(&stage["name"]);
        out.push(Entry {
            repo: repo.to_owned(),
            kind: "段",
            id: s(&stage["id"]),
            title: stage_name.clone(),
            place: String::new(),
            what: s(&stage["where"]),
            code: Vec::new(),
            text: format!("{} {}", stage_name, s(&stage["where"])),
        });
        for node in stage["nodes"].as_array().into_iter().flatten() {
            let anchors: Vec<String> = node["code"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            let code: Vec<String> = anchors
                .iter()
                .map(|a| {
                    let (file, name) = split_anchor(a);
                    format!("{file} {name}")
                })
                .collect();
            out.push(Entry {
                repo: repo.to_owned(),
                kind: "步骤",
                id: s(&node["id"]),
                title: s(&node["title"]),
                place: stage_name.clone(),
                what: s(&node["what"]),
                code: anchors,
                text: format!(
                    "{} {} {} {}",
                    s(&node["title"]),
                    s(&node["what"]),
                    stage_name,
                    code.join(" ")
                ),
            });
        }
    }
    for module in map["modules"].as_array().into_iter().flatten() {
        let names: Vec<&str> = module["match"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        out.push(Entry {
            repo: repo.to_owned(),
            kind: "接口",
            id: s(&module["id"]),
            title: s(&module["name"]),
            place: s(&module["kind"]),
            what: s(&module["what"]),
            code: Vec::new(),
            text: format!(
                "{} {} {} {} {}",
                s(&module["name"]),
                s(&module["id"]),
                s(&module["kind"]),
                s(&module["what"]),
                names.join(" ")
            ),
        });
    }
    out
}

/// The entries that match a query, best first: a match in the name counts more than one in the description or code.
pub fn search<'a>(all: &'a [Entry], query: &str, limit: usize) -> Vec<(&'a Entry, u32)> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    let mut buf = Vec::new();
    let mut score =
        |text: &str, matcher: &mut Matcher| pattern.score(Utf32Str::new(text, &mut buf), matcher);
    let mut found: Vec<(&Entry, u32)> = all
        .iter()
        .filter_map(|e| {
            let by_title = score(&e.title, &mut matcher).map(|s| s * 2);
            let by_text = score(&e.text, &mut matcher);
            by_title.max(by_text).map(|s| (e, s))
        })
        .collect();
    found.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| a.0.repo.cmp(&b.0.repo))
            .then_with(|| a.0.id.cmp(&b.0.id))
    });
    found.truncate(limit);
    found
}

/// A found entry as the window and agents get it.
pub fn json(entry: &Entry) -> Value {
    json!({
        "repo": entry.repo, "kind": entry.kind, "id": entry.id, "title": entry.title,
        "place": entry.place, "what": entry.what.chars().take(120).collect::<String>(), "code": entry.code,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_and_interfaces_are_found_by_name_words_and_code_in_either_language() {
        let shop = json!({"stages": [{"id": "C", "name": "退款", "nodes": [
            {"id": "C1", "title": "申请退款", "what": "检查订单能不能退，写入退款单", "code": ["src/refunds.py:request"]},
            {"id": "C2", "title": "查询进度", "what": "返回退款单的状态", "code": ["src/refunds.py:status"]},
        ]}], "modules": [{"id": "gateway", "name": "支付网关", "kind": "外部服务", "what": "第三方支付", "match": ["pay_client"]}]});
        let firmware = json!({"stages": [{"id": "B", "name": "电机", "nodes": [
            {"id": "B1", "title": "PID 控制", "what": "按目标速度算占空比", "code": ["Core/Src/motor.c:pid_update"]},
        ]}]});
        let mut all = entries("shop", &shop);
        all.extend(entries("fw", &firmware));
        let top = |q: &str| {
            search(&all, q, 3)
                .first()
                .map(|(e, _)| format!("{}:{}", e.repo, e.id))
        };
        assert_eq!(top("退款单").as_deref(), Some("shop:C1"));
        assert_eq!(top("pid").as_deref(), Some("fw:B1"));
        assert_eq!(top("pid_update").as_deref(), Some("fw:B1"));
        assert_eq!(top("支付").as_deref(), Some("shop:gateway"));
        assert_eq!(top("pay_client").as_deref(), Some("shop:gateway"));
        assert!(search(&all, "   ", 3).is_empty());
        assert!(search(&all, "完全没有的词", 3).is_empty());
    }
}
