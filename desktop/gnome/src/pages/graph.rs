//! The map. The shared code lays it out, draws it and says what a click meant; this page gives it a widget and carries out
//! what was meant. A double click goes below the map, to the functions.

use super::drill::Drill;
use crate::app::app;
use crate::graph::{Act, Graph, Key, Pointer};
use crate::model::activity;
use crate::model::host_types::*;
use crate::model::map::MapData;
use crate::paint::{Color, Palette, pt};
use crate::ui::canvas::{Brush, Canvas, Halo, Words};
use crate::ui::{kit, runs};
use crate::{col, tr};
use adw::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

pub struct GraphPage {
    pub root: gtk::Stack,
    pub drill: Rc<Drill>,
    map: Canvas,
    halo: Rc<Halo>,
    graph: Rc<RefCell<Graph>>,
    words: Rc<Words>,
    ticking: Rc<Cell<bool>>,
    hint: kit::Timer,
}

fn color(name: &str) -> Color {
    let c = app().color(name);
    let part = |v: f32| (v * 255.0).round() as u8;
    Color {
        r: part(c.red()),
        g: part(c.green()),
        b: part(c.blue()),
        a: 255,
    }
}
fn page() -> impl std::ops::Deref<Target = GraphPage> {
    struct Page(Rc<crate::app::App>);
    impl std::ops::Deref for Page {
        type Target = GraphPage;
        fn deref(&self) -> &GraphPage {
            &self.0.pages().graph
        }
    }
    Page(app())
}
/// What an agent's proposal or question opens, beside its mark.
pub fn questions(on: &impl IsA<gtk::Widget>, at: (f64, f64), id: &str) {
    let Some(d) = app().data() else { return };
    let Some(run) = activity::steps(&d)
        .remove(id)
        .filter(|r| !r.questions.is_empty())
    else {
        return;
    };
    let title = kit::strong(&tr!(
        "graph-open-questions",
        id = crate::tr::data(id),
        title = crate::tr::data(&d.title(id))
    ));
    let all: Vec<gtk::Widget> = run
        .questions
        .iter()
        .map(|(q, t)| runs::question(q, t.as_ref()))
        .collect();
    pop(on, at, &col![24; title, all]);
}
fn pop(on: &impl IsA<gtk::Widget>, at: (f64, f64), content: &impl IsA<gtk::Widget>) {
    let s = kit::scroll(content);
    s.set_propagate_natural_height(true);
    s.set_max_content_height(540);
    s.set_size_request(380, -1);
    kit::popover(on, &s).set_pointing_to(Some(&gdk::Rectangle::new(
        at.0 as i32,
        at.1 as i32,
        1,
        1,
    )));
}

/// Draws the map, and says so when its legend came out at another height.
fn drawn(graph: &RefCell<Graph>, brush: &mut Brush) {
    let before = graph.borrow().legend_height;
    graph.borrow_mut().draw(brush);
    if graph.borrow().legend_height != before {
        kit::later(|| app().chrome().raise_selection());
    }
}

impl GraphPage {
    pub fn new() -> Self {
        let graph = Rc::new(RefCell::new(Graph::new()));
        let words = Rc::new(Words::default());
        let halo = Halo::new();
        let map = Canvas::new({
            let (graph, words) = (graph.clone(), words.clone());
            move |snapshot, widget| {
                let mut brush = Brush {
                    snapshot,
                    widget,
                    words: &words,
                };
                drawn(&graph, &mut brush);
            }
        });
        map.on_size({
            let graph = graph.clone();
            move |w, h| graph.borrow_mut().resize(w, h)
        });
        map.set_focusable(true);
        map.set_accessible_role(gtk::AccessibleRole::Img);
        map.set_has_tooltip(true);
        let over = gtk::Overlay::new();
        over.set_child(Some(&map));
        over.add_overlay(&halo.root);
        let drill = Drill::new();
        let root = gtk::Stack::new();
        root.add_named(&over, Some("map"));
        root.add_named(&drill.root, Some("drill"));
        let hint = kit::Timer::new(500, || page().map.trigger_tooltip_query());
        let p = GraphPage {
            root,
            drill,
            map,
            halo,
            graph,
            words,
            ticking: Default::default(),
            hint,
        };
        p.wire();
        p
    }

