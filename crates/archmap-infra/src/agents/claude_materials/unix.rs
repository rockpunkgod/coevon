//! The same check as on Windows, in Codex's sandbox for macOS and Linux. Claude Proxy Guard does not exist here, so the
//! listener that must stay out of reach is Coevon's own.
use super::{arguments::material_arguments, check_init};
use crate::agents::{
    confinement, guarded_command, process, remove_claude_overrides, Provider, CODEX_SANDBOX,
};
use serde_json::{json, Value};
use std::{
    fs,
    net::TcpListener,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
    time::Duration,
};
const LAUNCH: &str = include_str!("offline-start.sh");

/// Windows locks the program's file between the check and the conversation. Here an update could replace it, so the same
/// file must still be there, unchanged.
#[derive(PartialEq)]
struct Identity(u64, u64, u64, i64, i64);
fn identity(file: &Path) -> Result<Identity, String> {
    let m = fs::metadata(file).map_err(|e| e.to_string())?;
    Ok(Identity(
        m.dev(),
        m.ino(),
        m.size(),
        m.mtime(),
        m.mtime_nsec(),
    ))
}

pub(in crate::agents) struct Session {
    _scratch: tempfile::TempDir,
    binary: PathBuf,
    verified: Identity,
    args: Vec<String>,
    structured: bool,
    probe: PathBuf,
    pub(in crate::agents) live: PathBuf,
}
fn json_file(path: &Path, value: &Value) -> Result<(), String> {
    fs::write(path, value.to_string()).map_err(|e| e.to_string())
}
impl Session {
    pub(super) fn open(
        model: &str,
        effort: Option<&str>,
        cancel: &AtomicBool,
    ) -> Result<Self, String> {
        Self::open_with_schema(model, effort, cancel, None)
    }
    pub(in crate::agents) fn open_with_schema(
        model: &str,
        effort: Option<&str>,
        cancel: &AtomicBool,
        schema: Option<&str>,
    ) -> Result<Self, String> {
        let claude = guarded_command(Provider::Claude, cancel)?;
        let binary = dunce::canonicalize(claude.get_program()).map_err(|e| e.to_string())?;
        let verified = identity(&binary)?;
        let temp = tempfile::Builder::new()
            .prefix("archmap-claude-materials-")
            .tempdir()
            .map_err(|e| e.to_string())?;
        let root = dunce::canonicalize(temp.path()).map_err(|e| e.to_string())?;
        let (probe, live) = (root.join("offline"), root.join("conversation"));
        for p in [&probe, &live] {
            fs::create_dir(p).map_err(|e| e.to_string())?;
        }
        let (settings, mcp) = (probe.join("settings.json"), probe.join("mcp.json"));
        json_file(
            &settings,
            &json!({"disableAllHooks":true,"availableModels":[model],"switchModelsOnFlag":false}),
        )?;
        json_file(&mcp, &json!({"mcpServers":{}}))?;
        let args = material_arguments(model, effort, schema, &settings, &mcp)?;
        Ok(Self {
            _scratch: temp,
            binary,
            verified,
            args,
            structured: schema.is_some(),
            probe,
            live,
        })
    }
    /// Returns the observed init and result after both pass the offline checks.
    pub(in crate::agents) fn attest(
        &self,
        model: &str,
        cancel: &AtomicBool,
    ) -> Result<(Value, Value), String> {
        let mut sandbox = guarded_command(Provider::Codex, cancel)?;
        remove_claude_overrides(&mut sandbox);
        // On Linux Codex starts itself again inside the sandbox.
        let codex = dunce::canonicalize(sandbox.get_program()).map_err(|e| e.to_string())?;
        let profile = format!(
            r#"permissions.archmap_claude_probe={{filesystem={{{}="read",{}="read",":minimal"="read",":workspace_roots"="write"}},network={{enabled=false}}}}"#,
            json!(self.binary),
            json!(codex)
        );
        // The connection is accepted by the system itself, so a refusal can only come from the sandbox.
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        sandbox
            .current_dir(&self.probe)
            .args(CODEX_SANDBOX)
            .args([
                "-c",
                &profile,
                "sandbox",
                "--include-managed-config",
                "--permission-profile",
                "archmap_claude_probe",
                "--",
            ])
            .arg(confinement::bash()?)
            .args(["--noprofile", "--norc", "-c", LAUNCH, "bash"])
            .arg(port.to_string())
            .arg(self.probe.join("state"))
            .arg(&self.binary)
            .args(&self.args);
        let mut isolated = false;
        let mut init = None;
        let mut result = None;
        let status = process::stream(sandbox, vec![], cancel, Duration::from_secs(60), |line| {
            let v: Value =
                serde_json::from_str(line).map_err(|_| "离线 Claude 能力验证响应异常")?;
            if v["archmap_offline"] == true {
                isolated = true;
                return Ok(());
            }
            if v["type"] == "system" && v["subtype"] == "init" {
                if !isolated || init.is_some() {
                    return Err("离线探针初始化顺序错误".into());
                }
                check_init(&v, &self.probe, model, self.structured)?;
                init = Some(v);
            } else if v["type"] == "result" && init.is_some() {
                result = Some(v);
            }
            Ok(())
        })?;
        if let Some((init, result)) = init.zip(result) {
            if !status.success()
                && result["is_error"] == true
                && result["total_cost_usd"].as_f64() == Some(0.0)
            {
                return Ok((init, result));
            }
        }
        Err("Claude 的离线工具权限和零费用核验未完成".into())
    }
    pub(in crate::agents) fn live_command(&self, cancel: &AtomicBool) -> Result<Command, String> {
        let mut cmd = guarded_command(Provider::Claude, cancel)?;
        if dunce::canonicalize(cmd.get_program()).map_err(|e| e.to_string())? != self.binary
            || identity(&self.binary)? != self.verified
        {
            return Err("Claude 程序在离线预检后发生变化".into());
        }
        cmd.current_dir(&self.live)
            .args(&self.args)
            .env_remove("ARCHMAP_TASK_REPO")
            .env_remove("ARCHMAP_TASK_MAP")
            .env_remove("PWD")
            .env_remove("OLDPWD")
            .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1");
        Ok(cmd)
    }
}
