//! Official CLI adapters. Events identify observed protocol output; the caller
//! binds them to its frozen task/attempt/role and performs scope checks.
mod action;
mod confinement;
pub use action::Action;
pub use confinement::probe_codex_confinement;
mod catalog;
mod claude_materials;
pub use claude_materials::{
    claude_material_preflight, claude_model_is_exact, review_claude_materials,
};
mod contained;
mod materials;
pub use catalog::{models, ModelInfo};
pub use materials::{gemini_material_preflight, review_gemini_materials, MaterialReview};
mod preflight;
mod process;
mod protocol;
pub use process::turn_pipe;
pub use protocol::SessionReply;
pub mod team;
mod test_command;
#[cfg(not(windows))]
mod unix_install;
mod usage;
pub use preflight::{preflight, Preflight};
pub use test_command::run_isolated_test;
pub use usage::{RunMeter, RunUsage, UsageCounts};

use crate::i18n::say;
use serde_json::{json, Value};
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
    time::Duration,
};

/// Platform gate for automated worktree execution, materials review and external tests.
/// It only says that this system has a sandbox to check. Every operation still checks the sandbox of this very computer
/// before it starts, and runs nothing when that check fails.
pub const fn platform_execution_block() -> Option<&'static str> {
    if cfg!(any(windows, target_os = "macos", target_os = "linux")) {
        None
    } else {
        Some("UNIX_EXECUTION_CONFINEMENT_UNVERIFIED")
    }
}

/// Fail before an operation can create a worker or record an attempted run.
pub fn require_native_execution() -> Result<(), String> {
    platform_execution_block().map_or(Ok(()), |reason| Err(reason.into()))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Provider {
    Codex,
    Claude,
    Gemini,
}
impl Provider {
    pub fn material_review(self) -> bool {
        matches!(self, Self::Claude | Self::Gemini)
    }
}
pub fn material_preflight(
    provider: Provider,
    model: &str,
    effort: Option<&str>,
    cancel: &AtomicBool,
) -> Result<String, String> {
    require_native_execution()?;
    match provider {
        Provider::Gemini => gemini_material_preflight(model, effort),
        Provider::Claude => claude_material_preflight(model, effort, cancel),
        Provider::Codex => Err(say("agents-mod-role-uses-read-only", &[])),
    }
}
pub fn review_materials(
    provider: Provider,
    model: &str,
    effort: Option<&str>,
    materials: &str,
    cancel: &AtomicBool,
    timeout: Duration,
    sink: impl FnMut(AgentEvent),
) -> Result<MaterialReview, String> {
    require_native_execution()?;
    let materials = crate::i18n::with_reply_language(materials);
    let materials = materials.as_ref();
    match provider {
        Provider::Gemini => {
            review_gemini_materials(model, effort, materials, cancel, timeout, sink)
        }
        Provider::Claude => {
            review_claude_materials(model, effort, materials, cancel, timeout, sink)
        }
        Provider::Codex => Err(say("agents-mod-role-uses-read-only", &[])),
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    ReadOnly,
    WorkspaceWrite,
}
impl Access {
    fn sandbox_mode(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::WorkspaceWrite => "workspace-write",
        }
    }
}
/// Windows has more than one sandbox to choose from. macOS (Seatbelt) and Linux (bubblewrap) have one each.
const CODEX_SANDBOX: &[&str] = if cfg!(windows) {
    &["-c", r#"windows.sandbox="mxc""#]
} else {
    &[]
};
const CODEX_WRITE_SCOPE: &[&str] = &[
    "-c",
    "sandbox_workspace_write.exclude_tmpdir_env_var=true",
    "-c",
    "sandbox_workspace_write.exclude_slash_tmp=true",
    "-c",
    "sandbox_workspace_write.writable_roots=[]",
];
#[derive(Debug, PartialEq)]
pub enum AgentEvent {
    /// Monotonic wall time of the primary process, including periods without output.
    Elapsed(Duration),
    /// Known provider totals overwrite earlier estimates field by field.
    Usage {
        counts: UsageCounts,
        duration_ms: Option<u64>,
    },
    Model(String),
    Delta(String),
    Activity(Action),
    SelfReport(Value),
}

pub struct Mcp<'a> {
    pub executable: &'a Path,
    pub activity_root: &'a Path,
    pub host_events: bool,
}

pub struct Turn<'a> {
    pub provider: Provider,
    pub model: &'a str,
    pub effort: Option<&'a str>,
    pub repo: &'a Path,
    pub map: &'a Path,
    pub access: Access,
    pub mcp: Option<Mcp<'a>>,
    pub timeout: Duration,
}

