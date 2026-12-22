//! The rows of steps and of interfaces: the same clicks, keys and marks on both pages.

use crate::app::app;
use crate::model::activity::{self, StepRun};
use crate::model::map::MapData;
use crate::paint::{Color, Icon, Palette};
use crate::ui::canvas::icon_name;
use crate::ui::kit;
use crate::ui::style::{self, Hue, Ink};
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{row, tr};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Row {
    pub id: String,
    pub name: String,
    /// Shown above the row, before the first of its group.
    pub head: Option<View>,
    pub version: String,
    pub build: Box<dyn FnOnce() -> View>,
}

pub struct Rows {
    pub root: Scroller,
    list: Stack,
    rows: RefCell<HashMap<String, (String, Bin)>>,
    order: RefCell<Vec<String>>,
    layout: RefCell<String>,
}

impl Rows {
    pub fn new() -> Rc<Self> {
        let list = Stack::down(2);
        kit::margins(&list, 0, 12, 96);
        Rc::new(Rows {
            root: kit::scroll(&list),
            list,
            rows: Default::default(),
            order: Default::default(),
            layout: Default::default(),
        })
    }

    fn row(&self, id: &str) -> Option<Bin> {
        self.rows.borrow().get(id).map(|r| r.1.clone())
    }
    fn focused(&self) -> Option<usize> {
        self.order
            .borrow()
            .iter()
            .position(|i| self.row(i).is_some_and(|r| r.has_focus()))
    }
    /// The arrows move and pick; with the command key they only move, and the space bar then adds one at a time.
    fn key(&self, id: &str, key: Key, m: Mods) -> bool {
        let order = self.order.borrow().clone();
        let Some(at) = order.iter().position(|i| i == id) else {
            return false;
        };
        let to = match key {
            Key::Return if m.control => {
                self.menu(id);
                return true;
            }
            _ if m.control => return false,
            Key::Space => {
                app().click(id, m.shift, m.command || m.option);
                return true;
            }
            _ if m.option => return false,
            Key::Up => at.saturating_sub(1),
            Key::Down => (at + 1).min(order.len() - 1),
            Key::Home => 0,
            Key::End => order.len() - 1,
            Key::Return if !m.command => {
                app().reveal(id, Some("graph"));
                return true;
            }
            _ => return false,
        };
        if let Some(r) = self.row(&order[to]) {
            r.grab_focus();
            kit::into_view(&r);
        }
        if !m.command {
            pick(&order[to], m.shift, false);
        }
        true
    }
    fn menu(&self, id: &str) {
        if let Some(r) = self.row(id) {
            crate::menu::open(id, &r, (48.0, r.height_now() / 2.0));
        }
    }

    pub fn show(self: &Rc<Self>, items: Vec<Row>) {
        let layout = format!(
            "{:?}{}{}",
            items
                .iter()
                .map(|i| (&i.id, i.head.is_some()))
                .collect::<Vec<_>>(),
            crate::tr::current(),
            dark()
        );
        if *self.layout.borrow() != layout {
            // Another map, or other groups: headings belong to a place in the list, so the list is made again.
            *self.layout.borrow_mut() = layout;
            let held = self.focused().map(|i| self.order.borrow()[i].clone());
            self.list.clear_kids();
            self.rows.borrow_mut().clear();
            *self.order.borrow_mut() = items.iter().map(|i| i.id.clone()).collect();
            for i in &items {
                if let Some(h) = &i.head {
                    self.list.append(h);
                }
                let r = Bin::new();
                r.add_class("row-body");
                r.add_class("row-button");
                self.wire(&r, &i.id);
                self.list.append(&r);
                self.rows
                    .borrow_mut()
                    .insert(i.id.clone(), (String::new(), r));
            }
            if let Some(r) = held.and_then(|h| self.row(&h)) {
                kit::later(move || {
                    r.grab_focus();
                });
            }
        }
        let a = app();
        let (picked, looking) = (a.picked.borrow().clone(), activity::view());
        let bright = looking.preview.as_ref().or(picked.highlight.as_ref());
        for i in items {
            let mut rows = self.rows.borrow_mut();
            let Some((version, r)) = rows.get_mut(&i.id) else {
                continue;
            };
            if *version != i.version {
                r.set_child(Some(&(i.build)()));
                *version = i.version;
            }
            let own = picked.set.contains(&i.id);
            r.set_class("picked", own);
            let shown =
                bright.is_none_or(|b| b.contains(&i.id)) || looking.preview.is_none() && own;
            r.set_opacity(if shown { 1.0 } else { 0.38 });
            r.set_name(&i.name);
            objc2_app_kit::NSAccessibility::setAccessibilitySelected(r.ns(), own);
        }
    }
    fn wire(self: &Rc<Self>, r: &Bin, id: &str) {
        let own = id.to_owned();
        let me = r.downgrade();
        r.on_click(move |m, n| {
            if let Some(r) = me.upgrade() {
                r.grab_focus();
            }
            if n == 2 {
                app().reveal(&own, Some("graph"));
            } else if n == 1 {
                pick(&own, m.shift, m.command);
            }
        });
        let (own, me) = (id.to_owned(), r.downgrade());
        r.on_menu(move |x, y| {
            let Some(r) = me.upgrade() else { return false };
            r.grab_focus();
            crate::menu::open(&own, &r, (x, y));
            true
        });
        let (own, list) = (id.to_owned(), Rc::downgrade(self));
        r.on_key(move |k, m| list.upgrade().is_some_and(|l| l.key(&own, k, m)));
    }
    /// Scrolls to a row, once the list has its place.
    pub fn reveal(&self, id: &str) {
        let Some(r) = self.row(id) else { return };
        kit::after(40, move || {
            r.grab_focus();
            kit::into_view(&r);
        });
    }
    pub fn focus(&self) {
        let id = app()
            .picked
            .borrow()
            .focus
            .clone()
            .filter(|i| self.row(i).is_some())
            .or_else(|| self.order.borrow().first().cloned());
        if let Some(r) = id.and_then(|i| self.row(&i)) {
            r.grab_focus();
        }
    }
}

