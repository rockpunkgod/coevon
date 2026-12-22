//! A list that is told what it should show and changes only the rows that differ, so what the person opened, typed or
//! scrolled in the others stays.

use crate::ui::view::*;
use crate::ui::widgets::Stack;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

pub struct Item {
    pub key: String,
    pub version: String,
    pub build: Box<dyn FnOnce() -> View>,
}
pub fn item(
    key: impl Into<String>,
    version: impl Into<String>,
    build: impl FnOnce() -> View + 'static,
) -> Item {
    Item {
        key: key.into(),
        version: version.into(),
        build: Box::new(build),
    }
}

pub struct Keyed {
    pub root: View,
    rows: RefCell<HashMap<String, (String, View)>>,
}

impl Keyed {
    pub fn new(spacing: i32) -> Self {
        Self::with(Stack::down(spacing))
    }
    pub fn with(root: impl Part) -> Self {
        Keyed {
            root: root.upcast(),
            rows: Default::default(),
        }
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
        let mut before: Option<View> = None;
        for i in items {
            let same = rows
                .get(&i.key)
                .filter(|r| r.0 == i.version)
                .map(|r| r.1.clone());
            let widget = same.unwrap_or_else(|| {
                let new = (i.build)();
                if let Some((_, old)) = rows.insert(i.key.clone(), (i.version, new.clone())) {
                    self.root.remove(&old);
                }
                new
            });
            if widget.parent().is_none() || widget.prev_sibling() != before {
                // Taken out first when it is moved, so its new place is counted without it.
                widget.unparent();
                let at = before
                    .as_ref()
                    .and_then(|b| self.root.kids().iter().position(|k| k == b))
                    .map_or(0, |i| i + 1);
                self.root.insert(&widget, at, self.root.ns());
            }
            before = Some(widget);
        }
    }
    pub fn clear(&self) {
        self.rows.borrow_mut().clear();
        self.root.clear_kids();
    }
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
