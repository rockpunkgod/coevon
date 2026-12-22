//! A subject's parts as rows that open in place, any number at a time. Each says its state on the right, so most need no
//! opening. A new problem opens its own row once.

use super::kit::{self, LabelExt};
use super::tags::Tag;
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{col, row, tr};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

struct Row {
    card: Stack,
    head: Button,
    icon: Image,
    arrow: Image,
    name: Label,
    summary: Bin,
    fold: Revealer,
    said: RefCell<String>,
    built: RefCell<Option<String>>,
}
impl Row {
    fn clear(&self) {
        self.fold.set_reveal_child(false);
        self.fold.set_child(None::<&View>);
        self.built.borrow_mut().take();
    }
}

pub struct Sections {
    pub root: Stack,
    rows: RefCell<HashMap<&'static str, Rc<Row>>>,
    headings: RefCell<HashMap<String, Label>>,
    open: RefCell<HashSet<&'static str>>,
    shown: RefCell<HashSet<String>>,
    first: &'static [&'static str],
    items: RefCell<Vec<Tag>>,
    subject: RefCell<Option<String>>,
}

impl Sections {
    /// `first` are open when a new subject is shown.
    pub fn new(first: &'static [&'static str]) -> Rc<Self> {
        Rc::new(Sections {
            root: col![6],
            rows: Default::default(),
            headings: Default::default(),
            open: Default::default(),
            shown: Default::default(),
            first,
            items: Default::default(),
            subject: Default::default(),
        })
    }
    pub fn show(
        self: &Rc<Self>,
        subject: &str,
        next: Vec<Tag>,
        first: Option<&'static str>,
        collapsed: bool,
    ) {
        let fresh = self.subject.borrow().as_deref() != Some(subject);
        {
            let (mut open, mut shown) = (self.open.borrow_mut(), self.shown.borrow_mut());
            if fresh {
                *self.subject.borrow_mut() = Some(subject.into());
                open.clear();
                shown.clear();
                if !collapsed {
                    open.extend(self.first);
                }
                self.rows.borrow().values().for_each(|r| r.clear());
            }
            if let Some(f) = first {
                if shown.insert(format!("first|{f}")) {
                    open.insert(f);
                }
            }
            for t in next.iter().filter(|t| t.problem && !collapsed) {
                if shown.insert(format!("{}|{}", t.id, t.count)) {
                    open.insert(t.id);
                }
            }
        }
        *self.items.borrow_mut() = next;
        self.draw();
    }
    pub fn open(self: &Rc<Self>, id: &str) {
        let Some(id) = self
            .items
            .borrow()
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.id)
        else {
            return;
        };
        let new = self.open.borrow_mut().insert(id);
        if new {
            self.draw();
        }
        let row = self.rows.borrow().get(id).cloned();
        if let Some(r) = row {
            kit::into_view(&r.card);
        }
    }
    pub fn toggle(self: &Rc<Self>, index: usize) -> bool {
        let Some(id) = self.items.borrow().get(index).map(|t| t.id) else {
            return false;
        };
        self.press(id);
        true
    }
    pub fn clear(self: &Rc<Self>) {
        self.subject.borrow_mut().take();
        self.items.borrow_mut().clear();
        self.draw();
    }
    fn press(self: &Rc<Self>, id: &'static str) {
        {
            let mut open = self.open.borrow_mut();
            if !open.insert(id) {
                open.remove(id);
            }
        }
        self.draw();
    }

    fn row(self: &Rc<Self>, id: &'static str) -> Rc<Row> {
        if let Some(r) = self.rows.borrow().get(id) {
            return r.clone();
        }
        let (icon, arrow) = (kit::icon(""), kit::quiet_icon("chevron.down", 14));
        let name = kit::strong("").one_line();
        let summary = Bin::new();
        summary.set_hexpand(true);
        summary.set_halign(Align::End);
        let head = Button::new();
        head.set_child(Some(&row![12; &icon, &name, &summary, &arrow]));
        head.add_class("flat");
        head.add_class("section-head");
        let own = Rc::downgrade(self);
        head.connect_clicked(move |_| {
            if let Some(own) = own.upgrade() {
                own.press(id);
            }
        });
        let fold = Revealer::new();
        let card = col![0; &head, &fold];
        card.add_class("card");
        let r = Rc::new(Row {
            card,
            head,
            icon,
            arrow,
            name,
            summary,
            fold,
            said: Default::default(),
            built: Default::default(),
        });
        self.rows.borrow_mut().insert(id, r.clone());
        r
    }
    fn draw(self: &Rc<Self>) {
        let items = self.items.borrow();
        let mut wanted: Vec<View> = Vec::new();
        let mut group = "";
        for (i, t) in items.iter().enumerate() {
            if !t.group.is_empty() && t.group != group {
                group = &t.group;
                let heading = self
                    .headings
                    .borrow_mut()
                    .entry(t.group.clone())
                    .or_insert_with(|| kit::strong(group))
                    .clone();
                kit::margins(&heading, if wanted.is_empty() { 0 } else { 18 }, 4, 2);
                wanted.push(heading.upcast());
            }
            let r = self.row(t.id);
            self.fill(&r, t, i);
            wanted.push(r.card.clone().upcast());
        }
        let mut at = self.root.first_child();
        while let Some(w) = at {
            at = w.next_sibling();
            if !wanted.contains(&w) {
                self.root.remove(&w);
            }
        }
        for (id, r) in self.rows.borrow().iter() {
            if items.iter().all(|t| t.id != *id) {
                r.clear();
            }
        }
        for (at, w) in wanted.iter().enumerate() {
            if self.root.kids().get(at) != Some(w) {
                w.unparent();
                self.root.insert(w, at, self.root.ns());
            }
        }
    }
    fn fill(&self, r: &Row, t: &Tag, index: usize) {
        let open = self.open.borrow().contains(t.id);
        r.icon.set_icon_name(t.icon);
        r.name.set_text(&t.name);
        r.arrow
            .set_icon_name(if open { "chevron.up" } else { "chevron.down" });
        let said = format!("{}|{}", t.tone, t.count);
        if r.said.replace(said.clone()) != said {
            let words = (!t.count.is_empty()).then(|| {
                let l = if matches!(t.tone, "neutral" | "") {
                    kit::hint(&t.count)
                } else {
                    kit::tone(t.tone, &t.count)
                }
                .one_line();
                l
            });
            r.summary.set_child(words.as_ref());
        }
        let name = if t.count.is_empty() {
            t.name.clone()
        } else {
            format!("{} {}", t.name, t.count)
        };
        r.head.set_name(&name);
        let said = if t.count.is_empty() {
            t.name.clone()
        } else {
            tr!(
                "section-summary",
                name = t.name.as_str(),
                summary = t.count.as_str()
            )
        };
        let does = tr!(if open {
            "section-collapse"
        } else {
            "section-expand"
        });
        kit::tip(
            &r.head,
            &if index < 6 {
                tr!(
                    "section-tip-shortcut",
                    summary = said,
                    action = does,
                    number = index + 1
                )
            } else {
                tr!("section-tip", summary = said, action = does)
            },
        );
        if !open {
            // A closed part holds nothing, so what it shows is made anew when it opens again.
            r.clear();
            return;
        }
        let version = format!("{}|{}", crate::tr::current(), t.version);
        if r.built.borrow().as_ref() != Some(&version) || r.fold.child().is_none() {
            *r.built.borrow_mut() = Some(version);
            let body = (t.build)();
            let inside = col![0; body];
            inside.add_class("section-body");
            r.fold.set_child(Some(&col![0; kit::separator(), inside]));
        }
        r.fold.set_reveal_child(true);
    }
}