const READ: &[&str] = &["where", "impact", "owners", "criteria"];
const WRITE: &[&str] = &[
    "claim",
    "progress",
    "question",
    "proposal",
    "test_result",
    "module_evidence",
];

#[cfg(windows)]
fn known(folder: known_folders::KnownFolder) -> Result<PathBuf, String> {
    known_folders::get_known_folder_path(folder)
        .ok_or_else(|| "Windows known folder unavailable".into())
}

/// Installers do not always record the install folder. Their icon is a file in it, such as `"C:\...\Antigravity.exe",0`.
#[cfg(windows)]
fn icon_folder(icon: &str) -> Option<PathBuf> {
    let file = match icon.rsplit_once(',') {
        Some((file, index)) if index.trim().parse::<i32>().is_ok() => file,
        _ => icon,
    };
    Some(Path::new(file.trim().trim_matches('"')).parent()?.into())
}

/// Where `agy.exe` can be, seen from Antigravity's own folder. That folder can be a link to another drive, and then
/// `agy.exe` is beside the folder it leads to.
#[cfg(windows)]
fn agy_near(app: &Path) -> Vec<PathBuf> {
    if !app.is_absolute() || !app.join("Antigravity.exe").is_file() {
        return vec![];
    }
    let mut found = Vec::new();
    for folder in [Some(app.to_path_buf()), dunce::canonicalize(app).ok()]
        .into_iter()
        .flatten()
    {
        found.push(folder.join("CLI/agy.exe"));
        if let Some(parent) = folder.parent() {
            found.push(parent.join("CLI/agy.exe"));
        }
    }
    found
}

#[cfg(windows)]
fn registered_antigravity() -> Vec<PathBuf> {
    use winreg::{
        enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
        RegKey,
    };
    let mut paths = Vec::new();
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let Ok(apps) = RegKey::predef(hive)
            .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Uninstall")
        else {
            continue;
        };
        for key in apps.enum_keys().flatten() {
            let Ok(entry) = apps.open_subkey(key) else {
                continue;
            };
            let Ok(name) = entry.get_value::<String, _>("DisplayName") else {
                continue;
            };
            if name != "Antigravity" && !name.starts_with("Antigravity ") {
                continue;
            }
            if let Ok(location) = entry.get_value::<String, _>("InstallLocation") {
                paths.extend(agy_near(Path::new(&location)));
            }
            if let Ok(icon) = entry.get_value::<String, _>("DisplayIcon") {
                paths.extend(icon_folder(&icon).iter().flat_map(|app| agy_near(app)));
            }
        }
    }
    paths
}

fn executable(provider: Provider) -> Result<PathBuf, String> {
    installed(provider, true)
}

