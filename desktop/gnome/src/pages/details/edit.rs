//! What the person writes into the map for a step: its acceptance criteria and the tests bound to it.

use super::{Details, place};
use crate::app::app;
use crate::graph::state_icon;
use crate::model::activity::{self, StepRun};
use crate::model::map::{MapData, Step};
use crate::pages::flow::test_icon;
use crate::pages::list::badge;
use crate::ui::keyed::{Item, item};
use crate::ui::kit::{self, LabelExt};
use crate::ui::runs::{self, say};
use crate::{args, col, engine, row, tr, version};
use adw::prelude::*;
use gtk::Align;
use serde_json::json;
use std::rc::Rc;

fn note(own: &Details, at: &str, form: &'static str) -> gtk::Label {
    let l = kit::hint("").selectable();
    let (words, problem) = own.noted(at, form).unwrap_or_default();
    l.set_text(&words);
    l.set_visible(!words.is_empty());
    if problem {
        l.remove_css_class("dim-label");
        l.add_css_class("error");
    }
    l
}
/// Said beside the form, and kept for when the form is made again.
fn tell(l: &gtk::Label, at: &str, form: &'static str, words: &str, problem: bool) {
    say(l, words, problem);
    app().pages().details.note(at, form, words, problem);
}
/// The map as it is now, when it still has the step.
fn still(at: &str, id: &str) -> Option<Rc<MapData>> {
    app().data().filter(|d| d.is_step(id) && place(d, id) == at)
}

pub fn criteria(own: &Details, d: &MapData, n: &Step) -> gtk::Widget {
    let at = place(d, n.id.as_str());
    let written: Vec<String> = activity::CRITERIA
        .iter()
        .map(|c| n.criteria.get(c.0).cloned().unwrap_or_default())
        .collect();
    let draft = own.kept.borrow().criteria.get(&at).cloned();
    let l = note(own, &at, "criteria");
    if draft.is_some() && !l.is_visible() {
        say(&l, &tr!("details-there-are-changes-not"), false);
    }
    let shown = draft.unwrap_or_else(|| written.clone());
    let boxes: Rc<Vec<kit::Area>> = Rc::new(
        activity::CRITERIA
            .iter()
            .zip(&shown)
            .map(|(c, v)| kit::Area::new(v, &tr!(c.2), 52, 160))
            .collect(),
    );
    let typed = {
        let views: Vec<gtk::TextView> = boxes.iter().map(|b| b.view.clone()).collect();
        move || -> Vec<String> {
            views
                .iter()
                .map(|v| {
                    let b = v.buffer();
                    b.text(&b.start_iter(), &b.end_iter(), false).into()
                })
                .collect()
        }
    };
    for b in boxes.iter() {
        // Weak, so that a form no longer shown is let go.
        let views: Vec<_> = boxes.iter().map(|b| b.view.downgrade()).collect();
        let (at, written) = (at.clone(), written.clone());
        b.on_change(move |_| {
            let now: Option<Vec<String>> = views
                .iter()
                .map(|v| {
                    v.upgrade().map(|v| {
                        let b = v.buffer();
                        b.text(&b.start_iter(), &b.end_iter(), false).into()
                    })
                })
                .collect();
            let Some(now) = now else { return };
            let a = app();
            let mut kept = a.pages().details.kept.borrow_mut();
            if now == written {
                kept.criteria.remove(&at);
                kept.said.remove(&(at.clone(), "criteria"));
            } else {
                kept.criteria.insert(at.clone(), now);
            }
        });
    }
    let id = n.id.clone();
    let fields: Vec<gtk::Box> = activity::CRITERIA
        .iter()
        .zip(boxes.iter())
        .map(|(c, b)| kit::area_field(&tr!(c.1), b))
        .collect();
    let form = col![12; fields];
    let save = kit::secondary_slow("", &tr!("details-save-acceptance-criteria"), {
        let (l, form) = (l.clone(), form.clone());
        move || {
            let (l, form, at, id, typed) =
                (l.clone(), form.clone(), at.clone(), id.clone(), typed());
            async move {
                let a = app();
                let own = &a.pages().details;
                let Some(map) = still(&at, &id) else {
                    own.kept.borrow_mut().criteria.insert(at.clone(), typed);
                    tell(
                        &l,
                        &at,
                        "criteria",
                        &tr!("details-map-changed-or-step"),
                        true,
                    );
                    return false;
                };
                let written: serde_json::Map<String, serde_json::Value> = activity::CRITERIA
                    .iter()
                    .zip(&typed)
                    .filter(|(_, v)| !v.trim().is_empty())
                    .map(|(c, v)| (c.0.into(), v.trim().into()))
                    .collect();
                form.set_sensitive(false);
                say(&l, &tr!("details-writing-map"), false);
                let done = engine::edit(
                    &map,
                    &map.path,
                    "set-criteria",
                    json!({ "step": id, "criteria": written }),
                )
                .await;
                form.set_sensitive(true);
                match done {
                    Ok(_) => {
                        own.kept.borrow_mut().criteria.remove(&at);
                        tell(
                            &l,
                            &at,
                            "criteria",
                            &tr!("details-written-map-stays-after"),
                            false,
                        );
                        app().reload(false).await;
                        true
                    }
                    Err(e) => {
                        let again = e.contains("变更") || e.contains(&tr!("engine-map-switched"));
                        let words = tr!("details-not-saved-what-you")
                            + &e
                            + &if again {
                                tr!("details-reload-press-save")
                            } else {
                                String::new()
                            };
                        own.kept.borrow_mut().criteria.insert(at.clone(), typed);
                        tell(&l, &at, "criteria", &words, true);
                        false
                    }
                }
            }
        }
    });
    save.set_halign(Align::Start);
    col![12; kit::explain(&tr!("details-how-are-these-criteria"), &tr!("details-they-re-written-on")), form, save, l].upcast()
}

