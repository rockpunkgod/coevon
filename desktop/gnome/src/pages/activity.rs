//! What agents asked and proposed, and the functions a task changed that no step holds: for this project's map, or a task's own.

use crate::app::app;
use crate::json::Take;
use crate::model::activity::{ActivityEvent, TaskActivity, strings, text};
use crate::model::host_types::{ActivityDiagnostic, ActivityState, NamedStep};
use crate::tr::{data, joined};
use crate::ui::forms::banner;
use crate::ui::keyed::{Keyed, item};
use crate::ui::kit::{self, Area, LabelExt, go};
use crate::ui::runs;
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::rc::Rc;

#[derive(Default)]
struct Kept {
    /// What was typed and picked for a question, by its id.
    answers: RefCell<HashMap<String, (String, Option<usize>)>>,
    picks: RefCell<HashMap<String, usize>>,
}
struct Shown {
    dialog: adw::Dialog,
    rows: Keyed,
    kept: Rc<Kept>,
}
thread_local!(static SHOWN: RefCell<Option<Rc<Shown>>> = const { RefCell::new(None) });

pub fn show() {
    go(open(false));
}
pub fn show_task() {
    go(open(true));
}
async fn open(task: bool) {
    let a = app();
    if !a.ask("openActivity", json!({ "task": task })).await {
        return;
    }
    let p = kit::Panel::new(
        &tr!(if task {
            "tasks-task-questions-map-proposals"
        } else {
            "menu-activity"
        }),
        560,
    );
    let rows = Keyed::new(12);
    p.body.append(&rows.root);
    let shown = Rc::new(Shown {
        dialog: p.dialog.clone(),
        rows,
        kept: Default::default(),
    });
    SHOWN.with(|s| *s.borrow_mut() = Some(shown));
    refresh();
    p.dialog.connect_closed(|d| {
        let ours = SHOWN.with(|s| s.borrow().as_ref().is_some_and(|s| s.dialog == *d));
        if ours {
            SHOWN.with(|s| s.borrow_mut().take());
            go(async { app().quietly("closeActivity", Value::Null).await });
        }
    });
    a.present(&p.dialog);
}
fn act(action: Value) -> impl Future<Output = bool> + 'static {
    async move {
        app()
            .ask("actOnActivity", json!({ "action": action }))
            .await
    }
}
fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

