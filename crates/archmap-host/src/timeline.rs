//! Turns journal events into sentences a person can check.
//!
//! The source stays visible on every row: what the host measured and what a model claimed must
//! never look alike. Unknown event kinds keep their recorded name, so nothing is hidden.
use crate::tone::Tone;
use archmap_infra::i18n::say;
use archmap_runtime::journal::{LoggedEvent, Source};
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Line {
    /// A meaning, such as `command`. The window picks the matching system icon.
    pub icon: &'static str,
    pub title: String,
    /// A command, tool target or reason.
    pub detail: Option<String>,
    /// Commands and paths read better in monospace.
    pub code: bool,
    pub files: Vec<String>,
    pub more_files: usize,
    pub outcome: Option<(String, Tone)>,
    pub started: bool,
}

impl Line {
    fn new(icon: &'static str, title: impl Into<String>) -> Self {
        Self {
            icon,
            title: title.into(),
            detail: None,
            code: false,
            files: Vec::new(),
            more_files: 0,
            outcome: None,
            started: false,
        }
    }
    fn detail(mut self, text: Option<&str>) -> Self {
        self.detail = text
            .filter(|text| !text.trim().is_empty())
            .map(|text| crate::task_info::display(text).into_owned());
        self
    }
    fn outcome(mut self, text: impl Into<String>, tone: Tone) -> Self {
        self.outcome = Some((text.into(), tone));
        self
    }
    /// One line for the activity bar.
    pub fn headline(&self) -> String {
        let extra = self
            .detail
            .as_deref()
            .and_then(|text| text.lines().next())
            .or_else(|| self.files.first().map(String::as_str));
        match extra {
            Some(extra) => {
                let mut short: String = extra.chars().take(72).collect();
                if extra.chars().nth(72).is_some() {
                    short.push('…');
                }
                format!("{} · {short}", self.title)
            }
            None => self.title.clone(),
        }
    }
}

pub fn source(source: &Source) -> (String, Tone, String) {
    match source {
        // Who did it is not a state; only what nobody checked is marked.
        Source::Runner => (
            say("tl-service", &[]),
            Tone::Neutral,
            say("tl-action-background-service-recorded", &[]),
        ),
        Source::Git => (
            "Git".to_string(),
            Tone::Neutral,
            say("tl-actual-changes-background-service", &[]),
        ),
        Source::Compiler => (
            say("tl-compiler", &[]),
            Tone::Neutral,
            say("tl-what-compiler-reported", &[]),
        ),
        Source::Manual => (
            say("tasks-you", &[]),
            Tone::Neutral,
            say("tl-action-you-confirmed", &[]),
        ),
        Source::SelfReport => (
            say("tl-agent-says", &[]),
            Tone::Warn,
            say("tl-what-agent-said-about", &[]),
        ),
    }
}

