//! Persistent, schema-bound client invocations for team members.
#[cfg(all(test, windows))]
mod tests;
use super::{
    claude_materials, materials, process, Access, AgentEvent, Provider, SessionReply, CODEX_MXC,
    CODEX_WRITE_SCOPE,
};
use serde_json::{json, Value};
use std::{io::Write, path::Path, process::Command, sync::atomic::AtomicBool, time::Duration};

const UNAVAILABLE: &str = "TEAM_CLIENT_UNAVAILABLE";
const ISOLATION: &str = "TEAM_ISOLATION_UNVERIFIED";
const SESSION: &str = "TEAM_SESSION_MISMATCH";

pub struct Turn<'a> {
    pub provider: Provider,
    pub access: Access,
    pub model: &'a str,
    pub effort: Option<&'a str>,
    pub cwd: &'a Path,
    pub resume: Option<&'a str>,
    pub schema: &'a str,
    pub prompt: &'a str,
    pub timeout: Duration,
}

pub(super) fn client_schema(contract: &str) -> Result<String, String> {
    let mut schema: Value =
        serde_json::from_str(contract).map_err(|e| format!("TEAM_HANDOFF_INVALID: schema: {e}"))?;
    // Claude Code's validator does not recognize the 2020-12 dialect declaration.
    // Omit only the root declaration from the schema sent to each team client.
    if let Some(root) = schema.as_object_mut() {
        root.remove("$schema");
    }
    Ok(schema.to_string())
}

fn codex_schema_file(contract: &str) -> Result<tempfile::NamedTempFile, String> {
    let schema = client_schema(contract)?;
    let mut file = tempfile::NamedTempFile::new().map_err(|_| "TEAM_IO_ERROR")?;
    file.write_all(schema.as_bytes())
        .map_err(|_| "TEAM_IO_ERROR")?;
    Ok(file)
}

fn codex_args(cmd: &mut Command, turn: &Turn<'_>, schema: &Path) {
    cmd.current_dir(turn.cwd).args([
        "-a",
        "never",
        "-c",
        CODEX_MXC,
        "exec",
        "--ignore-user-config",
        "--skip-git-repo-check",
    ]);
    cmd.args(CODEX_WRITE_SCOPE)
        .args(["--sandbox", turn.access.sandbox_mode(), "--cd"])
        .arg(turn.cwd);
    if turn.model != "default" {
        cmd.args(["--model", turn.model]);
    }
    if let Some(e) = turn.effort {
        cmd.arg("-c")
            .arg(format!("model_reasoning_effort={}", json!(e)));
    }
    if turn.resume.is_some() {
        cmd.arg("resume");
    }
    cmd.args(["--json", "--output-schema"]).arg(schema);
    if let Some(id) = turn.resume {
        cmd.arg(id);
    }
    cmd.arg("-");
}

fn material_args(cmd: &mut Command, t: &Turn<'_>) -> Result<(), String> {
    cmd.current_dir(t.cwd);
    if t.provider == Provider::Gemini {
        cmd.arg("--json-schema").arg(client_schema(t.schema)?);
    }
    if let Some(id) = t.resume {
        cmd.args([
            if t.provider == Provider::Claude {
                "--resume"
            } else {
                "--conversation"
            },
            id,
        ]);
    }
    Ok(())
}

fn account(
    mut cmd: Command,
    provider: Provider,
    model: &str,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let scratch = tempfile::tempdir().map_err(|_| UNAVAILABLE)?;
    let args: &[&str] = match provider {
        Provider::Codex => &["login", "status"],
        Provider::Claude => &["auth", "status"],
        Provider::Gemini => &["models"],
    };
    cmd.current_dir(scratch.path()).args(args);
    let mut output = String::new();
    let status = process::query(cmd, vec![], cancel, Duration::from_secs(15), |line| {
        if output.len() + line.len() > 1024 * 1024 {
            return Err(UNAVAILABLE.into());
        }
        output.push_str(line);
        output.push('\n');
        Ok(())
    })
    .map_err(|_| UNAVAILABLE)?;
    let available = match provider {
        Provider::Codex => true, // login status uses the exit code.
        Provider::Claude => {
            serde_json::from_str::<Value>(&output).is_ok_and(|v| v["loggedIn"] == true)
        }
        Provider::Gemini => output
            .lines()
            .any(|l| l.split_whitespace().next() == Some(model)),
    };
    if status.success() && available {
        Ok(())
    } else {
        Err(UNAVAILABLE.into())
    }
}