// Keep discovery in the user's install locations. In particular, never run a
// project-local codex.cmd or an arbitrary executable found in a checkout.
#[cfg(windows)]
fn codex_locations(local: &Path, profile: &Path, roaming: Option<&Path>) -> Vec<PathBuf> {
    let standard = profile.join("AppData/Local");
    let mut dirs = vec![local];
    if local != standard {
        dirs.push(&standard);
    }
    let mut candidates: Vec<_> = dirs
        .iter()
        .map(|p| p.join("Programs/OpenAI/Codex/bin/codex.exe"))
        .collect();
    for dir in dirs {
        let bin = dir.join("OpenAI/Codex/bin");
        candidates.push(bin.join("codex.exe"));
        // The desktop client can leave empty directories from previous versions.
        let mut builds = Vec::new();
        for entry in std::fs::read_dir(&bin).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.len() != 16
                || !name.bytes().all(|b| b.is_ascii_hexdigit())
                || !entry.file_type().is_ok_and(|kind| kind.is_dir())
            {
                continue;
            }
            let exe = entry.path().join("codex.exe");
            if let Ok(meta) = exe.symlink_metadata() {
                if meta.is_file() {
                    builds.push((meta.modified().ok(), exe));
                }
            }
        }
        builds.sort_unstable();
        candidates.extend(builds.into_iter().rev().map(|(_, path)| path));
    }
    // The npm shim is a script. Resolve the native binary directly.
    if let Some(roaming) = roaming {
        for (package, target) in [
            ("codex-win32-x64", "x86_64-pc-windows-msvc"),
            ("codex-win32-arm64", "aarch64-pc-windows-msvc"),
        ] {
            candidates.push(roaming.join(format!("npm/node_modules/@openai/codex/node_modules/@openai/{package}/vendor/{target}/bin/codex.exe")));
        }
    }
    candidates
}

fn installed(provider: Provider, legacy_search: bool) -> Result<PathBuf, String> {
    #[cfg(windows)]
    {
        use known_folders::KnownFolder::*;
        let profile = known(Profile)?;
        let local = known(LocalAppData)?;
        let candidates = match provider {
            Provider::Claude => vec![profile.join(".local/bin/claude.exe")],
            Provider::Codex => {
                codex_locations(&local, &profile, known(RoamingAppData).ok().as_deref())
            }
            Provider::Gemini => {
                let mut all: Vec<_> = legacy_search
                    .then(|| env::var_os("ARCHMAP_GEMINI_EXE"))
                    .flatten()
                    .map(PathBuf::from)
                    .filter(|p| {
                        p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.eq_ignore_ascii_case("agy.exe"))
                    })
                    .into_iter()
                    .collect();
                all.extend([
                    local.join("agy/bin/agy.exe"),
                    profile.join("AppData/Local/agy/bin/agy.exe"),
                    profile.join(".local/bin/agy.exe"),
                ]);
                if legacy_search {
                    all.extend(
                        env::split_paths(&env::var_os("PATH").unwrap_or_default())
                            .filter(|p| p.is_absolute())
                            .map(|p| p.join("agy.exe")),
                    );
                }
                if !all.iter().any(|p| p.is_absolute() && p.is_file()) {
                    all.extend(registered_antigravity());
                }
                all
            }
        };
        candidates
            .into_iter()
            .find(|p| p.is_absolute() && p.is_file())
            .ok_or_else(|| format!("{provider:?} executable missing"))
    }
    #[cfg(not(windows))]
    {
        let _ = legacy_search;
        unix_install::find(provider).ok_or_else(|| format!("{provider:?} executable missing"))
    }
}

#[cfg(any(windows, test))]
fn valid_proxy(output: &str) -> Result<&str, String> {
    let v = output.trim();
    if let Some(port) = v
        .strip_prefix("http://127.0.0.1:")
        .and_then(|s| s.parse::<u16>().ok())
    {
        if (2..=65534).contains(&port) && v == format!("http://127.0.0.1:{port}") {
            return Ok(v);
        }
    }
    Err("Guard did not authorize a local proxy".into())
}

fn overrides_claude(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    match name.as_str() {
        "CLAUDE_CODE_GIT_BASH_PATH" => false, // Windows Git Bash location.
        "CLAUDE_CONFIG_DIR" => false,         // User-selected login directory.
        name => {
            name.starts_with("CLAUDECODE")
                || name.starts_with("CLAUDE_")
                || name.starts_with("ANTHROPIC_")
        }
    }
}
/// The model list, the offline check and the real reply must all see the same Claude.
fn remove_claude_overrides(cmd: &mut Command) {
    for (name, _) in env::vars_os() {
        if overrides_claude(&name.to_string_lossy()) {
            cmd.env_remove(name);
        }
    }
}

