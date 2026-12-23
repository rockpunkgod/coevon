//! What is wanted next, in order: ticked items go to an agent as one order, or, when work is dispatched strictly, through the
//! sheet that is looked over first. The other tab holds what was done before.

use super::review::Review;
use super::team;
use crate::app::app;
use crate::model::host_types::{ProjectState, TasksState, TodoItem, TodoState};
use crate::model::map::{ACTIONS, Basket, HistoryEntry, goal_shown};
use crate::tr::joined;
use crate::ui::forms;
use crate::ui::keyed::{Item, Keyed, item};
use crate::ui::kit::{self, Area, LabelExt, go};
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

pub struct Todo {
    pub root: gtk::Widget,
    pub review: Rc<Review>,
    pages: gtk::Stack,
    head: Keyed,
    cards: Keyed,
    side: Keyed,
    other: Keyed,
    parts: gtk::Stack,
    on_history: Cell<bool>,
    shown: Cell<usize>,
    notes: Rc<RefCell<HashMap<String, Area>>>,
    sending: Cell<bool>,
}

fn label(t: &TodoItem) -> String {
    t.map
        .as_ref()
        .map_or_else(|| t.step.clone(), |m| m.title.clone())
}
fn targets(t: &TodoItem) -> Vec<String> {
    if !t.targets.is_empty() {
        t.targets.clone()
    } else if t.step.is_empty() {
        vec![]
    } else {
        vec![t.step.clone()]
    }
}

