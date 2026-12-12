use super::{usage, Action, AgentEvent, Provider};
use serde_json::Value;

/// Capture only the session announced by this turn's client handshake.
fn session_id(provider: Provider, event: &Value) -> Option<&str> {
    match provider {
        Provider::Codex if event["type"] == "thread.started" => event["thread_id"].as_str(),
        Provider::Claude if event["type"] == "system" && event["subtype"] == "init" => {
            event["session_id"].as_str()
        }
        Provider::Gemini if event["event"] == "init" => event["conversation_id"].as_str(),
        _ => None,
    }
}

/// One session-bound turn. This leaves the ephemeral strict-flow parser intact.
pub struct SessionReply {
    provider: Provider,
    session: Option<String>,
    reply: Reply,
}
impl SessionReply {
    pub fn new(provider: Provider) -> Self {
        Self {
            provider,
            session: None,
            reply: Reply::default(),
        }
    }
    pub fn event(&mut self, v: &Value, sink: &mut impl FnMut(AgentEvent)) -> Result<(), String> {
        if self.reply.terminal {
            return Err("event after terminal receipt".into());
        }
        if let Some(id) = session_id(self.provider, v) {
            if id.trim().is_empty() || self.session.replace(id.into()).is_some() {
                return Err("invalid or duplicate session handshake".into());
            }
        }
        let id = self.session.as_deref().ok_or("missing session handshake")?;
        let reported = match self.provider {
            Provider::Codex => v["thread_id"].as_str(),
            Provider::Claude => v["session_id"].as_str(),
            Provider::Gemini => v["event"]
                .as_str()
                .and_then(|kind| v[kind]["conversation_id"].as_str())
                .or(v["conversation_id"].as_str()),
        };
        if reported.is_some_and(|other| other != id) {
            return Err("event belongs to a different session".into());
        }
        self.reply.event(self.provider, v, sink)
    }
    pub fn finish(self) -> Result<(String, String), String> {
        let text = self.reply.finish()?;
        Ok((self.session.ok_or("missing session handshake")?, text))
    }
}
#[derive(Default)]
pub(super) struct Reply {
    claude_usage: usage::ClaudeUsage,
    text: Option<String>,
    terminal: bool,
}

impl Reply {
    pub fn finish(self) -> Result<String, String> {
        if !self.terminal {
            return Err("Agent exited without a terminal receipt".into());
        }
        self.text
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "Agent returned no delivery".into())
    }

    pub fn line(
        &mut self,
        provider: Provider,
        line: &str,
        sink: &mut impl FnMut(AgentEvent),
    ) -> Result<(), String> {
        if line.trim().is_empty() {
            return Ok(());
        }
        let v: Value =
            serde_json::from_str(line).map_err(|_| "Agent emitted an invalid JSON event")?;
        self.event(provider, &v, sink)
    }
    fn event(
        &mut self,
        provider: Provider,
        v: &Value,
        sink: &mut impl FnMut(AgentEvent),
    ) -> Result<(), String> {
        let s = |key: &str| v.pointer(key).and_then(Value::as_str);
        match provider {
            Provider::Codex => match s("/type") {
                Some("turn.failed" | "error") => return Err("Codex reported a failed turn".into()),
                Some("turn.completed") => {
                    usage::codex(v, sink);
                    self.terminal = true;
                }
                Some("item.started") => {
                    if let Some(action) = Action::codex(&v["item"], true) {
                        sink(AgentEvent::Activity(action));
                    }
                }
                Some("item.completed") => match s("/item/type") {
                    Some("agent_message") => {
                        self.text = s("/item/text").map(str::to_owned);
                    }
                    Some("mcp_tool_call") => {
                        if matches!(s("/item/server"), Some("coevon" | "archmap")) {
                            if let Some(result) =
                                v.pointer("/item/result/content").and_then(Value::as_array)
                            {
                                for part in result {
                                    if let Some(packet) = part["text"]
                                        .as_str()
                                        .and_then(|x| serde_json::from_str::<Value>(x).ok())
                                    {
                                        let kind = s("/item/tool").unwrap_or("");
                                        if super::WRITE.contains(&kind)
                                            && packet["archmap_event"] == 1
                                            && packet["kind"] == kind
                                        {
                                            sink(AgentEvent::SelfReport(packet));
                                        }
                                    }
                                }
                            }
                        }
                        if let Some(action) = Action::codex(&v["item"], false) {
                            sink(AgentEvent::Activity(action));
                        }
                    }
                    _ => {
                        if let Some(action) = Action::codex(&v["item"], false) {
                            sink(AgentEvent::Activity(action));
                        }
                    }
                },
                _ => {}
            },
            Provider::Claude => match s("/type") {
                Some("system") => {
                    if let Some(model) = s("/model") {
                        sink(AgentEvent::Model(model.into()))
                    }
                }
                Some("stream_event") => {
                    if let Some(text) = s("/event/delta/text") {
                        sink(AgentEvent::Delta(text.into()))
                    }
                }
                Some("assistant") => {
                    self.claude_usage.assistant(v, sink);
                    if let Some(model) = s("/message/model").filter(|x| *x != "<synthetic>") {
                        sink(AgentEvent::Model(model.into()))
                    }
                    for block in v
                        .pointer("/message/content")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter(|block| block["type"] == "tool_use")
                    {
                        sink(AgentEvent::Activity(Action::claude(block)));
                    }
                }
                Some("result") => {
                    self.claude_usage.result(v, sink);
                    if v["is_error"] == true {
                        return Err("Claude reported a failed turn".into());
                    }
                    self.terminal = true;
                    self.text = v
                        .get("structured_output")
                        .filter(|j| j.is_object())
                        .map(Value::to_string)
                        .or_else(|| s("/result").map(str::to_owned));
                }
                _ => {}
            },
            Provider::Gemini => match s("/event") {
                Some("init") => {
                    if let Some(m) = s("/init/model") {
                        sink(AgentEvent::Model(m.into()));
                    }
                }
                Some("step_update") => {
                    if let Some(d) = s("/step_update/text_delta") {
                        sink(AgentEvent::Delta(d.into()));
                    }
                    if s("/step_update/state") == Some("ACTIVE") {
                        sink(AgentEvent::Activity("step_update".into()));
                    }
                }
                Some("result") => {
                    usage::gemini(&v["result"], sink);
                    if s("/result/status") != Some("SUCCESS") {
                        return Err("Gemini reported a failed turn".into());
                    }
                    self.terminal = true;
                    self.text = s("/result/response").map(str::to_owned);
                }
                _ => {}
            },
        }
        Ok(())
    }
}
