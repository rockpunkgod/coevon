//! Draws the map: cards of steps, modules, the lines between them, and the agents' work on top.

use super::layout::{
    CARD_W, GAP, Kind, MARGIN, MOD_GAP, MOD_H, MOD_W, ModBox, ROW_H, Route, RowBox, StageBox,
    UNLINKED,
};
use super::view::{Act, Graph, Mark};
use crate::model::activity::{self, ActivityEvent, ProposalItem, StepRun, TaskActivity};
use crate::model::host_types::{RequirementStep, RequirementsState, task_name};
use crate::model::map::{HOW, MapData, Module, how_shown};
use crate::model::signals::SignalOverlay;
use crate::paint::{Color, Icon, Painter, Pt, Rect, font, pt, rect, rgb};
use crate::tr;
use std::collections::{HashMap, HashSet};

type P<'a> = &'a mut dyn Painter;

const MIN_TEXT: f64 = 12.0;
const MIN_ID: f64 = 11.0;

/// How a label's box is drawn.
struct Tag {
    fg: Color,
    bg: Color,
    stroke: Color,
    size: f64,
    wrap: bool,
    most: f64,
    /// The box hangs below the point instead of standing around it.
    hang: bool,
}

impl Tag {
    fn wrapping(self, most: f64) -> Tag {
        Tag {
            wrap: true,
            most,
            ..self
        }
    }
    fn hanging(self) -> Tag {
        Tag { hang: true, ..self }
    }
}

fn tag(p: P, words: &str, at: Pt, t: Tag) -> Rect {
    if words.is_empty() {
        return Rect::default();
    }
    let f = font(t.size).center();
    let full = p.width(words, f);
    let wraps = t.wrap && full > t.most;
    let (w, h) = if wraps {
        let (w, h) = p.wrapped(words, f, t.most);
        (w.min(t.most), h.min(t.size * 1.4 * 5.0) + 7.0)
    } else {
        (full.min(t.most), t.size * 1.45 + 6.0)
    };
    let r = rect(
        at.x - w / 2.0 - 7.0,
        if t.hang { at.y } else { at.y - h / 2.0 },
        w + 14.0,
        h,
    );
    let radius = if h > 24.0 { 7.0 } else { h / 2.0 };
    p.fill_round(r, radius, t.bg);
    p.stroke_round(r, radius, t.stroke, 1.0, false);
    p.text(
        words,
        rect(r.x + 7.0, r.y + 2.0, r.w - 14.0 + 1.0, r.h - 4.0),
        t.fg,
        f.wrap(wraps),
    );
    r
}

pub fn state_icon(kind: &str) -> Icon {
    match kind {
        "reading" => Icon::Reading,
        "modified" => Icon::Modified,
        "pending" => Icon::Pending,
        "returned" => Icon::Returned,
        "failed" | "red" => Icon::Failed,
        "undetermined" => Icon::Undetermined,
        "green" => Icon::Passed,
        "stale" => Icon::Expired,
        _ => Icon::Question,
    }
}
/// A module's picture, from the words the map uses for its kind.
pub fn module_icon(m: &Module) -> Icon {
    let k = format!("{} {}", m.kind, m.group);
    let has = |words: &[&str]| words.iter().any(|w| k.contains(w));
    match () {
        _ if has(&["邮件"]) => Icon::Mail,
        _ if has(&["数据"]) => Icon::Data,
        _ if has(&["窗口", "桌面"]) => Icon::Window,
        _ if has(&["网页", "对外"]) => Icon::Web,
        _ if has(&["API", "服务"]) => Icon::Service,
        _ if has(&["电机"]) => Icon::Motor,
        _ if has(&["遥控"]) => Icon::Remote,
        _ if has(&["惯性", "IMU"]) => Icon::Rotate,
        _ if has(&["上位机", "视觉"]) => Icon::Camera,
        _ if has(&["时钟", "时基", "定时"]) => Icon::Clock,
        _ if has(&["RTOS", "中间件"]) => Icon::Data,
        _ if has(&["看门狗", "中断", "系统"]) => Icon::Gear,
        _ if has(&["板外"]) => Icon::Remote,
        _ => Icon::Link,
    }
}
/// A requirement's state: its word, its picture and its tone.
pub fn requirement_look(state: &str) -> (String, Icon, &'static str) {
    match state {
        "failed" => (tr!("graph-not-passed"), Icon::Failed, "failed"),
        "waiting" => (tr!("graph-waiting-for-you"), Icon::Person, "stale"),
        "working" => (tr!("tasks-in-progress"), Icon::Play, "reading"),
        "open" => (tr!("graph-not-dispatched-yet"), Icon::Document, ""),
        "stopped" => (tr!("graph-not-finished"), Icon::Stop, ""),
        "reverted" => (tr!("graph-reverted"), Icon::Returned, ""),
        "done" => (tr!("run-done"), Icon::Passed, "green"),
        _ => (tr!("graph-state-unknown"), Icon::Unknown, ""),
    }
}
pub fn requirement_hint(mark: &RequirementStep, all: Option<&RequirementsState>) -> String {
    let mut lines = vec![
        tr!("graph-requirement", goal = mark.goal.as_str()),
        mark.text.clone(),
    ];
    if let Some(s) = all.and_then(|a| {
        a.items
            .iter()
            .find(|r| r.id == mark.requirement)?
            .status
            .as_ref()
    }) {
        let version = tr!("graph-version-2", version = s.version);
        let mut more = Vec::new();
        if !mark.text.contains(&version) {
            more.push(version);
        }
        if let Some(passed) = s.passed.filter(|_| s.total > 0) {
            more.push(tr!(
                "details-item-by-item-review",
                passed = passed,
                total = s.total
            ));
        }
        if !more.is_empty() {
            lines.push(more.join(" · "));
        }
    }
    if mark.more > 0 {
        lines.push(tr!("graph-step-also-part", more = mark.more));
    }
    lines.join("\n")
}

/// What is bright in this picture, worked out once.
struct Frame {
    d: std::rc::Rc<MapData>,
    preview: Option<HashSet<String>>,
    bright: Option<HashSet<String>>,
    focus: HashSet<String>,
    dim: f64,
    /// Said under a focused step: who works on it and how far it got.
    callouts: Vec<(Rect, String)>,
}

impl Graph {
    fn dim_of(&self, f: &Frame, id: &str) -> f64 {
        let lit = f.bright.as_ref().is_none_or(|b| b.contains(id))
            || f.preview.is_none() && self.selected.contains(id);
        if lit { 1.0 } else { 1.0 - 0.68 * f.dim }
    }
    fn dim_stage(&self, f: &Frame, s: &StageBox) -> f64 {
        s.rows
            .iter()
            .map(|r| self.dim_of(f, &r.id))
            .reduce(f64::max)
            .unwrap_or(1.0)
    }
    fn seen(&self, r: Rect) -> bool {
        let r = self.s(r);
        r.right() > -40.0
            && r.bottom() > -40.0
            && r.x < self.size.x + 40.0
            && r.y < self.size.y + 40.0
    }
    fn chip(&self, size: f64) -> Tag {
        let pal = &self.look.palette;
        Tag {
            fg: pal.text2,
            bg: pal.card_raised,
            stroke: pal.card_stroke,
            size,
            wrap: false,
            most: 140.0,
            hang: false,
        }
    }
    fn band_size(&self) -> f64 {
        (14.0 * self.zoom).clamp(12.0, 16.0)
    }