/// Picks a row. What is picked of the other kind stays picked, since both can be part of one change.
fn pick(id: &str, shift: bool, ctrl: bool) {
    let a = app();
    let Some(d) = a.data() else { return };
    if shift || ctrl {
        a.click(id, shift, ctrl);
        return;
    }
    let step = d.is_step(id);
    let mut ids: Vec<String> = a
        .sel()
        .into_iter()
        .filter(|i| d.is_step(i) != step)
        .collect();
    ids.push(id.into());
    a.select(ids, Some(id));
}

pub fn dark() -> bool {
    style::dark()
}
pub fn palette() -> Palette {
    style::palette()
}
/// Words in the colour of a lane.
pub fn colored(words: &str, c: Color, bold: bool) -> Label {
    let l = Label::new("");
    let hex = u32::from_be_bytes([0, c.r, c.g, c.b]);
    l.set_runs(vec![Run {
        words: words.into(),
        bold,
        ink: Some(Ink(Hue::Rgb(hex), 1.0)),
        ..Default::default()
    }]);
    l
}
/// A short state with its picture, in the colour that state has on the map.
pub fn badge(tone: &str, icon: Option<Icon>, words: &str, tip: &str) -> Stack {
    let l = Label::new(words);
    let b = row![4; icon.map(|i| {
        let i = kit::icon(icon_name(i));
        i.set_pixel_size(12);
        i
    }), &l];
    b.add_class("badge");
    b.add_class(&format!(
        "tone-{}",
        if tone.is_empty() { "none" } else { tone }
    ));
    b.set_valign(Align::Start);
    kit::tip(&b, tip);
    b
}
/// How far from the selection this is, along what is being traced.
pub fn hops(id: &str) -> Option<String> {
    let a = app();
    let p = a.picked.borrow();
    p.traced
        .get(id)
        .map(|n| format!("{}{n}", if p.trace == "up" { "↑" } else { "↓" }))
}
pub fn preview_badge(id: &str) -> Option<Stack> {
    let v = activity::view();
    v.preview.as_ref().filter(|p| p.contains(id))?;
    let mark = v.marks.as_ref().and_then(|m| m.get(id).copied());
    let words = mark.map_or_else(|| tr!("graph-preview-reach"), activity::mark_label);
    Some(badge(
        if mark == Some(activity::EXTRA) {
            "stale"
        } else {
            "accent"
        },
        None,
        &words,
        "",
    ))
}
pub fn failed_count(run: &StepRun) -> usize {
    let mut last: HashMap<&str, &str> = HashMap::new();
    for c in &run.checks {
        last.insert(&c.key, &c.result);
    }
    last.values().filter(|r| **r != "通过").count()
}
/// What the page shows of a map: told apart so that a row is made again only when something it says changed.
pub fn serial(d: &MapData) -> (usize, bool) {
    (d.serial, dark())
}