/// `agy` can start its own updater in the background. The download would keep Coevon waiting, and afterwards the program
/// would no longer be the build whose permissions were checked. This affects only the copies that Coevon starts.
/// See https://www.antigravity.google/docs/cli/troubleshooting
fn agy_command(exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    cmd.env("AGY_CLI_DISABLE_AUTO_UPDATE", "true");
    cmd
}

fn guarded_command(provider: Provider, cancel: &AtomicBool) -> Result<Command, String> {
    let exe = executable(provider)?;
    let mut cmd = match provider {
        Provider::Gemini => agy_command(&exe),
        _ => Command::new(&exe),
    };
    #[cfg(windows)]
    if provider == Provider::Codex && env::var_os("SystemDrive").is_none_or(|s| s.is_empty()) {
        let system = known(known_folders::KnownFolder::System)?;
        let drive = system.components().next().ok_or("System drive missing")?;
        cmd.env("SystemDrive", drive.as_os_str());
    }
    if provider == Provider::Claude {
        #[cfg(windows)]
        {
            use known_folders::KnownFolder::*;
            let script = known(System)?
                .ancestors()
                .last()
                .ok_or("System root missing")?
                .join("ProgramData")
                .join("ClaudeProxyGuard/scripts/configure-claude-code-guard.ps1");
            if !script.is_file() {
                return Err("Claude Proxy Guard verifier unavailable".into());
            }
            let mut guard =
                Command::new(known(System)?.join("WindowsPowerShell/v1.0/powershell.exe"));
            remove_claude_overrides(&mut guard);
            guard.current_dir(script.parent().ok_or("Invalid Guard script location")?);
            guard
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                ])
                .arg(&script)
                .arg("-Program")
                .arg(&exe);
            let mut reply = String::new();
            let status = process::stream(guard, vec![], cancel, Duration::from_secs(40), |line| {
                if reply.len() + line.len() > 256 {
                    return Err("Unexpected Guard output".into());
                }
                reply.push_str(line);
                Ok(())
            })?;
            if !status.success() {
                return Err("Claude Proxy Guard preflight failed".into());
            }
            let proxy = valid_proxy(&reply)?;
            for key in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
                cmd.env(key, proxy);
            }
            cmd.env("NO_PROXY", "localhost,127.0.0.1");
            remove_claude_overrides(&mut cmd);
        }
        #[cfg(not(windows))]
        {
            // Claude Proxy Guard exists only for Windows. Here Claude uses the network settings of this computer.
            let _ = cancel;
            remove_claude_overrides(&mut cmd);
        }
    }
    Ok(cmd)
}

pub struct Probe {
    pub version: String,
    /// Configured sandbox flags or --version alone do not demonstrate containment.
    pub containment_verified: bool,
}

/// Reads the installed client's version. Does not authenticate or start a model turn.
pub fn probe(provider: Provider, cancel: &AtomicBool) -> Result<Probe, String> {
    let mut cmd = guarded_command(provider, cancel)?;
    cmd.arg("--version");
    let mut version = String::new();
    let status = process::query(cmd, vec![], cancel, Duration::from_secs(10), |line| {
        if version.len() + line.len() > 512 {
            return Err("Unexpected version output".into());
        }
        version.push_str(line);
        Ok(())
    })?;
    if !status.success() || version.trim().is_empty() {
        return Err("Version probe failed".into());
    }
    Ok(Probe {
        version: version.trim().into(),
        containment_verified: false,
    })
}

