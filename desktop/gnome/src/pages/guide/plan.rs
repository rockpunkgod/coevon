//! What is allowed so far and what it reaches, and what the person does with it: try a goal on a copy, take the last
//! change back, or ask what a part does.

use super::{GuidePage, Show, bound, review_open, still, undoable};
use crate::app::app;
use crate::model::guide::{Guide, Scope};
use crate::model::host_types::{ChatState, task_name};
use crate::model::map::MapData;
use crate::tr;
use crate::tr::joined;
use crate::ui::keyed::{Item, item};
use crate::ui::kit::{self, LabelExt};
use crate::{col, version};
use adw::prelude::*;
use gtk::Align;
use serde_json::json;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

pub fn summary(g: &Rc<Guide>, chosen: &BTreeSet<usize>, scope: Scope) -> Vec<Item> {
    let (g, chosen) = (g.clone(), chosen.clone());
    vec![item("plan", version!(Rc::as_ptr(&g), chosen), move || {
        view(&g, &chosen, &scope)
    })]
}
fn files(words: &str, all: &[String]) -> gtk::Expander {
    let all = all.join("\n");
    kit::disclosure(words, move || kit::code(&all, true).selectable().upcast())
}
fn view(g: &Guide, chosen: &BTreeSet<usize>, scope: &Scope) -> gtk::Widget {
    let b = col![12; kit::strong(&tr!("guide-plan"))];
    let names = |ids: &mut dyn Iterator<Item = usize>| joined(ids.map(|i| g.name(i)));
    let held = !scope.blocked.is_empty();
    if chosen.is_empty() {
        b.append(&kit::hint(&tr!("guide-locked")));
    } else {
        let words = if chosen.len() <= 3 {
            tr!(
                if held {
                    "guide-picked"
                } else {
                    "guide-allowed"
                },
                names = names(&mut chosen.iter().copied())
            )
        } else {
            tr!("guide-allowed-count", count = chosen.len())
        };
        b.append(&kit::tone(if held { "warn" } else { "success" }, &words));
        if !scope.shared.is_empty() {
            b.append(&kit::tone(
                "warn",
                &tr!(
                    "guide-stays-locked",
                    names = names(&mut scope.locked_by.iter().copied())
                ),
            ));
            b.append(&files(&tr!("guide-locked-files"), &scope.shared));
        }
        let affected = g.affected(chosen);
        let partial = chosen.iter().any(|&i| g.doc.groups[i].affected_limited);
        if !affected.is_empty() {
            b.append(&kit::hint(&tr!(
                "guide-check",
                names = names(&mut affected.iter().copied().take(3))
            )));
        } else if !partial {
            b.append(&kit::hint(&tr!("guide-no-links")));
        }
        if affected.len() > 3 {
            let all = kit::ghost(
                "view-reveal-symbolic",
                &tr!("guide-affected-all", count = affected.len()),
                || app().pages().guide.choose(Show::Impact),
            );
            all.set_halign(Align::Start);
            b.append(&all);
        }
        if partial {
            b.append(&kit::tone("warn", &tr!("guide-impact-limited")));
        }
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        for e in g
            .doc
            .links
            .iter()
            .filter(|e| e.from != e.to && !matches!(e.kind.as_str(), "mount" | "reexport"))
        {
            if (chosen.contains(&e.from) || chosen.contains(&e.to))
                && !pairs.contains(&(e.from, e.to))
                && pairs.len() < 2
            {
                pairs.push((e.from, e.to));
            }
        }
        for (from, to) in pairs {
            b.append(&kit::hint(&format!("{}  →  {}", g.name(from), g.name(to))));
        }
        b.append(&files(
            &tr!("guide-file-count", count = scope.files.len()),
            &scope.files,
        ));
        if held {
            b.append(&kit::tone("danger", &tr!("guide-shared-only")));
        }
        let clear = kit::ghost("", &tr!("guide-clear"), || {
            let a = app();
            a.pages().guide.chosen.borrow_mut().clear();
            a.pages().guide.choose(Show::All);
        });
        clear.set_halign(Align::Start);
        b.append(&clear);
    }
    let (errors, review) = g
        .doc
        .diagnostics
        .as_ref()
        .map_or((0, 0), |r| (r.errors, r.review));
    let c = &g.doc.coverage;
    if errors + review > 0 {
        b.append(&kit::tone(
            if errors > 0 { "danger" } else { "warn" },
            &tr!("guide-diag-issues", errors = errors, review = review),
        ));
    } else if c.skipped > 0 || c.unmatched > 0 {
        b.append(&kit::hint(&tr!(
            "guide-incomplete",
            skipped = c.skipped,
            unmatched = c.unmatched
        )));
    }
    if c.limited {
        b.append(&kit::hint(&tr!("guide-limited")));
    }
    b.upcast()
}

