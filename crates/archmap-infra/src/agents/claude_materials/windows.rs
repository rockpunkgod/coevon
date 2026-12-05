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

pub(super) struct Session {
    _scratch: tempfile::TempDir,
    _verified_file: File,
    binary: PathBuf,
    args: Vec<String>,
    probe: PathBuf,
    pub(super) live: PathBuf,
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
        let mut args: Vec<String> = [
            "--print",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--no-session-persistence",
            "--max-turns",
            "1",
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
        args.push("--mcp-config".into());
        args.push(mcp.to_str().ok_or("无效 MCP 配置路径")?.into());
        args.push("--settings".into());
        args.push(settings.to_str().ok_or("无效设置路径")?.into());
        if let Some(e) = effort {
            args.extend(["--effort".into(), e.into()]);
        }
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
            probe,
            live,
        })
    }
    pub(super) fn attest(&self, model: &str, cancel: &AtomicBool) -> Result<(), String> {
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
        let mut initialized = false;
        let mut no_charge = false;
        let status = process::stream(mxc, vec![], cancel, Duration::from_secs(60), |line| {
            let v: Value =
                serde_json::from_str(line).map_err(|_| "离线 Claude 能力验证响应异常")?;
            if v["archmap_offline"] == true {
                isolated = true;
                return Ok(());
            }
            if v["type"] == "system" && v["subtype"] == "init" {
                if !isolated || initialized {
                    return Err("离线探针初始化顺序错误".into());
                }
                check_init(&v, &self.probe, model)?;
                initialized = true;
            }
            if v["type"] == "result" {
                no_charge = initialized
                    && v["is_error"] == true
                    && v["total_cost_usd"].as_f64() == Some(0.0);
            }
            Ok(())
        })?;
        if status.success() || !isolated || !initialized || !no_charge {
            return Err("Claude 的离线无工具/零费用核验未完成".into());
        }
        Ok(())
    }
    pub(super) fn live_command(&self, cancel: &AtomicBool) -> Result<Command, String> {
        let mut cmd = guarded_command(Provider::Claude, cancel)?;
        if dunce::canonicalize(cmd.get_program()).map_err(|e| e.to_string())? != self.binary {
            return Err("Claude 路径在离线预检后发生变化".into());
        }
        cmd.current_dir(&self.live)
            .args(&self.args)
            .env_remove("ARCHMAP_TASK_REPO")
            .env_remove("ARCHMAP_TASK_MAP")
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD")
            .env_remove("PWD")
            .env_remove("OLDPWD")
            .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1");
        Ok(cmd)
    }
}
