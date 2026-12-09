use super::check_init;
use crate::agents::{
    guarded_command, known, process, remove_claude_overrides, valid_proxy, Provider, CODEX_MXC,
};
use serde_json::{json, Value};
use std::{
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    net::SocketAddr,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
    time::Duration,
};
const LAUNCH: &str = include_str!("offline-start.ps1");

pub(in crate::agents) struct Session {
    _scratch: tempfile::TempDir,
    _verified_file: File,
    binary: PathBuf,
    args: Vec<String>,
    structured: bool,
    probe: PathBuf,
    pub(in crate::agents) live: PathBuf,
}
fn json_file(path: &Path, value: &Value) -> Result<(), String> {
    fs::write(path, serde_json::to_vec(value).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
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
        let guard = guarded_command(Provider::Claude, cancel)?;
        let binary = dunce::canonicalize(guard.get_program()).map_err(|e| e.to_string())?;
        let pin = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&binary)
            .map_err(|e| e.to_string())?;
        let proxy = guard
            .get_envs()
            .find_map(|(name, value)| {
                (name == OsStr::new("HTTPS_PROXY"))
                    .then_some(value)
                    .flatten()
                    .and_then(OsStr::to_str)
            })
            .ok_or("缺少 Guard 端点")?;
        let address: SocketAddr = valid_proxy(proxy)?
            .trim_start_matches("http://")
            .parse()
            .map_err(|_| "无效 Guard 端点")?;
        let temp = tempfile::Builder::new()
            .prefix("archmap-claude-materials-")
            .tempdir()
            .map_err(|e| e.to_string())?;
        let root = dunce::canonicalize(temp.path()).map_err(|e| e.to_string())?;
        let probe = root.join("offline");
        let live = root.join("conversation");
        for p in [&probe, &live] {
            fs::create_dir(p).map_err(|e| e.to_string())?;
        }
        let settings = probe.join("settings.json");
        let mcp = probe.join("mcp.json");
        json_file(
            &settings,
            &json!({"disableAllHooks":true,"availableModels":[model],"switchModelsOnFlag":false}),
        )?;
        json_file(&mcp, &json!({"mcpServers":{}}))?;
        let args = material_arguments(model, effort, schema, &settings, &mcp)?;
        json_file(
            &probe.join("launch.json"),
            &json!({"binary":binary,"args":args,"proxy":proxy,"port":address.port()}),
        )?;
        fs::write(probe.join("offline-start.ps1"), LAUNCH).map_err(|e| e.to_string())?;
        Ok(Self {
            _scratch: temp,
            _verified_file: pin,
            binary,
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
        let mut mxc = guarded_command(Provider::Codex, cancel)?;
        remove_claude_overrides(&mut mxc);
        let profile = format!(
            r#"permissions.archmap_claude_probe={{filesystem={{{}="read",":minimal"="read",":workspace_roots"="write"}},network={{enabled=false}}}}"#,
            json!(self.binary)
        );
        let shell = known(known_folders::KnownFolder::System)?
            .join("WindowsPowerShell/v1.0/powershell.exe");
        mxc.current_dir(&self.probe)
            .args([
                "-c",
                CODEX_MXC,
                "-c",
                &profile,
                "sandbox",
                "--include-managed-config",
                "--permission-profile",
                "archmap_claude_probe",
                "--",
            ])
            .arg(shell)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(self.probe.join("offline-start.ps1"));
        let mut isolated = false;
        let mut init = None;
        let mut result = None;
        let status = process::stream(mxc, vec![], cancel, Duration::from_secs(60), |line| {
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
        if dunce::canonicalize(cmd.get_program()).map_err(|e| e.to_string())? != self.binary {
            return Err("Claude 路径在离线预检后发生变化".into());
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

pub(in crate::agents) fn material_arguments(
    model: &str,
    effort: Option<&str>,
    schema: Option<&str>,
    settings: &Path,
    mcp: &Path,
) -> Result<Vec<String>, String> {
    let mut args: Vec<String> = [
        "--print",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
        "--no-session-persistence",
        "--max-turns",
        // Claude Code requests another turn to call StructuredOutput if the first
        // turn returns plain text. A one-turn limit can cut off that handoff.
        if schema.is_some() { "2" } else { "1" },
        "--restricted",
        "--safe-mode",
        "--no-chrome",
        "--setting-sources=",
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--permission-mode",
        "dontAsk",
        "--permission-prompts",
        "none",
        "--tools=",
        "--include-partial-messages",
        "--system-prompt",
        "Review only the supplied plain text.",
        "--model",
        model,
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    if let Some(schema) = schema {
        args.retain(|arg| arg != "--no-session-persistence");
        args.extend([
            "--json-schema".into(),
            crate::agents::team::client_schema(schema)?,
        ]);
    }
    args.push("--mcp-config".into());
    args.push(mcp.to_str().ok_or("无效 MCP 配置路径")?.into());
    args.push("--settings".into());
    args.push(settings.to_str().ok_or("无效设置路径")?.into());
    if let Some(e) = effort {
        args.extend(["--effort".into(), e.into()]);
    }
    Ok(args)
}
