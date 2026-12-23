//! What can be done with the steps and interfaces picked on the map, floating above it.

use crate::app::app;
use crate::ui::kit::{self, LabelExt, go};
use crate::{row, tr};
use adw::prelude::*;
use gtk::{Align, pango};
use std::cell::Cell;

pub struct Bar {
    pub root: gtk::Revealer,
    label: gtk::Label,
    count: gtk::Label,
    down: gtk::ToggleButton,
    up: gtk::ToggleButton,
    require: gtk::Button,
    words: Vec<gtk::Widget>,
    row: gtk::Box,
    narrow: Cell<u8>,
}

fn trace(icon: &str, words: &str, direction: &'static str, tip: &str) -> gtk::ToggleButton {
    let b = gtk::ToggleButton::new();
    b.set_child(Some(
        &row![6; kit::icon(icon), gtk::Label::new(Some(words))],
    ));
    b.add_css_class("flat");
    kit::tip(&b, tip);
    // The state is the map's, not the button's: it is set again when the map says so.
    b.connect_clicked(move |_| app().set_trace(direction));
    b
}
fn button(icon: &str, words: &str, tip: &str, act: impl Fn() + 'static) -> gtk::Button {
    let b = kit::ghost("", "", act);
    b.set_child(Some(
        &row![6; kit::icon(icon), gtk::Label::new(Some(words))],
    ));
    b.update_property(&[gtk::accessible::Property::Label(words)]);
    kit::tip(&b, tip);
    b
}

impl Bar {
    pub fn new() -> Self {
        let label = gtk::Label::new(None);
        label.add_css_class("heading");
        label.set_ellipsize(pango::EllipsizeMode::End);
        label.set_max_width_chars(20);
        label.set_margin_start(8);
        let count = kit::hint("").one_line();
        let down = trace(
            "go-down-symbolic",
            &tr!("details-downstream"),
            "down",
            &tr!("details-what-changing-would-reach"),
        );
        let up = trace(
            "go-up-symbolic",
            &tr!("details-upstream"),
            "up",
            &tr!("details-what-depends-on-u"),
        );
        let boundary = button(
            "applications-engineering-symbolic",
            &tr!("boundary-title"),
            &tr!("boundary-select"),
            || crate::pages::signals::show(true),
        );
        let ask = button(
            "chat-message-new-symbolic",
            &tr!("selection-ask-button"),
            &tr!("selection-ask-about-selection-read"),
            || go(async { app().ask_about("Ask").await }),
        );
        let require = button(
            "document-new-symbolic",
            &tr!("selection-raise-requirement"),
            &tr!("selection-raise-requirement-about-selection"),
            || go(async { app().ask_about("Business").await }),
        );
        let add = button(
            "list-add-symbolic",
            &tr!("details-add-do"),
            &tr!("selection-add-do-list-ctrl"),
            || {
                go(async {
                    app().add_to_todo().await;
                })
            },
        );
        let words = [
            down.upcast_ref::<gtk::Widget>(),
            up.upcast_ref(),
            boundary.upcast_ref(),
            ask.upcast_ref(),
            require.upcast_ref(),
            add.upcast_ref(),
        ]
        .iter()
        .filter_map(|b| b.first_child()?.last_child())
        .collect();
        let row = row![2; &label, &count, &down, &up, &boundary, &ask, &require, &add,
            kit::icon_button("edit-copy-symbolic", &tr!("selection-copy-change-order-ctrl"), || app().copy_brief()),
            kit::icon_button("window-close-symbolic", &tr!("selection-clear-selection"), || app().clear_selection())];
        row.add_css_class("hover-bar");
        row.update_property(&[gtk::accessible::Property::Label(&tr!(
            "selection-actions-on-selection"
        ))]);
        let root = gtk::Revealer::new();
        root.set_transition_type(gtk::RevealerTransitionType::SlideUp);
        root.set_transition_duration(180);
        root.set_child(Some(&row));
        root.set_halign(Align::Center);
        root.set_valign(Align::End);
        Bar {
            root,
            label,
            count,
            down,
            up,
            require,
            words,
            row,
            narrow: Cell::new(9),
        }
    }
    /// Its words go first when there is little room, then the selection's name.
    pub fn fit(&self) {
        let room = self.root.parent().map_or(0, |p| p.width()) - 24;
        if room <= 0 {
            return;
        }
        for level in 0..3u8 {
            self.words.iter().for_each(|w| w.set_visible(level == 0));
            self.label.set_visible(level < 2);
            self.count
                .set_visible(level < 2 && !self.count.text().is_empty());
            if level == 2 || self.row.measure(gtk::Orientation::Horizontal, -1).1 <= room {
                self.narrow.set(level);
                return;
            }
        }
    }
    pub fn refresh(&self, on_map: bool) {
        let a = app();
        let p = a.picked.borrow().clone();
        let open = on_map && !p.sel.is_empty();
        if open {
            self.label
                .set_text(&a.data().map(|d| d.label(&p.sel)).unwrap_or_default());
            self.count.set_text(&if p.sel.len() > 1 {
                tr!("tasks-text-9", count = p.sel.len())
            } else {
                String::new()
            });
            self.down.set_active(p.trace == "down");
            self.up.set_active(p.trace == "up");
            self.require.set_visible(a.strict());
            self.fit();
        }
        self.root.set_reveal_child(open);
        self.root.set_can_target(open);
    }
}
