//! What a trial came to, in plain words: whether it stayed where it was allowed, what it changed, and what was tested.

use super::{TaskState, now, some};
use crate::app::app;
use crate::tr::joined;
use crate::ui::forms::banner;
use crate::ui::kit::{self, LabelExt};
use crate::{col, tr};
use adw::prelude::*;
use serde_json::json;
use std::collections::BTreeSet;

pub fn has(t: &TaskState) -> bool {
    let violated = t
        .redlines
        .as_ref()
        .is_some_and(|r| r.scope.as_deref() == Some("violated"));
    !t.legacy
        && !t.stages.is_empty()
        && (t.changes.as_ref().is_some_and(|c| !c.files.is_empty())
            || violated
            || t.stages.iter().any(|s| s.delivery.is_some())
            || t.merged)
}
/// Something was changed outside what was allowed, and it has not been merged.
pub fn outside(t: &TaskState) -> bool {
    t.running.is_none()
        && !t.merged
        && t.redlines.as_ref().is_some_and(|r| {
            r.state == "ready"
                && r.scope.as_deref() == Some("violated")
                && r.rows.iter().any(|x| !x.outside.is_empty())
        })
}
fn goal(words: &str) -> gtk::Box {
    let l = kit::text(words).selectable();
    l.set_lines(3);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    kit::tip(&l, words);
    col![4; kit::hint(&tr!("guide-original")), l]
}
pub fn start(t: &TaskState, words: &str) -> gtk::Widget {
    let files: BTreeSet<&str> = t
        .stages
        .iter()
        .flat_map(|s| s.files.iter().map(String::as_str))
        .collect();
    let count = files.len();
    let (list, place) = (
        files.into_iter().collect::<Vec<_>>().join("\n"),
        format!("{}\n{}", t.path, t.base),
    );
    let allowed = kit::disclosure(&tr!("guide-file-count", count = count), move || {
        col![8; kit::mono(&list).selectable(), kit::mono(&place).selectable()].upcast()
    });
    kit::card(&col![10; goal(words), allowed]).upcast()
}
/// The first few different names.
fn names(all: impl IntoIterator<Item = String>) -> String {
    let mut out: Vec<String> = Vec::new();
    for n in all {
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out.truncate(4);
    joined(&out)
}

pub fn report(t: &TaskState) -> gtk::Widget {
    let a = app();
    let (d, guide) = (a.data(), a.guide());
    let groups = guide.as_ref().map_or(&[][..], |g| &g.doc.groups);
    let named = |i: usize| guide.as_ref().map_or(String::new(), |g| g.name(i));
    let checks = t
        .redlines
        .as_ref()
        .filter(|r| t.running.is_none() && r.state == "ready");
    let rows = checks.map_or(&[][..], |c| &c.rows);
    let scope = checks.and_then(|c| c.scope.as_deref());
    let mut over: Vec<&String> = Vec::new();
    for f in rows.iter().flat_map(|r| &r.outside) {
        if !over.contains(&f) {
            over.push(f);
        }
    }
    let all = col![10; kit::strong(&tr!("guide-report"))];
    if !over.is_empty() && !t.merged {
        let blocked = names(over.iter().map(|f| {
            groups
                .iter()
                .position(|g| g.files.contains(f) || g.read_only_file.as_ref() == Some(f))
                .map_or((*f).clone(), &named)
        }));
        all.append(&banner(
            "danger",
            &tr!("guide-stop"),
            &tr!("guide-outside", names = blocked),
            None,
        ));
    } else if scope == Some("clean") {
        all.append(&kit::tone("success", &tr!("guide-clean")));
    } else {
        all.append(&kit::tone(
            "warn",
            &tr!(if scope == Some("violated") {
                "guide-scope-error"
            } else {
                "guide-unknown"
            }),
        ));
    }
    if let Some(g) = some(&t.trial_goal) {
        all.append(&goal(g));
    }

    let changed = t.changes.as_ref().map(|c| &c.files);
    let hit = |files: &[String]| changed.is_some_and(|c| files.iter().any(|f| c.contains(f)));
    let area: Vec<usize> = (0..groups.len())
        .filter(|&i| hit(&groups[i].files))
        .collect();
    let what = if area.is_empty() {
        let steps = t
            .stages
            .iter()
            .filter(|s| changed.is_none() || hit(&s.files))
            .flat_map(|s| &s.steps);
        names(steps.map(|id| d.as_ref().map_or(id.clone(), |d| d.title(id))))
    } else {
        names(area.iter().map(|&i| named(i)))
    };
    if let Some(c) = changed {
        all.append(&if c.is_empty() {
            kit::hint(&tr!("tasks-no-changes-2"))
        } else if what.is_empty() {
            kit::strong(&tr!("guide-file-change", count = c.len()))
        } else {
            kit::strong(&tr!(
                "guide-changed",
                names = what.as_str(),
                count = c.len()
            ))
        });
    }
    let mut notes: Vec<&str> = Vec::new();
    for n in t
        .stages
        .iter()
        .filter_map(|s| s.delivery.as_ref())
        .map(|d| d.note.trim())
    {
        if !n.is_empty() && !notes.contains(&n) && notes.len() < 3 {
            notes.push(n);
        }
    }
    for n in notes {
        let l = kit::hint(&tr!("guide-said", note = n)).selectable();
        l.set_lines(4);
        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
        all.append(&l);
    }

    let tests: Vec<_> = rows.iter().filter(|r| r.test.is_some()).collect();
    let total: usize = t
        .stages
        .iter()
        .map(|s| {
            s.project_test_count
                .map_or(s.required_tests.len(), |n| n as usize)
        })
        .sum();
    let passed = tests.iter().filter(|r| r.result == "passed").count();
    let failed: Vec<String> = tests
        .iter()
        .filter(|r| r.result == "failed")
        .filter_map(|r| r.test.clone())
        .collect();
    if total == 0 {
        if over.is_empty() {
            all.append(&kit::hint(&tr!("guide-no-tests")));
        }
    } else if !failed.is_empty() {
        all.append(&kit::tone(
            "danger",
            &tr!("guide-failed", names = names(failed)),
        ));
    } else {
        let whole = passed == total && total == tests.len();
        all.append(&kit::tone(
            if whole { "success" } else { "warn" },
            &tr!("guide-test-count", passed = passed, total = total),
        ));
    }
    if over.is_empty() && changed.is_some_and(|c| !c.is_empty()) {
        let near = area.iter().flat_map(|&i| &groups[i].affected).copied();
        let page = area
            .iter()
            .copied()
            .chain(near)
            .map(|i| groups[i].page())
            .find(|p| !p.is_empty());
        let task = if what.is_empty() {
            some(&t.title).unwrap_or(&t.id).to_owned()
        } else {
            what
        };
        all.append(&kit::hint(&match page {
            Some(p) => tr!("guide-page-check", page = p, names = task),
            None => tr!("guide-manual", names = task),
        }));
    }
    all.append(&details(t));
    kit::card(&all).upcast()
}
pub fn details(t: &TaskState) -> gtk::Expander {
    let t = t.clone();
    kit::disclosure(&tr!("guide-details"), move || {
        evidence(&now().filter(|n| n.id == t.id).unwrap_or_else(|| t.clone()))
    })
}
fn evidence(t: &TaskState) -> gtk::Widget {
    let d = app().data();
    let all = col![10; kit::mono(&format!("{}\n{}", t.path, t.base)).selectable(), super::parts::redlines(t.redlines.as_ref())];
    if let Some(g) = some(&t.trial_goal) {
        all.append(&kit::text(g).selectable());
    }
    for s in &t.stages {
        all.append(&kit::strong(&s.role));
        all.append(&kit::mono(&s.files.join("\n")).selectable());
        if let Some(x) = &s.delivery {
            all.append(&kit::hint(&x.note).selectable());
        }
        for id in &s.steps {
            if let Some(step) = d.as_ref().and_then(|d| d.step(id)) {
                let id = id.clone();
                all.append(&kit::ghost(
                    "system-search-symbolic",
                    &step.title,
                    move || app().pages().graph.drill.enter(&id),
                ));
            }
        }
    }
    if t.running.is_none() {
        let own = t.clone();
        all.append(&kit::ghost_slow(
            "document-save-symbolic",
            &tr!("guide-raw"),
            move || {
                let seen = json!({ "seen": { "task": own.id, "attempt": own.attempt } });
                async move {
                    let a = app();
                    let Some(saved) = a.call("exportTaskDiff", seen).await else {
                        return false;
                    };
                    let file = saved["file"].as_str().unwrap_or("").to_owned();
                    let p = kit::Panel::new(&tr!("guide-raw-saved"), 520);
                    p.body.append(&kit::mono(&file).selectable());
                    p.button(&kit::secondary(
                        "folder-open-symbolic",
                        &tr!("tasks-open-in-file-explorer"),
                        move || app().show_in_files(&file),
                    ));
                    a.present(&p.dialog);
                    true
                }
            },
        ));
    }
    all.append(&super::parts::changes(t, None));
    all.upcast()
}
