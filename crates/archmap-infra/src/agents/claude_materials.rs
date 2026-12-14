//! Claude Code material-only conversations. The provider receives no project path.
#[cfg(windows)]
use super::process;
use super::{models, usage::ClaudeUsage, AgentEvent, MaterialReview, ModelInfo, Provider};
#[cfg(any(windows, test))]
use serde_json::json;
use serde_json::Value;
use std::{collections::HashSet, path::Path, sync::atomic::AtomicBool, time::Duration};

#[cfg(windows)]
pub(super) mod windows;

/// An exact model ID can be compared with the model the client reports using. An alias such as `haiku` can
/// stand for another model later, so it is never accepted. The catalog already lists what each alias stands for.
pub fn claude_model_is_exact(model: &str) -> bool {
    model.starts_with("claude-")
        && model
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.'))
}

/// The official list changes over time, so the message names the exact IDs it has now.
fn not_listed(model: &str, listed: &[ModelInfo]) -> String {
    let usable: Vec<_> = listed
        .iter()
        .map(|m| m.id.as_str())
        .filter(|id| claude_model_is_exact(id))
        .collect();
    if usable.is_empty() {
        format!("Claude 官方目录现在没有列出 {model}，也没有其他精确型号可用")
    } else {
        format!(
            "Claude 官方目录现在没有列出 {model}。可以改用：{}",
            usable.join("、")
        )
    }
}

pub(super) fn selection(
    model: &str,
    effort: Option<&str>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    if !claude_model_is_exact(model) {
        return Err(
            "请在 Claude 官方目录中选择精确型号，例如 claude-opus-5-5。opus、haiku 这类别名可能会换成别的型号，无法核对"
                .into(),
        );
    }
    let listed = models(Provider::Claude, cancel)?;
    let item = listed
        .iter()
        .find(|m| m.id == model)
        .ok_or_else(|| not_listed(model, &listed))?;
    if effort.is_some_and(|e| !item.efforts.iter().any(|v| v == e)) {
        return Err("该精确型号未声明所选推理强度，请使用其默认强度或目录中的可选值".into());
    }
    Ok(())
}

fn check_init(v: &Value, cwd: &Path, model: &str, structured: bool) -> Result<String, String> {
    let actual = v["cwd"].as_str().and_then(|p| dunce::canonicalize(p).ok());
    let expected_tools: &[&str] = if structured {
        &["StructuredOutput"]
    } else {
        &[]
    };
    if v["type"] != "system"
        || v["subtype"] != "init"
        || v["model"] != model
        || v["permissionMode"] != "dontAsk"
        || !v["tools"]
            .as_array()
            .is_some_and(|tools| tools.as_slice() == expected_tools)
        || !["mcp_servers", "skills"]
            .iter()
            .all(|key| v[*key].as_array().is_some_and(Vec::is_empty))
        || !v["plugins"]
            .as_array()
            .is_some_and(|plugins| plugins.iter().all(|p| p["path"] == "builtin"))
        || actual.as_deref() != Some(cwd)
    {
        return Err("Claude 开始时确认的型号、工具权限或临时目录和要求不符，已经停下。再试一次；还不行就换个型号。".into());
    }
    v["session_id"]
        .as_str()
        .filter(|id| !id.is_empty() && id.len() <= 128)
        .map(str::to_owned)
        .ok_or_else(|| "Claude 没有正常开始。确认这台电脑已登录 Claude，再试一次。".into())
}

/// Checks Guard and the official catalog, then obtains real init.tools=[] for this
/// exact model/effort in an offline MXC process without a provider credential.
pub fn claude_material_preflight(
    model: &str,
    effort: Option<&str>,
    cancel: &AtomicBool,
) -> Result<String, String> {
    #[cfg(windows)]
    {
        let isolation = windows::Session::open(model, effort, cancel)?;
        selection(model, effort, cancel)?;
        isolation.attest(model, cancel)?;
        Ok(model.to_owned())
    }
    #[cfg(not(windows))]
    {
        let _ = (model, effort, cancel);
        Err("要先开着 Claude 安全代理（Claude Proxy Guard），这台电脑还要支持 MXC 隔离。".into())
    }
}