fn results_of(run: &StepRun, bound: bool, words: [&str; 3], none: &str) -> gtk::Box {
    let b = col![4];
    match run.test.as_deref() {
        Some(t) => {
            b.append(&badge(t, Some(test_icon(t)), &activity::test_label(t), ""));
            let words = match t {
                "stale" => words[0],
                "red" => words[1],
                "green" => words[2],
                _ => "",
            };
            if !words.is_empty() {
                b.append(&kit::hint(&tr!(words)));
            }
        }
        None if bound => b.append(&kit::hint(&tr!(none))),
        None => {}
    }
    b
}
/// How the bound tests stand, above the form that binds them.
pub fn results(d: &Rc<MapData>, id: &str, run: &StepRun) -> Vec<Item> {
    let tests = d.step(id).map(|n| n.tests.clone()).unwrap_or_default();
    let run = run.clone();
    vec![item("results", version!(tests, run.test), move || {
        let state = results_of(
            &run,
            !tests.is_empty(),
            [
                "details-code-changed-so-old",
                "details-some-bound-tests-failed",
                "details-all-bound-tests-pass",
            ],
            "details-state-no-results-imported",
        );
        let said = if tests.is_empty() {
            tr!("details-no-tests-bound-yet")
        } else {
            tr!("details-count-3", count = tests.len())
        };
        let rows: Vec<gtk::Label> = tests.iter().map(|t| kit::mono(t).selectable()).collect();
        col![8; state, kit::hint(&said), rows].upcast()
    })]
}
/// What an agent did here lately, and how it was judged.
pub fn status(n: &Step, run: &StepRun) -> gtk::Widget {
    let b = col![8];
    if let Some(kind) = run.kind() {
        b.append(&badge(
            kind,
            Some(state_icon(kind)),
            &activity::label(kind),
            "",
        ));
        if let Some(f) = &run.failed {
            b.append(&kit::hint(&tr!(
                "details-review",
                result = activity::result_label(&f.result),
                checkLabel = activity::check_label(&f.key),
                reason = f.reason.as_str()
            )));
        }
    }
    if !run.claims.is_empty() {
        b.append(
            &kit::hint(&(tr!("details-claimed-agent-says") + &run.claims_line())).selectable(),
        );
    }
    let progress = run.progress();
    if !progress.is_empty() {
        b.append(&kit::hint(&(tr!("details-latest-progress-agent-says") + &progress)).selectable());
    }
    if run.test.is_some() || !n.tests.is_empty() {
        b.append(&results_of(
            run,
            !n.tests.is_empty(),
            ["details-code-changed-so-old-2", "", ""],
            "details-no-results-imported-yet",
        ));
    }
    let mut checks: Vec<activity::StepJudgment> = Vec::new();
    for c in &run.checks {
        match checks.iter_mut().find(|x| x.key == c.key) {
            Some(x) => *x = c.clone(),
            None => checks.push(c.clone()),
        }
    }
    if !checks.is_empty() {
        b.append(&runs::checks(&checks, Some(&tr!("details-latest-review"))));
    }
    if b.first_child().is_none() {
        b.append(&kit::hint(&tr!("details-no-agent-says-s")));
    }
    b.upcast()
}