/// Trying a goal needs the part of the window that keeps tasks.
async fn enable_trial(d: &Rc<MapData>) -> bool {
    let a = app();
    if a.strict() {
        return true;
    }
    if !a
        .confirm(
            &tr!("guide-enable"),
            &tr!("guide-enable-note"),
            &tr!("guide-enable"),
        )
        .await
    {
        return false;
    }
    let same = a.data().is_some_and(|x| Rc::ptr_eq(&x, d)) && bound(d).is_some();
    same && a
        .ask("setExtension", json!({ "name": "strict", "on": true }))
        .await
}
pub async fn start_trial() -> bool {
    let a = app();
    let page: &GuidePage = &a.pages().guide;
    let (Some(d), Some(g)) = (a.data(), a.guide()) else {
        return false;
    };
    let chosen = page.chosen.borrow().clone();
    if bound(&d).is_none() || chosen.is_empty() {
        return false;
    }
    if review_open() {
        a.go_to("todo");
        a.message(&tr!("guide-review-pending"), false);
        return false;
    }
    let scope = g.scope(&chosen);
    let note = page.goal.text().trim().to_owned();
    if !scope.blocked.is_empty() || note.is_empty() {
        return false;
    }
    let groups: Vec<&str> = chosen
        .iter()
        .map(|&i| g.doc.groups[i].id.as_str())
        .collect();
    if !enable_trial(&d).await || !still(&d, &g) {
        return false;
    }
    let Some(p) = bound(&d) else { return false };
    let asked = json!({ "map": p.map, "repo": p.repo, "revision": p.revision, "groups": groups, "files": scope.files, "note": note });
    if !a.ask("prepareTrial", asked).await {
        return false;
    }
    if a.data().is_some_and(|x| x.path == d.path) {
        a.go_to("todo");
    }
    true
}

pub async fn undo() -> bool {
    let a = app();
    let Some(d) = a.data().filter(|d| bound(d).is_some()) else {
        return false;
    };
    let all = undoable();
    if all.is_empty() || !enable_trial(&d).await {
        return false;
    }
    let target = if all.len() > 1 {
        let options: Vec<(String, String)> = all
            .iter()
            .map(|t| (t.id.clone(), format!("{} · {}", task_name(&t.id), t.id)))
            .collect();
        let pick = Rc::new(RefCell::new(all[0].id.clone()));
        let own = pick.clone();
        let choice = kit::choice(&options, &all[0].id, move |v| *own.borrow_mut() = v);
        let fields = col![10; choice, kit::hint(&tr!("guide-undo-tip"))];
        if !a
            .form(
                &tr!("guide-undo-pick"),
                "",
                Some(fields.upcast_ref()),
                &tr!("guide-undo-preview"),
                false,
            )
            .await
        {
            return false;
        }
        let id = pick.borrow().clone();
        all.into_iter().find(|t| t.id == id)
    } else {
        all.into_iter().next()
    };
    let Some(t) = target else { return false };
    let here = || a.data().is_some_and(|x| Rc::ptr_eq(&x, &d));
    if !here()
        || bound(&d).is_none()
        || !undoable()
            .iter()
            .any(|c| c.id == t.id && c.attempt == t.attempt)
    {
        return false;
    }
    if !a.ask("openTask", json!({ "id": t.id })).await || !here() {
        return false;
    }
    a.go_to("tasks");
    a.ask("runTask", json!({ "seen": { "task": t.id, "attempt": t.attempt }, "run": { "action": "prepareRevert" } })).await
}

