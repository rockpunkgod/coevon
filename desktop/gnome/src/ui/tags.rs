//! A subject's parts as a row of tags. One is open at a time, unless the person pins it; a new problem opens its own.

use super::keyed::{Item, Keyed};
use super::kit;
use crate::{col, row, tr};
use adw::prelude::*;
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

pub struct Tag {
    pub id: &'static str,
    pub icon: &'static str,
    pub name: String,
    pub count: String,
    pub tone: &'static str,
    /// Something here needs the person, so it opens once for each new count.
    pub problem: bool,
    pub version: String,
    pub pin_tip: Option<String>,
    /// The heading it stands under, in a list with headings.
    pub group: String,
    pub build: Rc<dyn Fn() -> gtk::Widget>,
}
impl Tag {
    pub fn new(
        id: &'static str,
        icon: &'static str,
        name: String,
        version: String,
        build: impl Fn() -> gtk::Widget + 'static,
    ) -> Self {
        Tag {
            id,
            icon,
            name,
            version,
            count: String::new(),
            tone: "neutral",
            problem: false,
            pin_tip: None,
            group: String::new(),
            build: Rc::new(build),
        }
    }
    pub fn count(mut self, tone: &'static str, words: impl ToString) -> Self {
        (self.tone, self.count) = (tone, words.to_string());
        self
    }
    pub fn problem(mut self, yes: bool) -> Self {
        self.problem = yes;
        self
    }
    pub fn pin_tip(mut self, words: String) -> Self {
        self.pin_tip = Some(words);
        self
    }
    pub fn group(mut self, name: &str) -> Self {
        self.group = name.into();
        self
    }
}

pub struct Tags {
    pub root: gtk::Box,
    bar: gtk::Box,
    sections: Keyed,
    tags: RefCell<Vec<Tag>>,
    buttons: RefCell<Vec<(String, gtk::ToggleButton)>>,
    current: RefCell<Option<String>>,
    pinned: RefCell<HashSet<String>>,
    shown: RefCell<HashSet<String>>,
    subject: RefCell<String>,
    filling: Cell<bool>,
}

impl Tags {
    pub fn new(columns: i32, pinned: &[&str]) -> Rc<Self> {
        let bar = super::layout::flow(8, 8);
        let list = if columns > 1 {
            super::layout::columns(12, columns, 420, false)
        } else {
            col![12]
        };
        let root = col![12; &bar, &list];
        Rc::new(Tags {
            root,
            bar,
            sections: Keyed::with(list),
            tags: Default::default(),
            buttons: Default::default(),
            current: Default::default(),
            pinned: RefCell::new(pinned.iter().map(|p| (*p).to_owned()).collect()),
            shown: Default::default(),
            subject: Default::default(),
            filling: Cell::new(false),
        })
    }
    pub fn show(self: &Rc<Self>, subject: &str, tags: Vec<Tag>, first: Option<&str>) {
        if *self.subject.borrow() != subject {
            *self.subject.borrow_mut() = subject.into();
            *self.current.borrow_mut() = first.map(Into::into);
            self.shown.borrow_mut().clear();
        }
        {
            let mut current = self.current.borrow_mut();
            if current
                .as_ref()
                .is_some_and(|c| tags.iter().all(|t| t.id != c))
            {
                *current = None;
            }
            for t in tags.iter().filter(|t| t.problem) {
                if self
                    .shown
                    .borrow_mut()
                    .insert(format!("{}|{}", t.id, t.count))
                    && !self.pinned.borrow().contains(t.id)
                {
                    *current = Some(t.id.into());
                }
            }
        }
        *self.tags.borrow_mut() = tags;
        self.draw();
    }
    fn is_open(&self, id: &str) -> bool {
        self.current.borrow().as_deref() == Some(id) || self.pinned.borrow().contains(id)
    }
    pub fn toggle(self: &Rc<Self>, index: usize) -> bool {
        let Some(id) = self.tags.borrow().get(index).map(|t| t.id) else {
            return false;
        };
        self.press(id);
        true
    }
    fn press(self: &Rc<Self>, id: &str) {
        let opening = !self.is_open(id);
        self.pinned.borrow_mut().remove(id);
        *self.current.borrow_mut() = opening.then(|| id.into());
        self.draw();
    }
    fn pin(self: &Rc<Self>, id: &str) {
        let was = self.pinned.borrow_mut().remove(id);
        if was {
            *self.current.borrow_mut() = Some(id.into());
        } else {
            self.pinned.borrow_mut().insert(id.into());
            let mut current = self.current.borrow_mut();
            if current.as_deref() == Some(id) {
                *current = None;
            }
        }
        self.draw();
    }