pub fn tests(own: &Details, d: &MapData, n: &Step) -> gtk::Widget {
    let at = place(d, n.id.as_str());
    let written = n.tests.join("\n");
    let shown = own
        .kept
        .borrow()
        .tests
        .get(&at)
        .cloned()
        .unwrap_or_else(|| written.clone());
    let bind = kit::Area::new(&shown, "", 52, 140);
    bind.view.set_monospace(true);
    bind.on_change({
        let at = at.clone();
        move |words| {
            let a = app();
            let mut kept = a.pages().details.kept.borrow_mut();
            if words == written {
                kept.tests.remove(&at);
            } else {
                kept.tests.insert(at.clone(), words);
            }
        }
    });
    let l = note(own, &at, "tests");
    let save = kit::secondary_slow("", &tr!("details-save-bindings"), {
        let (l, bind, at, id) = (l.clone(), bind.clone(), at.clone(), n.id.clone());
        move || {
            let (l, at, id, words) = (l.clone(), at.clone(), id.clone(), bind.text());
            async move {
                let Some(map) = still(&at, &id) else {
                    tell(&l, &at, "tests", &tr!("details-map-changed-or-step"), true);
                    return false;
                };
                let mut tests: Vec<&str> = Vec::new();
                for t in words.lines().map(str::trim).filter(|t| !t.is_empty()) {
                    if !tests.contains(&t) {
                        tests.push(t);
                    }
                }
                say(&l, &tr!("details-writing-map"), false);
                match engine::edit(
                    &map,
                    &map.path,
                    "bind-tests",
                    json!({ "step": id, "tests": tests }),
                )
                .await
                {
                    Ok(_) => {
                        app().pages().details.kept.borrow_mut().tests.remove(&at);
                        tell(&l, &at, "tests", &tr!("details-written-map"), false);
                        app().reload(false).await;
                        true
                    }
                    Err(e) => {
                        tell(
                            &l,
                            &at,
                            "tests",
                            &(tr!("details-not-saved-what-you") + &e),
                            true,
                        );
                        false
                    }
                }
            }
        }
    });
    save.set_halign(Align::Start);
    let report = kit::entry("", &tr!("details-junit-xml-file-in"));
    let import = kit::secondary_slow("", &tr!("details-import"), {
        let (l, report) = (l.clone(), report.clone());
        move || {
            let (l, report, at) = (l.clone(), report.clone(), at.clone());
            async move {
                let Some(map) = app().data() else {
                    return false;
                };
                let file = match runs::relative(&map, &report.text()) {
                    Ok(f) => f,
                    Err(e) => {
                        tell(&l, &at, "tests", &e, true);
                        return false;
                    }
                };
                say(&l, &tr!("details-importing"), false);
                match engine::query(
                    &map.path,
                    &args!["--repo", map.repo(), "import-junit", "--file", file],
                )
                .await
                {
                    Ok(_) => {
                        report.set_text("");
                        tell(
                            &l,
                            &at,
                            "tests",
                            &tr!("details-imported-refreshing-red-green"),
                            false,
                        );
                        app().activity_soon();
                        true
                    }
                    Err(e) => {
                        tell(&l, &at, "tests", &(tr!("details-not-imported") + &e), true);
                        false
                    }
                }
            }
        }
    });
    import.set_valign(Align::End);
    let results = own.live(&own.results, 0);
    col![12; results, kit::area_field(&tr!("details-bound-tests-one-per"), &bind), save,
        row![8; kit::field(&tr!("details-import-test-results"), &report), import], l]
    .upcast()
}
