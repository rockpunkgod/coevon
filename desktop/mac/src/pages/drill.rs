//! Below the map: the functions of a step, a stage, a file or an interface as cards, with the calls between them.

use crate::app::app;
use crate::drill::{self as shared, CARD_W, Card, Dash, Look, Scene, To};
use crate::json::Take;
use crate::model::activity::text;
use crate::model::map::Basket;
use crate::paint::Rect;
use crate::ui::canvas::Halo;
use crate::ui::kit::{self, LabelExt, go};
use crate::ui::style;
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{col, tr, version};
use objc2_app_kit::NSBezierPath;
use objc2_foundation::NSPoint;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Drill {
    pub root: Stack,
    crumbs: Flow,
    body: Pages,
    state: Bin,
    scroll: Scroller,
    surface: Fixed,
    lines: Canvas,
    halo: Rc<Halo>,
    legend: Label,
    path: RefCell<Vec<Value>>,
    map: RefCell<Option<String>>,
    shown: RefCell<String>,
    place: RefCell<String>,
    layer: RefCell<Option<Value>>,
    scene: Rc<RefCell<Scene>>,
    cards: RefCell<HashMap<String, View>>,
    summary: RefCell<String>,
    labels: RefCell<Vec<String>>,
}

fn draw_lines(scene: &Scene) {
    style::Ink(style::Hue::Text, 0.45).color().setStroke();
    for (from, to, dash) in &scene.lines {
        let dx = ((to.x - from.x).abs() / 2.0).max(24.0);
        let b = NSBezierPath::bezierPath();
        b.moveToPoint(NSPoint::new(from.x, from.y));
        b.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(to.x, to.y),
            NSPoint::new(from.x + dx, from.y),
            NSPoint::new(to.x - dx, to.y),
        );
        b.setLineWidth(1.3);
        let pattern = match dash {
            Dash::Solid => None,
            Dash::Handoff => Some([5.0, 4.0]),
            Dash::Guess => Some([1.5, 4.0]),
        };
        if let Some(p) = pattern {
            // SAFETY: the pattern has the two lengths it is said to have, and is copied.
            unsafe { b.setLineDash_count_phase(p.as_ptr(), 2, 0.0) };
        }
        b.stroke();
    }
}

impl Drill {
    pub fn new() -> Rc<Self> {
        let scene: Rc<RefCell<Scene>> = Default::default();
        let own = scene.clone();
        let lines = Canvas::new(move |_, _, _| draw_lines(&own.borrow()));
        lines.set_can_target(false);
        let halo = Halo::new();
        // The cards run from callers to what they call, left to right in every language.
        let surface = Fixed::new();
        let scroll = Scroller::new(true, true);
        scroll.zooms(0.4, 2.0);
        scroll.set_child(&surface);
        scroll.set_vexpand(true);
        let state = Bin::new();
        let body = Pages::new();
        body.add_named(&scroll, Some("cards"));
        body.add_named(&state, Some("state"));
        let crumbs = Flow::new(2, 2);
        kit::margins(&crumbs, 4, 12, 4);
        let legend = kit::hint("");
        kit::margins(&legend, 4, 16, 8);
        let d = Rc::new(Drill {
            root: col![0; &crumbs, &body, &legend],
            crumbs,
            body,
            state,
            scroll,
            surface,
            lines,
            halo,
            legend,
            path: Default::default(),
            map: Default::default(),
            shown: Default::default(),
            place: Default::default(),
            layer: Default::default(),
            scene,
            cards: Default::default(),
            summary: Default::default(),
            labels: Default::default(),
        });
        let own = Rc::downgrade(&d);
        d.surface.on_scroll(move |_, dy, _, _, m, fine| {
            let Some(d) = own.upgrade().filter(|_| m.command) else {
                return false;
            };
            d.scroll.set_zoom(
                (d.scroll.zoom() * (dy * if fine { 0.01 } else { 0.12 }).exp()).clamp(0.4, 2.0),
            );
            true
        });
        d
    }

    // ------------------------------------------------------------ where it is

