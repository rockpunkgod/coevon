//! Architecture semantics. Provider symbol identities never become business node IDs.
pub mod anchor_text;
pub mod business;
pub mod facts;
pub mod graph;
pub mod lookup;
pub mod team;
pub use graph::{Direction, Edge};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;

pub type Fields = Map<String, Value>;

#[derive(Clone, Debug, Deserialize)]
pub struct MapDocument {
    #[serde(default)]
    pub project: String,
    pub stages: Vec<Stage>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub modules: Vec<Module>,
    #[serde(default)]
    pub history: Vec<Value>,
    #[serde(flatten)]
    pub extra: Fields,
}
fn nullable_list<'de, D, T>(d: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(d)?.unwrap_or_default())
}
#[derive(Clone, Debug, Deserialize)]
pub struct Stage {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub main: bool,
    #[serde(default)]
    pub parallel: bool,
    pub nodes: Vec<Node>,
    #[serde(flatten)]
    pub extra: Fields,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Node {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub what: String,
    #[serde(default)]
    pub code: Vec<String>,
    #[serde(default)]
    pub modules: Vec<String>,
    #[serde(flatten)]
    pub extra: Fields,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Module {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub via: Vec<String>,
    #[serde(default)]
    pub code: Vec<String>,
    #[serde(flatten)]
    pub extra: Fields,
}
impl MapDocument {
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.stages.iter().flat_map(|s| &s.nodes)
    }
    pub fn criteria(&self, ids: &[String]) -> Value {
        if ids.is_empty() {
            return Value::Object(Fields::new());
        }

        let mut requested: HashMap<_, Option<usize>> =
            ids.iter().map(|id| (id.as_str(), None)).collect();
        let mut matched = Vec::new();
        for node in self.nodes() {
            let Some(index) = requested.get_mut(node.id.as_str()) else {
                continue;
            };
            // Keep the first occurrence's position and the last occurrence's criteria.
            if let Some(index) = *index {
                matched[index] = node;
            } else {
                *index = Some(matched.len());
                matched.push(node);
            }
        }
        if matched.is_empty() {
            return Value::Object(Fields::new());
        }

        let mut decisions = vec![Vec::new(); matched.len()];
        for (event_index, event) in self.history.iter().enumerate() {
            if event["kind"] != "decision" {
                continue;
            }
            let Some(event_ids) = event["ids"].as_array() else {
                continue;
            };
            if let [events] = decisions.as_mut_slice() {
                let id = matched[0].id.as_str();
                if event_ids.iter().any(|value| value.as_str() == Some(id)) {
                    events.push(event_index);
                }
                continue;
            }
            for id in event_ids.iter().filter_map(Value::as_str) {
                let Some(&Some(node_index)) = requested.get(id) else {
                    continue;
                };
                let events = &mut decisions[node_index];
                if events.last() != Some(&event_index) {
                    events.push(event_index);
                }
            }
        }

        Value::Object(
            matched
                .into_iter()
                .zip(decisions)
                .map(|(node, events)| {
                    let criteria = node
                        .extra
                        .get("criteria")
                        .cloned()
                        .unwrap_or_else(|| Value::Object(Fields::new()));
                    let decisions = Value::Array(
                        events
                            .into_iter()
                            .map(|i| self.history[i].clone())
                            .collect(),
                    );
                    let fields = [
                        ("criteria".to_owned(), criteria),
                        ("decisions".to_owned(), decisions),
                    ];
                    (node.id.clone(), Value::Object(fields.into_iter().collect()))
                })
                .collect(),
        )
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snapshot {
    pub repo_path: String,
    pub root: String,
    pub commit: Option<String>,
    pub worktree_fingerprint: String,
    pub index_id: String,
    pub engine: String,
    pub engine_version: String,
    pub indexed_at: String,
    pub coverage: String,
    pub build_context_fingerprint: Option<String>,
    #[serde(flatten, default)]
    pub coverage_details: Fields,
}

#[cfg(test)]
mod criteria_tests {
    use super::MapDocument;
    use serde_json::json;

    #[test]
    fn criteria_preserves_node_and_history_order() {
        let first_decision = json!({
            "kind": "decision", "ids": ["A1", 12, "A2", "A1", "12", "12"], "note": "first"
        });
        let last_decision = json!({
            "kind": "decision", "ids": ["A2", "A1", "UNKNOWN"], "note": "last"
        });
        let doc: MapDocument = serde_json::from_value(json!({
            "stages": [
                {"id": "A", "nodes": [
                    {"id": "A2", "title": "First", "criteria": "superseded"},
                    {"id": "A1", "title": "Second", "criteria": null},
                    {"id": "12", "title": "Third"},
                    {"id": "A3", "title": "Fourth", "criteria": true}
                ]},
                {"id": "B", "nodes": [
                    {"id": "A2", "title": "Duplicate", "criteria": [2, {"z": 1, "a": 0}]}
                ]}
            ],
            "history": [
                null, [], "decision", {"kind": ["decision"], "ids": ["A2"]},
                first_decision, {"kind": "decision", "ids": "A1"},
                {"kind": "decision", "ids": {"A2": true}},
                {"kind": "decision", "ids": [12, null, false, {"id": "A1"}]},
                {"kind": "decision"},
                {"kind": "change", "ids": ["A1"]},
                first_decision, last_decision
            ]
        }))
        .unwrap();
        let ids = ["A3", "12", "A1", "A2", "A2", "UNKNOWN"].map(String::from);
        let expected = json!({
            "A2": {"criteria": [2, {"z": 1, "a": 0}], "decisions": [
                first_decision, first_decision, last_decision
            ]},
            "A1": {"criteria": null, "decisions": [first_decision, first_decision, last_decision]},
            "12": {"criteria": {}, "decisions": [first_decision, first_decision]},
            "A3": {"criteria": true, "decisions": []}
        });

        assert_eq!(doc.criteria(&ids).to_string(), expected.to_string());
        let expected_single = json!({"A2": expected["A2"]});
        assert_eq!(
            doc.criteria(&ids[3..4]).to_string(),
            expected_single.to_string()
        );
        assert_eq!(
            doc.criteria(&ids[3..5]).to_string(),
            expected_single.to_string()
        );
        assert_eq!(doc.criteria(&ids[5..]).to_string(), "{}");
        assert_eq!(doc.criteria(&[]).to_string(), "{}");
    }
}