fn arguments(cmd: &mut Command, t: &Turn<'_>) -> Result<(), String> {
    let read = t.access == Access::ReadOnly;
    preflight::model_route(t.provider, t.model)?;
    let repo = dunce::canonicalize(t.repo).map_err(|_| "Task worktree is missing")?;
    let map = dunce::canonicalize(t.map).map_err(|_| "Task map is missing")?;
    cmd.current_dir(&repo)
        .env("ARCHMAP_TASK_REPO", &repo)
        .env("ARCHMAP_TASK_MAP", &map);
    match t.provider {
        Provider::Claude=>{
            cmd.args(["--print","--output-format","stream-json","--verbose","--no-session-persistence","--restricted","--settings",r#"{"disableAllHooks":true}"#,"--strict-mcp-config","--disable-slash-commands","--permission-mode",if read{"plan"}else{"acceptEdits"},"--permission-prompts","none","--tools",if read{"Read,Glob,Grep"}else{"Read,Glob,Grep,Edit,Write"}]);
            if t.model!="default"{cmd.args(["--model",t.model]);}
            if let Some(e)=t.effort{cmd.args(["--effort",e]);}
        }
        Provider::Codex=>{
            cmd.args(["-a","never"]).args(CODEX_SANDBOX).args(["exec","--json","--ephemeral","--ignore-user-config","--model",t.model]);
            cmd.args(CODEX_WRITE_SCOPE);
            if let Some(e)=t.effort{cmd.arg("-c").arg(format!("model_reasoning_effort={}",json!(e)));}
            cmd.args(["--sandbox",t.access.sandbox_mode(),"--skip-git-repo-check","--cd"]).arg(&repo);
        }
        Provider::Gemini=>return Err("Gemini task dispatch unavailable until its confinement is verified; plan mode alone does not certify read-only access".into()),
    }
    if let Some(m) = &t.mcp {
        if !m.executable.is_absolute() || !m.executable.is_file() || !m.activity_root.is_absolute()
        {
            return Err("Invalid native MCP executable or journal root".into());
        }
        let agent = if t.provider == Provider::Claude {
            "Claude Code"
        } else {
            "Codex"
        };
        let mut args = crate::activity::stdio_args(&map, &repo, agent, m.activity_root, read)?;
        if !read && t.provider == Provider::Codex && m.host_events {
            args.push("--host-events".into())
        }
        if t.provider == Provider::Claude {
            cmd.arg("--mcp-config")
                .arg(
                    json!({"mcpServers":{"coevon":{"command":m.executable,"args":args}}})
                        .to_string(),
                )
                .arg("--allowedTools");
            for tool in READ
                .iter()
                .chain(if read { [].iter() } else { WRITE.iter() })
            {
                // Claude names a server's tools after the key in --mcp-config above.
                cmd.arg(format!("mcp__coevon__{tool}"));
            }
        } else {
            cmd.arg("-c")
                .arg(format!(
                    "mcp_servers.coevon.command={}",
                    json!(m.executable)
                ))
                .arg("-c")
                .arg(format!("mcp_servers.coevon.args={}", json!(args)));
        }
    }
    if !map.starts_with(&repo) {
        let sidecar = repo.parent().map(|root| root.join("map"));
        if !read
            && (t.provider != Provider::Codex
                || map.parent() != sidecar.as_deref()
                || repo.file_name().and_then(|s| s.to_str()) != Some("work"))
        {
            return Err(say("agents-mod-external-task-map-must", &[]));
        }
        // Codex receives authorized external map edits as data. It has no additional writable directory.
        if t.provider == Provider::Claude {
            cmd.arg("--add-dir")
                .arg(map.parent().ok_or("Map directory missing")?);
        }
    }
    if t.provider == Provider::Codex {
        cmd.arg("-");
    }
    Ok(())
}

pub fn run_turn(
    t: &Turn<'_>,
    prompt: &str,
    cancel: &AtomicBool,
    mut sink: impl FnMut(AgentEvent),
) -> Result<String, String> {
    let capability = preflight(t.provider, t.model, t.access, &env::temp_dir(), cancel);
    if !capability.available {
        return Err(capability.detail);
    }
    let mut cmd = guarded_command(t.provider, cancel)?;
    arguments(&mut cmd, t)?;
    let mut reply = protocol::Reply::default();
    // The prompt stays as written; the agent is asked to reply in the person's language.
    let prompt = crate::i18n::with_reply_language(prompt);
    let status = process::agent_stream(
        cmd,
        prompt.as_bytes().to_vec(),
        cancel,
        t.timeout,
        false,
        &mut sink,
        |line, sink| reply.line(t.provider, line, sink),
    )?;
    if !status.success() {
        return Err(format!("{:?} exited with {status}", t.provider));
    }
    reply.finish()
}

#[cfg(test)]
mod tests;