/// Writes a question about these parts, or about one the person picks. It is sent only when they press send.
pub async fn explain(requested: Vec<usize>) -> bool {
    let a = app();
    let page: &GuidePage = &a.pages().guide;
    let (Some(d), Some(g)) = (a.data(), a.guide()) else {
        return false;
    };
    if bound(&d).is_none() {
        return false;
    }
    let mut topics = if requested.is_empty() {
        page.chosen.borrow().iter().copied().collect()
    } else {
        requested
    };
    if topics.is_empty() {
        let options: Vec<(String, String)> = (0..g.doc.groups.len())
            .filter(|&i| !g.doc.groups[i].ids.is_empty())
            .map(|i| (i.to_string(), g.name(i)))
            .collect();
        let Some(first) = options.first().map(|o| o.0.clone()) else {
            return false;
        };
        let pick = Rc::new(RefCell::new(first.clone()));
        let own = pick.clone();
        let choice = kit::choice(&options, &first, move |v| *own.borrow_mut() = v);
        let fields = col![12; kit::field(&tr!("guide-explain-which"), &choice), kit::hint(&tr!("guide-explain-tip"))];
        if !a
            .form(
                &tr!("guide-explain"),
                "",
                Some(fields.upcast_ref()),
                &tr!("guide-draft"),
                true,
            )
            .await
            || !still(&d, &g)
            || bound(&d).is_none()
        {
            return false;
        }
        topics.extend(pick.borrow().parse::<usize>());
    }
    let chat = a.host.get::<ChatState>("chat");
    let busy = chat.is_none_or(|c| {
        c.live.is_some() || c.feedback_to.is_some() || !c.files.is_empty() || !c.draft.is_empty()
    });
    if busy || a.pages().chat.has_draft() {
        a.open_chat(None);
        a.message(&tr!("guide-keep-draft"), false);
        return false;
    }
    let ids: HashSet<String> = topics
        .iter()
        .flat_map(|&i| g.doc.groups[i].ids.iter().cloned())
        .collect();
    if ids.is_empty() {
        return false;
    }
    a.select(d.sort_ids(&ids), None);
    a.ask_about("Ask").await;
    let ready = a.host.get::<ChatState>("chat").is_some_and(|c| {
        c.mode == "Ask"
            && c.live.is_none()
            && c.draft.is_empty()
            && c.files.is_empty()
            && c.steps.iter().cloned().collect::<HashSet<_>>() == ids
    });
    if !ready || !still(&d, &g) || a.pages().chat.has_draft() {
        return false;
    }
    let mut lines = vec![tr!(
        "guide-prompt",
        names = joined(topics.iter().map(|&i| g.name(i)))
    )];
    lines.extend(
        topics
            .iter()
            .flat_map(|&i| &g.doc.groups[i].routes)
            .take(8)
            .map(|r| format!("{}:{}  {}", r.file, r.line, r.label())),
    );
    lines.extend(
        g.doc
            .links
            .iter()
            .filter(|l| topics.contains(&l.from) || topics.contains(&l.to))
            .take(12)
            .map(|l| {
                let at = if l.line > 0 {
                    format!(" ({}:{})", l.file, l.line)
                } else {
                    String::new()
                };
                format!("{} → {} {}{at}", g.name(l.from), g.name(l.to), l.label)
            }),
    );
    a.ask("chatDraft", json!({ "text": lines.join("\n") }))
        .await
}