    pub fn inside(&self) -> bool {
        !self.path.borrow().is_empty()
    }
    /// The step or interface that is open here.
    pub fn is_at(&self, id: &str) -> bool {
        self.path
            .borrow()
            .last()
            .is_some_and(|t| matches!(text(t, "kind"), "step" | "module") && text(t, "id") == id)
    }
    /// What is shown now, while the page below the map is the one in view.
    pub fn layer(&self) -> Option<Value> {
        self.layer
            .borrow()
            .clone()
            .filter(|_| self.inside() && app().view.get() == "graph")
    }
    pub fn title(&self) -> String {
        self.labels
            .borrow()
            .last()
            .cloned()
            .unwrap_or_else(|| tr!("nav-graph"))
    }
    pub fn summary(&self) -> String {
        self.summary.borrow().clone()
    }
    pub fn enter(&self, id: &str) {
        let a = app();
        let Some(d) = a.data() else { return };
        // Another folder of an overview opens as a project of its own.
        if a.project()
            .is_some_and(|p| p.map_state.is_some_and(|m| m.overview.is_some()))
        {
            crate::entry::open_folder(crate::entry::overview_folders(id).unwrap_or_default());
            return;
        }
        if let Some(target) = shared::target_of(&d, id) {
            self.path.borrow_mut().clear();
            self.open(target);
        }
    }
    pub fn open(&self, target: Value) {
        let a = app();
        if a.data().is_none() {
            return;
        }
        if self.path.borrow().len() >= 64 {
            a.message(&tr!("drillin-path-too-long-click"), false);
            return;
        }
        self.path.borrow_mut().push(target);
        if a.view.get() != "graph" {
            a.go_to("graph");
        }
        self.send();
    }
    pub fn to(&self, depth: usize) {
        if depth < self.path.borrow().len() {
            self.path.borrow_mut().truncate(depth);
            self.send();
        }
    }
    pub fn up(&self) {
        let deep = self.path.borrow().len();
        self.to(deep.saturating_sub(1));
    }
    pub fn leave(&self) {
        self.to(0);
    }
    fn sibling(&self, step: &str) {
        if let Some(last) = self.path.borrow_mut().last_mut() {
            *last = json!({ "kind": "step", "id": step });
        }
        self.send();
    }
    pub fn to_function(&self, step: &str, file: &str, name: &str, line: i32) {
        let Some(d) = app().data().filter(|d| d.is_step(step)) else {
            return;
        };
        self.path.borrow_mut().clear();
        self.path.borrow_mut().extend(shared::target_of(&d, step));
        self.open(json!({ "kind": "function", "file": file, "name": name, "line": line }));
    }
    fn send(&self) {
        let a = app();
        let path = self.path.borrow().clone();
        if path.is_empty() {
            a.pages().graph.focus_map_soon();
        }
        a.send("drill", json!({ "path": path }));
        a.refresh();
    }
    /// Another map: what was open belongs to the one before.
    pub fn for_map(&self, map: Option<&str>) {
        let map = map.map(str::to_owned);
        if self.map.replace(map.clone()) != map {
            self.path.borrow_mut().clear();
        }
    }
    /// The service answered. After it was started again it has forgotten where this was, and is asked again.
    pub fn changed(&self) {
        if self.inside() && !app().host.raw("drill").is_object() {
            let path = self.path.borrow().clone();
            app().send("drill", json!({ "path": path }));
        }
    }

    // ------------------------------------------------------------ showing it

    pub fn refresh(self: &Rc<Self>) {
        let a = app();
        let raw = a.host.raw("drill");
        if !self.inside() || !raw.is_object() {
            return;
        }
        let key = version!(raw, a.data().map(|d| d.serial));
        if self.shown.replace(key.clone()) == key {
            return;
        }
        let labels: Vec<String> = Vec::<Value>::take(raw["path"].clone())
            .iter()
            .map(|p| text(p, "label").to_owned())
            .collect();
        self.show_path(&labels);
        *self.labels.borrow_mut() = labels;
        let reading = text(&raw, "state") == "reading";
        if raw["layer"].is_object() {
            self.render(&raw["layer"]);
            let mut said = self.scene.borrow().summary.clone();
            if reading {
                said += &tr!("drill-reading-code-again");
            }
            *self.summary.borrow_mut() = said;
        } else {
            self.show_state(&raw);
        }
    }
    fn show_path(self: &Rc<Self>, labels: &[String]) {
        kit::clear(&self.crumbs);
        self.crumbs.set_name(&tr!("drill-where-you-are"));
        let all: Vec<String> = [tr!("nav-graph")]
            .into_iter()
            .chain(labels.iter().cloned())
            .collect();
        for (i, l) in all.iter().enumerate() {
            if i > 0 {
                self.crumbs.append(&kit::quiet_icon("chevron.right", 12));
            }
            let own = Rc::downgrade(self);
            let b = kit::ghost("", l, move || {
                if let Some(d) = own.upgrade() {
                    d.to(i);
                }
            });
            if i + 1 == all.len() {
                b.add_class("heading");
            }
            self.crumbs.append(&b);
        }
    }
    fn show_state(&self, raw: &Value) {
        self.layer.borrow_mut().take();
        self.place.borrow_mut().clear();
        self.legend.set_visible(false);
        let problem = text(raw, "problem");
        let shown = if problem.is_empty() {
            *self.summary.borrow_mut() = tr!("drill-reading-code");
            let s = Spinner::new();
            s.set_size_request(32, 32);
            s.start();
            let b = col![12; s, kit::strong(&tr!("changes-reading")).centered(), kit::hint(&tr!("drill-first-time-takes-few")).centered()];
            b.set_valign(Align::Center);
            b
        } else {
            *self.summary.borrow_mut() = tr!("drill-couldn-t-read-level");
            let retry = (text(raw, "state") == "failed").then(|| {
                kit::primary("arrow.clockwise", &tr!("drill-try-again"), || {
                    app().send("drillRetry", Value::Null)
                })
                .upcast()
            });
            kit::empty(
                "xmark.octagon",
                &tr!("drill-couldn-t-read-level"),
                problem,
                retry,
                false,
            )
        };
        self.state.set_child(Some(&shown));
        self.body.set_visible_child_name("state");
    }

