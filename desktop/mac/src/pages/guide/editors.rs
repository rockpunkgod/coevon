//! Making the project ready for the coding tools on this computer: their rules, which files they may change, and the
//! map's own tools.

use crate::app::app;
use crate::engine;
use crate::json::Take;
use crate::model::map::MapData;
use crate::tr::joined;
use crate::ui::kit::{self, LabelExt, Question};
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{args, col, records, tr};
use std::collections::BTreeSet;
use std::rc::Rc;

records! {
    Editor { key: String, name: String, detected: bool, config: Option<String>, hook: bool, rules: String }
    EditorScope { files: Vec<String>, clients: Vec<String>, stale: bool }
    Editors { clients: Vec<Editor>, scope: Option<EditorScope>, installed: bool }
    Setup { changed: bool, backup: Option<String> }
}

pub async fn open() -> bool {
    let a = app();
    let Some(d) = a.data() else { return false };
    match offer(&d).await {
        Ok(done) => done,
        Err(why) => {
            a.message(&why, true);
            false
        }
    }
}
fn here(d: &Rc<MapData>) -> bool {
    app().data().is_some_and(|x| Rc::ptr_eq(&x, d))
}
async fn offer(d: &Rc<MapData>) -> Result<bool, String> {
    let a = app();
    let page = &a.pages().guide;
    let read = Editors::take(engine::query(&d.path, &args!["--repo", d.repo(), "connect"]).await?);
    if !here(d) {
        return Ok(false);
    }
    let available: Rc<Vec<Editor>> = Rc::new(
        read.clients
            .iter()
            .filter(|e| e.detected)
            .cloned()
            .collect(),
    );
    let capable: Vec<Editor> = available.iter().filter(|e| e.hook).cloned().collect();
    let saved = read.scope;
    let guide = a.guide();
    let chosen: BTreeSet<usize> = page.chosen.borrow().clone();
    // What may be protected: the files of the chosen parts, when nothing else owns them too.
    let files: Option<Vec<String>> = guide
        .as_ref()
        .map(|g| g.scope(&chosen))
        .filter(|s| s.blocked.is_empty() && !s.files.is_empty())
        .map(|s| s.files);
    let files = files.filter(|_| !capable.is_empty());

    let tools = joined(available.iter().map(|e| e.name.clone()));
    let summary = col![6; kit::strong(&if tools.is_empty() { tr!("guide-agent-fallback") } else { tools }), kit::hint(&tr!("guide-agent-intro"))];
    if let Some(s) = &saved {
        let names = joined(s.clients.iter().map(|k| {
            read.clients
                .iter()
                .find(|e| e.key == *k)
                .map_or(k.clone(), |e| e.name.clone())
        }));
        summary.append(&if s.stale {
            kit::tone("warn", &tr!("guide-agent-stale"))
        } else {
            kit::tone(
                "",
                &tr!(
                    "guide-agent-saved-scope",
                    tools = names,
                    count = s.files.len()
                ),
            )
        });
    }
    let protect = CheckButton::with_label(&tr!("guide-agent-protect"));
    protect.set_sensitive(files.is_some());
    if !capable.is_empty() {
        summary.append(&protect);
        if let (Some(g), Some(files)) = (&guide, &files) {
            let more = if chosen.len() > 3 { "…" } else { "" };
            summary.append(&kit::tone(
                "accent",
                &tr!(
                    "guide-picked",
                    names = joined(chosen.iter().take(3).map(|&i| g.name(i))) + more
                ),
            ));
            let tools = joined(capable.iter().map(|e| e.name.clone()));
            summary.append(&kit::hint(&tr!(
                "guide-agent-limit",
                tools = tools,
                count = files.len()
            )));
        } else {
            summary.append(&kit::hint(&tr!("guide-agent-select")));
        }
    }

    let mcp = CheckButton::with_label(&tr!("guide-agent-mcp"));
    let options: Vec<(String, String)> = available
        .iter()
        .map(|e| (e.key.clone(), e.name.clone()))
        .collect();
    let pick = kit::choice(
        &options,
        available.first().map_or("", |e| e.key.as_str()),
        |_| {},
    );
    let note = kit::hint("");
    let describe = {
        let (mcp, pick, note, available) =
            (mcp.clone(), pick.clone(), note.clone(), available.clone());
        move || {
            pick.set_sensitive(mcp.is_active());
            let to = pick
                .selected()
                .and_then(|i| available.get(i))
                .filter(|_| mcp.is_active());
            note.set_text(&to.map_or(String::new(), |e| {
                tr!(if e.key == "windsurf" {
                    "guide-global"
                } else {
                    "guide-agent-project-mcp"
                })
            }));
            note.set_visible(to.is_some());
        }
    };
    describe();
    let other = describe.clone();
    pick.connect_selected_notify(move |_| other());
    mcp.connect_toggled(move |_| describe());

    let extra = {
        let mut rules: Vec<String> = Vec::new();
        for e in available.iter() {
            if !rules.contains(&e.rules) {
                rules.push(e.rules.clone());
            }
        }
        if rules.is_empty() {
            rules.push("AGENTS.md".into());
        }
        let written = format!("{}\n.coevon/local/cli.json", rules.join(" · "));
        let settings: Vec<&str> = capable
            .iter()
            .map(|e| {
                if e.key == "codex" {
                    ".codex/hooks.json"
                } else {
                    ".claude/settings.local.json"
                }
            })
            .collect();
        let (settings, repo, files) = (settings.join("\n"), d.repo().to_owned(), files.clone());
        let current = saved
            .as_ref()
            .map(|s| s.files.join("\n"))
            .filter(|s| !s.is_empty());
        let mcp = (!available.is_empty())
            .then(|| col![8; &mcp, kit::field(&tr!("guide-editor-pick"), &pick), &note]);
        kit::disclosure(&tr!("guide-details"), move || {
            let shown = |words: &str| kit::code(words, true).selectable();
            let b = col![8; shown(&repo), shown(&written), shown("coevon entry\ncoevon blast <ID>\ncoevon slice <file>:15-35")];
            if let Some(current) = &current {
                b.append(&col![4; kit::strong(&tr!("guide-agent-current")), shown(current)]);
            }
            if let Some(files) = &files {
                b.append(
                    &col![4; kit::strong(&tr!("guide-agent-protect")), shown(&files.join("\n"))],
                );
                b.append(&col![4; kit::hint(&tr!("guide-agent-local-paths")), shown(&settings)]);
            }
            if let Some(mcp) = &mcp {
                b.append(mcp);
            }
            b.upcast()
        })
    };
    let mut ask = Question::new(&tr!("guide-connect"), "", &col![14; summary, extra]);
    let less = if saved.is_some() {
        Some("guide-agent-off")
    } else {
        read.installed.then_some("guide-agent-remove")
    };
    if let Some(less) = less {
        ask = ask.answer("less", &tr!(less), false);
    }
    let answer = ask
        .answer("yes", &tr!("guide-agent-apply"), true)
        .ask()
        .await;
    if !matches!(answer.as_str(), "yes" | "less") || !here(d) {
        return Ok(false);
    }

    let mut args = args![
        "--repo",
        d.repo(),
        "init",
        "--agents",
        "--expected",
        d.doc.revision.as_str()
    ];
    if answer == "less" {
        let remove = saved.is_none();
        let label = tr!(if remove {
            "guide-agent-remove"
        } else {
            "guide-agent-off"
        });
        let why = tr!(if remove {
            "guide-agent-remove-note"
        } else {
            "guide-agent-off-note"
        });
        if !a.confirm(&label, &why, &label).await || !here(d) {
            return Ok(false);
        }
        args.push((if remove { "--remove" } else { "--unprotect" }).into());
        engine::query(&d.path, &args).await?;
        a.message(&tr!("guide-agent-removed"), false);
        return Ok(true);
    }
    args.extend(available.iter().map(|e| format!("--client={}", e.key)));
    if protect.is_active() {
        let same = matches!((&guide, a.guide()), (Some(x), Some(y)) if Rc::ptr_eq(x, &y))
            && *page.chosen.borrow() == chosen;
        let Some(g) = guide.filter(|_| same && files.is_some()) else {
            return Err(tr!("guide-agent-stale"));
        };
        args.extend(
            chosen
                .iter()
                .map(|&i| format!("--allow={}", g.doc.groups[i].id)),
        );
    }
    let server = pick
        .selected()
        .and_then(|i| available.get(i))
        .filter(|_| mcp.is_active());
    // Windsurf keeps one list for every project, so writing to it is asked about by itself.
    let global = server.filter(|e| e.key == "windsurf");
    if let Some(e) = global {
        let where_to = format!(
            "{}\n{}",
            tr!("guide-global"),
            e.config.as_deref().unwrap_or_default()
        );
        if !a
            .confirm(
                &tr!("guide-editor-save"),
                &where_to,
                &tr!("guide-editor-save"),
            )
            .await
            || !here(d)
        {
            return Ok(false);
        }
    } else if let Some(e) = server {
        args.push(format!("--mcp={}", e.key));
    }
    let setup = Setup::take(engine::query(&d.path, &args).await?);
    let mut said = tr!(if setup.changed {
        "guide-agent-ready"
    } else {
        "guide-editor-same"
    });
    if let Some(e) = global.filter(|_| here(d)) {
        let access = Setup::take(
            engine::query(
                &d.path,
                &args![
                    "--repo",
                    d.repo(),
                    "connect",
                    "--client",
                    e.key.as_str(),
                    "--apply"
                ],
            )
            .await?,
        );
        if access.changed {
            said = tr!("guide-editor-saved");
        }
        if let Some(file) = access.backup {
            said += &format!("\n{}", tr!("guide-backup", file = file));
        }
    }
    a.message(&said, false);
    Ok(true)
}
