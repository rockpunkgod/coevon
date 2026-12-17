//! Claude Code keeps user-level MCP servers in its own settings file (`~/.claude.json`, or the one in
//! `CLAUDE_CONFIG_DIR`), which is also its running state: Coevon only reads it, to see what is there, and changes it
//! through Claude Code's own `claude mcp` commands.
use super::{on_path, Entry, Env, Now, Step};
use archmap_infra::i18n::say;
use serde_json::{json, Value};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

/// How Claude Code's command can be used here.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Cli {
    /// A program Coevon starts with a list of arguments, no shell between.
    Runs(PathBuf),
    /// Only a script (npm's `claude.cmd` or `claude.ps1` on Windows): Windows would run it through a shell, which
    /// can't be trusted to pass JSON on as it is, so the person runs the commands.
    Script,
    Missing,
}

/// Claude Code's command on `PATH`: on Windows only a real `claude.exe` is run.
pub(crate) fn cli(path: Option<&OsStr>, windows: bool) -> Cli {
    if !windows {
        return on_path(path, &["claude"])
            .into_iter()
            .next()
            .map_or(Cli::Missing, Cli::Runs);
    }
    if let Some(program) = on_path(path, &["claude.exe"]).into_iter().next() {
        return Cli::Runs(program);
    }
    if on_path(path, &["claude.cmd", "claude.ps1", "claude.bat"]).is_empty() {
        Cli::Missing
    } else {
        Cli::Script
    }
}

fn settings(env: &Env) -> Option<PathBuf> {
    env.claude_config
        .clone()
        .or_else(|| env.home.clone())
        .map(|dir| dir.join(".claude.json"))
}

/// Claude Code's user-level `coevon` entry, and its `env` (kept when the entry is written again).
pub(crate) fn current(file: Option<&Path>) -> (Now, Option<Value>) {
    let Some(file) = file else {
        return (Now::Unknown, None);
    };
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Now::Absent, None),
        Err(_) => return (Now::Unknown, None),
    };
    let Ok(Value::Object(top)) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}'))
    else {
        return (Now::Unknown, None);
    };
    let Some(server) = top.get("mcpServers").and_then(|s| s.get("coevon")) else {
        return (Now::Absent, None);
    };
    let stdio = server.get("type").is_none_or(|t| t == "stdio");
    let command = server["command"]
        .as_str()
        .filter(|_| stdio)
        .unwrap_or_default();
    let args = server["args"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a.as_str().map(str::to_owned))
        .collect();
    let env = server
        .get("env")
        .filter(|e| e.as_object().is_some_and(|o| !o.is_empty()))
        .cloned();
    (Now::Present(command.to_owned(), args), env)
}

