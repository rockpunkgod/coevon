//! Coevon owns a marked section, never the rest of a user's instructions.
use super::{
    plan::{self, Plan},
    Client, Selection, View,
};
use serde_json::{json, Value};
use std::path::Path;

pub(super) fn rules(old: Option<&str>, remove: bool) -> Result<Option<String>, String> {
    let text = old.unwrap_or_default();
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let body = include_str!("rules.md")
        .trim_end()
        .replace("\r\n", "\n")
        .replace('\n', newline);
    let block = |mode: &str| {
        format!("<!-- coevon:begin {mode} -->{newline}{body}{newline}<!-- coevon:end -->{newline}")
    };
    if text.contains("<!-- coevon:") {
        if text.matches("<!-- coevon:").count() != 2 {
            return Err(plan::conflict());
        }
        for mode in ["new", "append"] {
            let section = if mode == "new" {
                block(mode)
            } else {
                format!("{newline}{}", block(mode))
            };
            if let Some((a, b)) = text.split_once(&section) {
                return Ok(if !remove {
                    Some(text.into())
                } else if mode == "new" && a.is_empty() && b.is_empty() {
                    None
                } else {
                    Some(format!("{a}{b}"))
                });
            }
        }
        return Err(plan::conflict());
    }
    if remove {
        return Ok(old.map(str::to_owned));
    }
    Ok(Some(if old.is_none() {
        block("new")
    } else {
        format!("{text}{newline}{}", block("append"))
    }))
}

// Keep workstation paths out of shared Markdown and out of the Git index.
pub(super) fn locator(
    plan: &mut Plan,
    repo: &Path,
    map: &Path,
    exe: &Path,
    remove: bool,
) -> Result<(), String> {
    let dir = repo.join(".coevon/local");
    let config = dir.join("cli.json");
    let ignore = dir.join(".gitignore");
    let contents = json!({"coevon":1,"command":exe,"args":["--repo",repo,"--map",map]});
    let guard = "# Coevon local binding\n*\n";
    let existing = plan::read(&config)?;
    if remove && existing.is_none() {
        return Ok(());
    }
    if let Some(raw) = &existing {
        let v: Value = serde_json::from_str(raw).map_err(|_| plan::conflict())?;
        if v["coevon"] != 1
            || v["args"] != contents["args"]
            || v.as_object().map(|o| o.len()) != Some(3)
            || !v["command"].is_string()
        {
            return Err(plan::conflict());
        }
    }
    let ignore_file = |old: Option<&str>| {
        if old.is_some() && old != Some(guard) {
            return Err(plan::conflict());
        }
        Ok((!remove).then(|| guard.to_owned()))
    };
    if !remove {
        plan.change(ignore.clone(), ignore_file)?;
    }
    plan.change(config, |_| Ok((!remove).then(|| format!("{contents:#}\n"))))?;
    if remove {
        plan.change(ignore, ignore_file)?;
    }
    Ok(())
}

pub(super) fn command(exe: &Path, view: &View) -> Result<String, String> {
    let quote = |p: &Path| {
        let s = p.to_str().ok_or("UTF-8 path")?;
        if s.chars().any(|c| {
            c.is_control() || matches!(c, '"' | '$' | '`' | '!' | '%' | '^' | '&' | '|' | '<' | '>')
        }) {
            return Err("路径含有不支持的命令字符，无法安装编辑保护");
        }
        #[cfg(windows)]
        let s = s.replace('\\', "/");
        Ok(format!("\"{s}\""))
    };
    Ok(format!(
        "{} --repo {} --map {} guard --activity-root {}",
        quote(exe)?,
        quote(&view.ws.repo)?,
        quote(view.path)?,
        quote(&archmap_infra::activity::root(view.activity_root)?)?
    ))
}

fn group(client: Client, cmd: &str) -> Value {
    let matcher = match client {
        Client::Claude => "^(Edit|Write|MultiEdit|NotebookEdit)$",
        Client::Codex => "^apply_patch$",
        _ => unreachable!(),
    };
    json!({"matcher":matcher,"hooks":[{"type":"command","command":cmd,"timeout":10}]})
}

pub(super) fn hooks(
    plan: &mut Plan,
    root: &Path,
    old: Option<&Selection>,
    mut new: Option<&mut Selection>,
) -> Result<(), String> {
    for (client, file) in [
        (Client::Claude, ".claude/settings.local.json"),
        (Client::Codex, ".codex/hooks.json"),
    ] {
        let group_for = |s: &Selection| {
            s.clients
                .contains(&client)
                .then(|| group(client, &s.command))
        };
        let previous = old.and_then(group_for);
        let next = new.as_deref().and_then(group_for);
        if previous.is_none() && next.is_none() {
            continue;
        }
        plan.change(root.join(file), |value| {
            let created = value.is_none() || old.is_some_and(|s| s.created.contains(&client));
            if let Some(s) = new
                .as_deref_mut()
                .filter(|s| s.clients.contains(&client) && created)
            {
                s.created.insert(client);
            }
            let mut config: Value = match value {
                Some(s) => serde_json::from_str(s.trim_start_matches('\u{feff}'))
                    .map_err(|_| plan::conflict())?,
                None => json!({}),
            };
            let doc = config.as_object_mut().ok_or_else(plan::conflict)?;
            let hooks = doc
                .entry("hooks")
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or_else(plan::conflict)?;
            let list = hooks
                .entry("PreToolUse")
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .ok_or_else(plan::conflict)?;
            let owned = previous
                .as_ref()
                .and_then(|prev| list.iter().position(|item| item == prev));
            if let Some(at) = owned {
                list.remove(at);
            }
            // Don't stack guards bound to different maps / versions, and don't
            // take ownership of commands someone edited or installed by hand.
            if list.iter().any(|item| {
                item["hooks"].as_array().is_some_and(|v| {
                    v.iter().any(|h| {
                        h["command"].as_str().is_some_and(|c| {
                            c.contains(" --repo ")
                                && c.contains(" --map ")
                                && (c.ends_with(" guard") || c.contains(" guard --activity-root "))
                        })
                    })
                })
            }) {
                return Err(plan::conflict());
            }
            // The user may have removed our hook, then repurposed the file.
            // Leave even an empty document and its formatting alone.
            if (owned.is_none() && next.is_none()) || (owned.is_some() && previous == next) {
                return Ok(value.map(str::to_owned));
            }
            if let Some(new) = next {
                list.push(new);
            }
            if list.is_empty() {
                hooks.remove("PreToolUse");
            }
            if hooks.is_empty() {
                doc.remove("hooks");
            }
            if doc.is_empty() && created {
                return Ok(None);
            }
            Ok(Some(format!("{config:#}\n")))
        })?;
    }
    Ok(())
}