    pub fn draw(&mut self, p: P) {
        self.marks.clear();
        let Some(d) = self.data.clone() else { return };
        let z = self.zoom;
        let preview = activity::view().preview.clone();
        let mut focus = self.selected.clone();
        focus.extend(
            self.hover
                .iter()
                .filter(|h| !h.starts_with("stage:"))
                .cloned(),
        );
        let mut f = Frame {
            d,
            bright: preview.clone().or_else(|| self.look.highlight.clone()),
            preview,
            focus,
            dim: self.dim,
            callouts: vec![],
        };
        let mut marks = Vec::new();
        let pal = &self.look.palette;

        // The paper's dots spread out instead of crowding when zoomed far out.
        let mut scale = z;
        while scale < 0.75 {
            scale *= 2.0;
        }
        let step = 24.0 * scale;
        let from = pt(
            (-self.cam.x * z).rem_euclid(step),
            (-self.cam.y * z).rem_euclid(step),
        );
        p.dots(
            rect(0.0, 0.0, self.size.x, self.size.y),
            from,
            step,
            1.1 * scale,
            pal.text3.fade(if pal.dark { 0.30 } else { 0.34 }),
        );

        for (dock, r) in self.layout.docks.iter().filter(|x| self.seen(x.1)) {
            let r = self.s(*r);
            p.stroke_round(r, 8.0, pal.divider, 1.0, true);
            if *dock == UNLINKED {
                p.text(
                    &tr!("layout-used-by-no-step"),
                    rect(r.x + 2.0, r.y - 22.0, r.w, 18.0),
                    pal.text3,
                    font((12.0 * z).clamp(11.0, 12.5)),
                );
            }
        }

        // The flow between stages runs under the cards.
        for (i, r) in self
            .layout
            .flow
            .iter()
            .enumerate()
            .filter(|r| r.1.kind != Kind::Via)
        {
            let lit = f.focus.contains(&r.source)
                || f.focus.contains(&r.target)
                || self.hover_route == Some(i);
            let mut dim = self.dim_of(&f, &r.source).min(if r.target.is_empty() {
                1.0
            } else {
                self.dim_of(&f, &r.target)
            });
            let thick = if lit { 2.0 } else { 1.4 };
            let (color, width) = match r.kind {
                Kind::Handoff => (pal.line_strong, 2.2),
                Kind::Loop => (pal.loop_, thick),
                Kind::Link => (pal.link, thick),
                _ => (pal.exit, 1.4),
            };
            if r.kind == Kind::Handoff {
                if let (Some(a), Some(b)) =
                    (self.layout.stage(&r.source), self.layout.stage(&r.target))
                {
                    dim = self.dim_stage(&f, a).max(self.dim_stage(&f, b));
                }
            }
            self.route(
                p,
                r,
                color.fade(dim),
                width * (z + 0.25).clamp(0.7, 1.2),
                r.dashed,
            );
        }

        // Interface lines only for what is in focus, unless all of them are asked for.
        let tracing =
            f.preview.is_none() && !self.look.trace.is_empty() && self.look.highlight.is_some();
        for r in &self.layout.uses {
            let both = |set: &Option<HashSet<String>>| {
                set.as_ref()
                    .is_some_and(|s| s.contains(&r.source) && s.contains(&r.target))
            };
            let on_trace = || {
                let sel = self.selected.contains(&r.source) || self.selected.contains(&r.target);
                both(&f.bright)
                    && (sel
                        || self.look.traced.contains_key(&r.source)
                            && self.look.traced.contains_key(&r.target))
            };
            let lit = both(&f.preview)
                || f.focus.contains(&r.source)
                || f.focus.contains(&r.target)
                || tracing && on_trace();
            if lit {
                self.route(p, r, pal.how(&r.how), 1.8, r.how == "配置");
            } else if self.look.all_edges {
                let dim = self.dim_of(&f, &r.source).min(self.dim_of(&f, &r.target));
                self.route(p, r, pal.line.fade(0.55 * dim), 1.0, r.how == "配置");
            }
        }

        for b in &self.layout.bands {
            let at = self.sp(b.at);
            let size = self.band_size();
            let title = font(size).weight(600);
            let w = p.width(&b.title, title);
            p.fill_round(
                rect(at.x - 2.0, at.y, w + 4.0, size * 1.6),
                3.0,
                pal.card.alpha(if pal.dark { 200 } else { 255 }),
            );
            p.text(
                &b.title,
                rect(at.x, at.y, 400.0, size * 1.6),
                pal.text2,
                title,
            );
        }
        for s in self.layout.stages.iter().filter(|s| self.seen(s.r)) {
            self.stage(p, s, &mut f, &mut marks);
        }
        for m in self.layout.mods.iter().filter(|m| self.seen(m.r)) {
            self.module(p, m, &f);
        }
        for r in self.layout.flow.iter().filter(|r| r.kind == Kind::Via) {
            let lit = f.focus.contains(&r.source) || f.focus.contains(&r.target);
            if lit || !r.far || self.look.all_edges {
                let dim = self.dim_of(&f, &r.source).min(self.dim_of(&f, &r.target));
                self.route(
                    p,
                    r,
                    if lit { pal.line_strong } else { pal.line }.fade(dim),
                    if lit { 1.6 } else { 1.1 },
                    true,
                );
            }
        }

        self.draw_proposals(p, &f.d, &mut marks);
        let signals = f.d.signals.borrow().clone();
        if let Some(s) = signals.filter(|_| f.preview.is_none()) {
            self.draw_signals(p, &s);
        }
        if let Some(b) = self.selecting() {
            p.fill_round(b, 0.0, pal.accent_text.alpha(38));
            p.stroke_round(b, 0.0, pal.accent_text, 1.5, false);
        }
        for (row, words) in std::mem::take(&mut f.callouts) {
            let t = Tag {
                fg: pal.text1,
                ..self.chip((11.0 * z).clamp(MIN_ID, 12.0))
            };
            tag(
                p,
                &words,
                pt(row.mid().x, row.bottom() + 3.0),
                t.wrapping((row.w - 16.0).max(160.0)).hanging(),
            );
        }
        self.labels(p, &f);
        if let Some(r) = self
            .look
            .focus
            .as_ref()
            .filter(|_| self.look.keyboard)
            .and_then(|id| self.layout.rect_of(id))
        {
            p.stroke_round(self.s(r).grow(3.0), 7.0, pal.focus, 2.0, false);
        }
        let height = self.legend(p);
        self.legend_height = height;
        self.marks = marks;
    }

    /// Where the breathing rings go: the steps an agent works on now.
    pub fn working(&self) -> Vec<Rect> {
        self.look
            .running
            .iter()
            .filter_map(|id| self.layout.row(id))
            .filter(|r| self.seen(r.r))
            .map(|r| self.s(r.r).grow(3.5))
            .collect()
    }

    fn route(&self, p: P, r: &Route, color: Color, width: f64, dash: bool) {
        if r.pts.len() < 2 {
            return;
        }
        let pts: Vec<Pt> = r.pts.iter().map(|q| self.sp(*q)).collect();
        // Room for the line's width, its corners and its arrowheads.
        const EDGE: f64 = 40.0;
        let out = |far: &dyn Fn(&Pt) -> bool| pts.iter().all(far);
        if out(&|q| q.x < -EDGE)
            || out(&|q| q.y < -EDGE)
            || out(&|q| q.x > self.size.x + EDGE)
            || out(&|q| q.y > self.size.y + EDGE)
        {
            return;
        }
        p.path(&pts, 9.0 * (self.zoom + 0.2).min(1.0), color, width, dash);
        let n = pts.len();
        if r.arrow_end {
            arrow(p, pts[n - 2], pts[n - 1], color, 4.5 + width);
        }
        if r.arrow_start {
            arrow(p, pts[1], pts[0], color, 4.5 + width);
        }
    }

    // ------------------------------------------------------------ labels

