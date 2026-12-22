//! The map. The shared code lays it out, draws it and says what a click meant; this page gives it a widget and carries out
//! what was meant. A double click goes below the map, to the functions.

use super::drill::Drill;
use crate::app::app;
use crate::graph::{Act, Graph, Key, Pointer};
use crate::model::activity;
use crate::model::host_types::*;
use crate::model::map::MapData;
use crate::paint::pt;
use crate::ui::canvas::{Brush, Halo, Words};
use crate::ui::run::every;
use crate::ui::style::{self, mtm};
use crate::ui::view::{self, Part, Stage, View};
use crate::ui::widgets::{Canvas, Overlay, Pages};
use crate::ui::{kit, runs};
use crate::{col, tr};
use objc2_app_kit::{NSAccessibilityImageRole, NSApplication, NSCursor};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

pub struct GraphPage {
    pub root: Pages,
    pub drill: Rc<Drill>,
    map: Canvas,
    halo: Rc<Halo>,
    graph: Rc<RefCell<Graph>>,
    words: Rc<Words>,
    ticking: Rc<Cell<bool>>,
    began: Instant,
    hint: kit::Timer,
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
pub fn questions(on: &impl Part, at: (f64, f64), id: &str) {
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
    let all: Vec<View> = run
        .questions
        .iter()
        .map(|(q, t)| runs::question(q, t.as_ref()))
        .collect();
    pop(on, at, &col![24; title, all]);
}
fn pop(on: &impl Part, at: (f64, f64), content: &impl Part) {
    let p = kit::Popover::new();
    p.set_width_request(420);
    p.set_child(content);
    p.popup_in(on, at);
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
            move |_, _, _| drawn(&graph, &mut Brush { words: &words })
        });
        map.on_size({
            let graph = graph.clone();
            move |w, h| graph.borrow_mut().resize(w, h)
        });
        map.set_focusable(true);
        // SAFETY: a name AppKit declares.
        map.set_role(unsafe { NSAccessibilityImageRole });
        let over = Overlay::new();
        over.set_child(&map);
        over.add_overlay(&halo.root);
        let drill = Drill::new();
        let root = Pages::new();
        root.add_named(&over, Some("map"));
        root.add_named(&drill.root, Some("drill"));
        let hint = kit::Timer::new(500, || {
            let words = page().graph.borrow().hint();
            page().map.set_tooltip_text(words.as_deref());
        });
        let p = GraphPage {
            root,
            drill,
            map,
            halo,
            graph,
            words,
            ticking: Default::default(),
            began: Instant::now(),
            hint,
        };
        p.wire();
        p
    }

    fn wire(&self) {
        self.map.on_focus(|on| {
            page().graph.borrow_mut().look.keyboard = on;
            page().moved();
        });
        // Takes the keyboard; what a key means here is said with the window's own keys.
        self.map.on_key(|_, _| false);

        self.map.on_move(|x, y| {
            let p = page();
            let (cursor, changed) = p.graph.borrow_mut().pointer_moved(pt(x, y));
            p.point(cursor);
            if changed {
                p.map.set_tooltip_text(None);
                p.hint.restart();
            }
            p.moved();
        });
        self.map.on_hover(|on| {
            if !on {
                NSCursor::arrowCursor().set();
                page().graph.borrow_mut().pointer_left();
                page().moved();
            }
        });
        self.map.on_press(|stage, x, y, m| {
            let p = page();
            let at = pt(x, y);
            let act = match stage {
                Stage::Down => {
                    let twice = NSApplication::sharedApplication(mtm())
                        .currentEvent()
                        .is_some_and(|e| e.clickCount() == 2);
                    if twice {
                        let act = p.graph.borrow_mut().double_clicked(at, p.now());
                        p.graph.borrow_mut().cancelled();
                        act
                    } else {
                        p.graph.borrow_mut().pressed(at, m.shift);
                        None
                    }
                }
                Stage::Move => {
                    let (cursor, _) = p.graph.borrow_mut().pointer_moved(at);
                    p.point(cursor);
                    None
                }
                Stage::Up => p.graph.borrow_mut().released(at, m.shift, m.command),
            };
            p.moved();
            p.act(act);
            true
        });
        self.map.on_menu(|x, y| {
            page().map.grab_focus();
            let act = page().graph.borrow().right_clicked(pt(x, y));
            page().act(act);
            true
        });
        // Two fingers move the map and a pinch zooms it, as elsewhere; a wheel zooms with the command key held.
        self.map.on_scroll(|dx, dy, x, y, m, fine| {
            let p = page();
            let unit = if fine { 1.0 } else { 16.0 };
            if m.command {
                p.graph.borrow_mut().zoom_at(
                    (dy * unit / 96.0 * 0.15 * if fine { 4.0 } else { 6.0 }).exp(),
                    pt(x, y),
                    p.now(),
                    0.0,
                );
            } else {
                p.graph.borrow_mut().scrolled(-dx * unit, -dy * unit);
            }
            p.moved();
            true
        });
        self.map.on_zoom(|by, x, y| {
            page().graph.borrow_mut().pinched(1.0 + by, pt(x, y));
            page().moved();
        });
    }
    fn point(&self, cursor: Pointer) {
        match cursor {
            Pointer::Arrow => NSCursor::arrowCursor(),
            Pointer::Hand => NSCursor::pointingHandCursor(),
            Pointer::Move => NSCursor::closedHandCursor(),
            Pointer::Cross => NSCursor::crosshairCursor(),
        }
        .set();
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
    pub fn key(&self, key: view::Key, shift: bool, ctrl: bool) -> bool {
        if self.drill.inside() {
            return false;
        }
        let key = match key {
            view::Key::Up => Key::Up,
            view::Key::Down => Key::Down,
            view::Key::Left => Key::Left,
            view::Key::Right => Key::Right,
            view::Key::Space => Key::Space,
            view::Key::Return => Key::Enter,
            view::Key::Char('+' | '=') => Key::ZoomIn,
            view::Key::Char('-') => Key::ZoomOut,
            view::Key::Char('0') => Key::Fit,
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
            (self.map.width_now() / 2.0, self.map.height_now() / 2.0),
        );
    }

    // ------------------------------------------------------------ drawing

    fn now(&self) -> f64 {
        self.began.elapsed().as_secs_f64()
    }
    /// Something about the picture changed: draw it, and keep drawing until everything has come to rest.
    fn moved(&self) {
        self.map.queue_draw();
        if self.ticking.replace(true) {
            return;
        }
        let (graph, ticking) = (self.graph.clone(), self.ticking.clone());
        every(16, move || {
            let busy = graph.borrow_mut().tick(page().now());
            page().map.queue_draw();
            page().halo.show(graph.borrow().working());
            if crate::app::started() {
                app().chrome().show_zoom();
            }
            ticking.set(busy);
            busy
        });
    }
    /// The same picture in other colours.
    pub fn redraw(&self) {
        self.words.clear();
        self.moved();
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
            look.palette = style::palette();
            g.sync();
        }
        let said = self.graph.borrow().spoken();
        self.map.set_name(&said);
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
        kit::after(30, || page().focus());
    }
}
