//! The map as the person moves around it: camera, pointer, keys, and what they lead to. It knows no window system; the
//! window hands it events and draws what it asks for.

use super::layout::{CARD_W, Kind, Layout, MOD_GAP, MOD_H, MOD_W, RowBox};
use crate::model::activity::{self, ActivityEvent, ProposalItem, StepRun, TaskActivity};
use crate::model::host_types::RequirementsState;
use crate::model::map::MapData;
use crate::paint::{Palette, Pt, Rect, decelerate, pt, rect, rgb};
use crate::tr;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// What the rest of the window knows that the map shows.
pub struct Look {
    pub sel: Vec<String>,
    pub focus: Option<String>,
    /// "down", "up" or nothing.
    pub trace: String,
    pub traced: HashMap<String, i32>,
    pub matches: Option<HashSet<String>>,
    pub highlight: Option<HashSet<String>>,
    pub unreviewed: HashSet<String>,
    pub requirements: Option<RequirementsState>,
    pub show_requirements: bool,
    /// Steps an agent works on now, and steps with changes not yet committed.
    pub running: HashSet<String>,
    pub changed: HashSet<String>,
    pub all_edges: bool,
    pub motion: bool,
    /// The keyboard is on the map, so the focused item gets a ring.
    pub keyboard: bool,
    pub palette: Palette,
}
impl Default for Look {
    fn default() -> Self {
        Look {
            sel: vec![],
            focus: None,
            trace: String::new(),
            traced: Default::default(),
            matches: None,
            highlight: None,
            unreviewed: Default::default(),
            requirements: None,
            show_requirements: true,
            running: Default::default(),
            changed: Default::default(),
            all_edges: false,
            motion: true,
            keyboard: false,
            palette: Palette::new(false, rgb(0x1C71D8), rgb(0x1A5FB4)),
        }
    }
}

