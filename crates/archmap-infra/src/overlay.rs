//! Fold immutable activity into a view. Self-reported progress cannot authorize a verdict.
use crate::i18n::say;
use archmap_core::MapDocument;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn array(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn agent_id(s: &str) -> String {
    match s.trim().to_lowercase().as_str() {
        "claude" | "claude code" | "claude-code" => "claude".into(),
        "agy" | "gemini" | "antigravity" => "gemini".into(),
        "codex" => "codex".into(),
        _ => s.trim().into(),
    }
}
fn display(k: &str) -> std::borrow::Cow<'_, str> {
    match k {
        "codex" => "Codex".into(),
        "claude" => "Claude Code".into(),
        "gemini" => "Gemini".into(),
        "" => say("overlay-outside-agent", &[]).into(),
        k => k.into(),
    }
}
fn actor_key(row: &Value) -> String {
    let role = text(&row["role_id"]);
    if role.is_empty() {
        agent_id(text(&row["agent"]))
    } else {
        format!("role:{role}")
    }
}
fn workspace_agent(row: &Value) -> Value {
    let agent = agent_id(text(&row["agent"]));
    json!({"role_id":text(&row["role_id"]),"role_label":say("overlay-outside-agent", &[]),"duty":say("overlay-works-in-workspace-as", &[]),
        "agent":agent,"agent_name":display(&agent),"model":"","effort":"","model_text":"","status":"running","status_detail":say("overlay-active-in-workspace", &[]),
        "current_steps":[],"planned_steps":[],"last_progress":"","progress_source":"","progress_at":"","updated_at":""})
}
/// Only a matching identity supplied by the fact index may color a prior JUnit report green.
pub struct CodeIdentity<'a> {
    pub commit: Option<&'a str>,
    pub snapshot: &'a str,
    pub has_gaps: bool,
}
pub fn project(doc: &MapDocument, rows: &[Value], identity: Option<&CodeIdentity<'_>>) -> Value {
    let answered: HashSet<_> = doc
        .history
        .iter()
        .filter(|h| h["kind"] == "decision")
        .filter_map(|h| h["question_id"].as_str())
        .collect();
    let mut output = json!({"steps":{},"questions":[],"proposals":[],"judgments":[],"stages":[],"workspace_agents":[],"tests":{},"module_evidence":{}});
    let (mut agents, mut proposals) = (Map::new(), Map::new());
    let mut last_tests = HashMap::new();
    let active = rows
        .iter()
        .rev()
        .filter(|r| {
            r["self_report"] != true
                && matches!(
                    text(&r["kind"]),
                    "task_status" | "agent_status" | "stage" | "verdict"
                )
        })
        .find_map(|r| r["data"].get("attempt").filter(|v| !v.is_null()));
    for row in rows {
        let data = &row["data"];
        let kind = text(&row["kind"]);
        let own = row["self_report"] == true;
        if let (Some(actual), Some(a)) = (
            active,
            data.get("attempt").or_else(|| row.get("attempt_id")),
        ) {
            if a != actual && !matches!(kind, "module_evidence" | "test_result") {
                continue;
            }
        }
        if own
            && !matches!(
                kind,
                "claim" | "progress" | "question" | "proposal" | "module_evidence" | "test_result"
            )
        {
            continue;
        }
        match kind {
            "verdict" => output["judgments"]
                .as_array_mut()
                .unwrap()
                .push(data.clone()),
            "stage" => output["stages"].as_array_mut().unwrap().push(data.clone()),
            "proposal" | "approve" | "reject" => {
                if let Some(id) = data["proposal"].as_str() {
                    proposals.insert(id.into(), row.clone());
                }
            }
            "question" if !answered.contains(text(&row["id"])) => output["questions"]
                .as_array_mut()
                .unwrap()
                .push(row.clone()),
            "module_evidence" => {
                if let Some(m) = data["module"].as_str() {
                    output["module_evidence"]
                        .as_object_mut()
                        .unwrap()
                        .entry(m)
                        .or_insert_with(|| json!([]))
                        .as_array_mut()
                        .unwrap()
                        .push(row.clone());
                }
            }
            "test_result" => {
                if let Some(results) = data["results"].as_object() {
                    for (test, value) in results {
                        last_tests.insert(test.as_str(), (text(value), data));
                    }
                }
            }
            _ => {}
        }
        if own {
            let entry = agents
                .entry(actor_key(row))
                .or_insert_with(|| workspace_agent(row));
            entry["updated_at"] = row["at"].clone();
            for id in array(&data["steps"]) {
                let v = entry["current_steps"].as_array_mut().unwrap();
                if !v.contains(id) {
                    v.push(id.clone());
                }
            }
            if kind == "progress" {
                entry["last_progress"] = data["message"].clone();
                entry["progress_source"] = "self_report".into();
                entry["progress_at"] = row["at"].clone();
            }
        }
        for id in array(&data["steps"]).iter().filter_map(Value::as_str) {
            let step = output["steps"]
                .as_object_mut()
                .unwrap()
                .entry(id)
                .or_insert_with(|| json!({}));
            match kind {
                "claim" => {
                    step["claims"][text(&row["agent"])] = row["at"].clone();
                }
                "progress" => {
                    step["progress"] = data["message"].clone();
                    step["progress_agent"] = row["agent"].clone();
                    step["progress_at"] = row["at"].clone();
                }
                "state"
                    if data["status"] != "reading"
                        || !matches!(
                            text(&step["status"]),
                            "modified" | "pending" | "returned"
                        ) =>
                {
                    step["status"] = data["status"].clone()
                }
                "verdict" => {
                    if let Some(k) = data["key"].as_str() {
                        step["judgments"][k] = data.clone();
                        step["verdict"] = step["judgments"]
                            .as_object()
                            .unwrap()
                            .values()
                            .find(|v| v["result"] != "通过")
                            .unwrap_or(data)
                            .clone();
                        if data["result"] != "通过" {
                            step["status"] = "returned".into();
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let waiting: HashSet<_> = array(&output["questions"]).iter().map(actor_key).collect();
    for (k, e) in &mut agents {
        if waiting.contains(k) {
            e["status"] = "waiting".into();
            e["status_detail"] = say("overlay-has-open-question-waiting", &[]).into();
        }
    }
    output["proposals"] = proposals.into_values().collect::<Vec<_>>().into();
    output["workspace_agents"] = agents.into_values().collect::<Vec<_>>().into();
    for n in doc.nodes() {
        let tests = n.extra.get("tests").map(array).unwrap_or_default();
        let states: Vec<_> = tests
            .iter()
            .map(|t| {
                let Some((state, data)) = last_tests.get(text(t)) else {
                    return "none";
                };
                if identity.is_some_and(|s| {
                    !s.has_gaps
                        && s.snapshot == data["snapshot"]
                        && s.commit == data["commit"].as_str()
                        && data["gaps"].is_array()
                        && array(&data["gaps"]).is_empty()
                }) {
                    state
                } else {
                    "stale"
                }
            })
            .collect();
        output["tests"][&n.id] = if states.is_empty() {
            "none"
        } else if states.contains(&"red") {
            "red"
        } else if states.contains(&"stale") {
            "stale"
        } else if states.contains(&"none") {
            "none"
        } else {
            "green"
        }
        .into();
    }
    output
}