/// How people call an agent. Anything else keeps its recorded name.
fn agent_name(agent: &str) -> &str {
    match agent {
        "codex" => "Codex",
        "claude" => "Claude",
        "gemini" => "Gemini",
        other => other,
    }
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn executor(payload: &Value) -> Line {
    let unnamed = say("tl-unnamed-action", &[]);
    let event = payload["protocol_event"].as_str().unwrap_or(&unnamed);
    let target = payload["target"].as_str();
    let started = payload["started"] == true;
    let failed = payload["failed"] == true;
    let name = |now: &str, done: &str| if started { now } else { done }.to_owned();
    let mut line = match event {
        "command_execution" => Line::new(
            "command",
            name(&say("tl-running-command", &[]), &say("tl-ran-command", &[])),
        )
        .detail(target),
        "file_change" => Line::new(
            "edit",
            name(
                &say("tl-changing-files", &[]),
                &say("tasks-changed-files", &[]),
            ),
        ),
        "mcp_tool_call" => Line::new(
            "gear",
            name(&say("tl-calling-tool", &[]), &say("tl-called-tool", &[])),
        )
        .detail(target),
        "tool_use" => Line::new("gear", say("tl-used-tool", &[])).detail(target),
        "web_search" => Line::new(
            "search",
            name(&say("tl-searching-web", &[]), &say("tl-searched-web", &[])),
        )
        .detail(target),
        "step_update" => Line::new("pulse", say("tl-model-working", &[])),
        other => match other.strip_prefix("Denied tool: ") {
            Some(tool) => Line::new("blocked", say("tl-tool-request-blocked", &[]))
                .detail(Some(tool))
                .outcome(say("tl-refused", &[]), Tone::Warn),
            None => Line::new("dot", other),
        },
    };
    line.code = true;
    line.started = started;
    line.files = strings(&payload["files"]);
    line.more_files = payload["more_files"].as_u64().unwrap_or(0) as usize;
    if started {
        line.outcome = Some((say("tasks-in-progress", &[]), Tone::Accent));
    } else if let Some(code) = payload["exit_code"].as_i64() {
        // How it went first; the exit code only when it failed, for whoever looks into it.
        line.outcome = Some(if code == 0 {
            (say("tl-succeeded", &[]), Tone::Success)
        } else {
            (say("tl-failed-exit-code", &[("code", &code)]), Tone::Danger)
        });
    } else if failed {
        line.outcome = Some((say("run-failed", &[]), Tone::Danger));
    }
    line
}

/// The same wording for a live conversation, which has no journal.
pub fn action(action: &archmap_infra::agents::Action) -> String {
    let line = executor(&action.payload());
    match &line.outcome {
        Some((outcome, _)) if !line.started => format!("{} · {outcome}", line.headline()),
        _ => line.headline(),
    }
}

pub fn describe(row: &LoggedEvent) -> Line {
    let event = &row.event;
    let payload = &event.payload;
    let text = |key: &str| payload[key].as_str();
    match event.kind.as_str() {
        "cli_activity" => executor(payload),
        "usage" => {
            let usage = archmap_infra::agents::RunUsage::deserialize(payload).ok();
            Line::new("info", say("tl-run-s-usage", &[]))
                .detail(usage.as_ref().map(crate::usage::text).as_deref())
        }
        "limit_reached" => {
            let limit = archmap_runtime::limits::LimitReached::deserialize(payload).ok();
            Line::new("stop", say("tl-limit-reached-round-stopped", &[]))
                .detail(limit.map(|l| l.reason()).as_deref())
        }
        "stage_limits" => Line::new("info", say("tl-round-s-phase-limits", &[])),
        "confirmed" => Line::new("shield", say("tl-dispatch-confirmed-scope-prompts", &[])),
        "test_command" => {
            Line::new("test", say("tl-required-test-command-saved", &[])).detail(text("name"))
        }
        "launch_requested" => Line::new("play", say("tl-implementation-started", &[]))
            .detail(Some(agent_name(&event.agent))),
        "stage_changes" => {
            let files = strings(&payload["files"]);
            let mut line = Line::new(
                "diff",
                say("tl-checked-changed", &[("files_count", &files.len())]),
            );
            line.code = true;
            line.files = files;
            line
        }
        "delivered" => Line::new("delivery", say("tl-phase-delivered", &[]))
            .outcome(say("run-waiting-for-review", &[]), Tone::Warn),
        "review_requested" => Line::new("play", say("tasks-start-independent-review", &[]))
            .detail(Some(agent_name(&event.agent))),
        "reviewed" if payload["passed"] == true => Line::new("check", say("tl-review-done", &[]))
            .outcome(say("tasks-passed", &[]), Tone::Success),
        "reviewed" => Line::new("return", say("tl-review-done", &[]))
            .outcome(say("tasks-sent-back", &[]), Tone::Danger),
        "review_interrupted" => Line::new("alert", say("tl-review-interrupted", &[]))
            .detail(text("reason"))
            .outcome(say("chat-not-finished", &[]), Tone::Danger),
        "test_started" => {
            let mut line =
                Line::new("test", say("tl-required-test-started", &[])).detail(text("name"));
            line.started = true;
            line
        }
        "test_finished" => {
            let line =
                Line::new("test", say("tl-required-test-finished", &[])).detail(text("name"));
            match payload["exit_code"].as_i64() {
                Some(0) => line.outcome(say("tasks-passed", &[]), Tone::Success),
                Some(code) => {
                    line.outcome(say("tl-didn-t-pass-exit", &[("code", &code)]), Tone::Danger)
                }
                None => line.outcome(say("tl-no-result", &[]), Tone::Danger),
            }
        }
        // A test that did not run to its end says why in plain words, as the test's own section does.
        "test_interrupted" | "test_stale" => {
            let title = if event.kind == "test_stale" {
                say("tl-required-test-expired", &[])
            } else {
                say("tl-required-test-interrupted", &[])
            };
            let line = Line::new("stop", title).detail(text("name"));
            match text("reason").map(crate::view::test_reason) {
                Some(reason) if !reason.is_empty() => line.outcome(reason, Tone::Warn),
                _ => line,
            }
        }
        "accepted" => Line::new("shield", say("tl-review-results-confirmed", &[]))
            .outcome(say("tl-ready-merge", &[]), Tone::Success),
        "acceptance_waived" => {
            let reasons = payload["waivers"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| {
                    Some(say(
                        "tl-item",
                        &[
                            ("as_str", &(item["key"].as_str()?)),
                            ("as_str2", &(item["reason"].as_str()?)),
                        ],
                    ))
                })
                .collect::<Vec<_>>()
                .join("\n");
            Line::new("shield", say("tl-per-item-sign-off", &[])).detail(Some(&reasons))
        }
        "stopped" => {
            Line::new("stop", say("tl-task-stopped-worktree-kept", &[])).detail(text("reason"))
        }
        "interrupted" => Line::new("alert", say("tl-last-run-didn-t", &[])).detail(text("reason")),
        "retry" => {
            Line::new("return", say("tasks-send-back-start-new-2", &[])).detail(text("reason"))
        }
        "handoff" => {
            let to = ["provider", "model", "effort"]
                .into_iter()
                .filter_map(text)
                .map(agent_name)
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" / ");
            Line::new("handoff", say("tl-phase-handed-over", &[("to", &to)])).detail(text("reason"))
        }
        "external_references" => {
            Line::new("link", say("tl-external-tracker-references-updated", &[]))
        }
        "model" => Line::new("info", say("tl-actual-model", &[])).detail(text("model")),
        "report" => {
            let steps = strings(&payload["steps"]).join(&say("list-sep", &[]));
            let kind = match text("kind") {
                Some("claim") => say("tl-claimed-steps", &[]),
                Some("progress") => say("tl-reported-progress", &[]),
                Some("question") => say("tl-asked-question", &[]),
                Some("proposal") => say("tl-proposed-map-change", &[]),
                Some(other) => other.to_owned(),
                None => say("tl-sent-report", &[]),
            };
            Line::new("chat", kind).detail(Some(&steps))
        }
        "checkpoint" => {
            let mut line = Line::new("history", say("tl-checkpoint-recorded", &[]));
            line.files = strings(&payload["files"]);
            line
        }
        "merge_requested" => {
            Line::new("user", say("tl-merge-confirmed", &[])).detail(text("target"))
        }
        "revert_requested" if matches!(event.source, Source::Manual) => {
            Line::new("user", say("tl-reverting-merge-confirmed", &[]))
        }
        "merge_reverted" if matches!(event.source, Source::Git) => {
            Line::new("return", say("tl-merge-reverted", &[]))
                .outcome(say("graph-reverted", &[]), Tone::Neutral)
        }
        "revert_refused" if matches!(event.source, Source::Git) => {
            Line::new("blocked", say("tl-revert-refused", &[]))
                .detail(text("reason"))
                .outcome(say("tl-refused", &[]), Tone::Warn)
        }
        "merge_reverted" | "revert_requested" | "revert_refused" => {
            Line::new("dot", say("tl-revert-record-not-verified", &[]))
        }
        // The commit stays in the row's raw record. People go by the branch it went into.
        "merged" => Line::new("check", say("tl-merged-into-target-branch", &[]))
            .outcome(say("run-merged", &[]), Tone::Success),
        "merged_with_warning" => Line::new("alert", say("tl-merged-check-afterwards-found", &[]))
            .detail(text("reason"))
            .outcome(say("tl-needs-attention", &[]), Tone::Warn),
        "external_map_applied" => Line::new("check", say("tl-external-map-updated", &[]))
            .outcome(say("tl-applied", &[]), Tone::Success),
        "committed_only" => Line::new("alert", say("tl-task-committed-not-merged", &[]))
            .detail(text("reason"))
            .outcome(say("tl-waiting-merge", &[]), Tone::Warn),
        "merge_refused" => Line::new("blocked", say("tl-merge-refused", &[]))
            .detail(text("reason"))
            .outcome(say("tl-refused", &[]), Tone::Danger),
        other => Line::new("dot", other).detail(text("reason")),
    }
}

