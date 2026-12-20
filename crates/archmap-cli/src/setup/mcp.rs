use super::{
    plan::{self, Plan},
    Client,
};
use archmap_infra::i18n::say;
use serde_json::{json, Value};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

/// Probe only our own binary. Never execute a command read from a project or
/// start an editor/model to test a connection.
pub(super) fn probe(args: &[&str], input: &[u8], status: i32) -> Result<Vec<u8>, String> {
    let err = || say("guide-agent-probe", &[]);
    let mut cmd = Command::new(std::env::current_exe().map_err(|_| err())?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| err())?;
    let sent = child.stdin.take().unwrap().write_all(input);
    let r = child.wait_with_output().map_err(|_| err())?;
    if sent.is_err() || r.status.code() != Some(status) {
        return Err(err());
    }
    Ok(r.stdout)
}

pub(crate) fn verify_mcp(entry: &Value) -> Result<(), String> {
    let err = || say("guide-agent-probe", &[]);
    let args = entry["args"]
        .as_array()
        .ok_or_else(err)?
        .iter()
        .map(|v| v.as_str().ok_or_else(err))
        .collect::<Result<Vec<_>, _>>()?;
    let out=probe(&args,br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"coevon_query","arguments":{"op":"entry"}}}
"#,0)?;
    let rows = std::str::from_utf8(&out)
        .map_err(|_| err())?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| err())?;
    if rows.len() != 3
        || rows[0]["result"]["serverInfo"]["name"] != "coevon"
        || rows[1]["result"] != crate::quick::tools()
        || !rows[2]["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|s| s.starts_with("# "))
    {
        return Err(err());
    }
    Ok(())
}

fn toml_config(old: Option<&str>, entry: &Value) -> Result<Option<String>, String> {
    let raw = old.unwrap_or_default();
    let body = format!(
        "[mcp_servers.coevon]\ncommand = {}\nargs = {}\n",
        entry["command"], entry["args"]
    );
    let expected: toml::Value = toml::from_str(&body).map_err(|_| plan::conflict())?;
    let read = |text: &str| -> Result<Option<toml::Value>, String> {
        let doc: toml::Value =
            toml::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| plan::conflict())?;
        Ok(doc
            .get("mcp_servers")
            .and_then(|s| s.get("coevon"))
            .cloned())
    };
    let wanted = &expected["mcp_servers"]["coevon"];
    if let Some(prior) = read(raw)? {
        if &prior != wanted {
            return Err(plan::conflict());
        }
        return Ok(old.map(str::to_owned));
    }
    let new = if raw.is_empty() {
        body
    } else {
        format!("{raw}\n{body}")
    };
    if read(&new)?.as_ref() != Some(wanted) {
        return Err(plan::conflict());
    }
    Ok(Some(new))
}

pub(super) const WINDSURF: &str =
    "Windsurf 使用个人配置，请单独运行 coevon connect --client windsurf --apply";

pub(super) fn project_file(client: Client) -> Result<&'static str, String> {
    match client {
        Client::Codex => Ok(".codex/config.toml"),
        Client::Claude => Ok(".mcp.json"),
        Client::Cursor => Ok(".cursor/mcp.json"),
        Client::Windsurf => Err(WINDSURF.into()),
    }
}

pub(super) fn add(
    plan: &mut Plan,
    repo: &Path,
    client: Client,
    entry: &Value,
) -> Result<(), String> {
    let path = repo.join(project_file(client)?);
    if client == Client::Codex {
        return plan.change(path, |old| toml_config(old, entry));
    }
    plan.change(path, |old| {
        let mut doc = match old {
            Some(raw) => serde_json::from_str::<Value>(raw.trim_start_matches('\u{feff}'))
                .map_err(|_| plan::conflict())?,
            None => json!({}),
        };
        let servers = doc
            .as_object_mut()
            .ok_or_else(plan::conflict)?
            .entry("mcpServers")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(plan::conflict)?;
        if let Some(prior) = servers.get("coevon") {
            if prior != entry {
                return Err(plan::conflict());
            }
            return Ok(old.map(str::to_owned));
        }
        servers.insert("coevon".into(), entry.clone());
        Ok(Some(format!("{doc:#}\n")))
    })
}

pub(crate) fn codex_mcp(repo: &Path, entry: &Value) -> Result<Value, String> {
    let mut plan = Plan::default();
    add(&mut plan, repo, Client::Codex, entry)?;
    plan.apply(|| Ok(()))?;
    Ok(json!({"changed":!plan.paths().is_empty(),"backup":null}))
}
