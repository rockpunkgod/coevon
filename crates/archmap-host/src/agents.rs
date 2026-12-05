//! Recorded activity of every agent in this workspace, including ones started elsewhere.
use crate::project::Project;
use archmap_core::MapDocument;
use archmap_infra::i18n::say;
use archmap_infra::{activity::Journal, overlay};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
};

#[derive(Default)]
struct Card {
    task: String,
    round: String,
    stage: String,
    who: String,
    role: String,
    state: String,
    source: String,
    at: String,
    activity: String,
    steps: Vec<String>,
    reported_model: String,
    configured_model: String,
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}
fn key(agent: &str, role: &str) -> String {
    if role.is_empty() {
        overlay::agent_id(agent)
    } else {
        format!("role:{role}")
    }
}
fn state_label(raw: &str) -> &'static str {
    match raw {
        "running" => "运行",
        "completed" | "done" | "passed" | "accepted" | "finished" | "merged" => "完成",
        "failed" | "error" | "stopped" | "cancelled" | "canceled" => "失败",
        "waiting" | "pending" | "queued" | "blocked" => "等待",
        _ => "未核验",
    }
}

fn project(doc: &MapDocument, rows: &[Value]) -> Vec<Card> {
    let summary = overlay::project(doc, rows, None);
    let mut cards: BTreeMap<String, Card> = BTreeMap::new();
    for agent in summary["workspace_agents"].as_array().into_iter().flatten() {
        let role = text(agent, "role_id");
        let id = key(text(agent, "agent"), role);
        cards.insert(
            id,
            Card {
                who: text(agent, "agent_name").into(),
                role: role.into(),
                state: text(agent, "status").into(),
                source: say("hagents-what-agent-said-about", &[]),
                at: text(agent, "updated_at").into(),
                activity: text(agent, "last_progress").into(),
                steps: agent["current_steps"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
                ..Default::default()
            },
        );
    }
    for row in rows {
        let data = &row["data"];
        let kind = text(row, "kind");
        let own = row["self_report"] == true;
        let agent = if own {
            text(row, "agent")
        } else {
            data["agent"].as_str().unwrap_or(text(row, "agent"))
        };
        let role = row["role_id"].as_str().unwrap_or(text(data, "role_id"));
        let id = key(agent, role);
        if own {
            // A protocol packet can describe progress. Its status cannot issue a host receipt.
            let Some(card) = cards.get_mut(&id) else {
                continue;
            };
            if !matches!(
                kind,
                "claim" | "progress" | "question" | "proposal" | "module_evidence" | "test_result"
            ) {
                continue;
            }
            card.at = text(row, "at").into();
            card.activity = match kind {
                "progress" => text(data, "message").into(),
                "claim" => say("tl-claimed-steps", &[]),
                "question" => text(data, "question").into(),
                "proposal" => say("hagents-submitted-map-proposal", &[]),
                "module_evidence" => say("hagents-reported-interface-evidence", &[]),
                _ => say("hagents-reported-test-results", &[]),
            };
            card.source = say("hagents-what-agent-said-about", &[]);
            card.state = text(data, "reported_status").to_owned();
            if !matches!(
                card.state.as_str(),
                "running" | "waiting" | "completed" | "failed"
            ) {
                card.state = "running".into();
            }
            if let Some(m) = data["reported_model"].as_str() {
                card.reported_model = m.to_owned();
            }
        } else if kind == "agent_status" {
            let card = cards.entry(id).or_default();
            card.who = data["agent_name"].as_str().unwrap_or(agent).to_owned();
            card.role = role.into();
            card.state = text(data, "status").into();
            card.source = say("hagents-earlier-record-not-checked", &[]);
            card.at = text(row, "at").into();
            card.activity = data["progress"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or(text(data, "status_detail"))
                .into();
            card.configured_model = text(data, "model").into();
            card.steps = data["steps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
        }
    }
    for waiting in summary["questions"].as_array().into_iter().flatten() {
        let id = key(text(waiting, "agent"), text(waiting, "role_id"));
        if let Some(card) = cards.get_mut(&id)
            && !matches!(state_label(&card.state), "完成" | "失败")
        {
            card.state = "waiting".into();
        }
    }
    let mut out: Vec<_> = cards.into_values().collect();
    out.sort_by(|a, b| b.at.cmp(&a.at));
    out
}

fn read(map: &Path, repo: &Path, root: Option<&Path>) -> Result<Vec<Card>, String> {
    let doc: MapDocument = serde_json::from_slice(&std::fs::read(map).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let rows = Journal::open(map, repo, root)?.events(0)?;
    let repository = repo.canonicalize().map_err(|e| e.to_string())?;
    let mut bindings = HashMap::new();
    let mut groups = BTreeMap::<(String, String, String), Vec<Value>>::new();
    for row in rows.into_iter().filter(|r| {
        r["workspace"].as_str().is_some_and(|p| {
            *bindings.entry(p.to_owned()).or_insert_with(|| {
                Path::new(p)
                    .canonicalize()
                    .is_ok_and(|full| full == repository)
            })
        })
    }) {
        let group = (
            text(&row, "task_id").to_owned(),
            text(&row, "attempt_id").to_owned(),
            text(&row, "stage_id").to_owned(),
        );
        groups.entry(group).or_default().push(row);
    }
    let mut cards = Vec::new();
    for ((task, attempt, stage), rows) in groups {
        for mut card in project(&doc, &rows) {
            (card.task, card.round, card.stage) = (task.clone(), attempt.clone(), stage.clone());
            cards.push(card);
        }
    }
    cards.sort_by(|a, b| b.at.cmp(&a.at));
    Ok(cards)
}

/// Reads once. The window asks again while its page is open.
pub fn snapshot(p: &Project) -> Result<Value, String> {
    let cards = read(&p.path, &p.repo, None)?;
    Ok(cards
        .iter()
        .map(|card| {
            // The window names the task by its title. The round and the stage are said in words.
            let mut scope = Vec::new();
            if !card.round.is_empty() {
                scope.push(say("hagents-round", &[("round", &card.round)]));
            }
            if !card.stage.is_empty() {
                scope.push(p.role_name(&card.stage).to_owned());
            }
            json!({
                "task": card.task,
                "scope": scope.join(" · "),
                "who": card.who,
                "role": p.role_name(&card.role),
                "state": state_label(&card.state),
                "source": card.source,
                "at": card.at,
                "time": crate::timeline::full_time(&card.at),
                "activity": crate::task_info::display(&card.activity),
                "steps": card.steps,
                "reportedModel": card.reported_model,
                "configuredModel": card.configured_model,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use archmap_infra::activity::Assignment;
    use serde_json::json;
    use std::collections::HashSet;
    #[test]
    fn real_unbound_mcp_activity_shows_four_states_and_keeps_identity_self_reported() {
        let t = tempfile::tempdir().unwrap();
        let repo = t.path().join("repo");
        let other = t.path().join("other");
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let map = t.path().join("map.json");
        let root = t.path().join("activity");
        std::fs::write(
            &map,
            r#"{"stages":[{"id":"A","nodes":[{"id":"A1","title":"汇款"}]}]}"#,
        )
        .unwrap();
        let journal = Journal::open(&map, &repo, Some(&root)).unwrap();
        for (who, state) in [
            ("Gemini", "running"),
            ("Codex", "waiting"),
            ("review", "completed"),
            ("fourth", "failed"),
        ] {
            journal
                .tool(
                    &Assignment::external(who),
                    "progress",
                    &json!({"steps":["A1"],"message":"checking",
                "reported_status":state,"reported_model":"reported-only"}),
                    false,
                )
                .unwrap();
        }
        let other_ledger = Journal::open(&map, &other, Some(&root)).unwrap();
        other_ledger
            .tool(
                &Assignment::external("private"),
                "progress",
                &json!({"steps":["A1"],"message":"private"}),
                false,
            )
            .unwrap();
        assert!(
            journal
                .tool(
                    &Assignment::external("rogue"),
                    "progress",
                    &json!({"steps":["A1"],"message":"x","actual_model":"forged"}),
                    false
                )
                .is_err()
        );
        assert!(
            journal
                .tool(
                    &Assignment::external("rogue"),
                    "progress",
                    &json!({"steps":["A1"],"message":"x","reported_status":"accepted"}),
                    false
                )
                .is_err()
        );
        let cards = read(&map, &repo, Some(&root)).unwrap();
        assert_eq!(cards.len(), 4);
        let states: HashSet<_> = cards.iter().map(|c| state_label(&c.state)).collect();
        assert_eq!(states, HashSet::from(["运行", "等待", "完成", "失败"]));
        assert!(cards.iter().all(|c| c.source.contains("Agent 自己说的")
            && c.reported_model == "reported-only"
            && c.configured_model.is_empty()
            && c.activity == "checking"));
    }
}
