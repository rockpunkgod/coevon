//! What can be done with the steps and interfaces picked on the map, floating above it.

use crate::app::app;
use crate::ui::kit::{self, LabelExt, go};
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{row, tr};
use std::cell::Cell;

pub struct Bar {
    pub root: Revealer,
    label: Label,
    count: Label,
    down: ToggleButton,
    up: ToggleButton,
    require: Button,
    words: Vec<View>,
    row: Stack,
    narrow: Cell<u8>,
}

fn trace(icon: &str, words: &str, direction: &'static str, tip: &str) -> ToggleButton {
    let b = ToggleButton::new();
    b.set_child(Some(&row![6; kit::icon(icon), Label::new(words)]));
    b.add_class("flat");
    kit::tip(&b, tip);
    // The state is the map's, not the button's: it is set again when the map says so.
    b.connect_clicked(move |_| app().set_trace(direction));
    b
}
fn button(icon: &str, words: &str, tip: &str, act: impl Fn() + 'static) -> Button {
    let b = kit::ghost("", "", act);
    b.set_child(Some(&row![6; kit::icon(icon), Label::new(words)]));
    b.set_name(words);
    kit::tip(&b, tip);
    b
}

impl Bar {
    pub fn new() -> Self {
        let label = Label::new("");
        label.add_class("heading");
        label.set_cut(true);
        label.set_max_width_chars(20);
        label.set_margin_start(8);
        let count = kit::hint("").one_line();
        let down = trace(
            "arrow.down",
            &tr!("details-downstream"),
            "down",
            &tr!("details-what-changing-would-reach"),
        );
        let up = trace(
            "arrow.up",
            &tr!("details-upstream"),
            "up",
            &tr!("details-what-depends-on-u"),
        );
        let boundary = button(
            "stethoscope",
            &tr!("boundary-title"),
            &tr!("boundary-select"),
            || crate::pages::signals::show(true),
        );
        let ask = button(
            "bubble.left",
            &tr!("selection-ask-button"),
            &tr!("selection-ask-about-selection-read"),
            || go(async { app().ask_about("Ask").await }),
        );
        let require = button(
            "doc.badge.plus",
            &tr!("selection-raise-requirement"),
            &tr!("selection-raise-requirement-about-selection"),
            || go(async { app().ask_about("Business").await }),
        );
        let add = button(
            "plus",
            &tr!("details-add-do"),
            &tr!("selection-add-do-list-ctrl"),
            || {
                go(async {
                    app().add_to_todo().await;
                })
            },
        );
        let words = [
            down.upcast_ref(),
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
            kit::icon_button("doc.on.doc", &tr!("selection-copy-change-order-ctrl"), || app().copy_brief()),
            kit::icon_button("xmark", &tr!("selection-clear-selection"), || app().clear_selection())];
        row.add_class("floating");
        row.set_name(&tr!("selection-actions-on-selection"));
        let root = Revealer::new();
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
        let room = self.root.parent().map_or(0.0, |p| p.width_now()) - 24.0;
        if room <= 0.0 {
            return;
        }
        for level in 0..3u8 {
            self.words.iter().for_each(|w| w.set_visible(level == 0));
            self.label.set_visible(level < 2);
            self.count
                .set_visible(level < 2 && !self.count.text().is_empty());
            if level == 2 || self.row.widths().1 <= room {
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