    fn wire(&self) {
        self.map.connect_query_tooltip(|_, _, _, keyboard, tip| {
            let words = if keyboard {
                Some(page().graph.borrow().spoken())
            } else {
                page().graph.borrow().hint()
            };
            tip.set_text(words.as_deref());
            words.is_some()
        });
        self.map.connect_has_focus_notify(|w| {
            page().graph.borrow_mut().look.keyboard = w.has_focus();
            page().moved();
        });

        let motion = gtk::EventControllerMotion::new();
        motion.connect_motion(|_, x, y| {
            let p = page();
            let (cursor, changed) = p.graph.borrow_mut().pointer_moved(pt(x, y));
            p.map.set_cursor_from_name(Some(match cursor {
                Pointer::Arrow => "default",
                Pointer::Hand => "pointer",
                Pointer::Move => "grabbing",
                Pointer::Cross => "crosshair",
            }));
            if changed {
                p.hint.restart();
            }
            p.moved();
        });
        motion.connect_leave(|_| {
            page().graph.borrow_mut().pointer_left();
            page().moved();
        });
        self.map.add_controller(motion);

        let press = gtk::GestureClick::new();
        press.set_button(gdk::BUTTON_PRIMARY);
        let state = |g: &gtk::GestureClick| g.current_event_state();
        press.connect_pressed(move |g, n, x, y| {
            let p = page();
            p.map.grab_focus();
            if n == 2 {
                let act = p.graph.borrow_mut().double_clicked(pt(x, y), p.now());
                p.graph.borrow_mut().cancelled();
                p.moved();
                p.act(act);
            } else {
                p.graph
                    .borrow_mut()
                    .pressed(pt(x, y), state(g).contains(gdk::ModifierType::SHIFT_MASK));
            }
        });
        press.connect_released(move |g, _, x, y| {
            let s = state(g);
            let act = page().graph.borrow_mut().released(
                pt(x, y),
                s.contains(gdk::ModifierType::SHIFT_MASK),
                s.contains(gdk::ModifierType::CONTROL_MASK),
            );
            page().moved();
            page().act(act);
        });
        // A drag moves past what still counts as a click; its end is told here.
        press.connect_unpaired_release(|_, x, y, _, _| {
            let act = page().graph.borrow_mut().released(pt(x, y), false, false);
            page().moved();
            page().act(act);
        });
        press.connect_cancel(|_, _| page().graph.borrow_mut().cancelled());
        self.map.add_controller(press);

        let other = gtk::GestureClick::new();
        other.set_button(gdk::BUTTON_SECONDARY);
        other.connect_pressed(|_, _, x, y| {
            page().map.grab_focus();
            let act = page().graph.borrow().right_clicked(pt(x, y));
            page().act(act);
        });
        self.map.add_controller(other);
        let hold = gtk::GestureLongPress::new();
        hold.set_touch_only(true);
        hold.connect_pressed(|_, x, y| {
            let act = page().graph.borrow().right_clicked(pt(x, y));
            page().act(act);
        });
        self.map.add_controller(hold);

        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
        scroll.connect_scroll(|c, dx, dy| {
            let p = page();
            let s = c.current_event_state();
            // A wheel says notches, a touchpad pixels.
            let unit = if c.unit() == gdk::ScrollUnit::Wheel {
                96.0
            } else {
                1.0
            };
            if s.contains(gdk::ModifierType::CONTROL_MASK) {
                let at = c
                    .current_event()
                    .and_then(|e| e.position())
                    .and_then(|(x, y)| {
                        let root = p.map.root()?;
                        let (ox, oy) = p.map.native().map_or((0.0, 0.0), |n| n.surface_transform());
                        root.compute_point(
                            &p.map,
                            &gtk::graphene::Point::new((x - ox) as f32, (y - oy) as f32),
                        )
                    });
                let at = at.map_or(
                    pt(p.map.width() as f64 / 2.0, p.map.height() as f64 / 2.0),
                    |a| pt(a.x() as f64, a.y() as f64),
                );
                p.graph
                    .borrow_mut()
                    .zoom_at((-dy * unit / 96.0 * 0.15).exp(), at, p.now(), 0.12);
            } else if s.contains(gdk::ModifierType::SHIFT_MASK) && dx == 0.0 {
                p.graph.borrow_mut().scrolled(dy * unit, 0.0);
            } else {
                p.graph.borrow_mut().scrolled(dx * unit, dy * unit);
            }
            p.moved();
            glib::Propagation::Stop
        });
        self.map.add_controller(scroll);
        let zoom = gtk::GestureZoom::new();
        let last = Rc::new(Cell::new(1.0));
        zoom.connect_begin({
            let last = last.clone();
            move |_, _| last.set(1.0)
        });
        zoom.connect_scale_changed(move |g, scale| {
            if let Some((x, y)) = g.bounding_box_center() {
                page()
                    .graph
                    .borrow_mut()
                    .pinched(scale / last.replace(scale), pt(x, y));
                page().moved();
            }
        });
        self.map.add_controller(zoom);
    }