pub fn invoke(
    t: &Turn<'_>,
    cancel: &AtomicBool,
    sink: impl FnMut(AgentEvent),
) -> Result<(String, String), String> {
    if t.resume.is_some_and(|id| !valid_session(id)) {
        return Err(SESSION.into());
    }
    if t.access == Access::WorkspaceWrite && t.provider != Provider::Codex {
        return Err(ISOLATION.into());
    }
    let installed = super::installed(t.provider, false).map_err(|_| UNAVAILABLE)?;
    match t.provider {
        Provider::Codex => {
            super::preflight::model_route(t.provider, t.model).map_err(|_| UNAVAILABLE)?;
            let guarded = || super::guarded_command(t.provider, cancel).map_err(|_| UNAVAILABLE);
            account(guarded()?, t.provider, t.model, cancel)?;
            let capability =
                super::preflight(t.provider, t.model, t.access, &std::env::temp_dir(), cancel);
            if !capability.containment_verified {
                return Err(ISOLATION.into());
            }
            let schema = codex_schema_file(t.schema)?;
            let mut cmd = guarded()?;
            codex_args(&mut cmd, t, schema.path());
            exchange(cmd, t, t.model, cancel, sink)
        }
        Provider::Claude => {
            #[cfg(windows)]
            {
                let guarded = super::guarded_command(t.provider, cancel).map_err(|_| ISOLATION)?;
                account(guarded, t.provider, t.model, cancel)?;
                claude_materials::selection(t.model, t.effort, cancel).map_err(|_| UNAVAILABLE)?;
                let session = claude_materials::windows::Session::open_with_schema(
                    t.model,
                    t.effort,
                    cancel,
                    Some(t.schema),
                )
                .map_err(|_| ISOLATION)?;
                session.attest(t.model, cancel).map_err(|_| ISOLATION)?;
                let mut cmd = session.live_command(cancel).map_err(|_| ISOLATION)?;
                material_args(&mut cmd, t)?;
                exchange(cmd, t, t.model, cancel, sink)
            }
            #[cfg(not(windows))]
            Err(ISOLATION.into())
        }
        Provider::Gemini => {
            let model = materials::selected_model(t.model, t.effort).map_err(|_| UNAVAILABLE)?;
            let (exe, _pin) = materials::pin(installed).map_err(|_| ISOLATION)?;
            account(super::agy_command(&exe), t.provider, model, cancel)?;
            let mut cmd = materials::material_command(super::agy_command(&exe), t.cwd, model);
            material_args(&mut cmd, t)?;
            exchange(cmd, t, model, cancel, sink)
        }
    }
}

fn valid_session(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.starts_with('-')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn exchange(
    cmd: Command,
    t: &Turn<'_>,
    model: &str,
    cancel: &AtomicBool,
    mut sink: impl FnMut(AgentEvent),
) -> Result<(String, String), String> {
    let cwd = dunce::canonicalize(t.cwd).map_err(|_| ISOLATION)?;
    let mut codex = SessionReply::new(Provider::Codex);
    let mut claude = claude_materials::LiveReply::structured();
    let mut agy = materials::MaterialReview {
        model: String::new(),
        session_id: String::new(),
        text: String::new(),
        denied_tools: vec![],
    };
    let input = match t.provider {
        Provider::Codex => t.prompt.to_owned(),
        Provider::Claude => format!(
            "{}\n",
            json!({"type":"user","message":{"role":"user","content":t.prompt}})
        ),
        Provider::Gemini => format!(
            "{}\n",
            json!({"event":"user","message":{"content":t.prompt}})
        ),
    };
    let mut session: Option<String> = None;
    let status = process::agent_stream(
        cmd,
        input.into_bytes(),
        cancel,
        t.timeout,
        t.provider == Provider::Gemini,
        &mut sink,
        |line, sink| {
            let v: Value = serde_json::from_str(line).map_err(|_| "TEAM_AGENT_ERROR")?;
            // An uninitialized material client has no authenticated conversation to
            // receive stdin. Distinguish account/startup failures from an invalid receipt.
            if t.provider == Provider::Gemini && agy.session_id.is_empty() && v["event"] != "init" {
                return Err(UNAVAILABLE.into());
            }
            let id = match t.provider {
                Provider::Codex => v["thread_id"].as_str(),
                Provider::Claude => v["session_id"].as_str(),
                Provider::Gemini => v["conversation_id"].as_str().or_else(|| {
                    v["event"]
                        .as_str()
                        .and_then(|k| v[k]["conversation_id"].as_str())
                }),
            };
            if let Some(id) = id {
                if !valid_session(id)
                    || t.resume
                        .or(session.as_deref())
                        .is_some_and(|expected| expected != id)
                {
                    return Err(SESSION.into());
                }
                if session.is_none() {
                    session = Some(id.to_owned());
                }
            }
            let attesting = (t.provider == Provider::Claude && v["subtype"] == "init")
                || (t.provider == Provider::Gemini && agy.session_id.is_empty());
            match t.provider {
                Provider::Codex => codex.event(&v, sink),
                Provider::Claude => claude.line(line, &cwd, model, sink),
                Provider::Gemini => materials::ingest(&v, &cwd, model, &mut agy, sink),
            }
            .map_err(|_| {
                if attesting {
                    ISOLATION
                } else {
                    "TEAM_AGENT_ERROR"
                }
                .to_owned()
            })
        },
    )?;
    if !status.success() {
        return Err(UNAVAILABLE.into());
    }
    match t.provider {
        Provider::Codex => codex.finish().map_err(|_| "TEAM_AGENT_ERROR".into()),
        Provider::Claude => Ok((claude.session, claude.result.ok_or("TEAM_AGENT_ERROR")?)),
        Provider::Gemini if !agy.text.is_empty() => Ok((agy.session_id, agy.text)),
        Provider::Gemini => Err("TEAM_AGENT_ERROR".into()),
    }
}
