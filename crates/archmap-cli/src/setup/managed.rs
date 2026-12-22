//! Coevon owns a marked section, never the rest of a user's instructions.
use super::{
    plan::{self, Plan},
    Client, View,
};
use archmap_infra::{git, i18n::say};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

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

/// A command line of this program for this map, for a tool or Git to run.
pub(super) fn command(exe: &Path, view: &View, run: &str) -> Result<String, String> {
    Ok(format!(
        "{} --repo {} --map {} {run} --activity-root {}",
        quote(exe)?,
        quote(&view.ws.repo)?,
        quote(view.path)?,
        quote(&archmap_infra::activity::root(view.activity_root)?)?
    ))
}

fn quote(p: &Path) -> Result<String, String> {
    let s = p.to_str().ok_or("UTF-8 path")?;
    if s.chars().any(|c| {
        c.is_control() || matches!(c, '"' | '$' | '`' | '!' | '%' | '^' | '&' | '|' | '<' | '>')
    }) {
        return Err("路径含有不支持的命令字符，无法安装编辑保护".into());
    }
    #[cfg(windows)]
    let s = s.replace('\\', "/");
    Ok(format!("\"{s}\""))
}

/// When an editor runs a command of ours.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum When {
    /// Before its own editing tools change a file.
    Edit,
    /// Once it has answered.
    Finish,
}

impl When {
    fn event(self) -> &'static str {
        match self {
            When::Edit => "PreToolUse",
            When::Finish => "Stop",
        }
    }

    /// The command that answers it.
    pub(super) fn run(self) -> &'static str {
        match self {
            When::Edit => "guard",
            When::Finish => "finish",
        }
    }
}

/// A command of ours in the settings of some editors.
pub(super) struct Hook<'a> {
    pub clients: &'a [Client],
    pub command: &'a str,
    pub wait: u64,
}

impl Hook<'_> {
    fn entry(&self, when: When, client: Client) -> Option<Value> {
        if !self.clients.contains(&client) {
            return None;
        }
        let hooks = json!([{"type":"command","command":self.command,"timeout":self.wait}]);
        let matcher = match (when, client) {
            // It has no matcher: there is one end to an answer.
            (When::Finish, _) => return Some(json!({"hooks":hooks})),
            (When::Edit, Client::Claude) => "^(Edit|Write|MultiEdit|NotebookEdit)$",
            (When::Edit, Client::Codex) => "^apply_patch$",
            _ => return None,
        };
        Some(json!({"matcher":matcher,"hooks":hooks}))
    }
}

/// Puts a hook in the editors' project settings, or takes it out. `created`: the editors whose settings file is only
/// there for Coevon, before and after.
pub(super) fn hooks(
    plan: &mut Plan,
    root: &Path,
    when: When,
    old: Option<Hook>,
    new: Option<Hook>,
    created: &mut BTreeSet<Client>,
) -> Result<(), String> {
    for (client, file) in [
        (Client::Claude, ".claude/settings.local.json"),
        (Client::Codex, ".codex/hooks.json"),
    ] {
        let previous = old.as_ref().and_then(|h| h.entry(when, client));
        let next = new.as_ref().and_then(|h| h.entry(when, client));
        if previous.is_none() && next.is_none() {
            continue;
        }
        plan.change(root.join(file), |value| {
            if value.is_none() {
                created.insert(client);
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
                .entry(when.event())
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .ok_or_else(plan::conflict)?;
            let owned = previous
                .as_ref()
                .and_then(|prev| list.iter().position(|item| item == prev));
            if let Some(at) = owned {
                list.remove(at);
            }
            // Don't stack commands bound to different maps / versions, and don't
            // take ownership of commands someone edited or installed by hand.
            let run = format!(" {}", when.run());
            if list.iter().any(|item| {
                item["hooks"].as_array().is_some_and(|v| {
                    v.iter().any(|h| {
                        h["command"].as_str().is_some_and(|c| {
                            c.contains(" --repo ")
                                && c.contains(" --map ")
                                && (c.ends_with(&run)
                                    || c.contains(&format!("{run} --activity-root ")))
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
                hooks.remove(when.event());
            }
            if hooks.is_empty() {
                doc.remove("hooks");
            }
            if doc.is_empty() && created.contains(&client) {
                return Ok(None);
            }
            Ok(Some(format!("{config:#}\n")))
        })?;
    }
    Ok(())
}

const OURS: &str = "# Managed by Coevon (coevon init --agents --commits)";

/// The project's own `pre-commit` hook. One that is already there is never touched: its owner is told what to add.
pub(super) fn commit_hook(
    plan: &mut Plan,
    exe: &Path,
    view: &View,
    install: bool,
) -> Result<(), String> {
    let repo = &view.ws.repo;
    let at = |args: &[&str]| -> Result<PathBuf, String> {
        let path = repo.join(git::text(repo, args)?);
        std::path::absolute(path).map_err(|e| e.to_string())
    };
    let Ok(shared) = at(&["rev-parse", "--git-common-dir"]) else {
        return if install {
            Err(say("report-no-git", &[]))
        } else {
            Ok(())
        };
    };
    let shared = dunce::canonicalize(shared).map_err(|e| e.to_string())?;
    let hook = at(&["rev-parse", "--git-path", "hooks/pre-commit"])?;
    // The folder may not be there yet; Git's own folder is, whatever name led to it.
    let hook = match (hook.parent().map(dunce::canonicalize), hook.file_name()) {
        (Some(Ok(dir)), Some(name)) => dir.join(name),
        _ => shared.join("hooks/pre-commit"),
    };
    let line = command(exe, view, "commit-check")?;
    let taken = || {
        say(
            "guide-agent-commit-taken",
            &[("path", &hook.display()), ("line", &line)],
        )
    };
    // Hooks kept elsewhere belong to a tool such as Husky, or to every project of this person.
    if !hook.starts_with(&shared) {
        return if install { Err(taken()) } else { Ok(()) };
    }
    let program = quote(exe)?;
    let script = format!(
        "#!/bin/sh\n{OURS}\n# If Coevon was removed, commits go through.\n[ -x {program} ] || exit 0\nexec {line}\n"
    );
    plan.script(hook.clone(), |old| match old {
        Some(text) if !text.contains(OURS) => {
            if install {
                Err(taken())
            } else {
                Ok(Some(text.to_owned()))
            }
        }
        _ => Ok(install.then(|| script.clone())),
    })
}