    fn act(&self, act: Option<Act>) {
        let a = app();
        match act {
            None => {}
            Some(Act::Select { ids, focus }) => a.select(ids, focus.as_deref()),
            Some(Act::Click { id, shift, ctrl }) => a.click(&id, shift, ctrl),
            Some(Act::Focus(id)) => {
                a.focus_on(&id);
                a.announce(&self.graph.borrow().spoken());
            }
            Some(Act::Clear) => a.clear_selection(),
            Some(Act::Enter(id)) => self.drill.enter(&id),
            Some(Act::Menu(id, at)) => crate::menu::open(&id, &self.map, (at.x, at.y)),
            Some(Act::Questions(id, at)) => questions(&self.map, (at.x, at.y), &id),
            Some(Act::Proposal(id, at)) => {
                let found = self.graph.borrow().proposal(&id);
                if let Some((p, task)) = found {
                    pop(
                        &self.map,
                        (at.x, at.y),
                        &runs::proposal(&p, task.as_ref(), None),
                    );
                }
            }
            Some(Act::Changes(step)) => a.show_changes(Some(&step)),
            Some(Act::Details(id)) => {
                a.select(vec![id], None);
                a.show_details();
            }
        }
    }
    /// The map's own keys, wherever on the page the keyboard is.
    pub fn key(&self, key: gdk::Key, shift: bool, ctrl: bool) -> bool {
        if self.drill.inside() {
            return false;
        }
        let key = match key {
            gdk::Key::Up | gdk::Key::KP_Up => Key::Up,
            gdk::Key::Down | gdk::Key::KP_Down => Key::Down,
            gdk::Key::Left | gdk::Key::KP_Left => Key::Left,
            gdk::Key::Right | gdk::Key::KP_Right => Key::Right,
            gdk::Key::space => Key::Space,
            gdk::Key::Return | gdk::Key::KP_Enter => Key::Enter,
            gdk::Key::plus | gdk::Key::equal | gdk::Key::KP_Add => Key::ZoomIn,
            gdk::Key::minus | gdk::Key::KP_Subtract => Key::ZoomOut,
            gdk::Key::_0 | gdk::Key::KP_0 => Key::Fit,
            _ => return false,
        };
        let act = self.graph.borrow_mut().key(key, shift, ctrl, self.now());
        self.moved();
        self.act(act);
        true
    }
    pub fn menu_in_middle(&self, id: &str) {
        crate::menu::open(
            id,
            &self.map,
            (
                self.map.width() as f64 / 2.0,
                self.map.height() as f64 / 2.0,
            ),
        );
    }

