//! Codex reads MCP servers from `[mcp_servers.<name>]` in `$CODEX_HOME/config.toml` (`~/.codex` by default). The file is
//! the person's own and often commented, so it is edited with `toml_edit`, which keeps everything it is not asked to
//! change; only the keys of Coevon's own entry are set.
use super::{file, on_path, Entry, Env, Now, Step};
use archmap_infra::i18n::say;
use std::path::PathBuf;
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, TableLike, Value};

/// Variables Coevon reads that Codex does not pass to a server by itself (it starts servers with a small environment).
/// `env_vars` passes them on by name, with the values they have where Codex runs; checked in Codex 0.163's own
/// configuration (`RawMcpServerConfig`).
pub(crate) const FORWARD: [&str; 5] = [
    "COEVON_HOME",
    "COEVON_MAPS",
    "COEVON_CBM",
    "XDG_STATE_HOME",
    "XDG_CACHE_HOME",
];
/// A project without a map has one drawn on its first call, which can take a while: Codex's own limits are 10 seconds
/// to start and 60 for a call.
const STARTUP_SECONDS: i64 = 20;
const TOOL_SECONDS: i64 = 600;

pub(crate) fn folder(env: &Env) -> Option<PathBuf> {
    env.codex_home
        .clone()
        .or_else(|| env.home.as_ref().map(|home| home.join(".codex")))
}

pub(super) fn plan(env: &Env, entry: Option<&Entry>) -> (Now, Step) {
    let names: &[&str] = if cfg!(windows) {
        &["codex.exe", "codex.cmd", "codex.ps1"]
    } else {
        &["codex"]
    };
    let installed = !on_path(env.path.as_deref(), names).is_empty();
    plan_in(folder(env), installed, entry)
}

/// The plan for Codex's settings folder; `installed` when `codex` is on PATH. Without the folder nothing is created:
/// Codex makes it when it first runs.
pub(crate) fn plan_in(
    folder: Option<PathBuf>,
    installed: bool,
    entry: Option<&Entry>,
) -> (Now, Step) {
    let Some(folder) = folder.clone().filter(|f| f.is_dir()) else {
        let step = if !installed {
            Step::Missing
        } else if entry.is_none() {
            Step::Same
        } else {
            let shown = folder.map_or_else(|| "~/.codex".into(), |f| f.display().to_string());
            Step::Leave {
                why: say("mcp-config-codex-no-folder", &[("path", &shown)]),
                failed: false,
            }
        };
        return (Now::Absent, step);
    };
    let path = folder.join("config.toml");
    let old = match file::read(&path) {
        Ok(old) => old,
        Err(why) => return (Now::Unknown, Step::Leave { why, failed: true }),
    };
    let text = old.as_deref().unwrap_or("");
    let now = current(text).unwrap_or(Now::Unknown);
    let changed = match entry {
        Some(entry) => set(text, entry),
        None => remove(text),
    };
    let step = match changed {
        Err(()) => Step::Leave {
            why: say("mcp-config-not-toml", &[("path", &path.display())]),
            failed: true,
        },
        Ok(None) => Step::Same,
        Ok(Some(new)) => Step::Write { path, old, new },
    };
    (now, step)
}

fn parse(text: &str) -> Result<DocumentMut, ()> {
    text.parse::<DocumentMut>().map_err(|_| ())
}

fn servers(doc: &DocumentMut) -> Option<&dyn TableLike> {
    doc.as_table().get("mcp_servers")?.as_table_like()
}