fn moment(at: &str) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    chrono::DateTime::parse_from_rfc3339(at).ok()
}
/// Local clock time. Falls back to the recorded text instead of inventing a time.
pub fn clock(at: &str) -> String {
    moment(at).map_or_else(
        || at.to_owned(),
        |time| {
            time.with_timezone(&chrono::Local)
                .format("%H:%M:%S")
                .to_string()
        },
    )
}
/// Full local date and time for tooltips.
pub fn full_time(at: &str) -> String {
    moment(at).map_or_else(
        || at.to_owned(),
        |time| {
            time.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        },
    )
}
pub fn epoch_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_millis() as u64)
        .unwrap_or_default()
}

/// Only a later completion in the same stage and round closes a start. Provider item ids restart
/// with every turn, so the id alone is not enough.
fn completes(start: &LoggedEvent, end: &LoggedEvent) -> bool {
    let (a, b) = (&start.event, &end.event);
    if start.seq >= end.seq || start.attempt != end.attempt || a.stage_id != b.stage_id {
        return false;
    }
    match (a.kind.as_str(), b.kind.as_str()) {
        ("cli_activity", "cli_activity") => {
            a.payload["started"] == true
                && b.payload["started"] != true
                && a.payload["item"].is_string()
                && a.payload["item"] == b.payload["item"]
                && a.role_id == b.role_id
        }
        ("test_started", "test_finished") => {
            a.payload["run"].is_u64() && a.payload["run"] == b.payload["run"]
        }
        _ => false,
    }
}