    // ------------------------------------------------------------ drawing

    fn now(&self) -> f64 {
        glib::monotonic_time() as f64 / 1e6
    }
    /// Something about the picture changed: draw it, and keep drawing until everything has come to rest.
    fn moved(&self) {
        self.map.queue_draw();
        if self.ticking.replace(true) {
            return;
        }
        let (graph, ticking) = (self.graph.clone(), self.ticking.clone());
        self.map.add_tick_callback(move |w, _| {
            let busy = graph.borrow_mut().tick(glib::monotonic_time() as f64 / 1e6);
            w.queue_draw();
            page().halo.show(graph.borrow().working());
            app().chrome().show_zoom();
            ticking.set(busy);
            if busy {
                glib::ControlFlow::Continue
            } else {
                glib::ControlFlow::Break
            }
        });
    }
    pub fn refresh(&self) {
        let a = app();
        self.drill.refresh();
        self.root
            .set_visible_child_name(if self.drill.inside() { "drill" } else { "map" });
        if a.data().is_none() {
            return;
        }
        {
            let mut g = self.graph.borrow_mut();
            let p = a.picked.borrow();
            let project = a.project();
            let look = &mut g.look;
            look.sel = p.sel.clone();
            look.focus = p.focus.clone();
            look.trace = p.trace.clone();
            look.traced = p.traced.clone();
            look.matches = p.matches.clone();
            look.highlight = p.highlight.clone();
            let draft = project.and_then(|p| p.map_state?.draft);
            look.unreviewed = draft
                .map(|d| d.unreviewed.into_iter().collect())
                .unwrap_or_default();
            look.requirements = a.host.get::<RequirementsState>("requirements");
            look.show_requirements = a.choices.borrow().requirements;
            look.running = a
                .host
                .get::<RunningState>("running")
                .unwrap_or_default()
                .steps
                .into_iter()
                .collect();
            look.changed = a
                .host
                .get::<WorkspaceState>("workspace")
                .unwrap_or_default()
                .steps
                .into_keys()
                .collect();
            look.all_edges = a.state.borrow().all_edges;
            look.motion = kit::motion();
            look.palette = Palette::new(
                adw::StyleManager::default().is_dark(),
                color("accent_bg_color"),
                color("accent_color"),
            );
            g.sync();
        }
        let said = self.graph.borrow().spoken();
        self.map
            .update_property(&[gtk::accessible::Property::Label(&said)]);
        self.moved();
    }
    pub fn set_data(&self, d: &Rc<MapData>, keep: bool) {
        self.graph.borrow_mut().set_data(d.clone(), keep);
        self.moved();
    }
    pub fn read_activity(&self) {
        self.graph.borrow_mut().read_activity();
        self.moved();
    }
    /// The words changed with the language.
    pub fn relayout(&self) {
        self.words.clear();
        self.graph.borrow_mut().relayout();
        self.moved();
    }
    pub fn open_at(&self, id: &str) {
        self.graph.borrow_mut().open_at(id);
        self.moved();
    }
    pub fn reveal(&self, id: &str) {
        self.map.grab_focus();
        self.graph.borrow_mut().reveal(id, self.now());
        self.moved();
    }
    pub fn zoom(&self) -> f64 {
        self.graph.borrow().zoom()
    }
    pub fn zoom_by(&self, k: f64) {
        self.graph.borrow_mut().zoom_by(k, self.now());
        self.moved();
    }
    pub fn fit(&self) {
        self.graph.borrow_mut().fit(self.now());
        self.moved();
    }
    pub fn legend_height(&self) -> f64 {
        self.graph.borrow().legend_height
    }
    pub fn focus(&self) {
        if self.drill.inside() {
            self.drill.focus();
        } else {
            self.map.grab_focus();
        }
    }
    /// After the page came back from below the map.
    pub fn focus_map_soon(&self) {
        glib::timeout_add_local_once(Duration::from_millis(30), || page().focus());
    }
}
