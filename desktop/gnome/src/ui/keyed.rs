//! A list that is told what it should show and changes only the rows that differ, so what the person opened, typed or
//! scrolled in the others stays.

use super::kit;
use gtk::glib;
use adw::prelude::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

pub struct Item {
    pub key: String,
    pub version: String,
    pub build: Box<dyn FnOnce() -> gtk::Widget>,
}
pub fn item(key: impl Into<String>, version: impl Into<String>, build: impl FnOnce() -> gtk::Widget + 'static) -> Item {
    Item { key: key.into(), version: version.into(), build: Box::new(build) }
}

pub struct Keyed {
    pub root: gtk::Box,
    rows: RefCell<HashMap<String, (String, gtk::Widget)>>,
    lights: Option<fn(&str) -> bool>,
}

impl Keyed {
    pub fn new(spacing: i32) -> Self {
        Self::with(gtk::Box::new(gtk::Orientation::Vertical, spacing))
    }
    pub fn with(root: gtk::Box) -> Self {
        Keyed { root, rows: Default::default(), lights: None }
    }
    /// Rows whose change is worth a glance are lit for a moment.
    pub fn lit(mut self, when: fn(&str) -> bool) -> Self {
        self.lights = Some(when);
        self
    }
    pub fn show(&self, items: Vec<Item>) {
        let mut rows = self.rows.borrow_mut();
        let keep: HashSet<String> = items.iter().map(|i| i.key.clone()).collect();
        rows.retain(|key, row| {
            let kept = keep.contains(key);
            if !kept {
                self.root.remove(&row.1);
            }
            kept
        });
        let mut before: Option<gtk::Widget> = None;
        for i in items {
            let same = rows.get(&i.key).filter(|r| r.0 == i.version).map(|r| r.1.clone());
            let widget = same.unwrap_or_else(|| {
                let new = (i.build)();
                if let Some((_, old)) = rows.insert(i.key.clone(), (i.version, new.clone())) {
                    self.root.remove(&old);
                    if self.lights.is_some_and(|f| f(&i.key)) {
                        light(&new);
                    }
                }
                new
            });
            if widget.parent().is_none() {
                self.root.insert_child_after(&widget, before.as_ref());
            } else if widget.prev_sibling() != before {
                self.root.reorder_child_after(&widget, before.as_ref());
            }
            before = Some(widget);
        }
    }
    pub fn clear(&self) {
        self.rows.borrow_mut().clear();
        kit::clear(&self.root);
    }
    pub fn get(&self, key: &str) -> Option<gtk::Widget> {
        self.rows.borrow().get(key).map(|r| r.1.clone())
    }
}

pub fn light(widget: &gtk::Widget) {
    if !kit::motion() {
        return;
    }
    widget.add_css_class("lit");
    let widget = widget.downgrade();
    glib::timeout_add_local_once(Duration::from_millis(700), move || {
        if let Some(w) = widget.upgrade() {
            w.remove_css_class("lit");
        }
    });
}

/// What a row is made from, as one word to compare.
#[macro_export]
macro_rules! version {
    ($($part:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut v = String::from($crate::tr::current());
        $({ use std::fmt::Write; let _ = write!(v, "|{:?}", $part); })*
        v
    }};
}