/// `claude mcp add-json coevon <json> --scope user`, the program's name first.
pub(crate) fn add(entry: &Entry, env: Option<&Value>) -> Vec<String> {
    let mut server = json!({"type": "stdio", "command": entry.command, "args": entry.args});
    if let Some(env) = env {
        server["env"] = env.clone();
    }
    let json = server.to_string();
    [
        "claude", "mcp", "add-json", "coevon", &json, "--scope", "user",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// `claude mcp add coevon --scope user [-e KEY=VALUE]... -- <command> <args>...`, the program's name first: the same
/// entry, for a person to type into PowerShell. `add-json`'s JSON does not get through there: Windows PowerShell, and
/// PowerShell 7 running npm's `claude.cmd`, hand its double quotes on unescaped, and Claude Code reads
/// `{type:stdio,...}`. This form has no double quotes; its `--` is quoted when shown (see `quote`).
pub(crate) fn add_typed(entry: &Entry, env: Option<&Value>) -> Vec<String> {
    let mut words: Vec<String> = ["claude", "mcp", "add", "coevon", "--scope", "user"]
        .map(str::to_owned)
        .to_vec();
    for (key, value) in env.and_then(Value::as_object).into_iter().flatten() {
        let value = value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned);
        words.extend(["-e".to_owned(), format!("{key}={value}")]);
    }
    words.push("--".into());
    words.push(entry.command.clone());
    words.extend(entry.args.iter().cloned());
    words
}

/// The command that sets the entry up, as a person types it: `add-json` in a POSIX shell, `add` in PowerShell (see
/// `add_typed`).
pub(crate) fn add_by_hand(entry: &Entry, env: Option<&Value>, powershell: bool) -> Vec<String> {
    if powershell {
        add_typed(entry, env)
    } else {
        add(entry, env)
    }
}

/// `claude mcp remove coevon --scope user`, the program's name first.
pub(crate) fn remove() -> Vec<String> {
    ["claude", "mcp", "remove", "coevon", "--scope", "user"]
        .map(str::to_owned)
        .to_vec()
}

/// `named` when the person asked for Claude Code by name: when it can't be found, they get the commands to run once
/// it is there, instead of a note that it was skipped.
pub(super) fn plan(env: &Env, entry: Option<&Entry>, named: bool) -> (Now, Step) {
    plan_with(
        cli(env.path.as_deref(), cfg!(windows)),
        settings(env),
        entry,
        named,
        cfg!(windows),
    )
}

/// `powershell` when commands for the person are shown for PowerShell (Windows), not a POSIX shell.
pub(crate) fn plan_with(
    cli: Cli,
    settings: Option<PathBuf>,
    entry: Option<&Entry>,
    named: bool,
    powershell: bool,
) -> (Now, Step) {
    let (now, env) = current(settings.as_deref());
    let installed = cli != Cli::Missing || settings.as_deref().is_some_and(Path::is_file);
    if !installed && !(named && entry.is_some()) {
        return (now, Step::Missing);
    }
    let by_hand = !matches!(cli, Cli::Runs(_));
    let commands = match entry {
        Some(entry) => {
            if matches!(&now, Now::Present(command, args) if *command == entry.command && *args == entry.args)
            {
                return (now, Step::Same);
            }
            // Adding refuses a name that is taken, so an entry that may be there goes first.
            let mut commands = Vec::new();
            if now != Now::Absent {
                commands.push(remove());
            }
            commands.push(if by_hand {
                add_by_hand(entry, env.as_ref(), powershell)
            } else {
                add(entry, env.as_ref())
            });
            commands
        }
        None if now == Now::Absent => return (now, Step::Same),
        None => vec![remove()],
    };
    let step = match cli {
        Cli::Runs(program) => Step::Run {
            program,
            commands,
            unsure: entry.is_none() && now == Now::Unknown,
        },
        Cli::Script | Cli::Missing => Step::Manual { commands },
    };
    (now, step)
}

/// Runs the commands (each with its program's name first, which `program` replaces). A removal before another command
/// may fail (there was nothing to remove); the last command must work, unless it removes an entry that might not have
/// been there (`unsure`): then `false`, nothing was changed.
pub(crate) fn run(program: &Path, commands: &[Vec<String>], unsure: bool) -> Result<bool, String> {
    for (i, command) in commands.iter().enumerate() {
        let out = Command::new(program)
            .args(&command[1..])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| {
                say(
                    "mcp-config-claude-failed",
                    &[("problem", &super::file::plain_io(&e))],
                )
            })?;
        if out.status.success() || i + 1 < commands.len() {
            continue;
        }
        if unsure {
            return Ok(false);
        }
        return Err(say("mcp-config-claude-failed", &[("problem", &said(&out))]));
    }
    Ok(true)
}

/// What Claude Code said about a failure: its last line of errors, or of output.
fn said(out: &Output) -> String {
    [&out.stderr, &out.stdout]
        .into_iter()
        .filter_map(|bytes| {
            String::from_utf8_lossy(bytes)
                .lines()
                .map(str::trim)
                .rfind(|l| !l.is_empty())
                .map(str::to_owned)
        })
        .next()
        .unwrap_or_default()
}