    fn render(self: &Rc<Self>, layer: &Value) {
        let d = app().data();
        let scene = shared::scene(layer, d.as_deref());
        let here = format!("{}|{}", text(layer, "kind"), self.labels.borrow().join("/"));
        let same = self.place.replace(here.clone()) == here;
        let held = same
            .then(|| {
                self.cards
                    .borrow()
                    .iter()
                    .find(|c| c.1.has_focus())
                    .map(|c| c.0.clone())
            })
            .flatten();
        while let Some(c) = self.surface.first_child() {
            self.surface.remove(&c);
        }
        self.lines
            .set_size_request(scene.width as i32, scene.height as i32);
        self.halo
            .root
            .set_size_request(scene.width as i32, scene.height as i32);
        self.surface.put(&self.lines, 0.0, 0.0);
        let mut cards = HashMap::new();
        let mut first = None;
        for c in &scene.cards {
            let w = self.card(c);
            self.surface.put(&w, c.r.x, c.r.y);
            if first.is_none() && w.is_focusable() {
                first = Some(w.clone());
            }
            cards.insert(c.key.clone(), w);
        }
        self.surface.put(&self.halo.root, 0.0, 0.0);
        let rings: Vec<Rect> = scene
            .cards
            .iter()
            .filter(|c| c.working)
            .map(|c| c.r)
            .collect();
        self.legend.set_text(&scene.legend);
        self.legend.set_visible(true);
        let scene_size = (scene.width, scene.height);
        *self.scene.borrow_mut() = scene;
        *self.layer.borrow_mut() = Some(layer.clone());
        self.halo.show(rings);
        self.lines.queue_draw();
        self.surface
            .set_size_request(scene_size.0 as i32, scene_size.1 as i32);
        if !same {
            self.scroll.set_zoom(1.0);
        }
        self.body.set_visible_child_name("cards");
        let focus = held
            .and_then(|k| cards.get(&k).cloned())
            .or(first.filter(|_| !same));
        *self.cards.borrow_mut() = cards;
        if !same {
            self.scroll.go_to_start();
        }
        if let Some(w) = focus {
            kit::later(move || {
                w.grab_focus();
            });
        }
    }
    fn card(self: &Rc<Self>, c: &Card) -> View {
        let one = |l: Label| {
            l.set_wrap(false);
            l.set_cut(true);
            l
        };
        match c.look {
            Look::Heading => {
                let l = one(kit::strong(&c.title));
                l.set_size_request(CARD_W as i32, -1);
                l.set_max_width_chars(1);
                kit::tip(&l, &c.title);
                l.upcast()
            }
            Look::Hint => {
                let l = kit::hint(&c.title);
                l.set_size_request(CARD_W as i32, -1);
                l.set_max_width_chars(1);
                l.upcast()
            }
            _ => {
                let own = Rc::downgrade(self);
                let to = c.to.clone();
                let inside = c.inside.clone();
                let b = Button::new();
                b.connect_clicked(move |b| {
                    let Some(d) = own.upgrade() else { return };
                    if !inside.is_empty() {
                        d.unfold(b, &inside);
                        return;
                    }
                    match &to {
                        To::Into(t) => d.open(t.clone()),
                        To::Sibling(id) => d.sibling(id),
                        To::Module(id) => {
                            if let Some(t) = app().data().and_then(|m| shared::target_of(&m, id)) {
                                d.open(t);
                            }
                        }
                        To::Nowhere => {}
                    }
                });
                let sub = |t: &str| (!t.is_empty()).then(|| one(kit::hint(t)));
                let words = col![2; one(kit::strong(&c.title)), sub(&c.sub), sub(&c.detail)];
                words.set_valign(Align::Center);
                b.set_child(Some(&words));
                b.set_size_request(CARD_W as i32, c.r.h as i32);
                b.add_class("function");
                match c.look {
                    Look::Center => b.add_class("center"),
                    Look::Gone => b.add_class("gone"),
                    Look::Link | Look::Folded => b.add_class("flat"),
                    _ => {}
                }
                if c.changed {
                    b.add_class("changed");
                }
                // The ellipsis needs a width that does not grow with the words.
                let mut l = words.first_child();
                while let Some(w) = l {
                    if let Some(l) = w.downcast_ref::<Label>() {
                        l.set_max_width_chars(1);
                        l.set_hexpand(true);
                    }
                    l = w.next_sibling();
                }
                b.set_name(&c.name);
                kit::tip(&b, if c.tip.is_empty() { &c.name } else { &c.tip });
                b.set_focusable(
                    !(c.to == To::Nowhere && c.look != Look::Center && c.inside.is_empty()),
                );
                b.upcast()
            }
        }
    }
    fn unfold(self: &Rc<Self>, beside: &Button, inside: &[(String, String, Value)]) {
        let list = col![2];
        let p = kit::Popover::new();
        p.set_max_height(420.0);
        for (label, open, target) in inside {
            let (own, close, target) = (Rc::downgrade(self), p.downgrade(), target.clone());
            let b = kit::ghost("", label, move || {
                if let Some(p) = close.upgrade() {
                    p.popdown();
                }
                if let Some(d) = own.upgrade() {
                    d.open(target.clone());
                }
            });
            b.set_halign(Align::Fill);
            b.add_class("menu-item");
            kit::tip(&b, label);
            b.set_name(open);
            list.append(&b);
        }
        p.set_child(&list);
        p.popup(beside);
    }
    pub fn focus(&self) {
        let first = self.scene.borrow().cards.iter().find_map(|c| {
            self.cards
                .borrow()
                .get(&c.key)
                .filter(|w| w.is_focusable())
                .cloned()
        });
        if let Some(w) = first {
            w.grab_focus();
        }
    }

