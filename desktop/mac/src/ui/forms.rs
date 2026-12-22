//! Input that is kept as the person goes: notes, a choice with its label, a model's name, the limits of a round. Also the
//! coloured box that says how something stands.

use super::kit::{self, Area, Timer, go};
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{col, row, tr};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

pub type Saving = Pin<Box<dyn Future<Output = bool>>>;

/// How something stands: a colour, a title, a sentence, and more below when there is more.
pub fn banner(tone: &str, title: &str, words: &str, more: Option<View>) -> View {
    let icon = kit::icon(match tone {
        "success" => "checkmark",
        "warn" => "exclamationmark.triangle",
        "danger" => "xmark.octagon",
        _ => "info.circle",
    });
    icon.set_valign(Align::Start);
    icon.set_margin_top(2);
    icon.add_class(kit::tone_class(tone));
    let body = col![6; kit::strong(title), (!words.is_empty()).then(|| kit::text(words)), more];
    body.set_hexpand(true);
    let b = row![12; icon, body];
    b.add_class("banner");
    b.add_class(&format!(
        "banner-{}",
        if tone.is_empty() { "neutral" } else { tone }
    ));
    b.upcast()
}

/// Two or more views of the same thing, one of them shown.
pub fn tabs(words: &[String], current: usize, act: impl Fn(usize) + 'static) -> Segments {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let s = Segments::new(&words);
    s.select(current);
    s.set_halign(Align::Start);
    s.set_valign(Align::Center);
    s.on_pick(act);
    s
}

/// A choice with its label above it. A value that is not on the list is added to it, so nothing is changed by being shown.
pub fn pick(
    label: &str,
    options: Vec<(String, String)>,
    value: &str,
    act: impl Fn(String) + 'static,
) -> Stack {
    let mut options = options;
    if options.iter().all(|o| o.0 != value) {
        options.push((value.into(), value.into()));
    }
    let own = value.to_owned();
    let d = kit::choice(&options, value, move |v| {
        if v != own {
            act(v);
        }
    });
    kit::field(label, &d)
}

/// Keeps what is typed a moment after the last key, and at once when the person goes elsewhere.
pub fn keep(area: &Area, only_on_leave: bool, save: impl Fn(String) -> Saving + 'static) {
    let last = Rc::new(RefCell::new(area.text()));
    let own = area.view.downgrade();
    let now = {
        let last = last.clone();
        let save = Rc::new(save);
        Rc::new(move || {
            let Some(text) = own.upgrade().map(|v| v.text()) else {
                return;
            };
            let before = last.replace(text.clone());
            if before == text {
                return;
            }
            let (last, work) = (last.clone(), save(text));
            go(async move {
                if !work.await {
                    *last.borrow_mut() = before;
                }
            });
        })
    };
    let act = now.clone();
    let soon = Rc::new(Timer::new(500, move || act()));
    let (view, timer) = (area.view.downgrade(), soon.clone());
    area.on_change(move |text| match view.upgrade() {
        Some(v) if v.is_typing() => {
            if !only_on_leave {
                timer.restart();
            }
        }
        _ => *last.borrow_mut() = text,
    });
    let act = now.clone();
    area.view.on_leave(move || {
        soon.stop();
        act();
    });
    area.view.on_gone(move || now());
}

/// A model's name: typed, or picked from the ones the agent's own program lists. A refused name goes back to the one kept.
pub fn model(
    label: &str,
    value: &str,
    known: Vec<String>,
    save: impl Fn(String) -> Saving + 'static,
) -> Stack {
    let e = kit::entry(value, &tr!("review-choose-or-type-model"));
    e.set_width_chars(20);
    let kept = Rc::new(RefCell::new(value.to_owned()));
    let turn = Rc::new(Cell::new(0));
    let send = {
        let e = e.downgrade();
        let save = Rc::new(save);
        Rc::new(move || {
            let Some(e) = e.upgrade() else { return };
            let model = e.text().trim().to_owned();
            if *kept.borrow() == model {
                return;
            }
            let before = kept.replace(model.clone());
            let mine = turn.get() + 1;
            turn.set(mine);
            let (kept, turn, work) = (kept.clone(), turn.clone(), save(model));
            go(async move {
                if !work.await && turn.get() == mine {
                    e.set_text(&before);
                    *kept.borrow_mut() = before;
                }
            });
        })
    };
    let act = send.clone();
    e.connect_activate(move |_| act());
    let act = send.clone();
    e.on_leave(move || act());
    if !known.is_empty() {
        let own = e.downgrade();
        let more = kit::icon_button(
            "chevron.down",
            &tr!("review-choose-or-type-model"),
            move || {
                let Some(e) = own.upgrade() else { return };
                let items = known
                    .iter()
                    .map(|m| {
                        let (own, now, send) = (m.clone(), e.downgrade(), send.clone());
                        kit::item(
                            if e.text() == *m { kit::CHECK } else { "" },
                            m.clone(),
                            move || {
                                if let Some(e) = now.upgrade() {
                                    e.set_text(&own);
                                    send();
                                }
                            },
                        )
                    })
                    .collect();
                kit::menu(&e, None, items);
            },
        );
        e.set_more(&more);
    }
    kit::field(label, &e)
}

/// The most actions and minutes a round may take. Empty is no limit.
#[derive(Clone)]
pub struct Limits {
    pub root: Stack,
    actions: Entry,
    minutes: Entry,
}
pub type Bounds = (Option<i64>, Option<i64>);
impl Limits {
    pub fn new(now: Bounds) -> Self {
        let one = |label: &str, n: Option<i64>| {
            let e = kit::entry(
                &n.map_or(String::new(), |n| n.to_string()),
                &tr!("tasks-no-limit"),
            );
            e.set_max_length(6);
            e.set_width_chars(10);
            e.set_hexpand(false);
            kit::tip(&e, &tr!("tasks-leave-empty-for-no"));
            // Only a number can be written.
            e.connect_changed(|e| {
                let digits: String = e.text().chars().filter(char::is_ascii_digit).collect();
                if digits != e.text() {
                    let e = e.clone();
                    kit::later(move || e.set_text(&digits));
                }
            });
            (kit::field(&tr!(label), &e), e)
        };
        let ((a, actions), (m, minutes)) = (
            one("tasks-most-actions", now.0),
            one("tasks-most-minutes", now.1),
        );
        Limits {
            root: row![12; a, m],
            actions,
            minutes,
        }
    }
    pub fn read(&self) -> Bounds {
        let n = |e: &Entry| e.text().parse::<i64>().ok().filter(|n| *n >= 1);
        (n(&self.actions), n(&self.minutes))
    }
    pub fn set(&self, now: Bounds) {
        for (e, n) in [(&self.actions, now.0), (&self.minutes, now.1)] {
            let text = n.map_or(String::new(), |n| n.to_string());
            if !e.is_typing() && e.text() != text {
                e.set_text(&text);
            }
        }
    }
    pub fn on_change(&self, act: impl Fn() + 'static) {
        let act = Rc::new(act);
        for e in [&self.actions, &self.minutes] {
            let act = act.clone();
            let soon = Timer::new(500, move || act());
            e.connect_changed(move |_| soon.restart());
        }
    }
    pub fn body(b: Bounds) -> Value {
        json!({ "actions": b.0, "minutes": b.1 })
    }
}