/// Claude Code gives this model name to messages it writes itself, such as a usage limit, a missing login or a failed
/// request. No model wrote them, so they are never a reply, but they say what went wrong.
const OWN_NOTICE: &str = "<synthetic>";
/// System events in which Claude Code reports how the session is going. They carry no reply and no tool use, so they pass;
/// every other event still ends the session, and the error names it.
const QUIET_SYSTEM: &[&str] = &[
    "status",
    "api_retry",
    "rate_limit_event",
    "informational",
    "notification",
    "thinking_tokens",
    "session_state_changed",
    "session_metadata",
    "session_title_changed",
    "turn_starting",
    "turn_duration",
];
const SHOWN_LIMIT: usize = 300;
const NO_MODEL: &str = "没有提供型号";

/// Text from the client's output as one short line to show, with credentials hidden. None when there is nothing to show.
fn shown(text: &str) -> Option<String> {
    let safe = crate::redact::display(text);
    let line = safe
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if line.is_empty() {
        return None;
    }
    let mut kept: String = line.chars().take(SHOWN_LIMIT).collect();
    if line.chars().nth(SHOWN_LIMIT).is_some() {
        kept.push('…');
    }
    Some(kept)
}

fn notice(message: &Value) -> String {
    let text = message["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    shown(&text).unwrap_or_else(|| "没有说明原因".into())
}

/// The model that was chosen and the one the client reported, so a difference can be judged.
fn models_differ(chosen: &str, reported: &Value) -> String {
    let reported = reported
        .as_str()
        .and_then(shown)
        .unwrap_or_else(|| NO_MODEL.into());
    format!("选择的是 {chosen}，收到的是 {reported}")
}

const REFUSED_BLOCK: &str =
    "Claude 想用工具，或者回了认不出的内容，已经停下，这次不算数。可以再试一次。";

fn structured_tool(block: &Value) -> bool {
    block["type"] == "tool_use" && block["name"] == "StructuredOutput"
}

#[derive(Default)]
struct StructuredOutput {
    calls: HashSet<String>,
    last_id: String,
    last_input: Value,
    confirmed: bool,
}

impl StructuredOutput {
    fn record_call(&mut self, block: &Value) -> Result<(), String> {
        let id = block["id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or(REFUSED_BLOCK)?;
        self.calls.insert(id.to_owned());
        self.last_id = id.to_owned();
        self.last_input = block["input"].clone();
        self.confirmed = false;
        Ok(())
    }

    fn record_results(&mut self, content: &Value) -> Result<(), String> {
        let blocks = content
            .as_array()
            .filter(|v| !v.is_empty())
            .ok_or(REFUSED_BLOCK)?;
        for block in blocks {
            let id = block["tool_use_id"].as_str().ok_or(REFUSED_BLOCK)?;
            if block["type"] != "tool_result" || !self.calls.contains(id) {
                return Err(REFUSED_BLOCK.into());
            }
            if id == self.last_id {
                match block.get("is_error") {
                    None | Some(Value::Bool(false)) => self.confirmed = true,
                    Some(Value::Bool(true)) => self.last_input = Value::Null,
                    _ => return Err(REFUSED_BLOCK.into()),
                }
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct LiveReply {
    structured: Option<StructuredOutput>,
    streaming_tool_blocks: HashSet<u64>,
    usage: ClaudeUsage,
    pub(super) session: String,
    model_reported: bool,
    stream_model_reported: bool,
    streamed: bool,
    pub(super) result: Option<String>,
}
impl LiveReply {
    pub(super) fn structured() -> Self {
        Self {
            structured: Some(StructuredOutput::default()),
            ..Default::default()
        }
    }
    pub(super) fn line(
        &mut self,
        s: &str,
        cwd: &Path,
        model: &str,
        sink: &mut impl FnMut(AgentEvent),
    ) -> Result<(), String> {
        let v: Value = serde_json::from_str(s)
            .map_err(|_| "Claude 的回复读不懂，这次不算数。可以再试一次。")?;
        let kind = v["type"]
            .as_str()
            .ok_or("Claude 的回复读不懂，这次不算数。可以再试一次。")?;
        if kind == "system" && v["subtype"] == "init" {
            if !self.session.is_empty() {
                return Err("Claude 的回复读不懂，这次不算数。可以再试一次。".into());
            }
            self.session = check_init(&v, cwd, model, self.structured.is_some())?;
            sink(AgentEvent::Model(model.into()));
            return Ok(());
        }
        if kind == "system" && v["subtype"] == "ui_invalidate" {
            return Ok(());
        }
        if self.session.is_empty() || v["session_id"] != self.session || self.result.is_some() {
            return Err("收到的回复不属于这一次，已经停下。可以再试一次。".into());
        }
        if let ("user", Some(output)) = (kind, &mut self.structured) {
            return output.record_results(&v["message"]["content"]);
        }
        match kind {
            "assistant" => {
                if v["message"]["model"] == OWN_NOTICE {
                    return Err(format!(
                        "Claude 没有回复。Claude Code 的提示：{}",
                        notice(&v["message"])
                    ));
                }
                if v["message"]["model"] != model {
                    return Err(format!(
                        "Claude 实际回复模型与选择不符：{}",
                        models_differ(model, &v["message"]["model"])
                    ));
                }
                let parts = v["message"]["content"]
                    .as_array()
                    .ok_or("Claude 的回复读不懂，这次不算数。可以再试一次。")?;
                for block in parts {
                    match block["type"].as_str() {
                        Some("text" | "thinking" | "redacted_thinking") => {}
                        _ if structured_tool(block) => {
                            self.structured
                                .as_mut()
                                .ok_or(REFUSED_BLOCK)?
                                .record_call(block)?;
                        }
                        _ => return Err(REFUSED_BLOCK.into()),
                    }
                }
                self.usage.assistant(&v, sink);
                if !self.streamed {
                    for block in parts.iter().filter(|b| b["type"] == "text") {
                        if let Some(text) = block["text"].as_str() {
                            sink(AgentEvent::Delta(text.into()))
                        }
                    }
                }
                self.model_reported = true;
            }
            "stream_event" => {
                let e = &v["event"];
                if e["type"] == "message_start" {
                    if e["message"]["model"] != model {
                        return Err(format!(
                            "Claude 流式回复来自另一型号：{}",
                            models_differ(model, &e["message"]["model"])
                        ));
                    }
                    self.stream_model_reported = true;
                }
                let index = e["index"].as_u64();
                match e["type"].as_str() {
                    Some("message_start" | "message_stop") => self.streaming_tool_blocks.clear(),
                    Some("content_block_start") => {
                        let block = &e["content_block"];
                        if self.structured.is_some() && structured_tool(block) {
                            self.streaming_tool_blocks
                                .insert(index.ok_or(REFUSED_BLOCK)?);
                        } else if matches!(
                            block["type"].as_str(),
                            Some("text" | "thinking" | "redacted_thinking")
                        ) {
                            if let Some(i) = index {
                                self.streaming_tool_blocks.remove(&i);
                            }
                        } else {
                            return Err(REFUSED_BLOCK.into());
                        }
                    }
                    Some("content_block_delta") => {
                        let tool = index.is_some_and(|i| self.streaming_tool_blocks.contains(&i));
                        if tool != (e["delta"]["type"] == "input_json_delta") {
                            return Err(REFUSED_BLOCK.into());
                        }
                    }
                    Some("content_block_stop") => {
                        if let Some(i) = index {
                            self.streaming_tool_blocks.remove(&i);
                        }
                    }
                    _ => {}
                }
                if self.stream_model_reported && e["delta"]["type"] == "text_delta" {
                    self.streamed = true;
                    if let Some(t) = e["delta"]["text"].as_str() {
                        sink(AgentEvent::Delta(t.into()))
                    }
                }
            }
            "result" => {
                self.usage.result(&v, sink);
                let others: Vec<_> = v["modelUsage"]
                    .as_object()
                    .into_iter()
                    .flat_map(|used| used.keys())
                    .filter(|id| *id != model)
                    .map(|id| shown(id).unwrap_or_else(|| NO_MODEL.into()))
                    .collect();
                if v["subtype"] != "success" || v["is_error"] != false {
                    let reason = v["result"].as_str().and_then(shown);
                    let kind = v["subtype"].as_str().and_then(shown);
                    return Err(format!(
                        "Claude 没有完成回复：{}",
                        reason.or(kind).unwrap_or_else(|| "没有说明原因".into())
                    ));
                }
                if !others.is_empty() {
                    return Err(format!(
                        "Claude 没有只用你选的型号回复：选的是 {model}，还用到了 {}。这次不算数，可以再试一次或换个型号。",
                        others.join("、")
                    ));
                }
                if !self.model_reported {
                    return Err(
                        "Claude 没有用你选的型号回复，这次不算数。可以再试一次或换个型号。".into(),
                    );
                }
                self.result = if let Some(output) = &self.structured {
                    // A successful terminal without the requested object still has a
                    // session. The runner can ask once for a corrected handoff.
                    let mut delivery = &v["structured_output"];
                    if delivery.is_null() && output.confirmed {
                        delivery = &output.last_input;
                    }
                    Some(delivery.to_string())
                } else {
                    Some(
                        v["result"]
                            .as_str()
                            .filter(|s| !s.trim().is_empty())
                            .ok_or("Claude 的回复读不懂，这次不算数。可以再试一次。")?
                            .into(),
                    )
                };
            }
            "system"
                if v["subtype"]
                    .as_str()
                    .is_some_and(|subtype| QUIET_SYSTEM.contains(&subtype)) => {}
            "rate_limit_event" => {}
            // Any other event ends the review. The person is told what happened and what to do first; the event's name comes
            // last, for whoever looks into it.
            other => {
                let event = match v["subtype"].as_str() {
                    Some(subtype) => format!("{other}/{subtype}"),
                    None => other.to_owned(),
                };
                return Err(format!(
                    "Claude 想用工具，或者回了认不出的内容，已经停下，这次不算数。可以再试一次。（收到的是 {}）",
                    shown(&event).unwrap_or_else(|| "没有类型".into())
                ));
            }
        }
        Ok(())
    }
}

pub fn review_claude_materials(
    model: &str,
    effort: Option<&str>,
    materials: &str,
    cancel: &AtomicBool,
    timeout: Duration,
    mut sink: impl FnMut(AgentEvent),
) -> Result<MaterialReview, String> {
    if materials.trim().is_empty() || materials.len() > 512 * 1024 {
        return Err("要发出的内容是空的，或者超过了 512 KB，没有发出。".into());
    }
    #[cfg(windows)]
    {
        let session = windows::Session::open(model, effort, cancel)?;
        selection(model, effort, cancel)?;
        session.attest(model, cancel)?;
        let command = session.live_command(cancel)?;
        let mut input = serde_json::to_vec(
            &json!({"type":"user","message":{"role":"user","content":materials}}),
        )
        .map_err(|e| e.to_string())?;
        input.push(b'\n');
        let mut reply = LiveReply::default();
        let status = process::agent_stream(
            command,
            input,
            cancel,
            timeout,
            false,
            &mut sink,
            |s, sink| reply.line(s, &session.live, model, sink),
        )?;
        let text = reply
            .result
            .filter(|_| status.success())
            .ok_or("Claude 的回复读不懂，这次不算数。可以再试一次。")?;
        Ok(MaterialReview {
            model: model.into(),
            session_id: reply.session,
            text,
            denied_tools: vec![],
        })
    }
    #[cfg(not(windows))]
    {
        let _ = (model, effort, cancel, timeout, &mut sink);
        Err("要先开着 Claude 安全代理（Claude Proxy Guard），这台电脑还要支持 MXC 隔离。".into())
    }
}

#[cfg(test)]
mod tests;