    fn labels(&self, p: P, f: &Frame) {
        let (pal, z) = (&self.look.palette, self.zoom);
        // Labels under a card stack downwards, so two lines in focus at one card never cover each other.
        let mut under: HashMap<usize, f64> = HashMap::new();
        for (i, r) in self
            .layout
            .flow
            .iter()
            .enumerate()
            .filter(|r| !r.1.label.is_empty())
        {
            let lit = f.focus.contains(&r.source)
                || f.focus.contains(&r.target)
                || self.hover_route == Some(i);
            let at = self.sp(r.label_at);
            let size = (11.5 * z).clamp(MIN_ID, 12.5);
            match r.kind {
                Kind::Handoff => {
                    let gap = GAP * z - 18.0;
                    if gap >= 44.0 || lit {
                        tag(
                            p,
                            &r.label,
                            at,
                            self.chip((11.0 * z).clamp(MIN_ID, 12.0))
                                .wrapping(gap.min(150.0).max(44.0))
                                .hanging(),
                        );
                    }
                }
                Kind::Exit if z > 0.4 => {
                    tag(
                        p,
                        &r.label,
                        at,
                        Tag {
                            fg: pal.exit,
                            stroke: pal.exit.fade(0.5),
                            ..self.chip(size)
                        },
                    );
                }
                Kind::Loop | Kind::Link if lit || z > 0.6 => {
                    let words = if r.kind == Kind::Loop {
                        format!("↺ {}", r.label)
                    } else {
                        r.label.clone()
                    };
                    let fg = if r.kind == Kind::Loop {
                        pal.loop_
                    } else {
                        pal.link
                    };
                    let t = Tag {
                        fg,
                        stroke: fg.fade(0.5),
                        wrap: lit,
                        ..self.chip(size)
                    };
                    if let Some(room) = r.beside {
                        let w = p.width(&words, font(size)) + 14.0;
                        if w <= room * z {
                            tag(p, &words, pt(at.x - w / 2.0, at.y), t);
                        } else if let Some(row) = self.layout.row(&r.source).filter(|_| lit) {
                            let card = self.s(self.layout.stages[row.stage].r);
                            let most = (card.w - 14.0).max(60.0);
                            let top = under
                                .get(&row.stage)
                                .copied()
                                .unwrap_or(card.bottom() + 6.0);
                            let drawn = tag(
                                p,
                                &words,
                                pt(card.x + (w - 14.0).min(most) / 2.0 + 7.0, top),
                                t.wrapping(most).hanging(),
                            );
                            under.insert(row.stage, drawn.bottom() + 4.0);
                        }
                    } else {
                        let most = if r.gutter {
                            (GAP * z - 30.0).max(40.0)
                        } else if lit {
                            300.0
                        } else {
                            140.0
                        };
                        tag(p, &words, at, Tag { most, ..t });
                    }
                }
                Kind::Via if lit && z > 0.5 => {
                    tag(p, &r.label, at, self.chip((10.5 * z).clamp(MIN_ID, 11.5)));
                }
                _ => {}
            }
        }
        if z < 0.5 || f.focus.len() > 3 {
            return;
        }
        // A label on a line into the docks stays below the band's title and above the module it reaches.
        let size = (10.5 * z).clamp(MIN_ID, 11.5);
        let half = (size * 1.45 + 6.0) / 2.0;
        let floor = self
            .layout
            .bands
            .iter()
            .find(|b| b.modules)
            .map_or(f64::MIN, |b| {
                self.sy(b.at.y) + self.band_size() * 1.6 + half + 2.0
            });
        for r in &self.layout.uses {
            let at = if f.focus.contains(&r.target) {
                let q = self.sp(r.pts[0]);
                pt(q.x + 13.0 * z + 6.0, q.y - 9.0)
            } else if f.focus.contains(&r.source) {
                let y = (self.sy(r.label_at.y) - 9.0).max(floor);
                if self
                    .layout
                    .module(&r.target)
                    .is_some_and(|m| y > self.sy(m.r.y) - half - 2.0)
                {
                    continue;
                }
                pt(self.sx(r.label_at.x), y)
            } else {
                continue;
            };
            let c = pal.how(&r.how);
            tag(
                p,
                &how_shown(&r.how),
                at,
                Tag {
                    fg: c,
                    stroke: c.fade(0.5),
                    ..self.chip(size)
                },
            );
        }
    }

    // ------------------------------------------------------------ cards

    fn stage(&self, p: P, s: &StageBox, f: &mut Frame, marks: &mut Vec<Mark>) {
        let (pal, z) = (&self.look.palette, self.zoom);
        let r = self.s(s.r);
        let dim = self.dim_stage(f, s);
        let lane = pal.lane(s.slot);
        let radius = (8.0 * z).clamp(4.0, 8.0);
        p.fill_round(r, radius, pal.card.fade(dim.max(0.55)));
        p.stroke_round(r, radius, pal.card_stroke.fade(dim), 1.0, false);
        let head = self.s(s.header);
        if self.hover.as_deref().and_then(|h| h.strip_prefix("stage:")) == Some(&s.id) {
            p.fill_round(head.grow(-3.0), 5.0, pal.subtle_hover);
        }
        p.fill_round(
            rect(
                head.x + 6.0 * z,
                head.y + 13.0 * z,
                (3.5 * z).max(3.0),
                34.0 * z,
            ),
            2.0,
            lane.fade(dim),
        );
        let Some(stage) = f.d.stage(&s.id) else {
            return;
        };
        let size = (15.0 * z).clamp(12.0, 17.0);
        let sub_size = (11.5 * z).clamp(MIN_ID, 12.5);
        let line = size * 1.45;
        // A header too short for the name's line leaves it out; the rest is drawn as usual.
        if head.h >= line {
            let two = head.h >= line + sub_size * 1.4 + 10.0;
            let top = head.y
                + if two {
                    ((head.h - line - sub_size * 1.4) / 2.0 - 1.0).max(6.0)
                } else {
                    (head.h - line) / 2.0
                };
            let chip_size = (size * 0.82).max(MIN_ID);
            let chip_h = (size * 1.3).max(chip_size * 1.4);
            let words = p.width(&s.id, font(chip_size).weight(700)) + 10.0;
            let chip = rect(
                head.x + 18.0 * z,
                top + (line - chip_h) / 2.0,
                (size * 1.7).max(chip_size * 2.1).max(words),
                chip_h,
            );
            p.fill_round(chip, 4.0, pal.lane_soft(s.slot).fade(dim));
            p.text(
                &s.id,
                chip,
                lane.fade(dim),
                font(chip_size).weight(700).center(),
            );
            let x = chip.right() + 8.0;
            p.text(
                &stage.name,
                rect(x, top, (head.right() - x - 8.0).max(10.0), line),
                pal.text1.fade(dim),
                font(size).weight(600),
            );
            if two {
                let mut sub = tr!(
                    "graph-text-2",
                    laneLabel = crate::tr::data(&f.d.lane_name(f.d.lane_of(&stage.lane))),
                    count = s.rows.len()
                );
                if s.parallel {
                    sub += &tr!("graph-parallel");
                }
                if !stage.tag.is_empty() {
                    sub += &format!(" · {}", stage.tag);
                }
                if self.look.unreviewed.contains(&s.id) {
                    sub += &tr!("graph-draft-not-reviewed-yet");
                }
                p.text(
                    &sub,
                    rect(
                        head.x + 18.0 * z,
                        top + line,
                        head.w - 26.0 * z,
                        sub_size * 1.4,
                    ),
                    pal.text3.fade(dim),
                    font(sub_size),
                );
            }
        }
        p.path(
            &[
                pt(head.x + 1.0, head.bottom()),
                pt(head.right() - 1.0, head.bottom()),
            ],
            0.0,
            pal.divider.fade(dim),
            1.0,
            false,
        );
        for (words, g) in &s.groups {
            let g = self.s(*g);
            if g.h >= MIN_ID * 1.3 {
                let f = font((11.5 * z).clamp(MIN_ID, 12.0)).weight(600);
                p.text(
                    words,
                    rect(g.x + 36.0 * z, g.y + 2.0, g.w - 44.0 * z, g.h - 2.0),
                    pal.text3.fade(dim),
                    f,
                );
            }
        }
        let rail = r.x + 22.0 * z;
        if let [first, .., last] = s.rows.as_slice() {
            let (a, b) = (self.sy(first.cy()), self.sy(last.cy()));
            if s.parallel {
                for x in [rail - 3.0 * z, rail + 3.0 * z] {
                    p.path(
                        &[pt(x, a), pt(x, b)],
                        0.0,
                        pal.divider.fade(dim),
                        1.2,
                        false,
                    );
                }
            } else {
                p.path(
                    &[pt(rail, a), pt(rail, b)],
                    0.0,
                    pal.divider.mix(lane, 0.45).fade(dim),
                    (2.0 * z).max(1.5),
                    false,
                );
            }
        }
        for row in &s.rows {
            self.row(p, row, lane, rail, f, marks);
        }
    }

