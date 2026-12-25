//! The edits the guard refused the connected coding tools: what they reached for, whether the map or the code joins it to
//! what they may change, and letting such a file in.

use crate::app::app;
use crate::engine;
use crate::json::Take;
use crate::model::map::MapData;
use crate::tr::joined;
use crate::ui::kit::{self, LabelExt};
use crate::{args, col, records, tr, wrap};
use adw::prelude::*;
use std::rc::Rc;

records! {
    Blocked { count: usize, connected: Vec<BlockedFile>, other: Vec<BlockedFile> }
    BlockedFile { file: String, count: usize, ops: Vec<String>, via: Option<String>, can_allow: bool }
    Answer { blocked: Option<Blocked> }
}

/// Asks the engine, which leaves out what has been allowed since.
pub async fn read(d: &MapData, more: &[&str]) -> Result<Option<Blocked>, String> {
    let mut args = args!["--repo", d.repo(), "blocked"];
    args.extend(more.iter().map(|a| (*a).to_owned()));
    Ok(Answer::take(engine::query(&d.path, &args).await?).blocked)
}

/// All of them, with a button on each file that can be let in.
pub fn card(d: &Rc<MapData>, b: &Blocked) -> gtk::Widget {
    let count = tr!(
        "blocked-files",
        count = b.count,
        connected = b.connected.len()
    );
    let at = d.clone();
    let clear = kit::ghost_slow("edit-clear-symbolic", &tr!("blocked-clear"), move || {
        let at = at.clone();
        async move { change(&at, &["--clear"], None).await }
    });
    kit::tip(&clear, &tr!("blocked-clear-tip"));
    let all = col![10; kit::split(&col![2; kit::strong(&tr!("blocked-title")), kit::hint(&count)], &clear)];
    for (tone, title, files) in [
        ("warn", "viewer-blocked-connected", &b.connected),
        ("", "viewer-blocked-other", &b.other),
    ] {
        if files.is_empty() {
            continue;
        }
        all.append(&kit::tone(tone, &tr!(title)));
        for f in files {
            all.append(&row(d, f));
        }
    }
    all.append(&kit::hint(&tr!("viewer-blocked-note")));
    kit::card(&all).upcast()
}

fn op_name(op: &str) -> String {
    tr!(match op {
        "create" => "viewer-blocked-create",
        "delete" => "viewer-blocked-delete",
        "move" => "viewer-blocked-move",
        _ => "viewer-blocked-edit",
    })
}

fn row(d: &Rc<MapData>, f: &BlockedFile) -> gtk::Widget {
    let mut said = vec![
        joined(f.ops.iter().map(|op| op_name(op))),
        tr!("viewer-blocked-times", count = f.count),
    ];
    if let Some(via) = &f.via {
        said.push(tr!("viewer-blocked-via", name = via.as_str()));
    }
    let words = col![2; kit::mono(&f.file).selectable(), kit::hint(&said.join(" · "))];
    if !f.can_allow {
        return words.upcast();
    }
    let file = f.file.clone();
    let see = kit::ghost(
        "document-open-symbolic",
        &tr!("changes-open-file"),
        move || app().open_code_at(&file, 1),
    );
    let (at, file) = (d.clone(), f.file.clone());
    let allow = kit::secondary_slow("list-add-symbolic", &tr!("blocked-allow"), move || {
        let (at, file) = (at.clone(), file.clone());
        async move { change(&at, &["--allow", &file], Some(&file)).await }
    });
    kit::tip(&allow, &tr!("blocked-allow-tip"));
    kit::split(&words, &wrap![&see, &allow]).upcast()
}

/// Changes the limit or the records, and shows what is left.
async fn change(d: &Rc<MapData>, what: &[&str], allowed: Option<&str>) -> bool {
    let a = app();
    match read(d, what).await {
        Ok(left) => {
            if let Some(file) = allowed {
                a.message(&tr!("blocked-allowed", file = file), false);
            }
            a.pages().changes.set_blocked(d, left);
            true
        }
        Err(why) => {
            a.message(&why, true);
            false
        }
    }
}
