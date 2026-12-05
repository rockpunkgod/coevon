//! User-visible task evidence. The signed originals remain intact; display and copying share this filtered projection.
use crate::{Session, task_view::Card, wake::Wake};
use archmap_infra::i18n::say;
use serde_json::json;
use std::sync::mpsc;

pub use archmap_infra::redact::display;

#[derive(Default)]
pub struct Inspector {
    pending: Option<mpsc::Receiver<Result<String, String>>>,
    text: String,
    title: String,
}
fn legacy(card: &Card) -> Result<String, String> {
    let root = card
        .folder()
        .parent()
        .ok_or(say("task-info-task-root-folder-can", &[]))?;
    let current =
        archmap_infra::board::scan_project(&card.work.original_map, &card.work.main, None, root)?;
    let expected = std::fs::canonicalize(&card.work.repo).map_err(|e| e.to_string())?;
    let data = current
        .tasks
        .into_iter()
        .find(|r| {
            r["repo"]
                .as_str()
                .is_some_and(|s| std::fs::canonicalize(s).is_ok_and(|p| p == expected))
        })
        .ok_or(say("task-info-older-task-isn-t", &[]))?;
    let fields = [
        "id", "branch", "base", "status", "phase", "claims", "changed", "agents", "plan",
    ];
    let mut selected = serde_json::Map::new();
    for field in fields {
        if let Some(v) = data.get(field) {
            selected.insert(field.to_owned(), v.clone());
        }
    }
    serde_json::to_string_pretty(&selected).map_err(|e| e.to_string())
}

impl Inspector {
    pub fn poll(&mut self) {
        let Some(rx) = &self.pending else { return };
        self.text = match rx.try_recv() {
            Ok(Ok(text)) => text,
            Ok(Err(e)) => e,
            Err(mpsc::TryRecvError::Disconnected) => say("task-info-task-reading-thread-has", &[]),
            Err(mpsc::TryRecvError::Empty) => return,
        };
        self.pending = None;
    }
    pub fn view(&self) -> serde_json::Value {
        if self.title.is_empty() {
            return serde_json::Value::Null;
        }
        json!({"title": self.title, "text": self.text, "busy": self.pending.is_some()})
    }
}

pub fn open(s: &mut Session, stage: Option<String>) {
    let Some(detail) = &s.opened else {
        return;
    };
    let card = detail.card.clone();
    let attempt = detail.attempt;
    let title = stage
        .as_ref()
        .map_or(say("tasks-past-task-records", &[]), |id| {
            say(
                "task-info-frozen-prompt-settings",
                &[("stage_name", &crate::view::stage_name(s, detail, id))],
            )
        });
    let (send, recv) = mpsc::channel();
    s.task_info = Inspector {
        pending: Some(recv),
        text: String::new(),
        title,
    };
    let wake: Wake = s.wake.clone();
    std::thread::spawn(move || {
        let read = || -> Result<String, String> {
            let Some(id) = stage else {
                return legacy(&card);
            };
            let host = archmap_runtime::run_host::TaskHost::open(card.folder())?;
            let state = host.state()?;
            if state.attempt() != attempt {
                return Err(say("task-info-task-s-round-has", &[]));
            }
            let input = host.frozen_stage(&id)?;
            let assignment = state
                .plan()
                .assignments
                .get(&id)
                .ok_or(say("task-info-phase-can-t-be", &[]))?;
            let params = json!({"阶段":id,"轮次":attempt,"项目分支":state.plan().branch,"地图版本":state.plan().map_revision,"执行":assignment,"独立验收":input.reviewer});
            let readable = serde_json::to_string_pretty(&params).map_err(|e| e.to_string())?;
            Ok(format!("{}\n\n{}", readable, input.prompt))
        };
        let _ = send.send(read().map(|v| display(&v).into_owned()));
        wake.now();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_sensitive_records_and_keeps_regular_hashes() {
        let data = "step A1\nAuthorization: Bearer fixture\nAPI_KEY=fixture\n-----BEGIN TEST PRIVATE KEY-----\ninside\n-----END TEST PRIVATE KEY-----\nsha256:123";
        for example in [
            "tool --api-key fixture",
            "\"--client-secret\",\n\"fixture\"",
            "\"api_key\":\n\"fixture\"",
        ] {
            assert!(!display(example).contains("fixture"));
        }
        let result = display(data);
        assert!(result.contains("step A1") && result.contains("sha256:123"));
        assert!(!result.contains("fixture") && !result.contains("inside"));
        assert!(!display(r#"{\"client_secret\":\"mysecretvalue\"}"#).contains("mysecretvalue"));
        assert_eq!(
            display("使用 quote_total 查询符号"),
            "使用 quote_total 查询符号"
        );
    }
}
