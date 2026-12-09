use super::config::Kind;
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = include_str!("../../../../assets/schemas/team-handoff-v1.json");
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Done,
    Blocked,
    Failed,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Next {
    pub to: String,
    pub kind: Kind,
    pub task: String,
    pub files: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handoff {
    pub status: Status,
    pub summary: String,
    pub files: Vec<String>,
    pub next: Vec<Next>,
}
impl Handoff {
    pub fn parse(text: &str) -> Result<Self, String> {
        let h: Self =
            serde_json::from_str(text).map_err(|e| format!("TEAM_HANDOFF_INVALID: {e}"))?;
        if !(1..=300).contains(&h.summary.chars().count()) {
            return Err("TEAM_HANDOFF_INVALID: summary: expected 1..300 Unicode characters".into());
        }
        for (i, n) in h.next.iter().enumerate() {
            if n.to.is_empty() {
                return Err(format!("TEAM_HANDOFF_INVALID: next[{i}].to: empty"));
            }
            if n.task.is_empty() {
                return Err(format!("TEAM_HANDOFF_INVALID: next[{i}].task: empty"));
            }
        }
        Ok(h)
    }
}
