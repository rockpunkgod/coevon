//! What can be done with a step or an interface, wherever it is shown.

use crate::app::app;
use crate::model::map::split_anchor;
use crate::ui::kit::{self, Entry, go};
use crate::ui::view::*;
use crate::{group, tr};

pub fn open(id: &str, on: &impl Part, at: (f64, f64)) {
    let a = app();
    let Some(d) = a.data().filter(|d| d.has(id)) else {
        return;
    };
    if !a.picked.borrow().set.contains(id) {
        a.select(vec![id.into()], Some(id));
    }
    let view = a.view.get();
    let trace = |to: &'static str| {
        move || {
            let a = app();
            if a.picked.borrow().trace != to {
                a.set_trace(to);
            }
        }
    };
    let show = |on: &'static str| {
        let id = id.to_owned();
        move || app().reveal(&id, Some(on))
    };
    let label = d.label(&a.sel());
    let mut m = vec![
        kit::item("arrow.down", tr!("main-trace-downstream"), trace("down")),
        Entry::Keys("D"),
        kit::item("arrow.up", tr!("main-trace-upstream"), trace("up")),
        Entry::Keys("U"),
        Entry::Line,
        kit::item("doc.on.doc", tr!("details-copy-change-order"), || {
            app().copy_brief()
        }),
        Entry::Keys("Ctrl+C"),
        kit::item("plus", tr!("main-add-do-list"), || {
            go(async {
                app().add_to_todo().await;
            })
        }),
        Entry::Keys("Ctrl+Enter"),
        kit::item("doc.on.doc", tr!("main-copy-ids"), move || {
            app().copy_text(&label, &tr!("main-copied", label = label.as_str()))
        }),
    ];
    let own = id.to_owned();
    let assembly = d.doc.sources.as_ref().is_some_and(|s| !s.is_empty());
    if let Some(step) = d.step(id) {
        if assembly && step.from.is_some() {
            m.push(kit::item("pencil", tr!("main-how-use"), move || {
                go(group::edit_plan(own.clone()))
            }));
        } else if !assembly {
            m.push(kit::item(
                "folder.badge.plus",
                tr!("main-add-new-project"),
                move || {
                    let sel = app().sel();
                    go(group::add_to_project(if sel.is_empty() {
                        vec![own.clone()]
                    } else {
                        sel
                    }));
                },
            ));
        }
    }
    let code = d.code_of(id).to_vec();
    if !code.is_empty() {
        let places: Vec<String> = code
            .iter()
            .map(|c| {
                let (file, name) = split_anchor(c);
                let path = d.full_path(&file);
                if name.is_empty() {
                    path
                } else {
                    format!("{path}  {name}")
                }
            })
            .collect();
        let places = places.join("\n");
        m.push(kit::item(
            "doc.on.doc",
            tr!("details-copy-code-location-2"),
            move || app().copy_text(&places, &tr!("details-code-location-copied")),
        ));
        let items = code
            .into_iter()
            .take(12)
            .map(|c| kit::item("", c.clone(), move || app().open_code(&c)))
            .collect();
        m.push(Entry::More {
            text: tr!("main-open-code"),
            items,
        });
    }
    m.push(Entry::Line);
    if d.is_step(id) {
        if view != "flow" {
            m.push(kit::item(
                "list.bullet",
                tr!("main-show-in-flow"),
                show("flow"),
            ));
        }
        if view != "graph" {
            m.push(kit::item(
                "point.3.connected.trianglepath.dotted",
                tr!("main-show-on-map"),
                show("graph"),
            ));
        }
        let own = id.to_owned();
        m.push(kit::item(
            "checkmark.rectangle.stack",
            tr!("main-select-whole-stage"),
            move || app().select_stage(&own),
        ));
        m.push(Entry::Keys("Ctrl+A"));
    } else {
        if view != "modules" {
            m.push(kit::item(
                "puzzlepiece.extension",
                tr!("main-show-in-interfaces"),
                show("modules"),
            ));
        }
        if view != "graph" {
            m.push(kit::item(
                "point.3.connected.trianglepath.dotted",
                tr!("main-show-on-map"),
                show("graph"),
            ));
        }
        let users: Vec<String> = d.users_of(id).iter().map(|u| u.0.clone()).collect();
        if !users.is_empty() {
            m.push(kit::item(
                "checkmark.rectangle.stack",
                tr!("main-select-use", count = users.len()),
                move || app().select(users.clone(), Some(&users[0])),
            ));
        }
    }
    kit::menu(on, Some(at), m);
}
