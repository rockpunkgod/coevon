//! The change order the person writes for what is selected: how to change it, what matters, and a note.

use crate::app::app;
use crate::model::map::{ACTIONS, GOALS, goal_shown};
use crate::ui::kit::{self, LabelExt};
use crate::{col, tr, wrap};
use adw::prelude::*;
use std::cell::{Cell, RefCell};

struct Parts {
    outer: gtk::Expander,
    action: gtk::DropDown,
    goals: Vec<gtk::ToggleButton>,
    note: kit::Area,
    copy: gtk::Button,
    add: gtk::Button,
    preview: gtk::Expander,
    order: gtk::Label,
}

#[derive(Default)]
pub struct Composer {
    parts: RefCell<Option<Parts>>,
    open: Cell<bool>,
    filling: Cell<bool>,
}

impl Composer {
    /// Made again when the language changes; what was written is kept with the map.
    pub fn view(&self) -> gtk::Widget {
        let changed = || {
            let a = app();
            if a.pages().details.composer.filling.get() {
                return false;
            }
            a.save_later();
            true
        };
        let actions: Vec<(String, String)> = ACTIONS
            .iter()
            .map(|k| (k.key.to_owned(), tr!(format!("action-{}", k.key))))
            .collect();
        let action = kit::choice(&actions, "", move |v| {
            if changed() {
                app().state.borrow_mut().action = v;
                app().pages().details.composer.refresh();
            }
        });
        let goals: Vec<gtk::ToggleButton> = GOALS
            .iter()
            .map(|g| {
                let b = gtk::ToggleButton::with_label(&goal_shown(g.0));
                b.add_css_class("pill-tag");
                b.connect_toggled(move |b| {
                    if changed() {
                        let a = app();
                        {
                            let mut s = a.state.borrow_mut();
                            let now: Vec<String> = GOALS
                                .iter()
                                .map(|x| x.0)
                                .filter(|x| {
                                    if *x == g.0 {
                                        b.is_active()
                                    } else {
                                        s.goals.iter().any(|y| y == x)
                                    }
                                })
                                .map(Into::into)
                                .collect();
                            s.goals = now;
                        }
                        a.pages().details.composer.refresh();
                    }
                });
                b
            })
            .collect();
        let note = kit::Area::new("", &tr!("details-what-s-wrong-now"), 92, 220);
        note.on_change(move |words| {
            if changed() {
                app().state.borrow_mut().note = words;
                app().pages().details.composer.refresh();
            }
        });
        let add = kit::primary_slow("list-add-symbolic", &tr!("details-add-do"), || async {
            app().add_to_todo().await
        });
        kit::tip(&add, &tr!("details-add-do-list-hand"));
        let copy = kit::secondary(
            "edit-copy-symbolic",
            &tr!("details-copy-change-order"),
            || app().copy_brief(),
        );
        kit::tip(&copy, &tr!("details-copy-change-order-paste"));
        let order = kit::code("", true).selectable();
        let preview = gtk::Expander::new(Some(&tr!("details-preview-change-order")));
        preview.set_child(Some(&kit::scroll_code(&order, 360)));
        preview.connect_expanded_notify(|_| app().pages().details.composer.refresh());
        let body = col![12; kit::field(&tr!("details-how-change"), &action), col![4; kit::hint(&tr!("details-goals-pick-any")), wrap![goals.clone()]],
            kit::area_field(&tr!("details-notes"), &note), wrap![&add, &copy], &preview];
        action.set_halign(gtk::Align::Fill);
        body.set_margin_top(12);
        let outer = gtk::Expander::new(Some(&tr!("details-write-change-order")));
        outer.set_child(Some(&body));
        outer.set_expanded(self.open.get());
        outer.connect_expanded_notify(|e| app().pages().details.composer.open.set(e.is_expanded()));
        let card = kit::card(&outer);
        card.set_margin_top(16);
        *self.parts.borrow_mut() = Some(Parts {
            outer,
            action,
            goals,
            note,
            copy,
            add,
            preview,
            order,
        });
        self.sync();
        card.upcast()
    }
    /// Shows what is kept with the map.
    pub fn sync(&self) {
        let parts = self.parts.borrow();
        let Some(p) = parts.as_ref() else { return };
        let (action, goals, note) = {
            let a = app();
            let s = a.state.borrow();
            (s.action.clone(), s.goals.clone(), s.note.clone())
        };
        self.filling.set(true);
        let at = ACTIONS.iter().position(|k| k.key == action).unwrap_or(0);
        p.action.set_selected(at as u32);
        for (b, g) in p.goals.iter().zip(GOALS) {
            b.set_active(goals.iter().any(|x| x == g.0));
        }
        p.note.set_text(&note);
        if !note.is_empty() || !goals.is_empty() || at > 0 {
            p.outer.set_expanded(true);
        }
        self.filling.set(false);
        drop(parts);
        self.refresh();
    }
    pub fn refresh(&self) {
        let parts = self.parts.borrow();
        let Some(p) = parts.as_ref() else { return };
        let a = app();
        let sel = a.sel();
        p.copy.set_sensitive(!sel.is_empty());
        p.add
            .set_sensitive(!sel.is_empty() && !p.add.has_css_class("working"));
        if p.preview.is_expanded() {
            let s = a.state.borrow();
            let order = a
                .data()
                .filter(|_| !sel.is_empty())
                .map(|d| d.brief(&sel, &s.action, &s.goals, &s.note, true));
            let order = order.unwrap_or_default();
            if p.order.text() != order {
                p.order.set_text(&order);
            }
        }
    }
}
