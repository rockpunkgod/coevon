// This module is included only by test targets. The executable and script are fixed.
use archmap_infra::agents::{Provider, SessionReply};
use archmap_runtime::team::{
    config::Client,
    runner::{Adapter, Control, Receipt, TurnRequest},
};
use serde_json::Value;
use std::{path::Path, process::Command};

pub struct Fake;
impl Adapter for Fake {
    fn turn(
        &mut self,
        q: &TurnRequest,
        control: &Control<'_>,
        raw: &mut dyn FnMut(&Value) -> Result<(), String>,
    ) -> Result<Receipt, String> {
        let script =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/team/fake-agent.ps1");
        let mut cmd = Command::new(if cfg!(windows) {
            "powershell.exe"
        } else {
            "pwsh"
        });
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&script)
        .current_dir(&q.cwd);
        let provider = match q.client {
            Client::Codex => Provider::Codex,
            Client::Claude => Provider::Claude,
            Client::Antigravity => Provider::Gemini,
        };
        let mut reply = SessionReply::new(provider);
        let status = archmap_infra::agents::turn_pipe(
            cmd,
            serde_json::to_vec(q).map_err(|e| e.to_string())?,
            control.cancel,
            control.timeout,
            || control.stopped(),
            |line| {
                let event: Value =
                    serde_json::from_str(line).map_err(|e| format!("invalid JSON event: {e}"))?;
                raw(&event)?;
                reply.event(&event, &mut |e| control.observe(&e))
            },
        )?;
        if !status.success() {
            return Err(format!("child exited {status}"));
        }
        let (session, content) = reply.finish()?;
        Ok(Receipt {
            client: q.client,
            session,
            content,
        })
    }
}