    fn row(
        &self,
        p: P,
        row: &RowBox,
        lane: Color,
        rail: f64,
        f: &mut Frame,
        marks: &mut Vec<Mark>,
    ) {
        let (pal, z) = (&self.look.palette, self.zoom);
        let d = f.d.clone();
        let Some(n) = d.step(&row.id) else { return };
        let id = row.id.as_str();
        let dim = self.dim_of(f, id);
        let r = self.s(row.r);
        let inner = rect(r.x + 4.0, r.y + 1.5, r.w - 8.0, (r.h - 3.0).max(1.0));
        let selected = self.selected.contains(id);
        let hops = self.look.traced.get(id);
        let run = self.runs.get(id);
        let state = run.and_then(StepRun::kind);
        let tone = state.map_or(pal.accent, |s| pal.tone(s));
        let radius = (5.0 * z).clamp(3.0, 5.0);
        if state.is_some() {
            p.fill_round(
                inner,
                radius,
                tone.alpha(if pal.dark { 0x38 } else { 0x26 }).fade(dim),
            );
        }
        let fill = if selected {
            Some(pal.accent_soft)
        } else if f.preview.as_ref().is_some_and(|s| s.contains(id)) {
            Some(pal.accent_faint.fade(1.8))
        } else if hops.is_some() {
            Some(pal.accent_faint.fade(1.4))
        } else {
            self.look
                .matches
                .as_ref()
                .filter(|m| m.contains(id))
                .map(|_| pal.accent_faint)
        };
        if let Some(c) = fill {
            p.fill_round(inner, radius, c);
        }
        if let Some(g) = self.glow.get(id).filter(|g| **g > 0.0) {
            p.fill_round(inner, radius, pal.subtle_hover.fade(g * 1.6));
        }
        if let Some(s) = state {
            p.stroke_round(
                inner,
                radius,
                tone.fade(dim),
                if matches!(s, "failed" | "undetermined" | "returned") {
                    2.0
                } else {
                    1.2
                },
                false,
            );
        }
        if let Some(o) = self.outlines.get(id) {
            // Changed outside the plan is a heavy solid line, changed as planned a solid one, planned but untouched dashed.
            let (c, w, dash) = self.mark_line(o.kind.as_deref());
            p.stroke_round(
                rect(inner.x - 2.0, inner.y - 1.0, inner.w + 4.0, inner.h + 2.0),
                radius,
                c.fade(o.value),
                w,
                dash,
            );
        }
        if selected {
            p.fill_round(
                rect(inner.x, inner.y + inner.h * 0.25, 3.0, inner.h * 0.5),
                1.5,
                pal.accent,
            );
        }
        let live = run.map(said).unwrap_or_default();
        if !live.is_empty() && (selected || self.hover.as_deref() == Some(id)) {
            f.callouts.push((r, live.join("\n")));
        }
        let cy = r.y + r.h / 2.0;
        let dot = (4.2 * z).clamp(2.2, 5.0);
        p.fill_circle(pt(rail, cy), dot + 1.6, pal.card);
        p.fill_circle(
            pt(rail, cy),
            dot,
            if selected || hops.is_some() {
                pal.accent
            } else {
                lane
            }
            .fade(dim),
        );
        if d.recent.contains(id) {
            p.stroke_circle(pt(rail, cy), dot + 3.0, pal.ok.fade(dim), 1.3);
        }
        if r.h < 9.0 {
            return;
        }
        let size = (13.0 * z).clamp(MIN_TEXT, 14.0);
        let small = r.h < size * 1.25;
        let id_font = font((11.5 * z).clamp(MIN_ID, 12.5)).weight(600);
        let x = rail + 13.0 * z;
        let id_width = p.width(id, id_font);
        if r.h >= id_font.size * 1.15 {
            p.text(
                id,
                rect(x, r.y, id_width + 2.0, r.h),
                if selected { pal.accent_text } else { pal.text2 }.fade(dim),
                id_font,
            );
        }
        let tx = x + (36.0 * z).max(id_width + 7.0);
        let title = font(size).weight(if selected { 600 } else { 400 });
        // The name is sized first: a long one keeps at least four ideographs' worth of room.
        let edge = r.right() - 8.0;
        let title_end =
            tx + if small {
                0.0
            } else {
                (p.width(&n.title, title) + 3.0).min(4.0 * size)
            } + 6.0;
        let room = (edge - title_end).max(0.0);
        let mut run_marks = 0;
        if let Some(run) = run {
            run_marks += i32::from(state.is_some()) + i32::from(!run.questions.is_empty());
            if !small {
                run_marks += i32::from(run.test.is_some()) + i32::from(!live.is_empty());
            }
        }
        let badge = self.badges.get(id).is_some_and(|b| b.kind.is_some());
        let count = run_marks + i32::from(badge);
        let dot_room = if self.look.changed.contains(id) {
            2.0 * (3.4 * z).clamp(2.4, 3.6) + 4.0
        } else {
            0.0
        };
        let hop = hops.filter(|_| !small).map(|h| {
            format!(
                "{}{h}",
                if self.look.trace == "up" {
                    '↑'
                } else {
                    '↓'
                }
            )
        });
        let hop_font = font(MIN_ID).weight(600).center();
        let hop_width = hop.as_ref().map_or(0.0, |h| p.width(h, hop_font) + 10.0);
        let hop_room = if hop.is_some() { hop_width + 6.0 } else { 0.0 };
        let tail = dot_room + hop_room;
        let normal = if small {
            (11.0 * z).clamp(8.0, 12.0)
        } else {
            18.0
        };
        let h = ((room - tail) / count.max(1) as f64 - 4.0)
            .max(8.0)
            .min(normal);
        // Once every small mark fits, their words share what is left. Otherwise the run's marks come first.
        let fits = room + 0.5 >= count as f64 * (h + 4.0) + tail;
        let kept = if fits { tail } else { 0.0 };
        let mut right = edge;
        if let Some(run) = run {
            let left = title_end + kept + if badge && fits { h + 4.0 } else { 0.0 };
            right = self.run_marks(
                p,
                id,
                run,
                cy,
                right,
                left,
                dim,
                small,
                h,
                run_marks,
                !live.is_empty(),
                marks,
            );
        }
        right = self.requirement_mark(p, id, cy, right, title_end + kept, dim, small, h, marks);
        right = self.changed_mark(
            p,
            id,
            cy,
            right,
            title_end + if fits { hop_room } else { 0.0 },
            dim,
            small,
            marks,
        );
        if small {
            return;
        }
        if let Some(h) = hop.filter(|_| right - hop_width >= tx) {
            let b = rect(right - hop_width, cy - 9.0, hop_width, 18.0);
            p.fill_round(b, 9.0, pal.accent);
            p.text(&h, b, pal.on_accent, hop_font);
            right -= hop_room;
        }
        if z >= 0.62 {
            let order = |how: &str| HOW.iter().position(|x| x.0 == how);
            let mut links: Vec<_> = d
                .links_of(id)
                .filter(|kv| !self.layout.hubs.contains(kv.0))
                .collect();
            links.sort_by_key(|kv| order(&kv.1.how));
            let bf = font((10.5 * z).clamp(MIN_ID, 11.5));
            let least = title_end.max(tx + 60.0);
            let mut shown = 0;
            for (id, info) in &links {
                let Some(m) = self.layout.module(id) else {
                    continue;
                };
                if shown == 2 && links.len() > 3 {
                    let more = format!("+{}", links.len() - 2);
                    let w = p.width(&more, bf) + 8.0;
                    if right - w >= least {
                        p.text(
                            &more,
                            rect(right - w, r.y, w, r.h),
                            pal.text3.fade(dim),
                            bf.center(),
                        );
                        right -= w + 3.0;
                    }
                    break;
                }
                let w = p.width(&m.short, bf) + 16.0;
                if right - w < least {
                    break;
                }
                let k = (z + 0.1).min(1.0);
                let b = rect(right - w, cy - 9.0 * k, w, 18.0 * k);
                let c = pal.how(&info.how);
                p.fill_round(b, 4.0, pal.subtle.fade(dim * 2.0));
                p.stroke_round(b, 4.0, c.fade(0.55 * dim), 1.0, info.how == "配置");
                p.fill_circle(pt(b.x + 6.0, cy), 2.4, c.fade(dim));
                p.text(
                    &m.short,
                    rect(b.x + 10.0, b.y, b.w - 11.0, b.h),
                    pal.text2.fade(dim),
                    bf,
                );
                right -= w + 4.0;
                shown += 1;
            }
        }
        let width = right - tx - 2.0;
        if width <= 0.0 {
            return;
        }
        // The progress line gets its own row only when both lines fit at their smallest.
        if !live.is_empty() && r.h >= size * 1.3 + MIN_ID * 1.45 {
            let top = (r.h * 0.52).max(11.5);
            let title = font(size.min(12.5)).weight(title.weight);
            p.text(
                &n.title,
                rect(tx, r.y + 1.0, width, top),
                pal.text1.fade(dim),
                title,
            );
            p.text(
                &live.join(" · "),
                rect(tx, r.y + top, width, (r.h - top - 1.0).max(8.0)),
                pal.accent_text.fade(dim),
                font(MIN_ID),
            );
        } else {
            p.text(
                &n.title,
                rect(tx, r.y, width, r.h),
                pal.text1.fade(dim),
                title,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn run_marks(
        &self,
        p: P,
        id: &str,
        run: &StepRun,
        cy: f64,
        mut right: f64,
        left: f64,
        dim: f64,
        small: bool,
        h: f64,
        mut rest: i32,
        live: bool,
        marks: &mut Vec<Mark>,
    ) -> f64 {
        let (pal, z) = (&self.look.palette, self.zoom);
        let words = font((10.5 * z).clamp(MIN_ID, 11.5)).weight(600);
        let on = pal.on_accent.fade(dim);
        // Each remaining mark keeps room for its picture before this one shows words.
        let floor = |right: f64, rest: i32| {
            if right - left >= rest as f64 * (h + 4.0) - 4.0 {
                left + (rest - 1) as f64 * (h + 4.0)
            } else {
                f64::INFINITY
            }
        };
        if let Some(state) = run.kind().filter(|_| right - left >= h) {
            let label = if !small && z >= 0.55 {
                activity::label(state)
            } else {
                String::new()
            };
            let mut w = h + if label.is_empty() {
                0.0
            } else {
                p.width(&label, words) + 5.0
            };
            let shows = !label.is_empty() && right - w >= floor(right, rest);
            if !shows {
                w = h;
            }
            let b = rect(right - w, cy - h / 2.0, w, h);
            p.fill_round(b, h / 2.0, pal.tone(state).fade(dim));
            p.icon(state_icon(state), rect(b.x, b.y, h, h), h * 0.6, on);
            if shows {
                p.text(&label, rect(b.x + h - 3.0, b.y, w - h + 2.0, h), on, words);
            }
            right -= w + 4.0;
            rest -= 1;
        }
        if !run.questions.is_empty() && right - left >= h {
            let many = run.questions.len();
            let mut count = if !small && many > 1 {
                many.to_string()
            } else {
                String::new()
            };
            let mut w = h + if count.is_empty() {
                0.0
            } else {
                p.width(&count, words) + 3.0
            };
            if right - w < floor(right, rest) {
                count.clear();
                w = h;
            }
            let b = rect(right - w, cy - h / 2.0, w, h);
            p.fill_round(b, h / 2.0, pal.tone("question").fade(dim));
            p.icon(Icon::Question, rect(b.x, b.y, h, h), h * 0.6, on);
            if !count.is_empty() {
                p.text(&count, rect(b.x + h - 3.0, b.y, w - h + 2.0, h), on, words);
            }
            marks.push(Mark {
                r: b,
                act: Act::Questions(id.into(), b.mid()),
                tip: tr!("graph-click-answer", id = id, count = many),
                priority: 3,
            });
            right -= w + 4.0;
            rest -= 1;
        }
        if small {
            return right;
        }
        if let Some(test) = run.test.as_deref().filter(|_| right - left >= h) {
            let c = pal.tone(test);
            let mut label = if test == "stale" && z >= 0.6 {
                tr!("graph-expired")
            } else {
                String::new()
            };
            let mut w = h + if label.is_empty() {
                0.0
            } else {
                p.width(&label, words) + 5.0
            };
            if right - w < floor(right, rest) {
                label.clear();
                w = h;
            }
            let b = rect(right - w, cy - h / 2.0, w, h);
            p.fill_round(b, h / 2.0, c.alpha(0x30).fade(dim));
            p.stroke_round(b, h / 2.0, c.fade(dim), 1.2, test == "stale");
            p.icon(
                state_icon(test),
                rect(b.x, b.y, h, h),
                h * 0.55,
                c.fade(dim),
            );
            if !label.is_empty() {
                p.text(
                    &label,
                    rect(b.x + h - 3.0, b.y, w - h + 2.0, h),
                    c.fade(dim),
                    words,
                );
            }
            right -= w + 4.0;
        }
        if live && right - left >= h {
            let i = if run.claims.is_empty() {
                Icon::Speech
            } else {
                Icon::Person
            };
            p.icon(
                i,
                rect(right - h, cy - h / 2.0, h, h),
                h * 0.7,
                pal.accent_text.fade(dim),
            );
            right -= h + 2.0;
        }
        right
    }

    #[allow(clippy::too_many_arguments)]
    fn requirement_mark(
        &self,
        p: P,
        id: &str,
        cy: f64,
        right: f64,
        left: f64,
        dim: f64,
        small: bool,
        h: f64,
        marks: &mut Vec<Mark>,
    ) -> f64 {
        let Some((b, kind)) = self
            .badges
            .get(id)
            .and_then(|b| Some((b, b.kind.as_deref()?)))
        else {
            return right;
        };
        let (label, icon, tone) = requirement_look(kind);
        let (pal, z) = (&self.look.palette, self.zoom);
        let words = font((10.5 * z).clamp(MIN_ID, 11.5)).weight(600);
        let c = if tone.is_empty() {
            pal.text3
        } else {
            pal.tone(tone)
        };
        let a = dim * b.value;
        let mut shows = !small && z >= 0.7;
        let mut w = h + if shows {
            p.width(&label, words) + 6.0
        } else {
            0.0
        };
        if shows && right - w < left {
            w = right - left - 1.0;
            shows = w >= h + 3.0 * words.size;
            if !shows {
                w = h;
            }
        }
        if right - w < left {
            return right;
        }
        let r = rect(right - w, cy - h / 2.0, w, h);
        p.fill_round(r, 4.0, c.alpha(0x26).fade(a));
        p.stroke_round(r, 4.0, c.fade(a), 1.2, false);
        p.icon(icon, rect(r.x, r.y, h, h), h * 0.55, c.fade(a));
        if shows {
            p.text(
                &label,
                rect(r.x + h - 3.0, r.y, w - h + 2.0, h),
                c.fade(a),
                words,
            );
        }
        // A badge on its way out can no longer be clicked.
        let all = self
            .look
            .requirements
            .as_ref()
            .filter(|_| self.look.show_requirements && b.target > 0.0);
        if let Some(mark) = all.and_then(|a| a.steps.get(id)) {
            marks.push(Mark {
                r,
                act: Act::Details(id.into()),
                tip: requirement_hint(mark, all) + &tr!("graph-click-see-step-s"),
                priority: 2,
            });
        }
        right - w - 4.0
    }

    #[allow(clippy::too_many_arguments)]
    fn changed_mark(
        &self,
        p: P,
        id: &str,
        cy: f64,
        right: f64,
        left: f64,
        dim: f64,
        small: bool,
        marks: &mut Vec<Mark>,
    ) -> f64 {
        if !self.look.changed.contains(id) {
            return right;
        }
        let (pal, z) = (&self.look.palette, self.zoom);
        let green = pal.ok.fade(dim);
        let act = Act::Changes(id.into());
        let tip = format!("{id} · {}", tr!("graph-step-has-uncommitted-changes"));
        let words = font((10.5 * z).clamp(MIN_ID, 11.5));
        let label = tr!("graph-changed");
        let w = p.width(&label, words) + 20.0;
        if small || z < 0.55 || right - w < left {
            let r = (3.4 * z).clamp(2.4, 3.6);
            if right - 2.0 * r < left {
                return right;
            }
            p.fill_circle(pt(right - r, cy), r, green);
            marks.push(Mark {
                r: rect(
                    right - 2.0 * r - 3.0,
                    cy - r - 3.0,
                    2.0 * r + 6.0,
                    2.0 * r + 6.0,
                ),
                act,
                tip,
                priority: 2,
            });
            return right - 2.0 * r - 4.0;
        }
        let b = rect(right - w, cy - 9.0, w, 18.0);
        p.fill_round(
            b,
            9.0,
            pal.ok.alpha(if pal.dark { 0x33 } else { 0x1F }).fade(dim),
        );
        p.fill_circle(pt(b.x + 8.0, cy), 3.0, green);
        p.text(
            &label,
            rect(b.x + 14.0, b.y, w - 14.0, b.h),
            pal.text1.fade(dim),
            words,
        );
        marks.push(Mark {
            r: b,
            act,
            tip,
            priority: 2,
        });
        right - w - 4.0
    }

    fn module(&self, p: P, m: &ModBox, f: &Frame) {
        let (pal, z) = (&self.look.palette, self.zoom);
        let Some(own) = f.d.module(&m.id) else { return };
        let r = self.s(m.r);
        let dim = self.dim_of(f, &m.id);
        let selected = self.selected.contains(&m.id);
        let hops = self.look.traced.get(&m.id);
        let previewed = f.preview.as_ref().is_some_and(|s| s.contains(&m.id));
        let radius = (7.0 * z).clamp(3.0, 7.0);
        let fill = if m.device {
            pal.card.mix(pal.subtle_hover.alpha(255), 0.06)
        } else {
            pal.card
        };
        p.fill_round(r, radius, fill.fade(dim.max(0.55)));
        if selected {
            p.fill_round(r, radius, pal.accent_soft);
        } else if previewed || hops.is_some() {
            p.fill_round(
                r,
                radius,
                pal.accent_faint.fade(if previewed { 1.8 } else { 1.4 }),
            );
        }
        if let Some(g) = self.glow.get(&m.id).filter(|g| **g > 0.0) {
            p.fill_round(r, radius, pal.subtle_hover.fade(g * 1.6));
        }
        let stroke = if selected {
            pal.accent
        } else if previewed || hops.is_some() {
            pal.accent.fade(0.7)
        } else {
            pal.card_stroke.fade(dim * 1.6)
        };
        p.stroke_round(
            r,
            radius,
            stroke,
            if selected { 1.6 } else { 1.0 },
            m.device,
        );
        let used = f.d.users_of(&m.id).len();
        let k = z.max(0.6);
        let c = if used == 0 {
            pal.text3
        } else {
            pal.accent_text
        }
        .fade(dim);
        p.icon(
            module_icon(own),
            rect(r.x + 4.0, r.y, 26.0 * k, r.h),
            (15.0 * z).clamp(9.0, 16.0),
            c,
        );
        let x = r.x + 30.0 * k;
        let w = r.right() - x - 6.0;
        // The second line shows only when both fit at their smallest, and a box too low even for the short name shows its
        // picture alone.
        let name = font((12.5 * z).clamp(MIN_TEXT, 13.5)).weight(600);
        let kind = font((11.0 * z).clamp(MIN_ID, 12.0));
        if w >= 8.0 && r.h >= name.size * 1.3 + kind.size * 1.45 + 8.0 * z {
            p.text(
                &own.name,
                rect(x, r.y + 4.0 * z, w, r.h / 2.0 - 4.0 * z),
                pal.text1.fade(dim),
                name,
            );
            let far = m
                .via
                .iter()
                .filter_map(|v| self.layout.module(v))
                .find(|b| b.dock != m.dock);
            let more = match far {
                Some(b) => tr!("graph-via", short = b.short.as_str()),
                None if used == 0 => String::new(),
                None if m.hub => tr!("graph-shared", used = used),
                None => tr!("graph-text-4", used = used),
            };
            let c = if m.hub { pal.accent_text } else { pal.text3 }.fade(dim);
            p.text(
                &(own.kind.clone() + &more),
                rect(x, r.y + r.h / 2.0, w, r.h / 2.0 - 4.0 * z),
                c,
                kind,
            );
        } else if w >= 8.0 && r.h >= kind.size * 1.15 {
            p.text(
                &m.short,
                rect(x, r.y, w, r.h),
                pal.text1.fade(dim),
                kind.weight(600),
            );
        }
        if previewed {
            p.stroke_round(r.grow(3.0), radius + 2.0, pal.accent, 2.0, true);
        }
        let mark = font(MIN_ID).weight(600);
        let kept = activity::evidence(&f.d, &m.id).len();
        if z >= 0.45 && kept > 0 {
            let c = pal.accent_text.fade(dim);
            let w = p.width(&kept.to_string(), mark) + 22.0;
            let b = rect(r.x - 4.0, r.y - 8.0, w, 17.0);
            p.fill_round(b, 8.5, pal.card_raised);
            p.stroke_round(b, 8.5, c, 1.0, false);
            p.icon(Icon::Evidence, rect(b.x + 2.0, b.y, 16.0, 17.0), 10.0, c);
            p.text(
                &kept.to_string(),
                rect(b.x + 17.0, b.y, w - 18.0, 17.0),
                c,
                mark,
            );
        }
        if let Some(h) = hops {
            let words = format!(
                "{}{h}",
                if self.look.trace == "up" {
                    '↑'
                } else {
                    '↓'
                }
            );
            let w = p.width(&words, mark) + 10.0;
            let b = rect(r.right() - w + 4.0, r.y - 8.0, w, 17.0);
            p.fill_round(b, 8.5, pal.accent);
            p.text(&words, b, pal.on_accent, mark.center());
        }
    }

    // ------------------------------------------------------------ proposals

    fn draw_proposals(&self, p: P, d: &MapData, marks: &mut Vec<Mark>) {
        if self.proposals.is_empty() {
            return;
        }
        let (pal, z) = (&self.look.palette, self.zoom);
        let (plain, warn) = (pal.tone("proposal"), pal.tone("returned"));
        let size = (12.0 * z).clamp(MIN_ID, 13.5);
        let (big, less) = (font(size).weight(600), font(size * 0.9));
        let mut below: HashMap<&str, usize> = HashMap::new();
        let mut placed: HashMap<String, Rect> = HashMap::new();
        let mut extra = 0;
        let issues: Vec<usize> = self
            .proposals
            .iter()
            .map(|(_, t, items)| {
                if t.is_none() {
                    activity::validate(d, items).len()
                } else {
                    0
                }
            })
            .collect();
        let all = || {
            self.proposals
                .iter()
                .zip(&issues)
                .flat_map(|((e, t, items), n)| items.iter().map(move |i| (e, t.as_ref(), i, *n)))
        };
        let mark = |r: Rect,
                    e: &ActivityEvent,
                    t: Option<&TaskActivity>,
                    i: &ProposalItem,
                    n: usize,
                    priority: i32| Mark {
            r,
            act: Act::Proposal(e.id.clone(), r.mid()),
            tip: proposal_hint(e, t, i, n),
            priority,
        };
        for (e, t, i, n) in all() {
            let Some(id) =
                i.id.as_ref()
                    .filter(|_| matches!(i.op.as_str(), "add_step" | "add_module"))
            else {
                continue;
            };
            let stage = i
                .field("stage")
                .filter(|_| i.op == "add_step")
                .and_then(|s| self.layout.stage(s));
            let at = match stage {
                Some(s) => {
                    let k = below.entry(&s.id).or_default();
                    *k += 1;
                    rect(
                        s.r.x,
                        s.r.bottom() + 10.0 + (*k - 1) as f64 * (ROW_H + 8.0),
                        CARD_W,
                        ROW_H,
                    )
                }
                None => {
                    extra += 1;
                    rect(
                        MARGIN + (extra - 1) as f64 * (MOD_W + MOD_GAP),
                        self.layout.bounds.bottom() - MARGIN + 8.0,
                        MOD_W,
                        MOD_H,
                    )
                }
            };
            placed.insert(id.clone(), at);
            let r = self.s(at);
            let c = if n > 0 || stage.is_none() && i.op == "add_step" {
                warn
            } else {
                plain
            };
            p.fill_round(r, 8.0, pal.card_raised.fade(0.95));
            p.stroke_round(r, 8.0, c, 1.6, true);
            let name = if i.op == "add_step" {
                format!("+ {id}  {}", i.field("title").unwrap_or(""))
            } else {
                format!("+ {}", i.field("name").unwrap_or(id))
            };
            if stage.is_some() {
                p.text(
                    &name,
                    rect(r.x + 10.0, r.y, (r.w - 20.0).max(10.0), r.h),
                    c,
                    big,
                );
            } else {
                let w = (r.w - 14.0).max(10.0);
                p.text(&name, rect(r.x + 8.0, r.y + 2.0, w, r.h / 2.0), c, big);
                let more = if i.op == "add_step" {
                    tr!("graph-new-step-invalid-stage")
                } else {
                    tr!("graph-new-interface", id = id.as_str())
                };
                p.text(
                    &more,
                    rect(r.x + 8.0, r.y + r.h / 2.0, w, r.h / 2.0 - 2.0),
                    c.fade(0.85),
                    less,
                );
            }
            marks.push(mark(r, e, t, i, n, 2));
        }
        let place = |id: &str| {
            self.layout
                .rect_of(id)
                .or_else(|| placed.get(id).copied())
                .or_else(|| self.layout.stage(id).map(|s| s.header))
        };
        for (e, t, i, n) in all() {
            let c = if n > 0 { warn } else { plain };
            let chip = |c: Color| Tag {
                fg: c,
                stroke: c,
                ..self.chip(size * 0.9)
            };
            if i.op == "retire" {
                let Some(row) = i.id.as_ref().and_then(|id| self.layout.row(id)) else {
                    continue;
                };
                let r = self.s(row.r);
                let b = rect(
                    r.x + 2.0,
                    r.y + 1.0,
                    (r.w - 4.0).max(1.0),
                    (r.h - 2.0).max(1.0),
                );
                p.stroke_round(b, 4.0, c, 1.6, true);
                p.path(
                    &[pt(b.x + 6.0, b.mid().y), pt(b.right() - 6.0, b.mid().y)],
                    0.0,
                    c,
                    1.6,
                    false,
                );
                let words = tr!(
                    "graph-retired-moved",
                    field = i.field("destination").unwrap_or("")
                );
                let l = tag(
                    p,
                    &words,
                    pt(b.right() - 70.0, b.bottom() + 2.0),
                    chip(c).hanging(),
                );
                marks.push(mark(b, e, t, i, n, 1));
                marks.push(mark(l, e, t, i, n, 2));
                continue;
            }
            let Some(from) = i.field("from").filter(|_| i.op == "flow") else {
                continue;
            };
            let group = i.field("group").unwrap_or("");
            let line = |pts: &[Pt]| Route {
                pts: pts.to_vec(),
                arrow_end: true,
                ..Default::default()
            };
            if group == "handoff" {
                let Some(s) = self.layout.stage(from) else {
                    continue;
                };
                let next = self
                    .layout
                    .stages
                    .iter()
                    .filter(|x| x.band == 0 && x.col > s.col)
                    .min_by_key(|x| x.col);
                let y = s.header.y + 24.0;
                let head = self.s(s.header);
                let at = match next {
                    Some(x) => {
                        self.route(p, &line(&[pt(s.r.right(), y), pt(x.r.x, y)]), c, 2.2, true);
                        pt(
                            (self.sx(s.r.right()) + self.sx(x.r.x)) / 2.0,
                            self.sy(y) + 14.0,
                        )
                    }
                    None => pt(head.right() + 12.0, head.mid().y),
                };
                let words = tr!(
                    "graph-handoff-becomes",
                    field = i.field("label").unwrap_or("")
                );
                let l = tag(
                    p,
                    &words,
                    at,
                    Tag {
                        hang: next.is_some(),
                        ..chip(c).wrapping(150.0)
                    },
                );
                marks.push(mark(l, e, t, i, n, 2));
                continue;
            }
            let (Some(a), Some(b)) = (place(from), i.field("to").and_then(place)) else {
                continue;
            };
            let removing = i.flag("remove");
            let c = if removing { warn } else { c };
            let (x1, x2, mx) = if (a.x - b.x).abs() < 1.0 {
                (a.x, b.x, a.x - 28.0)
            } else {
                let (x1, x2) = if b.x < a.right() {
                    (a.x, b.right())
                } else {
                    (a.right(), b.x)
                };
                (x1, x2, (x1 + x2) / 2.0)
            };
            let (y1, y2) = (a.mid().y, b.mid().y);
            self.route(
                p,
                &line(&[pt(x1, y1), pt(mx, y1), pt(mx, y2), pt(x2, y2)]),
                c,
                1.8,
                true,
            );
            let mut words = tr!(if removing {
                "run-remove"
            } else if group == "loops" {
                "graph-new-loop"
            } else {
                "graph-new-jump"
            });
            if let Some(l) = i.field("label").filter(|l| !l.is_empty()) {
                words += &(tr!("graph-text-3") + l);
            }
            let l = tag(
                p,
                &words,
                self.sp(pt(mx, (y1 + y2) / 2.0)),
                chip(c).wrapping(150.0),
            );
            marks.push(mark(l, e, t, i, n, 2));
        }
    }

    // ------------------------------------------------------------ code signals

    fn draw_signals(&self, p: P, layer: &SignalOverlay) {
        let pal = &self.look.palette;
        let (red, yellow, violet) = (rgb(0xE1414C), rgb(0xE6A31E), rgb(0xA868DF));
        let boxes: HashMap<&str, Rect> = layer
            .steps
            .keys()
            .filter_map(|id| Some((id.as_str(), self.place_of(id)?)))
            .collect();
        let near = |id: &str| self.selected.contains(id) || self.hover.as_deref() == Some(id);
        // The order of an exception's frames shows even on a dense map. Other connections follow the focus.
        let mut seen = HashSet::new();
        for (from, to, kind) in &layer.links {
            let (Some(a), Some(b)) = (boxes.get(from.as_str()), boxes.get(to.as_str())) else {
                continue;
            };
            if kind != "frame" && layer.links.len() > 40 && !near(from) && !near(to)
                || !seen.insert((from, to))
            {
                continue;
            }
            let c = match kind.as_str() {
                "frame" => red,
                "state" => violet,
                _ => pal.accent_text,
            };
            let left = b.right() < a.x;
            let x1 = if left { a.x } else { a.right() };
            let x2 = if a.right() < b.x { b.x } else { b.right() };
            let lane = if a.right() < b.x || left {
                (x1 + x2) / 2.0
            } else {
                x1.max(x2) + 14.0
            };
            let (y1, y2) = (a.mid().y, b.mid().y);
            let pts = [pt(x1, y1), pt(lane, y1), pt(lane, y2), pt(x2, y2)];
            p.path(
                &pts,
                5.0,
                c,
                if kind == "frame" { 2.5 } else { 1.7 },
                !matches!(kind.as_str(), "frame" | "call"),
            );
            if !matches!(kind.as_str(), "env" | "frame") {
                arrow(p, pts[2], pts[3], c, 5.0);
            }
        }
        for (id, r) in boxes {
            if r.bottom() < 0.0 || r.y > self.size.y || r.right() < 0.0 || r.x > self.size.x {
                continue;
            }
            let any = |test: &dyn Fn(&crate::model::signals::SignalNode) -> bool| {
                layer.of_step(id).any(test)
            };
            let checks = |n: i32| layer.checks.get(&n).map_or(&[][..], Vec::as_slice);
            let stack = any(&|n| !n.frames.is_empty());
            let missing = any(&|n| n.missing);
            let risk = any(&|n| n.events.iter().any(|e| e.risk()));
            let failed = layer
                .of_step(id)
                .find_map(|n| checks(n.id).iter().find(|c| c.failed()));
            let pending = any(&|n| {
                layer.skipped.contains(&n.id)
                    || checks(n.id)
                        .iter()
                        .any(|c| matches!(c.status.as_str(), "review" | "blocked"))
            });
            let bad = stack || failed.is_some();
            let c = if bad {
                red
            } else if missing || pending {
                yellow
            } else if risk {
                violet
            } else {
                pal.accent_text
            };
            p.stroke_round(r, 5.0, c, if bad { 2.8 } else { 1.8 }, false);
            for (on, at, c) in [
                (any(&|n| n.hot), 0.0, pal.ok),
                (missing, 11.0, yellow),
                (risk, 22.0, violet),
            ] {
                if on {
                    p.fill_circle(pt(r.x + 4.0 + at, r.y + 5.0), 4.5, c);
                }
            }
            if self.zoom < 0.55 {
                continue;
            }
            let sample = layer
                .of_step(id)
                .find_map(|n| layer.values.get(&n.id)?.first());
            let frame = layer.of_step(id).flat_map(|n| n.frames.iter()).min();
            let badge = if let Some(f) = failed {
                f.badge()
            } else if pending {
                "?".into()
            } else if any(&|n| layer.checks.contains_key(&n.id)) {
                "✓".into()
            } else {
                let parts = [
                    frame.filter(|f| **f > 0).map(|f| format!("#{f}")),
                    sample.map(|s| s.badge()),
                ];
                parts.into_iter().flatten().collect::<Vec<_>>().join("  ")
            };
            if !badge.is_empty() {
                let most = (r.w * 0.6).clamp(40.0, 260.0);
                let w = p.width(&badge, font(11.0)).min(most);
                let t = Tag {
                    fg: pal.text1,
                    stroke: c,
                    most,
                    ..self.chip(11.0)
                };
                tag(p, &badge, pt(r.right() - w / 2.0 - 9.0, r.mid().y), t);
            }
        }
    }

    // ------------------------------------------------------------ legend

    fn mark_line(&self, mark: Option<&str>) -> (Color, f64, bool) {
        let pal = &self.look.palette;
        match mark {
            Some(activity::EXTRA) => (pal.tone("stale"), 3.0, false),
            Some(activity::DONE) => (pal.accent, 2.0, false),
            _ => (pal.accent, 2.0, true),
        }
    }

    /// Draws what the lines and marks mean along the bottom edge, and says how tall that is.
    fn legend(&self, p: P) -> f64 {
        enum Sign {
            Line(Color, bool),
            Changed,
            Filled(Icon, Color),
            Ringed(Icon, Color, bool),
            Outline(Color, f64, bool),
            None,
        }
        let pal = &self.look.palette;
        let mut fixed: Vec<(String, Sign)> = [
            ("graph-receive-read", "收"),
            ("graph-write", "写"),
            ("graph-call", "用"),
            ("graph-configure", "配置"),
        ]
        .map(|(id, how)| (tr!(id), Sign::Line(pal.how(how), how == "配置")))
        .into_iter()
        .collect();
        fixed.push((tr!("legend-loop"), Sign::Line(pal.loop_, true)));
        fixed.push((tr!("graph-changed-2"), Sign::Changed));

        let mut live: Vec<(String, Sign)> = Vec::new();
        let states: HashSet<&str> = self.runs.values().filter_map(StepRun::kind).collect();
        for s in [
            "reading",
            "modified",
            "pending",
            "returned",
            "failed",
            "undetermined",
        ]
        .into_iter()
        .filter(|s| states.contains(s))
        {
            live.push((activity::label(s), Sign::Filled(state_icon(s), pal.tone(s))));
        }
        if self.runs.values().any(|r| !r.questions.is_empty()) {
            live.push((
                tr!("graph-open-questions-2"),
                Sign::Filled(Icon::Question, pal.tone("question")),
            ));
        }
        if self.runs.values().any(|r| !r.claims.is_empty()) {
            live.push((
                tr!("graph-claimed-agent-says"),
                Sign::Filled(Icon::Person, pal.accent_text),
            ));
        }
        for t in ["green", "red", "stale"]
            .into_iter()
            .filter(|t| self.runs.values().any(|r| r.test.as_deref() == Some(t)))
        {
            live.push((
                activity::test_label(t),
                Sign::Ringed(state_icon(t), pal.tone(t), t == "stale"),
            ));
        }
        let kinds: HashSet<&str> = self
            .badges
            .values()
            .filter(|b| b.target > 0.0)
            .filter_map(|b| b.kind.as_deref())
            .collect();
        for k in [
            "failed", "waiting", "working", "open", "stopped", "reverted", "done",
        ]
        .into_iter()
        .filter(|k| kinds.contains(k))
        {
            let (label, icon, tone) = requirement_look(k);
            let c = if tone.is_empty() {
                pal.text3
            } else {
                pal.tone(tone)
            };
            live.push((
                tr!("graph-requirement-2") + &label,
                Sign::Ringed(icon, c, false),
            ));
        }
        if !self.proposals.is_empty() {
            live.push((
                tr!("graph-proposals-waiting-for-approval"),
                Sign::Outline(pal.tone("proposal"), 1.5, true),
            ));
        }
        let view = activity::view();
        let line = |m| {
            let (c, w, dash) = self.mark_line(m);
            Sign::Outline(c, w, dash)
        };
        if let Some(marks) = &view.marks {
            for m in [activity::EXTRA, activity::DONE, activity::PLANNED]
                .into_iter()
                .filter(|m| marks.values().any(|v| v == m))
            {
                live.push((activity::mark_label(m), line(Some(m))));
            }
        } else if view.preview.is_some() {
            live.push((tr!("graph-preview-reach"), line(None)));
        }
        match view.filter.as_deref() {
            None => {}
            Some(activity::MAIN) => live.push((tr!("graph-only-outside-agents-in"), Sign::None)),
            Some(t) if task_name(t) != t => {
                live.push((tr!("graph-only-task", named = task_name(t)), Sign::None))
            }
            Some(_) => live.push((tr!("graph-only-one-task"), Sign::None)),
        }

        let words = font(11.5);
        let mut rows: Vec<(f64, Vec<(String, Sign, f64)>)> = Vec::new();
        for items in [live, fixed] {
            let mut fresh = true;
            for (label, sign) in items {
                let text = p.width(&label, words);
                let w = text
                    + match sign {
                        Sign::None => 12.0,
                        Sign::Line(..) | Sign::Outline(..) => 34.0,
                        _ => 30.0,
                    };
                if fresh || rows.last().is_some_and(|r| r.0 + w > self.size.x - 16.0) {
                    rows.push((12.0, Vec::new()));
                    fresh = false;
                }
                if let Some(row) = rows.last_mut() {
                    row.0 += w;
                    row.1.push((label, sign, w));
                }
            }
        }
        let mut y = self.size.y - 30.0 * rows.len() as f64;
        let height = self.size.y - y + 6.0;
        for (width, items) in rows {
            let mut x = 16.0;
            let b = rect(x - 8.0, y - 6.0, width, 26.0);
            p.fill_round(b, 8.0, pal.card_raised.fade(0.92));
            p.stroke_round(b, 8.0, pal.card_stroke, 1.0, false);
            for (label, sign, w) in items {
                let badge = rect(x, y - 1.0, 16.0, 16.0);
                let inset = match sign {
                    Sign::Line(c, dash) => {
                        p.path(
                            &[pt(x + 2.0, y + 7.0), pt(x + 20.0, y + 7.0)],
                            0.0,
                            c,
                            2.0,
                            dash,
                        );
                        26.0
                    }
                    Sign::Changed => {
                        p.fill_circle(pt(x + 8.0, y + 7.0), 3.5, pal.text3);
                        p.stroke_circle(pt(x + 8.0, y + 7.0), 6.5, pal.ok, 1.3);
                        20.0
                    }
                    Sign::Filled(icon, c) => {
                        p.fill_round(badge, 8.0, c);
                        p.icon(icon, badge, 9.5, pal.on_accent);
                        20.0
                    }
                    Sign::Ringed(icon, c, dash) => {
                        p.fill_round(badge, 8.0, c.alpha(0x30));
                        p.stroke_round(badge, 8.0, c, 1.2, dash);
                        p.icon(icon, badge, 9.0, c);
                        20.0
                    }
                    Sign::Outline(c, width, dash) => {
                        p.stroke_round(rect(x + 1.0, y + 1.0, 18.0, 12.0), 3.0, c, width, dash);
                        24.0
                    }
                    Sign::None => 0.0,
                };
                p.text(
                    &label,
                    rect(x + inset, y - 3.0, w - inset, 20.0),
                    pal.text2,
                    words,
                );
                x += w;
            }
            y += 30.0;
        }
        height
    }
}

/// Who claimed the step and how far they say it got.
fn said(run: &StepRun) -> Vec<String> {
    let mut out = Vec::new();
    if !run.claims.is_empty() {
        out.push(tr!("details-claimed-agent-says") + &run.claims_line());
    }
    let progress = run.progress();
    if !progress.is_empty() {
        out.push(
            tr!(if run.claims.is_empty() {
                "graph-progress-agent-says"
            } else {
                "graph-progress"
            }) + &progress,
        );
    }
    out
}

fn proposal_hint(
    e: &ActivityEvent,
    task: Option<&TaskActivity>,
    i: &ProposalItem,
    issues: usize,
) -> String {
    let who = if e.self_report {
        tr!("panels-agent-says", agent = e.agent.as_str())
    } else {
        e.agent.clone()
    };
    let mut head = tr!(
        "graph-map-difference-proposal-waiting",
        name = activity::text(&e.data, "proposal")
    );
    if e.version() > 0 {
        head += &tr!("graph-version", ver = e.version());
    }
    if let Some(t) = task {
        head += &tr!("panels-task", of = task_name(&t.id));
    }
    if activity::view().drafts.contains_key(&e.id) {
        head += &tr!("graph-with-unapproved-edits");
    }
    let mut lines = vec![
        head,
        tr!(
            "panels-text-2",
            key = i.key.as_str(),
            describe = i.describe()
        ),
    ];
    lines.extend(Some(i.detail()).filter(|d| !d.is_empty()));
    lines.push(tr!("graph-submitted-by", who = who));
    lines.push(if issues > 0 {
        tr!("graph-fix-before-can-be", issues = issues)
    } else {
        tr!("graph-click-edit-approve-or")
    });
    lines.join("\n")
}

fn arrow(p: P, from: Pt, tip: Pt, c: Color, size: f64) {
    let (dx, dy) = (tip.x - from.x, tip.y - from.y);
    let len = dx.hypot(dy);
    if len < 0.1 {
        return;
    }
    let (ux, uy) = (dx / len * size, dy / len * size);
    let back = pt(tip.x - ux * 1.35, tip.y - uy * 1.35);
    p.polygon(
        &[
            tip,
            pt(back.x - uy * 0.75, back.y + ux * 0.75),
            pt(back.x + uy * 0.75, back.y - ux * 0.75),
        ],
        c,
    );
}