fn card(
    t: &TodoItem,
    first: bool,
    last: bool,
    strict: bool,
    notes: &RefCell<HashMap<String, Area>>,
) -> gtk::Widget {
    let name = label(t);
    let check = gtk::CheckButton::new();
    check.set_active(t.checked);
    check.set_valign(gtk::Align::Center);
    kit::name(
        &check,
        &tr!(
            if strict {
                "todo-check-dispatch"
            } else {
                "todo-check-select"
            },
            item = name.as_str()
        ),
    );
    let key = t.key.clone();
    check.connect_toggled(move |c| {
        app().send("checkTodo", json!({ "key": key, "on": c.is_active() }))
    });

    let place = (t.map.is_none() || !t.step.is_empty()).then(|| {
        let ids = targets(t);
        let b = gtk::Button::new();
        let step = kit::mono(&t.step);
        step.set_wrap(false);
        b.set_child(Some(&step));
        b.add_css_class("flat");
        b.set_valign(gtk::Align::Center);
        b.update_property(&[gtk::accessible::Property::Label(&tr!(
            "todo-place",
            item = name.as_str()
        ))]);
        kit::tip(&b, &tr!("todo-place-tip"));
        b.connect_clicked(move |_| {
            let a = app();
            match ids.iter().find(|id| a.data().is_some_and(|d| d.has(id))) {
                Some(id) => {
                    a.select(ids.clone(), Some(id));
                    a.reveal(id, Some("graph"));
                }
                None => a.message(&tr!("todo-not-on-map"), true),
            }
        });
        b
    });
    let approved = t.basket.as_ref().is_some_and(|b| b.difference.is_some());
    let words = t
        .map
        .as_ref()
        .map(|m| m.title.clone())
        .or(t.title.clone())
        .unwrap_or_else(|| {
            tr!(if approved {
                "todo-approved-change"
            } else {
                "todo-plan-item"
            })
        });
    let title = kit::strong(&words).one_line().grow();
    title.set_valign(gtk::Align::Center);
    let step = |icon: &str, id: &str, up: bool, can: bool| {
        let key = t.key.clone();
        let b = kit::icon_button(icon, &tr!(id, item = name.as_str()), move || {
            app().send("moveTodo", json!({ "key": key, "up": up }))
        });
        b.set_sensitive(can);
        b
    };
    let own = t.clone();
    let remove = kit::icon_button(
        "user-trash-symbolic",
        &tr!("todo-remove", item = name.as_str()),
        move || {
            let t = own.clone();
            go(async move {
                let a = app();
                let asks = !t.note.trim().is_empty() || t.work.is_some();
                if !asks
                    || a.confirm(
                        &tr!("todo-remove-ask", item = label(&t)),
                        &tr!("todo-remove-said"),
                        &tr!("todo-remove-do"),
                    )
                    .await
                {
                    a.ask("removeTodo", json!({ "key": t.key })).await;
                }
            });
        },
    );
    let head = row![8; check, place, title, row![0; step("go-up-symbolic", "todo-up", true, !first), step("go-down-symbolic", "todo-down", false, !last), remove]];

    let pills = wrap![];
    for r in &t.roles {
        pills.append(&kit::role(r, &tr!("todo-role-tip")));
    }
    if t.roles.is_empty() {
        pills.append(&kit::pill_tip(
            "warn",
            &tr!("todo-no-role"),
            &tr!("todo-no-role-tip"),
        ));
    }
    match &t.basket {
        Some(_) if approved => pills.append(&kit::pill("accent", &tr!("todo-approved-change"))),
        Some(b) => {
            if ACTIONS.iter().any(|a| a.key == b.action) {
                pills.append(&kit::pill("neutral", &tr!(format!("action-{}", b.action))));
            }
            for g in &b.goals {
                pills.append(&kit::pill("neutral", &goal_shown(g)));
            }
        }
        None => {}
    }
    if t.targets.len() > 1 {
        pills.append(&kit::pill_tip(
            "neutral",
            &tr!("todo-places", count = t.targets.len()),
            &joined(&t.targets),
        ));
    }
    if let Some(w) = &t.work {
        pills.append(&kit::pill(
            if w.writes_map { "accent" } else { "neutral" },
            &tr!(if w.writes_map {
                "todo-writes-map"
            } else {
                "todo-keeps-map"
            }),
        ));
    }
    if let Some(m) = &t.map {
        pills.append(&kit::pill_tip(
            "accent",
            &tr!(if m.kind == "fix" {
                "todo-fix-map"
            } else {
                "todo-draw-map"
            }),
            &tr!("todo-map-only-tip"),
        ));
        if !m.steps.is_empty() {
            pills.append(&kit::pill_tip(
                "neutral",
                &tr!("todo-steps", count = m.steps.len()),
                &joined(&m.steps),
            ));
        }
    }

    let all = col![8; head, pills];
    if t.editable {
        let area = Area::new(&t.note, &tr!("todo-note-placeholder"), 36, 200);
        area.view
            .update_property(&[gtk::accessible::Property::Label(&tr!(
                "todo-note-name",
                item = name.as_str()
            ))]);
        let key = t.key.clone();
        forms::keep(&area, false, move |text| {
            let key = key.clone();
            Box::pin(async move {
                app()
                    .ask("editTodo", json!({ "key": key, "note": text }))
                    .await
            })
        });
        all.append(&area.root);
        notes.borrow_mut().insert(t.key.clone(), area);
    } else {
        notes.borrow_mut().remove(&t.key);
        let difference = t.basket.as_ref().and_then(|b| b.difference.as_ref());
        all.append(&kit::text(&difference.map_or(t.note.clone(), |d| d.describe())).selectable());
        all.append(&kit::hint(&tr!("todo-approved-fixed")));
        if difference.is_some() {
            let note = t.note.clone();
            all.append(&kit::disclosure(&tr!("todo-raw"), move || {
                kit::mono(&note).selectable().upcast()
            }));
        }
    }
    if let Some(w) = &t.work {
        let (files, key, said) = (
            w.files.clone(),
            t.key.clone(),
            tr!("todo-files-name", item = name.as_str()),
        );
        let count = files.lines().filter(|l| !l.is_empty()).count();
        all.append(&kit::disclosure(
            &tr!("todo-files", count = count),
            move || {
                let area = Area::new(&files, &tr!("todo-files-placeholder"), 72, 160);
                area.view.set_wrap_mode(gtk::WrapMode::None);
                area.view.set_monospace(true);
                area.view
                    .update_property(&[gtk::accessible::Property::Label(&said)]);
                let key = key.clone();
                forms::keep(&area, true, move |text| {
                    let key = key.clone();
                    Box::pin(async move {
                        app()
                            .ask("todoFiles", json!({ "key": key, "files": text }))
                            .await
                    })
                });
                area.root.upcast()
            },
        ));
    }
    kit::card(&all).upcast()
}