pub struct Entry<'a> {
    pub row: &'a LoggedEvent,
    pub line: Line,
    pub took: Option<String>,
}
/// Newest first, like the journal page. A finished action shows once, with its duration.
pub fn entries(rows: &[LoggedEvent]) -> Vec<Entry<'_>> {
    rows.iter()
        .enumerate()
        // Rows are newest first, so a completion sits before its start.
        .filter(|(index, row)| !rows[..*index].iter().any(|later| completes(row, later)))
        .map(|(index, row)| {
            let took = rows[index + 1..]
                .iter()
                .find(|earlier| completes(earlier, row))
                .and_then(|start| Some(moment(&row.at)? - moment(&start.at)?))
                .filter(|delta| delta.num_milliseconds() >= 0)
                .map(|delta| {
                    let ms = delta.num_milliseconds();
                    if ms < 60_000 {
                        say("tl-s", &[("ms", &(ms / 1000)), ("ms2", &(ms % 1000 / 100))])
                    } else {
                        say(
                            "tl-min-s",
                            &[("minutes", &(ms / 60_000)), ("ms", &(ms / 1000 % 60))],
                        )
                    }
                });
            Entry {
                row,
                line: describe(row),
                took,
            }
        })
        .collect()
}

/// The action worth showing as "now": one still running, otherwise the latest one recorded.
pub fn current(rows: &[LoggedEvent]) -> Option<String> {
    let shown = entries(rows);
    shown
        .iter()
        .find(|entry| entry.line.started)
        .or_else(|| {
            shown
                .iter()
                .find(|entry| entry.row.event.payload["protocol_event"] != "step_update")
        })
        .or_else(|| shown.first())
        .map(|entry| entry.line.headline())
}

#[cfg(test)]
mod tests {
    use super::*;
    use archmap_runtime::journal::Event;
    use serde_json::json;

