//! The rows of steps and of interfaces: the same clicks, keys and marks on both pages.

use crate::app::app;
use crate::model::activity::{self, StepRun};
use crate::model::map::MapData;
use crate::paint::{Color, Icon, Palette};
use crate::ui::canvas::icon_name;
use crate::ui::kit;
use crate::{row, tr};
use adw::prelude::*;
use gtk::{gdk, glib};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

pub struct Row {
    pub id: String,
    pub name: String,
    /// Shown above the row, before the first of its group.
    pub head: Option<gtk::Widget>,
    pub version: String,
    pub build: Box<dyn FnOnce() -> gtk::Widget>,
}

pub struct Rows {
    pub root: gtk::ScrolledWindow,
    list: gtk::ListBox,
    rows: RefCell<HashMap<String, (String, gtk::ListBoxRow)>>,
    order: RefCell<Vec<String>>,
    layout: RefCell<String>,
    heads: Rc<RefCell<HashMap<String, gtk::Widget>>>,
}

impl Rows {
    pub fn new() -> Rc<Self> {
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.add_css_class("rows");
        kit::margins(&list, 0, 12, 96);
        let own = Rc::new(Rows {
            root: kit::scroll(&list),
            list,
            rows: Default::default(),
            order: Default::default(),
            layout: Default::default(),
            heads: Default::default(),
        });
        let heads = own.heads.clone();
        own.list.set_header_func(move |r, _| {
            r.set_header(heads.borrow().get(r.widget_name().as_str()))
        });
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&own);
        keys.connect_key_pressed(move |_, key, _, state| match weak.upgrade() {
            Some(own) if own.key(key, state) => glib::Propagation::Stop,
            _ => glib::Propagation::Proceed,
        });
        own.list.add_controller(keys);
        own
    }

    fn focused(&self) -> Option<usize> {
        let at = self
            .list
            .focus_child()?
            .downcast::<gtk::ListBoxRow>()
            .ok()?;
        self.order
            .borrow()
            .iter()
            .position(|i| *i == at.widget_name())
    }
    /// The arrows move and pick; with Ctrl they only move, and the space bar then adds one at a time.
    fn key(&self, key: gdk::Key, state: gdk::ModifierType) -> bool {
        let Some(at) = self.focused() else {
            return false;
        };
        let (shift, ctrl) = (
            state.contains(gdk::ModifierType::SHIFT_MASK),
            state.contains(gdk::ModifierType::CONTROL_MASK),
        );
        if state.contains(gdk::ModifierType::ALT_MASK) {
            return false;
        }
        let order = self.order.borrow().clone();
        let to = match key {
            gdk::Key::Up => at.saturating_sub(1),
            gdk::Key::Down => (at + 1).min(order.len() - 1),
            gdk::Key::Home => 0,
            gdk::Key::End => order.len() - 1,
            gdk::Key::space => {
                app().click(&order[at], shift, ctrl);
                return true;
            }
            gdk::Key::Return | gdk::Key::KP_Enter if !ctrl => {
                app().reveal(&order[at], Some("graph"));
                return true;
            }
            gdk::Key::Menu => {
                self.menu(&order[at]);
                return true;
            }
            gdk::Key::F10 if shift => {
                self.menu(&order[at]);
                return true;
            }
            _ => return false,
        };
        let row = self.rows.borrow().get(&order[to]).map(|r| r.1.clone());
        if let Some(r) = row {
            r.grab_focus();
        }
        if !ctrl {
            pick(&order[to], shift, false);
        }
        true
    }
    fn menu(&self, id: &str) {
        let row = self.rows.borrow().get(id).map(|r| r.1.clone());
        if let Some(r) = row {
            crate::menu::open(id, &r, (48.0, r.height() as f64 / 2.0));
        }
    }

    pub fn show(&self, items: Vec<Row>) {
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
            self.list.remove_all();
            self.rows.borrow_mut().clear();
            *self.order.borrow_mut() = items.iter().map(|i| i.id.clone()).collect();
            *self.heads.borrow_mut() = items
                .iter()
                .filter_map(|i| Some((i.id.clone(), i.head.clone()?)))
                .collect();
            for i in &items {
                let r = gtk::ListBoxRow::new();
                r.set_widget_name(&i.id);
                self.wire(&r, &i.id);
                self.list.append(&r);
                self.rows
                    .borrow_mut()
                    .insert(i.id.clone(), (String::new(), r));
            }
            if let Some(r) = held.and_then(|h| self.rows.borrow().get(&h).map(|r| r.1.clone())) {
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
            if own {
                r.add_css_class("picked")
            } else {
                r.remove_css_class("picked")
            }
            let shown =
                bright.is_none_or(|b| b.contains(&i.id)) || looking.preview.is_none() && own;
            r.set_opacity(if shown { 1.0 } else { 0.38 });
            r.update_property(&[gtk::accessible::Property::Label(&i.name)]);
            r.update_state(&[gtk::accessible::State::Selected(Some(own))]);
        }
    }
    fn wire(&self, r: &gtk::ListBoxRow, id: &str) {
        let press = gtk::GestureClick::new();
        press.set_button(0);
        let own = id.to_owned();
        press.connect_pressed(move |g, n, x, y| {
            let Some(r) = g.widget() else { return };
            r.grab_focus();
            let s = g.current_event_state();
            if g.current_button() == gdk::BUTTON_SECONDARY {
                crate::menu::open(&own, &r, (x, y));
            } else if g.current_button() == gdk::BUTTON_PRIMARY {
                if n == 2 {
                    app().reveal(&own, Some("graph"));
                } else if n == 1 {
                    pick(
                        &own,
                        s.contains(gdk::ModifierType::SHIFT_MASK),
                        s.contains(gdk::ModifierType::CONTROL_MASK),
                    );
                }
            }
        });
        r.add_controller(press);
    }
    /// Scrolls to a row, once the list has its place.
    pub fn reveal(&self, id: &str) {
        let Some(r) = self.rows.borrow().get(id).map(|r| r.1.clone()) else {
            return;
        };
        glib::timeout_add_local_once(Duration::from_millis(40), move || {
            r.grab_focus();
            kit::into_view(&r);
        });
    }
    pub fn focus(&self) {
        let a = app();
        let id = a
            .picked
            .borrow()
            .focus
            .clone()
            .or_else(|| self.order.borrow().first().cloned());
        let r = id
            .and_then(|i| self.rows.borrow().get(&i).map(|r| r.1.clone()))
            .or_else(|| self.list.row_at_index(0));
        if let Some(r) = r {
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
    adw::StyleManager::default().is_dark()
}
pub fn palette() -> Palette {
    let color = |name: &str| {
        let (c, part) = (app().color(name), |v: f32| (v * 255.0).round() as u8);
        Color {
            r: part(c.red()),
            g: part(c.green()),
            b: part(c.blue()),
            a: 255,
        }
    };
    Palette::new(dark(), color("accent_bg_color"), color("accent_color"))
}
pub fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}
/// Words in the colour of a lane.
pub fn colored(words: &str, c: Color, bold: bool) -> gtk::Label {
    let l = gtk::Label::new(None);
    let weight = if bold { " weight=\"bold\"" } else { "" };
    l.set_markup(&format!(
        "<span foreground=\"{}\"{weight}>{}</span>",
        hex(c),
        glib::markup_escape_text(words)
    ));
    l
}
/// A short state with its picture, in the colour that state has on the map.
pub fn badge(tone: &str, icon: Option<Icon>, words: &str, tip: &str) -> gtk::Box {
    let l = gtk::Label::new(Some(words));
    let b = row![4; icon.map(|i| {
        let i = kit::icon(icon_name(i));
        i.set_pixel_size(12);
        i
    }), &l];
    b.add_css_class("badge");
    b.add_css_class(&format!(
        "tone-{}",
        if tone.is_empty() { "none" } else { tone }
    ));
    b.set_valign(gtk::Align::Start);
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
pub fn preview_badge(id: &str) -> Option<gtk::Box> {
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