/// What the person asked for on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Select {
        ids: Vec<String>,
        focus: Option<String>,
    },
    Click {
        id: String,
        shift: bool,
        ctrl: bool,
    },
    Focus(String),
    Clear,
    Enter(String),
    Menu(String, Pt),
    Questions(String, Pt),
    /// A proposal, by its event's id.
    Proposal(String, Pt),
    Changes(String),
    Details(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Space,
    Enter,
    ZoomIn,
    ZoomOut,
    Fit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pointer {
    Arrow,
    Hand,
    Move,
    Cross,
}

pub(super) struct Mark {
    pub r: Rect,
    pub act: Act,
    pub tip: String,
    pub priority: i32,
}

pub(super) struct Fading {
    pub value: f64,
    pub target: f64,
    pub kind: Option<String>,
}
pub(super) type Fades = HashMap<String, Fading>;

struct Move {
    from: (f64, f64, f64),
    to: (f64, f64, f64),
    start: f64,
    len: f64,
}

struct Press {
    at: Pt,
    cam: Pt,
    moved: bool,
    selecting: bool,
}

#[derive(Default)]
pub struct Graph {
    pub(super) data: Option<Rc<MapData>>,
    pub(super) layout: Layout,
    pub look: Look,
    pub(super) selected: HashSet<String>,
    pub(super) size: Pt,
    /// The point of the map at the window's top left, and the scale.
    pub(super) cam: Pt,
    pub(super) zoom: f64,
    moving: Option<Move>,
    /// The whole map has been shown once; `auto_fit` while it still is, so a new size fits it again.
    fitted: bool,
    auto_fit: bool,
    /// The item last brought into view: its id, whether zooming in was wanted, and whether the map was opened at it.
    shown: Option<(String, bool, bool)>,
    pub(super) hover: Option<String>,
    pub(super) hover_route: Option<usize>,
    pub(super) hover_mark: Option<String>,
    press: Option<Press>,
    pub(super) box_end: Option<Pt>,
    pub(super) glow: HashMap<String, f64>,
    pub(super) dim: f64,
    last: f64,
    pub(super) runs: HashMap<String, StepRun>,
    pub(super) proposals: Vec<(ActivityEvent, Option<TaskActivity>, Vec<ProposalItem>)>,
    pub(super) marks: Vec<Mark>,
    pub(super) outlines: Fades,
    pub(super) badges: Fades,
    pub legend_height: f64,
}

const MIN_ZOOM: f64 = 0.15;
const MAX_ZOOM: f64 = 2.5;
const PAGE: f64 = 0.30;
const NORMAL: f64 = 0.167;

impl Graph {
    pub fn new() -> Self {
        Graph {
            zoom: 1.0,
            ..Default::default()
        }
    }

    // ------------------------------------------------------------ data

    pub fn set_data(&mut self, d: Rc<MapData>, keep_view: bool) {
        self.layout = Layout::build(&d);
        self.data = Some(d);
        self.glow.clear();
        // Another map's marks never fade out over this one.
        self.outlines.clear();
        self.badges.clear();
        self.hover = None;
        self.hover_route = None;
        self.read_activity();
        if !keep_view {
            self.shown = None;
        }
        if !keep_view || !self.fitted {
            self.fitted = false;
            self.place();
        }
    }
    /// The words changed, so everything measured from them is laid out again.
    pub fn relayout(&mut self) {
        if let Some(d) = &self.data {
            self.layout = Layout::build(d);
        }
    }
    /// The agents' work, or what of it is being looked at, changed.
    pub fn read_activity(&mut self) {
        let Some(d) = self.data.clone() else { return };
        self.runs = activity::steps(&d);
        self.proposals = activity::proposals(&d, false)
            .into_iter()
            .map(|(p, t)| {
                let items = activity::proposal_items(&p);
                (p, t, items)
            })
            .collect();
        self.sync();
    }
    /// After `look` changed.
    pub fn sync(&mut self) {
        self.selected = self.look.sel.iter().cloned().collect();
        let motion = self.look.motion;
        let view = activity::view();
        let on_map = |id: &&String| self.layout.row(id).is_some();
        let outlines: Vec<(String, Option<String>)> = view
            .preview
            .iter()
            .flatten()
            .filter(on_map)
            .map(|id| {
                (
                    id.clone(),
                    view.marks
                        .as_ref()
                        .and_then(|m| m.get(id))
                        .map(|m| (*m).to_owned()),
                )
            })
            .collect();
        let badges: Vec<(String, Option<String>)> = self
            .look
            .requirements
            .iter()
            .filter(|_| self.look.show_requirements)
            .flat_map(|r| r.steps.iter())
            .filter(|kv| on_map(&kv.0))
            .map(|(id, s)| (id.clone(), Some(s.state.clone())))
            .collect();
        wish(&mut self.outlines, outlines, motion);
        wish(&mut self.badges, badges, motion);
    }
    fn dim_target(&self) -> f64 {
        if self.look.highlight.is_some() || activity::view().preview.is_some() {
            1.0
        } else {
            0.0
        }
    }

    // ------------------------------------------------------------ camera

    pub fn zoom(&self) -> f64 {
        self.zoom
    }
    pub fn resize(&mut self, w: f64, h: f64) {
        if self.size == pt(w, h) {
            return;
        }
        self.size = pt(w, h);
        if self.fitted
            && self
                .shown
                .as_ref()
                .is_some_and(|s| !self.selected.contains(&s.0))
        {
            self.shown = None;
        }
        if self.data.is_none() || w <= 0.0 {
            return;
        }
        if !self.fitted || self.auto_fit || self.shown.as_ref().is_some_and(|s| s.2) {
            self.place();
        } else if let Some((id, zoom_in, _)) = self.shown.clone() {
            self.reveal_now(&id, zoom_in, true, 0.0);
        }
    }
    pub fn fit(&mut self, now: f64) {
        self.fit_in(now, PAGE);
    }
    fn fit_in(&mut self, now: f64, len: f64) {
        if self.size.x < 10.0 {
            return;
        }
        let (b, s) = (self.layout.bounds, self.size);
        let z = (s.x / b.w).min(s.y / b.h).clamp(0.55, 1.0);
        let x = if b.w * z <= s.x {
            b.x + b.w / 2.0 - s.x / 2.0 / z
        } else {
            b.x
        };
        let y = if b.h * z <= s.y {
            b.y + b.h / 2.0 - s.y / 2.0 / z
        } else {
            b.y
        };
        self.go((x, y, z), now, len);
        self.fitted = true;
        self.auto_fit = true;
    }
    pub fn zoom_by(&mut self, k: f64, now: f64) {
        self.zoom_at(k, pt(self.size.x / 2.0, self.size.y / 2.0), now, NORMAL);
    }
    pub fn zoom_at(&mut self, k: f64, at: Pt, now: f64, len: f64) {
        let (x, y, z) = self
            .moving
            .as_ref()
            .map_or((self.cam.x, self.cam.y, self.zoom), |m| m.to);
        let to = (z * k).clamp(MIN_ZOOM, MAX_ZOOM);
        self.go(
            (x + at.x / z - at.x / to, y + at.y / z - at.y / to, to),
            now,
            len,
        );
    }
    /// The map opens at an item: its place is worked out from the whole map for every window size.
    pub fn open_at(&mut self, id: &str) {
        self.shown = Some((id.into(), false, true));
        self.place();
    }
    fn place(&mut self) {
        let item = self.shown.clone();
        self.fit_in(0.0, 0.0);
        if self.size.x < 10.0 {
            self.shown = item;
        } else if let Some((id, zoom_in, _)) = &item {
            self.reveal_now(id, *zoom_in, true, 0.0);
            self.shown = item;
        }
    }
    pub fn reveal(&mut self, id: &str, now: f64) {
        self.reveal_now(id, true, false, now);
    }
    fn reveal_now(&mut self, id: &str, zoom_in: bool, instant: bool, now: f64) {
        if !self.fitted {
            self.shown = Some((id.into(), zoom_in, true));
            return;
        }
        let Some(r) = self
            .layout
            .rect_of(id)
            .or_else(|| self.layout.stage(id).map(|s| s.r))
        else {
            return;
        };
        let z = if zoom_in {
            self.zoom.max(0.75)
        } else {
            self.zoom
        };
        let (sx, sy) = ((r.x - self.cam.x) * z, (r.y - self.cam.y) * z);
        // A request leaves room around the item. Opening or resizing moves the map only when the item is cut off.
        let edge = if instant { 8.0 } else { 40.0 };
        let seen = z == self.zoom
            && sx > edge
            && sy > edge
            && sx + r.w * z < self.size.x - edge
            && sy + r.h * z < self.size.y - edge;
        if !seen {
            let to = (
                r.x + r.w / 2.0 - self.size.x / 2.0 / z,
                r.y + r.h / 2.0 - self.size.y / 2.0 / z,
                z,
            );
            self.go(to, now, if instant { 0.0 } else { PAGE });
        }
        self.shown = Some((id.into(), zoom_in, false));
    }
    fn moved(&mut self) {
        self.auto_fit = false;
        self.shown = None;
    }
    fn go(&mut self, to: (f64, f64, f64), now: f64, len: f64) {
        self.moved();
        if len <= 0.0 || !self.look.motion {
            self.cam = pt(to.0, to.1);
            self.zoom = to.2;
            self.moving = None;
        } else {
            self.moving = Some(Move {
                from: (self.cam.x, self.cam.y, self.zoom),
                to,
                start: now,
                len,
            });
        }
    }
    /// Moves everything that is moving on to this time; false once all of it has come to rest.
    pub fn tick(&mut self, now: f64) -> bool {
        let dt = (now - self.last).clamp(0.0, 0.05);
        self.last = now;
        let motion = self.look.motion;
        let mut busy = false;
        if let Some(m) = &self.moving {
            let t = (now - m.start) / m.len;
            let k = decelerate(t);
            // The scale moves in even proportions, so zooming feels steady.
            self.zoom = (m.from.2.ln() + (m.to.2.ln() - m.from.2.ln()) * k).exp();
            self.cam = pt(
                m.from.0 + (m.to.0 - m.from.0) * k,
                m.from.1 + (m.to.1 - m.from.1) * k,
            );
            if t >= 1.0 {
                self.cam = pt(m.to.0, m.to.1);
                self.zoom = m.to.2;
                self.moving = None;
            } else {
                busy = true;
            }
        }
        let target = self.dim_target();
        if (self.dim - target).abs() > 0.004 {
            self.dim += (target - self.dim) * if motion { (dt / 0.06).min(1.0) } else { 1.0 };
            busy = true;
        } else {
            self.dim = target;
        }
        let hover = self.hover.clone();
        self.glow.retain(|id, v| {
            let to = if hover.as_ref() == Some(id) { 1.0 } else { 0.0 };
            *v += (to - *v) * if motion { (dt / 0.05).min(1.0) } else { 1.0 };
            if (*v - to).abs() < 0.01 {
                *v = to;
                return to > 0.0;
            }
            busy = true;
            true
        });
        busy |= step(&mut self.outlines, dt, motion);
        busy | step(&mut self.badges, dt, motion)
    }

    pub(super) fn sx(&self, x: f64) -> f64 {
        (x - self.cam.x) * self.zoom
    }
    pub(super) fn sy(&self, y: f64) -> f64 {
        (y - self.cam.y) * self.zoom
    }
    pub(super) fn sp(&self, p: Pt) -> Pt {
        pt(self.sx(p.x), self.sy(p.y))
    }
    pub(super) fn s(&self, r: Rect) -> Rect {
        rect(self.sx(r.x), self.sy(r.y), r.w * self.zoom, r.h * self.zoom)
    }
    fn world(&self, p: Pt) -> Pt {
        pt(self.cam.x + p.x / self.zoom, self.cam.y + p.y / self.zoom)
    }

    // ------------------------------------------------------------ pointer

    /// A step, a module, "stage:" and a stage, or a line, by its place in the layout.
    fn hit(&self, at: Pt) -> (Option<String>, Option<usize>) {
        let w = self.world(at);
        if let Some(s) = self.layout.stages.iter().find(|s| s.r.has(w)) {
            let id = s.rows.iter().find(|r| r.r.has(w)).map(|r| r.id.clone());
            return (
                id.or_else(|| s.header.has(w).then(|| format!("stage:{}", s.id))),
                None,
            );
        }
        if let Some(m) = self.layout.mods.iter().find(|m| m.r.has(w)) {
            return (Some(m.id.clone()), None);
        }
        let near = 6.0 / self.zoom;
        let on = |a: Pt, b: Pt| {
            rect(
                a.x.min(b.x),
                a.y.min(b.y),
                (a.x - b.x).abs(),
                (a.y - b.y).abs(),
            )
            .grow(near)
            .has(w)
        };
        let line = self.layout.flow.iter().position(|r| {
            matches!(r.kind, Kind::Loop | Kind::Link | Kind::Exit)
                && r.pts.windows(2).any(|p| on(p[0], p[1]))
        });
        (None, line)
    }
    fn mark_at(&self, at: Pt) -> Option<&Mark> {
        self.marks
            .iter()
            .filter(|m| m.r.has(at))
            .max_by_key(|m| m.priority)
    }
    /// Which pointer to show. `true` when what is under it changed, so a hint for it may be due.
    pub fn pointer_moved(&mut self, at: Pt) -> (Pointer, bool) {
        if let Some(p) = &mut self.press {
            let (dx, dy) = (at.x - p.at.x, at.y - p.at.y);
            p.moved |= dx.abs() + dy.abs() > 4.0;
            if !p.moved {
                return (Pointer::Arrow, false);
            }
            if p.selecting {
                self.box_end = Some(at);
                return (Pointer::Cross, false);
            }
            self.cam = pt(p.cam.x - dx / self.zoom, p.cam.y - dy / self.zoom);
            self.moving = None;
            self.moved();
            return (Pointer::Move, false);
        }
        let mark = self.mark_at(at).map(|m| m.tip.clone());
        let (id, route) = self.hit(at);
        let changed = mark != self.hover_mark || id != self.hover || route != self.hover_route;
        let hand = mark.is_some() || id.is_some() || route.is_some();
        if let Some(id) = &id {
            self.glow.entry(id.clone()).or_insert(0.0);
        }
        self.hover_mark = mark;
        self.hover = id;
        self.hover_route = route;
        (if hand { Pointer::Hand } else { Pointer::Arrow }, changed)
    }
    pub fn pointer_left(&mut self) {
        if self.press.is_none() {
            self.hover = None;
            self.hover_mark = None;
            self.hover_route = None;
        }
    }
    pub fn pressed(&mut self, at: Pt, shift: bool) {
        let selecting = shift && activity::view().preview.is_none();
        self.press = Some(Press {
            at,
            cam: self.cam,
            moved: false,
            selecting,
        });
    }
    pub fn cancelled(&mut self) {
        self.press = None;
        self.box_end = None;
    }
    pub fn released(&mut self, at: Pt, shift: bool, ctrl: bool) -> Option<Act> {
        let p = self.press.take()?;
        self.box_end = None;
        if p.moved {
            if !p.selecting {
                return None;
            }
            let area = self.box_of(p.at, at);
            let hits = |r: Rect| {
                let r = self.s(r);
                r.right() > area.x
                    && r.x < area.right()
                    && r.y < area.bottom()
                    && r.bottom() > area.y
            };
            let rows = self
                .layout
                .rows()
                .filter(|r| hits(r.r))
                .map(|r| r.id.clone());
            let ids: Vec<String> = rows
                .chain(
                    self.layout
                        .mods
                        .iter()
                        .filter(|m| hits(m.r))
                        .map(|m| m.id.clone()),
                )
                .collect();
            let focus = ids.first().cloned();
            return Some(Act::Select {
                ids: if ctrl {
                    self.look.sel.iter().cloned().chain(ids).collect()
                } else {
                    ids
                },
                focus,
            });
        }
        if let Some(m) = self.mark_at(at) {
            return Some(match m.act.clone() {
                Act::Questions(id, _) => Act::Questions(id, at),
                Act::Proposal(id, _) => Act::Proposal(id, at),
                other => other,
            });
        }
        match self.hit(at).0 {
            None if shift || ctrl => None,
            None => Some(Act::Clear),
            Some(id) => Some(match id.strip_prefix("stage:") {
                None => Act::Click { id, shift, ctrl },
                Some(stage) => {
                    let own: Vec<String> = self
                        .layout
                        .stage(stage)
                        .into_iter()
                        .flat_map(|s| &s.rows)
                        .map(|r| r.id.clone())
                        .collect();
                    let focus = own.first().cloned();
                    Act::Select {
                        ids: if ctrl {
                            self.look.sel.iter().cloned().chain(own).collect()
                        } else {
                            own
                        },
                        focus,
                    }
                }
            }),
        }
    }
    pub(super) fn box_of(&self, a: Pt, b: Pt) -> Rect {
        rect(
            a.x.min(b.x),
            a.y.min(b.y),
            (a.x - b.x).abs().max(1.0),
            (a.y - b.y).abs().max(1.0),
        )
    }
    pub(super) fn selecting(&self) -> Option<Rect> {
        Some(self.box_of(self.press.as_ref()?.at, self.box_end?))
    }
    pub fn double_clicked(&mut self, at: Pt, now: f64) -> Option<Act> {
        if self.mark_at(at).is_some() {
            return None;
        }
        match self.hit(at).0 {
            Some(id) => Some(Act::Enter(id)),
            None => {
                self.fit(now);
                None
            }
        }
    }
    pub fn right_clicked(&self, at: Pt) -> Option<Act> {
        self.hit(at)
            .0
            .filter(|id| !id.starts_with("stage:"))
            .map(|id| Act::Menu(id, at))
    }
    pub fn scrolled(&mut self, dx: f64, dy: f64) {
        self.moving = None;
        self.moved();
        self.cam = pt(self.cam.x + dx / self.zoom, self.cam.y + dy / self.zoom);
    }
    /// Two fingers: the scale changes about a point.
    pub fn pinched(&mut self, scale: f64, at: Pt) {
        let w = self.world(at);
        self.moving = None;
        self.moved();
        self.zoom = (self.zoom * scale).clamp(MIN_ZOOM, MAX_ZOOM);
        self.cam = pt(w.x - at.x / self.zoom, w.y - at.y / self.zoom);
    }

    /// What is under the pointer, said in words.
    pub fn hint(&self) -> Option<String> {
        let d = self.data.as_ref()?;
        if let Some(m) = &self.hover_mark {
            return Some(m.clone());
        }
        if let Some(r) = self.hover_route.map(|i| &self.layout.flow[i]) {
            let kind = tr!(match r.kind {
                Kind::Loop => "legend-loop",
                Kind::Link => "run-jump",
                _ => "graph-exit",
            });
            let more = if r.how.is_empty() {
                String::new()
            } else {
                format!("\n{}", crate::model::map::how_shown(&r.how))
            };
            return Some(tr!("graph-text", kind = kind, label = r.label.as_str()) + &more);
        }
        let id = self.hover.as_ref()?;
        if let Some(n) = d.step(id) {
            return Some(
                format!("{} {}\n{}", n.id, n.title, n.what)
                    .trim()
                    .to_owned()
                    + &self.run_hint(id)
                    + &self.boundary_hint(id),
            );
        }
        if let Some(m) = d.module(id) {
            let kept = activity::evidence(d, id).len();
            let said = tr!(
                "graph-used-by",
                name = m.name.as_str(),
                kind = tr::kind_label(&m.kind),
                what = m.what.as_str(),
                count = d.users_of(id).len()
            );
            return Some(if kept > 0 {
                said + &tr!("graph-run-evidence-attached-see", evidenceCount = kept)
            } else {
                said
            });
        }
        let s = d.stage(id.strip_prefix("stage:")?)?;
        let draft = if self.look.unreviewed.contains(&s.id) {
            tr!("graph-draft-worked-out-from")
        } else {
            String::new()
        };
        let lines = [&format!("{} {}", s.id, s.name), &s.where_, &s.states];
        let said: Vec<&str> = lines
            .iter()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();
        Some(said.join("\n") + &draft + &tr!("graph-click-select-whole-stage"))
    }
    fn run_hint(&self, id: &str) -> String {
        let Some(run) = self.runs.get(id) else {
            return String::new();
        };
        let mut lines = Vec::new();
        if let Some(label) = run
            .status
            .as_deref()
            .map(activity::label)
            .filter(|l| !l.is_empty())
        {
            lines.push(tr!("graph-state") + &label);
        }
        if let Some(j) = &run.failed {
            let mut last: HashMap<&str, &str> = HashMap::new();
            run.checks.iter().for_each(|c| {
                last.insert(&c.key, &c.result);
            });
            let count = last.values().filter(|r| **r != "通过").count();
            let said = tr!(
                "graph-review",
                resultLabel = activity::result_label(&j.result),
                checkLabel = activity::check_label(&j.key),
                reason = j.reason.as_str()
            );
            lines.push(if count > 1 {
                said + &tr!("graph-not-passed-in-all", failedCount = count)
            } else {
                said
            });
        }
        if !run.claims.is_empty() {
            lines.push(tr!("details-claimed-agent-says") + &run.claims_line());
        }
        let progress = run.progress();
        if !progress.is_empty() {
            lines.push(tr!("details-latest-progress-agent-says") + &progress);
        }
        if let Some(t) = &run.test {
            lines.push(
                activity::test_label(t)
                    + &if t == "stale" {
                        tr!("graph-code-changed-so-old")
                    } else {
                        String::new()
                    },
            );
        }
        if !run.questions.is_empty() {
            lines.push(tr!(
                "graph-click-question-mark-answer",
                count = run.questions.len()
            ));
        }
        if lines.is_empty() {
            String::new()
        } else {
            format!("\n\n{}", lines.join("\n"))
        }
    }
    fn boundary_hint(&self, id: &str) -> String {
        let signals = self.data.as_ref().and_then(|d| d.signals.borrow().clone());
        let Some(layer) = signals else {
            return String::new();
        };
        let found = layer.of_step(id).find_map(|n| {
            Some((
                n.name(),
                layer.checks.get(&n.id)?.iter().find(|c| c.failed())?,
            ))
        });
        found
            .map(|(name, c)| format!("\n\n{name} · {}\n{}", c.basis_text(), c.details()))
            .unwrap_or_default()
    }
    /// The focused item and its state, for people who cannot see the map.
    pub fn spoken(&self) -> String {
        let (Some(d), Some(id)) = (&self.data, &self.look.focus) else {
            return tr!("nav-graph");
        };
        if !d.has(id) {
            return tr!("nav-graph");
        }
        let said = format!("{id} {}", d.title(id));
        let badge = self
            .look
            .requirements
            .as_ref()
            .filter(|_| self.look.show_requirements)
            .and_then(|r| Some(super::requirement_hint(r.steps.get(id)?, Some(r))));
        badge.map_or(said.clone(), |b| format!("{said} · {b}"))
    }

    // ------------------------------------------------------------ keys

    pub fn key(&mut self, key: Key, shift: bool, ctrl: bool, now: f64) -> Option<Act> {
        let cur = self
            .look
            .focus
            .clone()
            .or_else(|| self.look.sel.first().cloned());
        let next = match key {
            Key::Up => self.neighbour(cur.as_deref(), 0, -1),
            Key::Down => self.neighbour(cur.as_deref(), 0, 1),
            Key::Left => self.neighbour(cur.as_deref(), -1, 0),
            Key::Right => self.neighbour(cur.as_deref(), 1, 0),
            Key::Space => {
                let id = cur?;
                return Some(if ctrl {
                    Act::Click {
                        id,
                        shift: false,
                        ctrl,
                    }
                } else {
                    Act::Select {
                        ids: vec![id.clone()],
                        focus: Some(id),
                    }
                });
            }
            Key::Enter => return cur.map(Act::Enter),
            Key::ZoomIn => {
                self.zoom_by(1.25, now);
                return None;
            }
            Key::ZoomOut => {
                self.zoom_by(0.8, now);
                return None;
            }
            Key::Fit => {
                self.fit(now);
                return None;
            }
        }?;
        self.reveal(&next, now);
        Some(if ctrl && !shift {
            Act::Focus(next)
        } else {
            Act::Click {
                id: next,
                shift,
                ctrl: false,
            }
        })
    }
    fn neighbour(&self, id: Option<&str>, dx: i32, dy: i32) -> Option<String> {
        let l = &self.layout;
        let first = |rows: &[RowBox]| rows.first().map(|r| r.id.clone());
        let Some(id) = id else {
            return l.stages.first().and_then(|s| first(&s.rows));
        };
        if let Some(row) = l.row(id) {
            let s = &l.stages[row.stage];
            if dy != 0 {
                if let Some(r) = row
                    .index
                    .checked_add_signed(dy as isize)
                    .and_then(|i| s.rows.get(i))
                {
                    return Some(r.id.clone());
                }
                let at = |band: Option<usize>, col| {
                    l.stages
                        .iter()
                        .find(|x| Some(x.band) == band && col == Some(x.col))
                };
                if dy < 0 {
                    return at(s.band.checked_sub(1), Some(s.col))?
                        .rows
                        .last()
                        .map(|r| r.id.clone());
                }
                let below = at(Some(s.band + 1), Some(s.col))
                    .or_else(|| l.stages.iter().find(|x| x.band == s.band + 1));
                if let Some(b) = below {
                    return first(&b.rows);
                }
                let key = |m: &&super::layout::ModBox| {
                    (m.dock.abs_diff(s.col), m.r.y as i64, m.r.x as i64)
                };
                return l.mods.iter().min_by_key(key).map(|m| m.id.clone());
            }
            let side = l
                .stages
                .iter()
                .find(|x| x.band == s.band && x.col as i32 == s.col as i32 + dx)?;
            return side
                .rows
                .iter()
                .min_by(|a, b| {
                    (a.cy() - row.cy())
                        .abs()
                        .total_cmp(&(b.cy() - row.cy()).abs())
                })
                .map(|r| r.id.clone());
        }
        let m = l.module(id)?;
        let to = pt(
            m.r.mid().x + dx as f64 * (MOD_W + MOD_GAP),
            m.r.y + MOD_H / 2.0 + dy as f64 * (MOD_H + MOD_GAP),
        );
        if let Some(n) = l.mods.iter().find(|n| n.id != m.id && n.r.has(to)) {
            return Some(n.id.clone());
        }
        if dy < 0 {
            return l
                .stages
                .iter()
                .filter(|s| s.col == m.dock)
                .max_by_key(|s| s.band)?
                .rows
                .last()
                .map(|r| r.id.clone());
        }
        let ahead = |n: &&super::layout::ModBox| {
            dx > 0 && n.r.x > m.r.x + 1.0 || dx < 0 && n.r.x < m.r.x - 1.0
        };
        let far = |n: &&super::layout::ModBox| {
            ((n.r.x - m.r.x).abs() as i64, (n.r.y - m.r.y).abs() as i64)
        };
        l.mods
            .iter()
            .filter(ahead)
            .min_by_key(far)
            .map(|n| n.id.clone())
    }

    /// Where an item is in the window now.
    pub fn place_of(&self, id: &str) -> Option<Rect> {
        self.layout.rect_of(id).map(|r| self.s(r))
    }
    pub fn run(&self, id: &str) -> Option<&StepRun> {
        self.runs.get(id)
    }
    pub fn proposal(&self, id: &str) -> Option<(ActivityEvent, Option<TaskActivity>)> {
        self.proposals
            .iter()
            .find(|p| p.0.id == id)
            .map(|p| (p.0.clone(), p.1.clone()))
    }
    pub fn column_width(&self) -> f64 {
        CARD_W * self.zoom
    }
}

fn wish(fades: &mut Fades, wanted: Vec<(String, Option<String>)>, motion: bool) {
    let keep: HashSet<&String> = wanted.iter().map(|w| &w.0).collect();
    fades.retain(|id, f| {
        if !keep.contains(id) {
            f.target = 0.0;
        }
        motion || f.target > 0.0
    });
    for (id, kind) in wanted {
        let f = fades.entry(id).or_insert(Fading {
            value: 0.0,
            target: 1.0,
            kind: None,
        });
        f.target = 1.0;
        f.kind = kind;
        if !motion {
            f.value = 1.0;
        }
    }
}
fn step(fades: &mut Fades, dt: f64, motion: bool) -> bool {
    let mut busy = false;
    fades.retain(|_, f| {
        let far = f.target - f.value;
        f.value += if motion {
            far.signum() * far.abs().min(dt / NORMAL)
        } else {
            far
        };
        if (f.value - f.target).abs() < 0.01 {
            f.value = f.target;
            return f.target > 0.0;
        }
        busy = true;
        true
    });
    busy
}
