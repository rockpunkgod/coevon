//! Plain-text Antigravity review. No project path, resume ID, MCP, or file grants
//! are accepted here. Task-worktree capability remains a separate interface.
use super::{executable, process, AgentEvent, Provider};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Duration,
};

// Upgrades require an explicit capability refresh against the new client.
const VERIFIED_AGY: &str = "60c16388d756f661f0286eef2a1911bda8d6e4ed82e810eee528803b2fed709d";
const DENY: [&str; 7] = [
    "read_file(*)",
    "write_file(*)",
    "command(*)",
    "unsandboxed(*)",
    "read_url(*)",
    "execute_url(*)",
    "mcp(*)",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialReview {
    pub model: String,
    pub session_id: String,
    pub text: String,
    pub denied_tools: Vec<String>,
}

pub(super) fn selected_model(model: &str, effort: Option<&str>) -> Result<&'static str, String> {
    match (model, effort) {
        ("gemini-4-neon", None | Some("high")) | ("gemini-4-neon-high", None | Some("high")) => {
            Ok("gemini-4-neon-high")
        }
        ("gemini-4-neon", Some("xhigh")) | ("gemini-4-neon-xhigh", None | Some("xhigh")) => {
            Ok("gemini-4-neon-xhigh")
        }
        ("claude-opus-5-5-high", None | Some("high")) => Ok("claude-opus-5-5-high"),
        _ => Err(
            "Select Gemini 4 Neon High/XHigh or Antigravity Claude Opus 5.5 High with its matching catalog effort"
                .into(),
        ),
    }
}

fn verified_client() -> Result<(PathBuf, File), String> {
    pin(executable(Provider::Gemini)?)
}

pub(super) fn pin(path: PathBuf) -> Result<(PathBuf, File), String> {
    let exe = dunce::canonicalize(path).map_err(|e| format!("Cannot resolve Antigravity: {e}"))?;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1); // FILE_SHARE_READ only, held through the turn.
    }
    let mut handle = options
        .open(&exe)
        .map_err(|e| format!("Cannot verify Antigravity: {e}"))?;
    let mut hash = Sha256::new();
    io::copy(&mut handle, &mut hash).map_err(|e| format!("Cannot hash Antigravity: {e}"))?;
    if format!("{:x}", hash.finalize()) != VERIFIED_AGY {
        return Err(
            "Antigravity changed; refresh material-permission evidence before using this build"
                .into(),
        );
    }
    Ok((exe, handle))
}

/// Local capability check only. No model or account request is made.
pub fn gemini_material_preflight(model: &str, effort: Option<&str>) -> Result<String, String> {
    let model = selected_model(model, effort)?;
    let _verified = verified_client()?;
    Ok(model.to_owned())
}

pub fn review_gemini_materials(
    model: &str,
    effort: Option<&str>,
    materials: &str,
    cancel: &AtomicBool,
    timeout: Duration,
    sink: impl FnMut(AgentEvent),
) -> Result<MaterialReview, String> {
    let dir = tempfile::Builder::new()
        .prefix("archmap-material-review-")
        .tempdir()
        .map_err(|e| format!("Cannot create an empty review directory: {e}"))?;
    review_in(dir.path(), model, effort, materials, cancel, timeout, sink)
}

fn review_in(
    directory: &Path,
    model: &str,
    effort: Option<&str>,
    materials: &str,
    cancel: &AtomicBool,
    timeout: Duration,
    mut sink: impl FnMut(AgentEvent),
) -> Result<MaterialReview, String> {
    if materials.trim().is_empty() || materials.len() > 512 * 1024 {
        return Err("Supply 1–524288 bytes of plain-text review material".into());
    }
    let expected_model = selected_model(model, effort)?;
    let (binary, _pinned_binary) = verified_client()?;
    let directory =
        dunce::canonicalize(directory).map_err(|e| format!("Invalid review directory: {e}"))?;
    let cmd = material_command(super::agy_command(&binary), &directory, expected_model);
    let mut packet = serde_json::to_vec(&json!({"event":"user","message":{"content":materials}}))
        .map_err(|e| e.to_string())?;
    packet.push(b'\n');
    let mut reply = MaterialReview {
        model: String::new(),
        session_id: String::new(),
        text: String::new(),
        denied_tools: vec![],
    };
    let status = process::agent_stream(
        cmd,
        packet,
        cancel,
        timeout,
        true,
        &mut sink,
        |line, sink| {
            let v: Value =
                serde_json::from_str(line).map_err(|_| "Invalid material-review receipt")?;
            ingest(&v, &directory, expected_model, &mut reply, sink)
        },
    )?;
    if !status.success() || reply.text.trim().is_empty() {
        return Err("Antigravity returned no successful material review".into());
    }
    Ok(reply)
}