    fn draw(self: &Rc<Self>) {
        self.filling.set(true);
        let tags = self.tags.borrow();
        let ids: Vec<String> = tags.iter().map(|t| t.id.to_owned()).collect();
        let same = self.buttons.borrow().iter().map(|b| &b.0).eq(ids.iter());
        if !same {
            // The keyboard stays on the tag it was on.
            let held = self
                .buttons
                .borrow()
                .iter()
                .find(|b| b.1.has_focus())
                .map(|b| b.0.clone());
            kit::clear(&self.bar);
            let made = tags
                .iter()
                .map(|t| {
                    let b = gtk::ToggleButton::new();
                    b.add_css_class("pill-tag");
                    let (own, id) = (Rc::downgrade(self), t.id);
                    b.connect_toggled(move |_| {
                        if let Some(own) = own.upgrade().filter(|o| !o.filling.get()) {
                            own.press(id);
                        }
                    });
                    self.bar.append(&b);
                    if held.as_deref() == Some(t.id) {
                        let b = b.clone();
                        glib::idle_add_local_once(move || {
                            b.grab_focus();
                        });
                    }
                    (t.id.to_owned(), b)
                })
                .collect();
            *self.buttons.borrow_mut() = made;
        }
        for (i, (t, (_, b))) in tags.iter().zip(self.buttons.borrow().iter()).enumerate() {
            let open = self.is_open(t.id);
            let count = (!t.count.is_empty()).then(|| kit::pill(t.tone, &t.count));
            let arrow = kit::quiet_icon(
                if open {
                    "pan-up-symbolic"
                } else {
                    "pan-down-symbolic"
                },
                12,
            );
            b.set_child(Some(
                &row![6; kit::icon(t.icon), gtk::Label::new(Some(&t.name)), count, arrow],
            ));
            b.set_active(open);
            let does = tr!(if open { "tags-close" } else { "tags-open-2" });
            let hint = if i < 6 {
                tr!("tags-alt", open = does, index = i + 1)
            } else {
                does
            };
            kit::tip(b, &hint);
            let name = if t.count.is_empty() {
                t.name.clone()
            } else {
                format!("{} {}", t.name, t.count)
            };
            b.update_property(&[gtk::accessible::Property::Label(&name)]);
        }
        let open: Vec<Item> = tags
            .iter()
            .filter(|t| self.is_open(t.id))
            .map(|t| {
                let pinned = self.pinned.borrow().contains(t.id);
                let (own, id, name, build) =
                    (Rc::downgrade(self), t.id, t.name.clone(), t.build.clone());
                let tip = if pinned {
                    tr!("tags-unpin", name = t.name.as_str())
                } else {
                    t.pin_tip
                        .clone()
                        .unwrap_or_else(|| tr!("tags-pin-so-stays-open", name = t.name.as_str()))
                };
                super::keyed::item(
                    t.id,
                    format!("{}|{pinned}|{}", crate::tr::current(), t.version),
                    move || {
                        let pin = kit::icon_button("view-pin-symbolic", &tip, move || {
                            if let Some(own) = own.upgrade() {
                                own.pin(id);
                            }
                        });
                        if pinned {
                            pin.add_css_class("accent");
                        }
                        let title = kit::strong(&name);
                        title.set_valign(gtk::Align::Center);
                        kit::inset(&col![8; kit::split(&title, &pin), build()]).upcast()
                    },
                )
            })
            .collect();
        drop(tags);
        self.sections.root.set_visible(!open.is_empty());
        self.sections.show(open);
        self.filling.set(false);
    }
}