pub fn refresh() {
    let Some(shown) = SHOWN.with(|s| s.borrow().clone()) else {
        return;
    };
    let Some(a) = app().host.get::<ActivityState>("activity") else {
        return shown.rows.show(vec![item("closed", version!(), || {
            kit::hint(&tr!("activity-window-has-closed-open")).upcast()
        })]);
    };
    let own = a.clone();
    let mut rows = vec![item(
        "note",
        version!(a.note, a.busy, a.read_only, a.functions.is_some()),
        move || note(&own),
    )];
    if let Some(functions) = &a.functions {
        let writable = a.read_only.is_none() && !a.busy;
        let (questions, proposals) = (list(&a.questions), list(&a.proposals));
        let empty = questions.is_empty()
            && proposals.is_empty()
            && functions.is_empty()
            && a.diagnostics.is_empty();
        for q in questions {
            let kept = shown.kept.clone();
            rows.push(item(
                format!("question:{}", text(&q, "id")),
                version!(q, writable),
                move || question(&q, writable, &kept),
            ));
        }
        for p in proposals {
            let task = a.task.then(|| {
                let t = super::tasks::now().unwrap_or_default();
                TaskActivity {
                    id: t.id,
                    repo: t.path,
                    map: a.map.clone(),
                    ..Default::default()
                }
            });
            rows.push(item(
                format!("proposal:{}", text(&p["row"], "id")),
                version!(p, writable),
                move || proposal(&p, task.as_ref(), writable),
            ));
        }
        if a.task {
            let count = functions.len();
            rows.push(item("functions", version!(count), move || {
                col![4; wrap![kit::strong(&tr!("activity-changed-functions-not-on")), kit::pill(if count > 0 { "warn" } else { "success" }, &tr!("details-text-3", count = count))],
                    kit::hint(&tr!(if count == 0 { "activity-no-changed-functions-are" } else { "activity-put-each-function-into" }))].upcast()
            }));
        }
        for code in functions {
            let (code, steps, kept) = (code.clone(), a.steps.clone(), shown.kept.clone());
            rows.push(item(
                format!("function:{code}"),
                version!(steps, writable),
                move || function(&code, &steps, writable, &kept),
            ));
        }
        if !a.diagnostics.is_empty() {
            let all = a.diagnostics.clone();
            rows.push(item("diagnostics", version!(all), move || {
                diagnostics(&all)
            }));
        }
        if empty {
            rows.push(item("none", version!(), || {
                kit::hint(&tr!("activity-no-open-questions-map")).upcast()
            }));
        }
    }
    shown.rows.show(rows);
}
fn note(a: &ActivityState) -> gtk::Widget {
    let path = kit::hint(&tr!(if a.task {
        "activity-task-s-own-map"
    } else {
        "activity-current-project-s-map"
    }));
    kit::tip(&path, &a.map);
    let again = kit::ghost_slow("view-refresh-symbolic", &tr!("panels-check-again"), || {
        act(json!({ "kind": "refresh" }))
    });
    again.set_sensitive(!a.busy);
    let all = col![8; kit::split(&path, &again)];
    if a.busy {
        let s = gtk::Spinner::new();
        s.start();
        all.append(&row![8; s, kit::hint(&tr!("activity-checking-current-content"))]);
    }
    if let Some(why) = &a.read_only {
        all.append(&banner("", &tr!("activity-read-only"), why, None));
    }
    if !a.note.is_empty() {
        let l = kit::tone(
            if a.functions.is_none() && !a.busy {
                "danger"
            } else {
                "success"
            },
            &a.note,
        )
        .selectable();
        l.set_accessible_role(gtk::AccessibleRole::Status);
        all.append(&l);
    }
    all.upcast()
}
fn question(q: &Value, writable: bool, kept: &Rc<Kept>) -> gtk::Widget {
    let id = text(q, "id").to_owned();
    let body = q.get("data").cloned().unwrap_or_default();
    let options = strings(&body, "options");
    let (typed, choice) = kept.answers.borrow().get(&id).cloned().unwrap_or_default();
    let agent = match text(q, "agent") {
        "" => tr!("activity-unknown-source"),
        a => data(a),
    };
    // The first is never shown: it is what nothing picked looks like.
    let none = gtk::CheckButton::new();
    let choices: Vec<gtk::CheckButton> = options
        .iter()
        .map(|o| {
            let c = gtk::CheckButton::new();
            c.set_child(Some(&kit::text(o)));
            c.set_group(Some(&none));
            c.set_sensitive(writable);
            c
        })
        .collect();
    match choice.and_then(|i| choices.get(i)) {
        Some(c) => c.set_active(true),
        None => none.set_active(true),
    }
    let own = Area::new(
        &typed,
        &tr!(if options.is_empty() {
            "panels-write-answer"
        } else {
            "panels-or-write-your-own"
        }),
        56,
        160,
    );
    own.view.set_sensitive(writable);
    own.view
        .update_property(&[gtk::accessible::Property::Label(&tr!(
            "activity-write-your-own-answer"
        ))]);
    let answer = {
        let (own, choices, options) = (own.clone(), choices.clone(), options.clone());
        move || {
            let words = own.text().trim().to_owned();
            if !words.is_empty() {
                words
            } else {
                choices
                    .iter()
                    .position(|c| c.is_active())
                    .map(|i| options[i].clone())
                    .unwrap_or_default()
            }
        }
    };
    let submit = {
        let (id, answer) = (id.clone(), answer.clone());
        kit::secondary_slow(
            "object-select-symbolic",
            &tr!("panels-answer-write-into-map"),
            move || act(json!({ "kind": "answer", "id": id, "text": answer() })),
        )
    };
    submit.set_halign(gtk::Align::Start);
    let changed = Rc::new({
        let (own, choices, submit, kept) =
            (own.clone(), choices.clone(), submit.clone(), kept.clone());
        move || {
            kept.answers.borrow_mut().insert(
                id.clone(),
                (own.text(), choices.iter().position(|c| c.is_active())),
            );
            submit.set_sensitive(writable && !answer().is_empty());
        }
    });
    changed();
    // One answer at a time: writing lets go of the option, and picking lets go of the words.
    own.on_change({
        let changed = changed.clone();
        move |words| {
            if !words.trim().is_empty() {
                none.set_active(true);
            }
            changed();
        }
    });
    for c in &choices {
        let (own, changed) = (own.clone(), changed.clone());
        c.connect_toggled(move |c| {
            if c.is_active() {
                own.set_text("");
            }
            changed();
        });
    }
    kit::card(&col![8; wrap![kit::pill("warn", &tr!("activity-waiting-for-your-answer")), kit::hint(&tr!("activity-asked", agent = agent, join = joined(strings(&body, "steps"))))],
        kit::strong(text(&body, "question")).selectable(), choices, &own, submit]).upcast()
}
fn proposal(entry: &Value, task: Option<&TaskActivity>, writable: bool) -> gtk::Widget {
    let one = &entry["row"];
    let kind = text(one, "kind");
    let body = one.get("data").cloned().unwrap_or_default();
    let name = text(&body, "proposal").to_owned();
    let title = kit::strong(&tr!("panels-map-difference-proposal", name = name.as_str()));
    if kind == "proposal" {
        if !writable {
            return kit::card(&col![8; wrap![title, kit::pill("warn", &tr!("activity-waiting-for-approval"))], kit::hint(&tr!("activity-for-now-can-only"))]).upcast();
        }
        let p = ActivityEvent::take(one.clone());
        let id = p.id.clone();
        let submit: runs::Submit = Rc::new(move |approve, items| {
            let items: Vec<Value> = items.iter().map(|i| i.json()).collect();
            Box::pin(act(
                json!({ "kind": "review", "proposal": name, "expected": id, "approve": approve, "items": items }),
            ))
        });
        return kit::card(&runs::proposal(&p, task, Some(submit))).upcast();
    }
    let (tone, said) = match kind {
        "approve" => ("success", tr!("activity-approved")),
        "reject" => ("danger", tr!("activity-rejected")),
        _ => ("neutral", tr!("activity-state", kind = kind)),
    };
    let all = col![8; wrap![title, kit::pill(tone, &said)]];
    if kind == "approve" {
        if entry["queued"].as_bool() == Some(true) {
            all.append(&kit::hint(&tr!("activity-s-in-do-list")));
        } else {
            let id = text(one, "id").to_owned();
            let b = kit::secondary_slow(
                "view-refresh-symbolic",
                &tr!("activity-add-do-list-again"),
                move || {
                    let event = json!({ "event": id });
                    async move { app().ask("recoverApproval", event).await }
                },
            );
            b.set_halign(gtk::Align::Start);
            all.append(&b);
        }
    }
    let raw = serde_json::to_string_pretty(&body).unwrap_or_default();
    all.append(&kit::disclosure(&tr!("todo-raw"), move || {
        kit::code(&raw, true).upcast()
    }));
    kit::card(&all).upcast()
}
fn function(code: &str, steps: &[NamedStep], writable: bool, kept: &Rc<Kept>) -> gtk::Widget {
    let mut words: Vec<String> = vec![tr!("activity-choose-where-belongs")];
    words.extend(steps.iter().map(|s| format!("{} {}", s.id, s.title)));
    words.push(tr!("activity-belongs-no-step"));
    let choice = gtk::DropDown::from_strings(&words.iter().map(String::as_str).collect::<Vec<_>>());
    choice.set_hexpand(true);
    choice.set_enable_search(steps.len() > 12);
    choice.set_sensitive(writable);
    choice.update_property(&[gtk::accessible::Property::Label(&tr!(
        "activity-where-belongs",
        code = code
    ))]);
    let ids: Rc<Vec<String>> = Rc::new(steps.iter().map(|s| s.id.clone()).collect());
    let save = {
        let (code, choice, kept) = (code.to_owned(), choice.clone(), kept.clone());
        kit::secondary_slow(
            "object-select-symbolic",
            &tr!("activity-confirm"),
            move || {
                let (code, kept, picked) = (code.clone(), kept.clone(), choice.selected() as usize);
                let step = ids.get(picked.wrapping_sub(1)).cloned();
                async move {
                    if picked == 0 {
                        return false;
                    }
                    if step.is_none() {
                        let words =
                            format!("{code}\n\n{}", tr!("activity-once-confirmed-map-stops"));
                        if !app()
                            .confirm(
                                &tr!("activity-confirm-belongs-no-step"),
                                &words,
                                &tr!("activity-belongs-no-step"),
                            )
                            .await
                        {
                            return false;
                        }
                    }
                    let ok = act(json!({ "kind": "classify", "code": code, "step": step })).await;
                    if ok {
                        kept.picks.borrow_mut().remove(&code);
                    }
                    ok
                }
            },
        )
    };
    save.update_property(&[gtk::accessible::Property::Label(&tr!(
        "activity-confirm-where-belongs",
        code = code
    ))]);
    choice.set_selected(
        kept.picks
            .borrow()
            .get(code)
            .copied()
            .filter(|i| *i < words.len())
            .unwrap_or(0) as u32,
    );
    save.set_sensitive(writable && choice.selected() > 0);
    choice.connect_selected_notify({
        let (code, save, kept) = (code.to_owned(), save.clone(), kept.clone());
        move |c| {
            kept.picks
                .borrow_mut()
                .insert(code.clone(), c.selected() as usize);
            save.set_sensitive(writable && c.selected() > 0);
        }
    });
    kit::inset(&col![8; kit::code(code, true), row![8; choice, save]]).upcast()
}
fn diagnostics(all: &[ActivityDiagnostic]) -> gtk::Widget {
    let b = col![8; kit::strong(&tr!("activity-worth-look"))];
    for d in all {
        b.append(&kit::text(&d.text).selectable());
        if let Some(raw) = d.raw.clone() {
            b.append(&kit::disclosure(&tr!("todo-raw"), move || {
                kit::code(&raw, true).upcast()
            }));
        }
    }
    kit::card(&b).upcast()
}