fn wide(b: gtk::Button) -> gtk::Button {
    b.set_halign(gtk::Align::Fill);
    b
}
fn side(t: &TodoState, strict: bool, team: bool) -> gtk::Widget {
    let some = t.selected > 0;
    let give = |primary: bool, tip: &str| {
        let make = if primary {
            kit::primary
        } else {
            kit::secondary
        };
        let b = wide(make("edit-copy-symbolic", &tr!("todo-give"), || {
            app().pages().todo.copy_selected()
        }));
        kit::tip(&b, &tr!(tip));
        b.set_sensitive(some);
        b
    };
    let to_team = team.then(|| {
        let b = wide(kit::secondary(
            "system-users-symbolic",
            &tr!("team-send"),
            || go(async { app().pages().todo.copy(true).await }),
        ));
        b.set_sensitive(some);
        b
    });
    if !strict {
        return kit::card(&col![12; kit::strong(&tr!("todo-hand-over")), kit::hint(&tr!("todo-hand-over-said")), give(true, "todo-give-tip"), to_team,
            kit::hint(&tr!(if some { "todo-changes-show" } else { "todo-pick-one" }))]).upcast();
    }
    let all = col![12; kit::strong(&tr!("todo-dispatch"))];
    if t.split.is_empty() && t.unowned.is_empty() {
        all.append(&kit::hint(&tr!("todo-dispatch-empty")));
    }
    for part in &t.split {
        all.append(&col![4; kit::role(&part.role, ""), kit::hint(&joined(&part.steps))]);
    }
    if !t.unowned.is_empty() {
        all.append(
            &col![4; kit::pill("warn", &tr!("todo-no-role")), kit::hint(&joined(&t.unowned))],
        );
    }
    let start = wide(kit::primary_slow(
        "emblem-documents-symbolic",
        &tr!("todo-review"),
        || async {
            app()
                .ask("prepareReview", json!({ "proposal": null }))
                .await
        },
    ));
    start.set_sensitive(some && !t.preparing);
    all.append(&start);
    all.append(&kit::hint(&tr!(if t.preparing {
        "todo-preparing"
    } else if some {
        "todo-review-next"
    } else {
        "todo-pick-one"
    })));
    all.append(&give(false, "todo-give-own-tip"));
    if let Some(b) = to_team {
        all.append(&b);
    }
    kit::card(&all).upcast()
}

fn record(h: &HistoryEntry) -> gtk::Widget {
    let some = |s: &str| (!s.trim().is_empty()).then(|| s.to_owned());
    let words = if h.kind == "decision" {
        tr!(
            "todo-qa",
            question = h.question.as_str(),
            answer = h.answer.as_str()
        )
    } else {
        some(&h.note).unwrap_or_else(|| tr!("todo-no-note"))
    };
    let by: Vec<String> = [some(&h.at), some(&h.by).or(some(&h.agent)), some(&h.rev)]
        .into_iter()
        .flatten()
        .collect();
    let d = app().data();
    let ids: Vec<gtk::Button> = h
        .ids
        .iter()
        .map(|id| {
            let own = id.clone();
            let b = kit::ghost("", id, move || {
                app().select(vec![own.clone()], None);
                app().reveal(&own, Some("graph"));
            });
            kit::name(&b, &tr!("todo-locate", id = id.as_str()));
            b.set_sensitive(d.as_ref().is_some_and(|d| d.has(id)));
            b
        })
        .collect();
    kit::card(&col![8; kit::hint(&by.join(" · ")), kit::text(&words).selectable(), (!ids.is_empty()).then(|| wrap![ids])]).upcast()
}

