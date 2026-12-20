//! Cursor reads its user-level MCP servers from `~/.cursor/mcp.json` (`{"mcpServers": {...}}`). The file is read as
//! strict JSON: one with comments or anything else Coevon would have to guess about is left as it is. Only
//! `mcpServers.coevon` changes; every other key keeps its place.
use super::{file, on_path, Entry, Env, Now, Step};
use archmap_infra::i18n::say;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Why a file is left as it is.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Problem {
    /// Not JSON (JSON with comments, for one).
    NotJson,
    /// JSON, but not an object, or its `mcpServers` is not one.
    NotObject,
}

pub(crate) fn folder(env: &Env) -> Option<PathBuf> {
    env.home.as_ref().map(|home| home.join(".cursor"))
}

pub(super) fn plan(env: &Env, entry: Option<&Entry>) -> (Now, Step) {
    let names: &[&str] = if cfg!(windows) {
        &["cursor.cmd", "cursor.exe"]
    } else {
        &["cursor"]
    };
    let installed = !on_path(env.path.as_deref(), names).is_empty();
    plan_in(folder(env), installed, entry)
}

/// The plan for Cursor's settings folder; `installed` when `cursor` is on PATH, in which case its folder is made when
/// missing (Cursor makes it on its first start, and reads the file from then on).
pub(crate) fn plan_in(
    folder: Option<PathBuf>,
    installed: bool,
    entry: Option<&Entry>,
) -> (Now, Step) {
    let Some(folder) = folder.filter(|f| f.is_dir() || installed) else {
        return (Now::Absent, Step::Missing);
    };
    let path = folder.join("mcp.json");
    let old = match file::read(&path) {
        Ok(old) => old,
        Err(why) => return (Now::Unknown, Step::Leave { why, failed: true }),
    };
    if old.is_none() && entry.is_none() {
        return (Now::Absent, Step::Same);
    }
    let text = old.as_deref().unwrap_or("");
    let now = current(text).unwrap_or(Now::Unknown);
    let changed = match entry {
        Some(entry) => set(text, entry),
        None => remove(text),
    };
    let step = match changed {
        Err(problem) => Step::Leave {
            why: said(problem, &path),
            failed: true,
        },
        Ok(None) => Step::Same,
        Ok(Some(new)) => Step::Write { path, old, new },
    };
    (now, step)
}

fn said(problem: Problem, path: &Path) -> String {
    let id = match problem {
        Problem::NotJson => "mcp-config-not-json",
        Problem::NotObject => "mcp-config-not-object",
    };
    say(id, &[("path", &path.display())])
}

/// The file's top level; an empty file is an empty object.
fn parse(text: &str) -> Result<Map<String, Value>, Problem> {
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(top)) => Ok(top),
        Ok(_) => Err(Problem::NotObject),
        Err(_) => Err(Problem::NotJson),
    }
}

fn render(top: Map<String, Value>) -> String {
    let mut text = serde_json::to_string_pretty(&Value::Object(top)).expect("JSON in memory");
    text.push('\n');
    text
}

pub(crate) fn current(text: &str) -> Result<Now, Problem> {
    let top = parse(text)?;
    let Some(coevon) = top.get("mcpServers").and_then(|s| s.get("coevon")) else {
        return Ok(Now::Absent);
    };
    let command = coevon["command"].as_str().unwrap_or_default().to_owned();
    let args = coevon["args"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a.as_str().map(str::to_owned))
        .collect();
    Ok(Now::Present(command, args))
}

/// The file with Coevon's entry set; `None` when it already is. Keys of the entry other than `command` and `args`
/// (an `env` someone added) stay.
pub(crate) fn set(text: &str, entry: &Entry) -> Result<Option<String>, Problem> {
    let mut top = parse(text)?;
    let before = top.clone();
    let servers = top
        .entry("mcpServers")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or(Problem::NotObject)?;
    match servers.get_mut("coevon") {
        Some(Value::Object(coevon)) => {
            coevon.insert("command".into(), entry.command.clone().into());
            coevon.insert("args".into(), entry.args.clone().into());
        }
        _ => {
            servers.insert(
                "coevon".into(),
                json!({"command": entry.command, "args": entry.args}),
            );
        }
    }
    Ok((top != before).then(|| render(top)))
}

/// The file without Coevon's entry; `None` when it has none.
pub(crate) fn remove(text: &str) -> Result<Option<String>, Problem> {
    let mut top = parse(text)?;
    let Some(servers) = top.get_mut("mcpServers") else {
        return Ok(None);
    };
    let servers = servers.as_object_mut().ok_or(Problem::NotObject)?;
    if servers.shift_remove("coevon").is_none() {
        return Ok(None);
    }
    Ok(Some(render(top)))
}

/// Coevon's entry as it goes into `mcp.json`.
pub(crate) fn snippet(entry: &Entry) -> String {
    render(
        json!({"mcpServers": {"coevon": {"command": entry.command, "args": entry.args}}})
            .as_object()
            .cloned()
            .unwrap_or_default(),
    )
    .trim_end()
    .to_owned()
}