    // ------------------------------------------------------------ what can be done with the function in the middle

    fn steps(&self, f: &Value) -> Vec<String> {
        app()
            .data()
            .map(|d| shared::steps_of(f, &self.path.borrow(), &d))
            .unwrap_or_default()
    }
    pub async fn ask_about(self: Rc<Self>, f: Value) {
        let a = app();
        if a.data().is_none() {
            return;
        }
        if a.host
            .get::<crate::model::host_types::ChatState>("chat")
            .is_some_and(|c| c.live.is_some())
        {
            a.message(&tr!("drillin-reply-being-written-ask"), false);
            a.open_chat(None);
            return;
        }
        let steps = self.steps(&f);
        if steps.is_empty() {
            a.open_chat(Some("Ask"));
        } else {
            a.select(steps, None);
            a.ask_about("Ask").await;
        }
        a.ask("chatContext", json!({ "addFile": text(&f, "file") }))
            .await;
        a.ask("chatDraft", json!({ "text": shared::about(&f) }))
            .await;
        a.pages().chat.focus_input();
    }
    pub fn copy_brief(&self, layer: &Value) {
        let a = app();
        let (Some(d), Some(f)) = (a.data(), layer.get("function")) else {
            return;
        };
        let steps = self.steps(f);
        let order = {
            let s = a.state.borrow();
            shared::brief(layer, &steps, &d, &s.action, &s.goals, &s.note)
        };
        if let Some(order) = order {
            let name = text(f, "short");
            a.copy_order(
                &order,
                &steps,
                name,
                &tr!("drillin-copied-change-order-for", str = name),
                &[text(f, "file").into()],
            );
        }
    }
    pub fn add_todo(&self, f: &Value) {
        let a = app();
        let ids = self.steps(f);
        if ids.is_empty() {
            a.message(&tr!("drillin-function-isn-t-in"), false);
            return;
        }
        let basket = {
            let s = a.state.borrow();
            let note = tr!(
                "drillin-function",
                str = text(f, "short"),
                str2 = text(f, "file"),
                lines = shared::lines_of(f),
                note = s.note.as_str()
            );
            Basket {
                ids,
                action: s.action.clone(),
                goals: s.goals.clone(),
                note: note.trim().into(),
                ..Default::default()
            }
        };
        go(async move {
            if a.add_baskets(&[basket]).await {
                a.message(&tr!("drillin-added-do-list"), false);
            }
        });
    }
}
