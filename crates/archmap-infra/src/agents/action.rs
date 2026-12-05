//! What an executor actually did, taken from its own protocol stream.
//!
//! Only the action is kept: the command line, the files, the tool and its exit status. Output
//! bodies stay out of the journal, and every text field passes the credential filter first.
use serde_json::{json, Value};

const TEXT_LIMIT: usize = 600;
const FILE_LIMIT: usize = 40;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Action {
    /// Protocol event name, unchanged from earlier journals.
    pub kind: String,
    /// Provider item id. Pairs a start with its completion inside one turn.
    pub item: Option<String>,
    pub started: bool,
    pub target: Option<String>,
    pub files: Vec<String>,
    /// Files beyond the recorded ones, so a truncated list never looks complete.
    pub more_files: usize,
    pub exit_code: Option<i64>,
    pub failed: bool,
}

impl From<&str> for Action {
    fn from(kind: &str) -> Self {
        Self {
            kind: kind.into(),
            ..Self::default()
        }
    }
}
impl From<String> for Action {
    fn from(kind: String) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }
}

fn clean(text: &str) -> Option<String> {
    let safe = crate::redact::display(text.trim());
    if safe.is_empty() {
        return None;
    }
    let mut kept: String = safe.chars().take(TEXT_LIMIT).collect();
    if safe.chars().nth(TEXT_LIMIT).is_some() {
        kept.push('…');
    }
    Some(kept)
}

impl Action {
    fn with_target(mut self, text: Option<&str>) -> Self {
        self.target = text.and_then(clean);
        self
    }

    /// A Codex `item.started` or `item.completed` body. Unknown fields stay unknown.
    pub(super) fn codex(item: &Value, started: bool) -> Option<Self> {
        let kind = item["type"].as_str()?;
        let mut action = Self {
            item: item["id"].as_str().map(str::to_owned),
            started,
            failed: matches!(item["status"].as_str(), Some("failed" | "declined")),
            ..Self::from(kind)
        };
        match kind {
            "command_execution" => {
                action.exit_code = item["exit_code"].as_i64();
                action.failed |= action.exit_code.is_some_and(|code| code != 0);
                action = action.with_target(item["command"].as_str());
            }
            "file_change" => {
                let mut files: Vec<_> = item["changes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|change| change["path"].as_str())
                    .filter_map(clean)
                    .collect();
                action.more_files = files.len().saturating_sub(FILE_LIMIT);
                files.truncate(FILE_LIMIT);
                action.files = files;
            }
            "mcp_tool_call" => {
                let name = [item["server"].as_str(), item["tool"].as_str()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" / ");
                action.failed |= item["error"].is_object();
                action = action.with_target(Some(&name));
            }
            "web_search" => action = action.with_target(item["query"].as_str()),
            _ => return None,
        }
        Some(action)
    }

    /// One Claude `tool_use` block. The input field that names its target varies by tool.
    pub(super) fn claude(block: &Value) -> Self {
        let input = &block["input"];
        let target = ["command", "file_path", "path", "pattern", "query", "url"]
            .into_iter()
            .find_map(|key| input[key].as_str());
        let name = block["name"].as_str().unwrap_or_default();
        let text = match target {
            Some(target) if !name.is_empty() => format!("{name} · {target}"),
            Some(target) => target.to_owned(),
            None => name.to_owned(),
        };
        Self {
            item: block["id"].as_str().map(str::to_owned),
            ..Self::from("tool_use")
        }
        .with_target(Some(&text))
    }

    pub fn payload(&self) -> Value {
        let mut value = json!({"protocol_event": self.kind});
        if let Some(item) = &self.item {
            value["item"] = json!(item);
        }
        if self.started {
            value["started"] = true.into();
        }
        if let Some(target) = &self.target {
            value["target"] = json!(target);
        }
        if !self.files.is_empty() {
            value["files"] = json!(self.files);
        }
        if self.more_files > 0 {
            value["more_files"] = json!(self.more_files);
        }
        if let Some(code) = self.exit_code {
            value["exit_code"] = json!(code);
        }
        if self.failed {
            value["failed"] = true.into();
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_items_keep_the_action_and_drop_its_output() {
        let done = Action::codex(
            &json!({"id":"item_3","type":"command_execution","command":"pytest -q","aggregated_output":"PRIVATE BODY","exit_code":1,"status":"failed"}),
            false,
        )
        .unwrap();
        assert_eq!(done.target.as_deref(), Some("pytest -q"));
        assert_eq!((done.exit_code, done.failed), (Some(1), true));
        let payload = done.payload();
        assert_eq!(payload["protocol_event"], "command_execution");
        assert!(!payload.to_string().contains("PRIVATE BODY"));

        let changes: Vec<_> = (0..FILE_LIMIT + 2)
            .map(|i| json!({"path":format!("src/{i}.rs"),"kind":"update"}))
            .collect();
        let edit = Action::codex(&json!({"type":"file_change","changes":changes}), false).unwrap();
        assert_eq!((edit.files.len(), edit.more_files), (FILE_LIMIT, 2));
        assert!(Action::codex(&json!({"type":"reasoning","text":"x"}), false).is_none());
    }

    #[test]
    fn missing_fields_fall_back_to_the_recorded_event_name() {
        let bare = Action::codex(&json!({"type":"command_execution"}), false).unwrap();
        assert_eq!(
            bare.payload(),
            json!({"protocol_event":"command_execution"})
        );
        assert_eq!(
            Action::from("step_update").payload(),
            json!({"protocol_event":"step_update"})
        );
    }

    #[test]
    fn stored_actions_are_filtered_and_bounded() {
        let secret = Action::claude(
            &json!({"id":"t1","name":"Bash","input":{"command":"deploy --token hunter2fixture"}}),
        );
        assert!(!secret.payload().to_string().contains("hunter2fixture"));
        let long = "长".repeat(TEXT_LIMIT + 5);
        let cut = Action::from("command_execution").with_target(Some(&long));
        let text = cut.target.unwrap();
        assert_eq!(text.chars().count(), TEXT_LIMIT + 1);
        assert!(text.ends_with('…'));
        let read = Action::claude(&json!({"name":"Read","input":{"file_path":"src/a.rs"}}));
        assert_eq!(read.target.as_deref(), Some("Read · src/a.rs"));
    }
}