impl Todo {
    pub fn new() -> Self {
        let review = Review::new();
        let (head, cards, side, other) =
            (Keyed::new(0), Keyed::new(8), Keyed::new(0), Keyed::new(8));
        cards.root.set_hexpand(true);
        let both = row![16; &cards.root];
        let body = kit::beside(&both, &both, &side.root, 320, 1120, 820.0);
        let parts = gtk::Stack::new();
        parts.add_named(&body, Some("list"));
        parts.add_named(&kit::page_body(&other.root, 960), Some("other"));
        parts.set_vexpand(true);
        let pages = gtk::Stack::new();
        pages.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
        pages.add_named(&col![0; &head.root, &parts], Some("list"));
        pages.add_named(&review.root, Some("review"));
        Todo {
            root: pages.clone().upcast(),
            review,
            pages,
            head,
            cards,
            side,
            other,
            parts,
            on_history: Cell::new(false),
            shown: Cell::new(40),
            notes: Default::default(),
            sending: Cell::new(false),
        }
    }
    pub fn toggle(&self, index: usize) -> bool {
        self.pages.visible_child_name().as_deref() == Some("review") && self.review.toggle(index)
    }
    pub fn refresh(&self) {
        let a = app();
        let reviewing = self.review.refresh();
        self.pages
            .set_transition_duration(if kit::motion() { 200 } else { 0 });
        self.pages
            .set_visible_child_name(if reviewing { "review" } else { "list" });
        if reviewing {
            return;
        }
        let todos = a.host.get::<TodoState>("todos").unwrap_or_default();
        let history = self.on_history.get();
        let (strict, team) = (a.strict(), a.team());
        let tasks = a
            .host
            .get::<TasksState>("tasks")
            .map_or(0, |t| t.cards.len());
        let (some, selected) = (todos.items.len(), todos.selected);
        self.head.show(vec![item(
            "head",
            version!(history, some, selected, strict, tasks),
            move || {
                let sub = if history || some == 0 {
                    String::new()
                } else {
                    tr!("todo-selected", selected = selected, total = some)
                };
                let note = (!strict && tasks > 0).then(|| {
                    let on = kit::link(&tr!("todo-strict-on"), || {
                        app().send("setExtension", json!({ "name": "strict", "on": true }))
                    });
                    kit::tip(&on, &tr!("todo-strict-on-tip"));
                    let words = kit::hint(&tr!("todo-strict-tasks", count = tasks));
                    words.set_valign(gtk::Align::Center);
                    wrap![words, on].upcast::<gtk::Widget>()
                });
                let clear =
                    (!history && some > 0).then(|| {
                        let b = kit::ghost("user-trash-symbolic", &tr!("todo-clear"), || {
                            go(clear_all())
                        });
                        kit::tip(&b, &tr!("todo-clear-tip"));
                        b.upcast()
                    });
                let tabs = forms::tabs(
                    &[tr!("todo-tab"), tr!("todo-history-tab")],
                    history as usize,
                    |i| {
                        app().pages().todo.on_history.set(i == 1);
                        kit::later(|| app().pages().todo.refresh());
                    },
                );
                let sub = kit::hint(&sub);
                sub.set_valign(gtk::Align::Center);
                kit::page_head(
                    if history { 960 } else { 1120 },
                    &wrap![tabs, sub, note],
                    clear,
                )
            },
        )]);
        if history {
            self.parts.set_visible_child_name("other");
            return self.show_history();
        }
        if some == 0 {
            self.cards.clear();
            self.notes.borrow_mut().clear();
            self.parts.set_visible_child_name("other");
            return self.other.show(vec![item("empty", version!(0), || {
                let go = kit::secondary("coevon-map-symbolic", &tr!("todo-go-graph"), || {
                    app().go_to("graph")
                });
                kit::empty(
                    "view-list-symbolic",
                    &tr!("todo-empty"),
                    &tr!("todo-empty-said"),
                    Some(go.upcast()),
                    false,
                )
                .upcast()
            })]);
        }
        self.parts.set_visible_child_name("list");
        self.notes
            .borrow_mut()
            .retain(|k, _| todos.items.iter().any(|t| t.key == *k));
        self.cards.show(
            todos
                .items
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let (own, first, last, notes) =
                        (t.clone(), i == 0, i + 1 == some, self.notes.clone());
                    // What is being typed does not make the card anew.
                    let mut seen = t.clone();
                    if t.editable {
                        seen.note.clear();
                        if let Some(b) = &mut seen.basket {
                            b.note.clear();
                        }
                    }
                    item(
                        t.key.clone(),
                        version!(seen, first, last, strict),
                        move || card(&own, first, last, strict, &notes),
                    )
                })
                .collect(),
        );
        for t in &todos.items {
            let area = self.notes.borrow().get(&t.key).cloned();
            if let Some(area) = area.filter(|a| !a.view.has_focus() && a.text() != t.note) {
                area.set_text(&t.note);
            }
        }
        let version = version!(
            todos.selected,
            some,
            todos.split,
            todos.unowned,
            todos.preparing,
            strict,
            team
        );
        self.side.show(vec![item("side", version, move || {
            side(&todos, strict, team)
        })]);
    }

    fn show_history(&self) {
        let Some(d) = app().data() else {
            return self.other.clear();
        };
        let all = &d.doc.history;
        if all.is_empty() {
            return self.other.show(vec![item("empty", version!(1), || {
                kit::empty(
                    "document-open-recent-symbolic",
                    &tr!("todo-history-empty"),
                    &tr!("todo-history-empty-said"),
                    None,
                    false,
                )
                .upcast()
            })]);
        }
        let shown = self.shown.get();
        let mut rows: Vec<Item> = all
            .iter()
            .enumerate()
            .rev()
            .take(shown)
            .map(|(i, h)| {
                let h = h.clone();
                item(format!("h{i}"), version!(h), move || record(&h))
            })
            .collect();
        if all.len() > shown {
            rows.push(item("more", version!(shown), move || {
                kit::ghost("pan-down-symbolic", &tr!("todo-more"), move || {
                    let a = app();
                    let own = &a.pages().todo;
                    own.shown.set(shown + 40);
                    own.refresh();
                })
                .upcast()
            }));
        }
        self.other.show(rows);
    }

    pub fn copy_selected(&self) {
        go(async { app().pages().todo.copy(false).await });
    }
    async fn copy(&self, to_team: bool) {
        let a = app();
        let items: Vec<TodoItem> = a
            .host
            .get::<TodoState>("todos")
            .unwrap_or_default()
            .items
            .into_iter()
            .filter(|t| t.checked)
            .collect();
        let Some(d) = a.data().filter(|_| !items.is_empty()) else {
            return a.message(&tr!("todo-pick-first"), true);
        };
        let n = items.len();
        let (order, ids, said) = if items.iter().any(|t| t.work.is_some()) {
            let Some(order) = a.call("copyTodos", Value::Null).await else {
                return;
            };
            (
                order.as_str().unwrap_or("").to_owned(),
                items.iter().flat_map(targets).collect::<Vec<_>>(),
                tr!("todo-copied", count = n),
            )
        } else {
            let baskets: Vec<Basket> = items
                .into_iter()
                .map(|t| {
                    let ids = targets(&t);
                    t.basket.unwrap_or(Basket {
                        ids,
                        note: t.note,
                        ..Default::default()
                    })
                })
                .collect();
            (
                d.basket_text(&baskets),
                baskets.iter().flat_map(|b| b.ids.clone()).collect(),
                tr!("todo-copied-paste", count = n),
            )
        };
        if to_team {
            if !self.sending.replace(true) {
                team::send(&order).await;
                self.sending.set(false);
            }
            return;
        }
        a.copy_order(
            &order,
            &ids,
            &tr!("todo-order-label", count = n),
            &said,
            &[],
        );
    }
}

async fn clear_all() {
    let a = app();
    let keys: Vec<String> = a
        .host
        .get::<TodoState>("todos")
        .unwrap_or_default()
        .items
        .into_iter()
        .map(|t| t.key)
        .collect();
    if keys.is_empty()
        || !a
            .confirm(
                &tr!("todo-clear-ask"),
                &tr!("todo-clear-said", count = keys.len()),
                &tr!("todo-clear"),
            )
            .await
    {
        return;
    }
    for key in keys.iter().rev() {
        if !a.ask("removeTodo", json!({ "key": key })).await {
            return;
        }
    }
}

/// The repository a moment ago, to see that it is still the one shown.
pub fn repo() -> Option<String> {
    app().host.get::<ProjectState>("project").map(|p| p.repo)
}