pub(super) fn material_command(
    mut cmd: std::process::Command,
    directory: &Path,
    expected_model: &str,
) -> std::process::Command {
    let settings = json!({"toolPermission":"strict","permissions":{"deny":DENY},
        "statusLine":{"enabled":false},"title":{"enabled":false}});

    cmd.current_dir(directory)
        .args(["--model", expected_model, "--settings"])
        .arg(settings.to_string())
        .args([
            "--disable-slash-commands",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
        ]);
    for key in ["ARCHMAP_TASK_REPO", "ARCHMAP_TASK_MAP"] {
        cmd.env_remove(key);
    }
    cmd
}

pub(super) fn ingest(
    event: &Value,
    directory: &Path,
    expected_model: &str,
    reply: &mut MaterialReview,
    sink: &mut impl FnMut(AgentEvent),
) -> Result<(), String> {
    let kind = event["event"]
        .as_str()
        .ok_or("Missing Antigravity event kind")?;
    if reply.session_id.is_empty() {
        let init = &event["init"];
        let announced_dir = init["cwd"]
            .as_str()
            .and_then(|s| dunce::canonicalize(s).ok());
        let id = event["conversation_id"]
            .as_str()
            .filter(|s| !s.is_empty() && s.len() <= 128)
            .ok_or("Missing Antigravity session ID")?;
        if kind != "init"
            || init["permission_mode"] != "strict"
            || init["model"] != expected_model
            || announced_dir.as_deref() != Some(directory)
        {
            return Err(
                "Material withheld: unexpected Antigravity model, workspace, or permission mode"
                    .into(),
            );
        }
        reply.session_id = id.to_owned();
        reply.model = expected_model.to_owned();
        sink(AgentEvent::Model(reply.model.clone()));
        return Ok(());
    }
    let payload = &event[kind];
    if payload["conversation_id"] != reply.session_id || !reply.text.is_empty() {
        return Err("Unexpected material-review session or extra turn".into());
    }
    if kind == "result" {
        super::usage::gemini(payload, sink);
    }
    match kind {
        "step_update" if payload["step_type"] == "tool" => {
            let name = payload["tool_name"]
                .as_str()
                .filter(|s| s.len() <= 128)
                .ok_or("Missing tool name")?;
            match payload["state"].as_str() {
                Some("ACTIVE") => {}
                Some("ERROR") => {
                    let error = &payload["tool_info"]["error"];
                    let message = error["message"].as_str().unwrap_or("").to_ascii_lowercase();
                    if error["type"] != "TOOL_ERROR"
                        || !(message.contains("permission denied")
                            || message.contains("denied by")
                            || message.contains("user-configured deny rule"))
                    {
                        return Err(
                            "Unexpected Antigravity tool error during material review".into()
                        );
                    }
                    reply.denied_tools.push(name.to_owned());
                    sink(AgentEvent::Activity(format!("Denied tool: {name}").into()));
                }
                _ => return Err("Antigravity did not deny a material-review tool action".into()),
            }
        }
        "step_update" => {
            if let Some(t) = payload["text_delta"].as_str() {
                sink(AgentEvent::Delta(t.to_owned()));
            }
        }
        "result" if payload["status"] == "SUCCESS" => {
            reply.text = payload["response"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or("No Antigravity material response")?
                .to_owned();
        }
        _ => return Err("Unexpected Antigravity terminal or protocol event".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests;