    fn row(seq: u64, stage: &str, kind: &str, payload: Value) -> LoggedEvent {
        LoggedEvent {
            seq,
            attempt: 1,
            at: format!("2026-11-29T15:01:{:02}.500Z", seq),
            event: Event {
                stage_id: stage.into(),
                role_id: "implementation".into(),
                agent: "codex".into(),
                steps: vec![],
                source: Source::Runner,
                kind: kind.into(),
                payload,
            },
        }
    }
    fn command(seq: u64, stage: &str, item: &str, started: bool) -> LoggedEvent {
        let mut payload =
            json!({"protocol_event":"command_execution","item":item,"target":"pytest -q"});
        if started {
            payload["started"] = true.into();
        } else {
            payload["exit_code"] = 1.into();
        }
        row(seq, stage, "cli_activity", payload)
    }

    #[test]
    fn finished_actions_collapse_with_their_duration() {
        let rows = [
            command(7, "build", "item_1", false),
            command(4, "build", "item_1", true),
        ];
        let shown = entries(&rows);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].took.as_deref(), Some("3.0 秒"));
        assert_eq!(
            shown[0].line.outcome,
            Some(("失败 · 退出码 1".into(), Tone::Danger))
        );
    }

    #[test]
    fn reused_item_ids_never_hide_a_running_action() {
        // The new turn reuses item_1. Its start follows the old completion and is still running.
        let same_stage = [
            command(9, "build", "item_1", true),
            command(5, "build", "item_1", false),
        ];
        assert_eq!(entries(&same_stage).len(), 2);
        assert_eq!(
            current(&same_stage).as_deref(),
            Some("正在执行命令 · pytest -q")
        );
        let other_stage = [
            command(9, "review", "item_1", false),
            command(5, "build", "item_1", true),
        ];
        assert_eq!(entries(&other_stage).len(), 2);
    }

    #[test]
    fn earlier_journals_and_unknown_kinds_stay_readable() {
        let old = describe(&row(
            1,
            "build",
            "cli_activity",
            json!({"protocol_event":"command_execution"}),
        ));
        assert_eq!(old.title, "执行命令");
        assert!(old.detail.is_none() && old.outcome.is_none());
        let unknown = describe(&row(2, "build", "new_kind", json!({})));
        assert_eq!(unknown.title, "new_kind");
        let secret = describe(&row(
            3,
            "",
            "stopped",
            json!({"reason":"request failed: Authorization: Bearer fixturevalue123"}),
        ));
        assert!(!secret.detail.unwrap().contains("fixturevalue123"));
        assert_eq!(clock("not a time"), "not a time");
    }

    #[test]
    fn rows_name_agents_and_merges_the_way_people_do() {
        let commit = "2806f88e7a8f2465ec18c5434d41d220b28e56f5";
        let merged = describe(&row(1, "", "merged", json!({"commit": commit})));
        assert_eq!(merged.title, "已合入目标分支");
        assert!(merged.detail.is_none() && !merged.headline().contains(&commit[..7]));
        let launched = describe(&row(2, "build", "launch_requested", json!({})));
        assert_eq!(launched.detail.as_deref(), Some("Codex"));
        let handed = describe(&row(
            3,
            "build",
            "handoff",
            json!({"provider":"claude","model":"claude-opus-5-5","effort":"high"}),
        ));
        assert_eq!(handed.title, "阶段接力给 Claude / claude-opus-5-5 / high");
    }

    #[test]
    fn a_test_that_did_not_finish_says_why_in_plain_words() {
        let stopped = describe(&row(
            9,
            "build",
            "test_interrupted",
            json!({"name":"unit","reason":"Required test cancelled"}),
        ));
        assert_eq!(stopped.title, "必需测试中断");
        assert_eq!(
            stopped.outcome,
            Some(("已按要求停止，没有跑完".into(), Tone::Warn))
        );
        let stale = describe(&row(
            10,
            "build",
            "test_stale",
            json!({"name":"unit","reason":"Attempt, command or worktree snapshot changed"}),
        ));
        assert_eq!(stale.title, "必需测试已过期");
        assert_eq!(
            stale.outcome,
            Some((
                "执行之后轮次、命令或文件有变化，需要重新执行".into(),
                Tone::Warn
            ))
        );
    }
}