pub(crate) fn current(text: &str) -> Result<Now, ()> {
    let doc = parse(text)?;
    let Some(coevon) = servers(&doc).and_then(|s| s.get("coevon")) else {
        return Ok(Now::Absent);
    };
    let command = coevon
        .get("command")
        .and_then(Item::as_str)
        .unwrap_or_default();
    let args = coevon
        .get("args")
        .and_then(Item::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    Ok(Now::Present(command.to_owned(), args))
}

/// Whether Coevon's entry already says what it would write.
fn same(coevon: &dyn TableLike, entry: &Entry) -> bool {
    let text = |key| coevon.get(key).and_then(Item::as_str);
    let list = |key| {
        coevon
            .get(key)
            .and_then(Item::as_array)
            .map(|a| a.iter().map(|v| v.as_str()).collect::<Option<Vec<_>>>())
    };
    let number = |key| coevon.get(key).and_then(Item::as_integer);
    let args: Vec<&str> = entry.args.iter().map(String::as_str).collect();
    text("command") == Some(entry.command.as_str())
        && list("args") == Some(Some(args))
        && list("env_vars") == Some(Some(FORWARD.to_vec()))
        && number("startup_timeout_sec") == Some(STARTUP_SECONDS)
        && number("tool_timeout_sec") == Some(TOOL_SECONDS)
}

/// Sets a key, keeping the comment and spacing around a value that was there.
fn put(table: &mut dyn TableLike, key: &str, new: Value) {
    match table.get_mut(key) {
        Some(Item::Value(old)) => {
            let decor = old.decor().clone();
            *old = new;
            *old.decor_mut() = decor;
        }
        _ => {
            table.insert(key, Item::Value(new));
        }
    }
}

/// The file with Coevon's entry set; `None` when it already is. `Err` when the file is not TOML, or its
/// `mcp_servers` or `coevon` is not a table.
pub(crate) fn set(text: &str, entry: &Entry) -> Result<Option<String>, ()> {
    let mut doc = parse(text)?;
    let first = doc.as_table().is_empty();
    let root = doc.as_table_mut();
    if !root.contains_key("mcp_servers") {
        // Only `[mcp_servers.coevon]` shows; an empty `[mcp_servers]` above it would say nothing.
        let mut servers = Table::new();
        servers.set_implicit(true);
        root.insert("mcp_servers", Item::Table(servers));
    }
    let inline = root.get("mcp_servers").is_some_and(Item::is_inline_table);
    let servers = root
        .get_mut("mcp_servers")
        .and_then(Item::as_table_like_mut)
        .ok_or(())?;
    match servers.get("coevon") {
        Some(coevon) => {
            if same(coevon.as_table_like().ok_or(())?, entry) {
                return Ok(None);
            }
        }
        None if inline => {
            servers.insert(
                "coevon",
                Item::Value(Value::InlineTable(InlineTable::new())),
            );
        }
        None => {
            let mut table = Table::new();
            if !first {
                table.decor_mut().set_prefix("\n");
            }
            servers.insert("coevon", Item::Table(table));
        }
    }
    let coevon = servers
        .get_mut("coevon")
        .and_then(Item::as_table_like_mut)
        .ok_or(())?;
    put(coevon, "command", Value::from(entry.command.as_str()));
    let args: Array = entry.args.iter().map(String::as_str).collect();
    put(coevon, "args", Value::Array(args));
    put(
        coevon,
        "env_vars",
        Value::Array(FORWARD.iter().copied().collect()),
    );
    put(coevon, "startup_timeout_sec", Value::from(STARTUP_SECONDS));
    put(coevon, "tool_timeout_sec", Value::from(TOOL_SECONDS));
    Ok(Some(doc.to_string()))
}

/// The file without Coevon's entry; `None` when it has none.
pub(crate) fn remove(text: &str) -> Result<Option<String>, ()> {
    let mut doc = parse(text)?;
    let Some(servers) = doc
        .as_table_mut()
        .get_mut("mcp_servers")
        .and_then(Item::as_table_like_mut)
    else {
        return Ok(None);
    };
    if servers.remove("coevon").is_none() {
        return Ok(None);
    }
    Ok(Some(doc.to_string()))
}

/// Coevon's entry as it goes into `config.toml`.
pub(crate) fn snippet(entry: &Entry) -> String {
    set("", entry)
        .ok()
        .flatten()
        .unwrap_or_default()
        .trim_end()
        .to_owned()
}
