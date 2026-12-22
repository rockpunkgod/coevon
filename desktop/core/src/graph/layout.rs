//! Where everything on the map stands: stages as columns of steps, modules docked under the columns that use them, and
//! the lines between them in the gaps.

use crate::model::map::{FlowRef, MapData, Module, Stage, how_shown, inbound};
use crate::paint::{Pt, Rect, pt, rect};
use crate::tr;
use std::collections::{HashMap, HashSet};

pub const CARD_W: f64 = 280.0;
pub const HEAD_H: f64 = 62.0;
pub const ROW_H: f64 = 34.0;
const GROUP_H: f64 = 26.0;
const PAD_B: f64 = 10.0;
pub const GAP: f64 = 132.0;
pub const MARGIN: f64 = 56.0;
pub const MOD_W: f64 = 134.0;
pub const MOD_H: f64 = 48.0;
pub const MOD_GAP: f64 = 12.0;
const BAND_TITLE_H: f64 = 34.0;
const CHANNEL_H: f64 = 56.0;
pub const UNLINKED: usize = 999;

pub struct RowBox {
    pub id: String,
    /// Its place in `stages`.
    pub stage: usize,
    pub r: Rect,
    pub index: usize,
}
impl RowBox {
    pub fn cy(&self) -> f64 {
        self.r.y + self.r.h / 2.0
    }
}
pub struct StageBox {
    pub id: String,
    pub r: Rect,
    pub header: Rect,
    pub col: usize,
    /// 0 the main path, 1 off it.
    pub band: usize,
    pub slot: usize,
    pub parallel: bool,
    pub rows: Vec<RowBox>,
    pub groups: Vec<(String, Rect)>,
}
pub struct ModBox {
    pub id: String,
    pub r: Rect,
    pub dock: usize,
    pub device: bool,
    pub short: String,
    pub hub: bool,
    pub via: Vec<String>,
}
impl ModBox {
    fn cx(&self) -> f64 {
        self.r.x + self.r.w / 2.0
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Handoff,
    Loop,
    Link,
    Exit,
    Via,
    Uses,
}
#[derive(Clone, Default)]
pub struct Route {
    pub kind: Kind,
    pub source: String,
    pub target: String,
    pub label: String,
    pub how: String,
    pub pts: Vec<Pt>,
    pub label_at: Pt,
    pub arrow_end: bool,
    pub arrow_start: bool,
    pub dashed: bool,
    /// A line between docks: drawn only when one end is in focus.
    pub far: bool,
    /// Runs between two columns: its label must fit there.
    pub gutter: bool,
    /// An arc on a card's left edge: its label goes left of it, in this much room, never over the card.
    pub beside: Option<f64>,
}
pub struct Band {
    pub title: String,
    pub at: Pt,
    pub modules: bool,
}

#[derive(Default)]
pub struct Layout {
    pub stages: Vec<StageBox>,
    pub stage_at: HashMap<String, usize>,
    row_at: HashMap<String, (usize, usize)>,
    pub mods: Vec<ModBox>,
    pub mod_at: HashMap<String, usize>,
    pub flow: Vec<Route>,
    pub uses: Vec<Route>,
    pub bands: Vec<Band>,
    pub docks: Vec<(usize, Rect)>,
    pub hubs: HashSet<String>,
    pub bounds: Rect,
    cols: usize,
    main_index: HashMap<String, usize>,
}

fn col_left(c: usize) -> f64 {
    MARGIN + c as f64 * (CARD_W + GAP)
}
fn stage_key(d: &MapData, id: &str) -> String {
    if d.stage(id).is_some() {
        id.into()
    } else {
        d.stage_of(id).map_or(id.into(), |s| s.id.clone())
    }
}
/// Corners only: points that repeat the one before are left out.
fn ortho(points: &[Pt]) -> Vec<Pt> {
    let mut out: Vec<Pt> = Vec::new();
    for &p in points {
        if out
            .last()
            .is_none_or(|l| (l.x - p.x).abs() > 0.1 || (l.y - p.y).abs() > 0.1)
        {
            out.push(p);
        }
    }
    out
}

pub fn short_name(m: &Module) -> String {
    let mut name = m.name.as_str();
    for open in ['（', '('] {
        if let Some(k) = name.find(open).filter(|k| *k > 0) {
            name = &name[..k];
        }
    }
    let parts: Vec<&str> = name.split_whitespace().collect();
    let Some(&first) = parts.first() else {
        return m.id.clone();
    };
    let latin = |p: &&&str| p.is_ascii() && p.chars().any(|c| c.is_ascii_alphanumeric());
    if latin(&&first) {
        return first.into();
    }
    let found = parts
        .iter()
        .find(|p| latin(p) && p.chars().any(|c| c.is_ascii_digit()))
        .or_else(|| parts.iter().find(latin));
    if let Some(l) = found.filter(|l| l.len() >= 2) {
        return (*l).into();
    }
    let mut word = first;
    for tail in ["接口", "模块", "服务"] {
        if let Some(rest) = word.strip_suffix(tail).filter(|r| r.chars().count() > 1) {
            word = rest;
            break;
        }
    }
    if word.chars().count() > 5 {
        word.chars().take(4).collect::<String>() + "…"
    } else {
        word.into()
    }
}

impl Layout {
    pub fn row(&self, id: &str) -> Option<&RowBox> {
        self.row_at.get(id).map(|&(s, r)| &self.stages[s].rows[r])
    }
    pub fn stage(&self, id: &str) -> Option<&StageBox> {
        self.stage_at.get(id).map(|&i| &self.stages[i])
    }
    pub fn module(&self, id: &str) -> Option<&ModBox> {
        self.mod_at.get(id).map(|&i| &self.mods[i])
    }
    pub fn rows(&self) -> impl Iterator<Item = &RowBox> {
        self.stages.iter().flat_map(|s| &s.rows)
    }
    pub fn rect_of(&self, id: &str) -> Option<Rect> {
        self.row(id)
            .map(|r| r.r)
            .or_else(|| self.module(id).map(|m| m.r))
    }

    pub fn build(d: &MapData) -> Self {
        let mut g = Layout::default();
        let (mut main, mut other): (Vec<&Stage>, Vec<&Stage>) =
            d.stages().iter().partition(|s| s.main);
        if main.is_empty() {
            main = std::mem::take(&mut other);
        }
        g.cols = main.len().max(other.len()).max(1);
        g.main_index = main
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id.clone(), i))
            .collect();
        // Only a line going back, or skipping ahead, uses the channel above the main row; one to the next stage runs
        // forward between the columns, so it never looks like a loop.
        let all = || {
            d.doc
                .loops
                .iter()
                .map(|l| (l, Kind::Loop))
                .chain(d.doc.links.iter().map(|l| (l, Kind::Link)))
        };
        let jumps: Vec<(&FlowRef, Kind)> = all()
            .filter(|x| stage_key(d, &x.0.from) != stage_key(d, &x.0.to))
            .collect();
        let channel = jumps.iter().filter(|x| !g.next_stage(d, x.0)).count();
        g.bands.push(Band {
            title: tr!("layout-main-path"),
            at: pt(MARGIN, MARGIN),
            modules: false,
        });
        let main_top = MARGIN
            + BAND_TITLE_H
            + if channel > 0 {
                22.0 + channel as f64 * 16.0
            } else {
                0.0
            };
        let mut bottom = main_top;
        for (c, s) in main.iter().enumerate() {
            bottom = bottom.max(g.place_stage(d, s, c, 0, main_top));
        }
        // The stages off the main path are one row under one title, so a stage below a short column is not mistaken for
        // a part of the main path above it.
        if !other.is_empty() {
            let top = bottom + 64.0;
            g.bands.push(Band {
                title: tr!("layout-off-main-path"),
                at: pt(col_left(0), top),
                modules: false,
            });
            for (c, s) in other.iter().enumerate() {
                bottom = bottom.max(g.place_stage(d, s, c, 1, top + BAND_TITLE_H));
            }
        }
        let mod_bottom = if d.modules().is_empty() {
            bottom
        } else {
            g.place_modules(d, bottom + 86.0)
        };
        g.route_flow(d, all().collect(), &jumps, main_top);
        g.route_uses(d);
        g.route_via(mod_bottom);
        let right = g
            .mods
            .iter()
            .map(|m| m.r.right())
            .fold(col_left(g.cols - 1) + CARD_W, f64::max);
        g.bounds = rect(
            0.0,
            0.0,
            right + MARGIN,
            mod_bottom.max(bottom) + MARGIN + 30.0,
        );
        g
    }

    fn next_stage(&self, d: &MapData, l: &FlowRef) -> bool {
        let at = |id| self.main_index.get(&stage_key(d, id));
        matches!((at(&l.from), at(&l.to)), (Some(a), Some(b)) if *b == a + 1)
    }

    fn place_stage(&mut self, d: &MapData, s: &Stage, col: usize, band: usize, top: f64) -> f64 {
        let at = self.stages.len();
        let x = col_left(col);
        let mut y = top + HEAD_H;
        let (mut rows, mut groups, mut group) = (Vec::new(), Vec::new(), "");
        for (i, n) in s.nodes.iter().enumerate() {
            if !n.group.is_empty() && n.group != group {
                groups.push((n.group.clone(), rect(x, y, CARD_W, GROUP_H)));
                y += GROUP_H;
            }
            group = &n.group;
            self.row_at.insert(n.id.clone(), (at, i));
            rows.push(RowBox {
                id: n.id.clone(),
                stage: at,
                r: rect(x, y, CARD_W, ROW_H),
                index: i,
            });
            y += ROW_H;
        }
        let r = rect(x, top, CARD_W, y - top + PAD_B);
        self.stage_at.insert(s.id.clone(), at);
        self.stages.push(StageBox {
            id: s.id.clone(),
            r,
            header: rect(x, top, CARD_W, HEAD_H),
            col,
            band,
            slot: d.slot(&s.lane),
            parallel: s.parallel,
            rows,
            groups,
        });
        r.bottom()
    }

    fn place_modules(&mut self, d: &MapData, top: f64) -> f64 {
        let users = |m: &Module| d.users_of(&m.id);
        let steps = d.nodes().count().max(1) as f64;
        let many = (steps * 0.3).max(6.0);
        self.hubs = d
            .modules()
            .iter()
            .filter(|m| users(m).len() as f64 >= many)
            .map(|m| m.id.clone())
            .collect();
        // A module docks under the column whose steps use it. Data counts more than configuration, the main path more than
        // the stages off it, and a bus is pulled towards its devices and they towards it.
        let mut own: HashMap<&str, Vec<f64>> = HashMap::new();
        for m in d.modules() {
            let mut w = vec![0.0; self.cols];
            for (step, info) in users(m) {
                if let Some(r) = self.row(step) {
                    let s = &self.stages[r.stage];
                    w[s.col] += if info.how == "配置" { 0.2 } else { 1.0 }
                        * if s.band == 0 { 1.0 } else { 0.25 };
                }
            }
            own.insert(&m.id, w);
        }
        let mut dock: HashMap<&str, usize> = HashMap::new();
        let mut unlinked: Vec<&Module> = Vec::new();
        for m in d.modules() {
            let mut w = own[m.id.as_str()].clone();
            for dev in d.modules().iter().filter(|x| x.via.contains(&m.id)) {
                own[dev.id.as_str()]
                    .iter()
                    .enumerate()
                    .for_each(|(c, v)| w[c] += v);
            }
            for bus in m.via.iter().filter_map(|b| own.get(b.as_str())) {
                bus.iter().enumerate().for_each(|(c, v)| w[c] += 0.4 * v);
            }
            let most = w.iter().copied().fold(0.0, f64::max);
            match w.iter().position(|v| *v == most).filter(|_| most > 0.0) {
                Some(c) => {
                    dock.insert(&m.id, c);
                }
                None => unlinked.push(m),
            }
        }
        // A device with no steps of its own sits with its bus, and the other way round.
        unlinked.retain(|m| {
            let partner = m
                .via
                .iter()
                .find(|v| dock.contains_key(v.as_str()))
                .map(String::as_str)
                .or_else(|| {
                    d.modules()
                        .iter()
                        .find(|x| x.via.contains(&m.id) && dock.contains_key(x.id.as_str()))
                        .map(|x| x.id.as_str())
                });
            let at = partner.map(|p| dock[p]);
            if let Some(c) = at {
                dock.insert(&m.id, c);
            }
            at.is_none()
        });
        self.bands.push(Band {
            title: tr!("layout-interface-modules"),
            at: pt(MARGIN, top),
            modules: true,
        });
        let y0 = top + BAND_TITLE_H + CHANNEL_H;
        let mut bottom = y0;
        for c in 0..self.cols {
            let mine: Vec<&Module> = d
                .modules()
                .iter()
                .filter(|m| dock.get(m.id.as_str()) == Some(&c))
                .collect();
            if mine.is_empty() {
                continue;
            }
            // A bus on the left with its devices down the right; plain modules two to a row.
            let mut heads: Vec<&Module> = mine
                .iter()
                .copied()
                .filter(|m| !m.via.iter().any(|v| mine.iter().any(|x| x.id == *v)))
                .collect();
            heads.sort_by_key(|m| {
                (
                    !mine.iter().any(|x| x.via.contains(&m.id)),
                    std::cmp::Reverse(users(m).len()),
                    d.rank_of(&m.id),
                )
            });
            let mut slots: Vec<(&Module, usize, usize)> = Vec::new();
            let (mut row, mut free) = (0, false);
            for h in heads {
                let devs: Vec<&Module> = mine
                    .iter()
                    .copied()
                    .filter(|m| m.via.contains(&h.id) && !slots.iter().any(|s| s.0.id == m.id))
                    .collect();
                if devs.is_empty() && free {
                    slots.push((h, row - 1, 1));
                    free = false;
                    continue;
                }
                slots.push((h, row, 0));
                free = devs.is_empty();
                if free {
                    row += 1;
                }
                for dev in devs {
                    slots.push((dev, row, 1));
                    row += 1;
                }
            }
            for m in &mine {
                if !slots.iter().any(|s| s.0.id == m.id) {
                    slots.push(if free { (m, row - 1, 1) } else { (m, row, 0) });
                    row += usize::from(!free);
                    free = !free;
                }
            }
            let x = col_left(c);
            let rows = slots.iter().map(|s| s.1).max().unwrap_or(0) + 1;
            for (m, r, k) in slots {
                let at = rect(
                    x + k as f64 * (MOD_W + MOD_GAP),
                    y0 + r as f64 * (MOD_H + MOD_GAP),
                    MOD_W,
                    MOD_H,
                );
                bottom = bottom.max(at.bottom());
                self.add_module(m, at, c);
            }
            self.docks.push((
                c,
                rect(
                    x - 10.0,
                    y0 - 10.0,
                    CARD_W + 20.0,
                    rows as f64 * (MOD_H + MOD_GAP) - MOD_GAP + 20.0,
                ),
            ));
        }
        if !unlinked.is_empty() {
            let (top, x0) = (bottom + 64.0, col_left(0));
            let per_row = (((col_left(self.cols - 1) + CARD_W - x0 + MOD_GAP) / (MOD_W + MOD_GAP))
                as usize)
                .max(2);
            for (i, m) in unlinked.iter().enumerate() {
                let at = rect(
                    x0 + (i % per_row) as f64 * (MOD_W + MOD_GAP),
                    top + (i / per_row) as f64 * (MOD_H + MOD_GAP),
                    MOD_W,
                    MOD_H,
                );
                bottom = bottom.max(at.bottom());
                self.add_module(m, at, UNLINKED);
            }
            let n = per_row.min(unlinked.len()) as f64;
            let rows = unlinked.len().div_ceil(per_row) as f64;
            self.docks.push((
                UNLINKED,
                rect(
                    x0 - 10.0,
                    top - 10.0,
                    n * (MOD_W + MOD_GAP) - MOD_GAP + 20.0,
                    rows * (MOD_H + MOD_GAP) - MOD_GAP + 20.0,
                ),
            ));
        }
        bottom
    }
    fn add_module(&mut self, m: &Module, r: Rect, dock: usize) {
        self.mod_at.insert(m.id.clone(), self.mods.len());
        self.mods.push(ModBox {
            id: m.id.clone(),
            r,
            dock,
            device: !m.via.is_empty(),
            short: short_name(m),
            hub: self.hubs.contains(&m.id),
            via: m.via.clone(),
        });
    }

    fn route_flow(
        &mut self,
        d: &MapData,
        all: Vec<(&FlowRef, Kind)>,
        jumps: &[(&FlowRef, Kind)],
        main_top: f64,
    ) {
        let mut flow: Vec<Route> = Vec::new();
        let mut mains: Vec<&StageBox> = self.stages.iter().filter(|s| s.band == 0).collect();
        mains.sort_by_key(|s| s.col);
        for w in mains.windows(2) {
            let (a, b) = (w[0], w[1]);
            let y = a.header.y + 24.0;
            flow.push(Route {
                kind: Kind::Handoff,
                source: a.id.clone(),
                target: b.id.clone(),
                label: d
                    .stage(&a.id)
                    .map(|s| s.handoff.clone())
                    .unwrap_or_default(),
                pts: ortho(&[pt(a.r.right(), y), pt(b.r.x, y)]),
                label_at: pt((a.r.right() + b.r.x) / 2.0, y + 10.0),
                arrow_end: true,
                ..Default::default()
            });
        }
        // Inside one stage: an arc down the left edge of the card.
        for (l, kind) in all {
            let key = stage_key(d, &l.from);
            if key != stage_key(d, &l.to) {
                continue;
            }
            let Some(s) = self.stage(&key).filter(|s| !s.rows.is_empty()) else {
                continue;
            };
            let from = self.row(&l.from).unwrap_or(&s.rows[s.rows.len() - 1]);
            let to = self.row(&l.to).unwrap_or(&s.rows[0]);
            let x = s.r.x - 16.0;
            flow.push(Route {
                kind,
                source: from.id.clone(),
                target: to.id.clone(),
                label: l.label.clone(),
                dashed: true,
                arrow_end: true,
                pts: ortho(&[
                    pt(s.r.x, from.cy()),
                    pt(x, from.cy()),
                    pt(x, to.cy()),
                    pt(s.r.x, to.cy()),
                ]),
                label_at: pt(x - 6.0, (from.cy() + to.cy()) / 2.0),
                beside: Some(if s.col == 0 { MARGIN } else { GAP } - 24.0),
                ..Default::default()
            });
        }
        // Into the next stage: from the end of one to the start of the next is the handoff itself, so it only names it;
        // any other pair gets a line between the columns.
        let mut forward = 0;
        for (l, kind) in jumps.iter().filter(|x| self.next_stage(d, x.0)) {
            let (Some(a), Some(b)) = (
                self.stage(&stage_key(d, &l.from)),
                self.stage(&stage_key(d, &l.to)),
            ) else {
                continue;
            };
            let (from, to) = (self.row(&l.from), self.row(&l.to));
            let ends = from.is_none_or(|f| a.parallel || f.index + 1 == a.rows.len());
            let starts = to.is_none_or(|t| b.parallel || t.index == 0);
            let handoff = flow
                .iter_mut()
                .find(|r| r.kind == Kind::Handoff && r.source == a.id && r.target == b.id);
            if let Some(h) = handoff.filter(|_| ends && starts) {
                if !l.label.is_empty() && h.label != l.label {
                    h.label = if h.label.is_empty() {
                        l.label.clone()
                    } else {
                        format!("{} · {}", h.label, l.label)
                    };
                }
                continue;
            }
            let (sy, ty) = (
                from.map_or(a.header.y + 24.0, RowBox::cy),
                to.map_or(b.header.y + 24.0, RowBox::cy),
            );
            let gx = a.r.right() + GAP * 0.62 + (forward % 3) as f64 * 8.0;
            forward += 1;
            let target = to.or(b.rows.first()).map_or(&b.id, |r| &r.id);
            flow.push(Route {
                kind: *kind,
                source: from.map_or(&a.id, |r| &r.id).clone(),
                target: target.clone(),
                label: l.label.clone(),
                dashed: true,
                pts: ortho(&[pt(a.r.right(), sy), pt(gx, sy), pt(gx, ty), pt(b.r.x, ty)]),
                arrow_end: true,
                gutter: true,
                label_at: pt((a.r.right() + b.r.x) / 2.0, (sy + ty) / 2.0),
                ..Default::default()
            });
        }
        // Back, ahead of the next stage, or across the bands: up beside the source, along above the main row, down into
        // the target.
        let back = jumps.iter().filter(|x| !self.next_stage(d, x.0));
        for (track, (l, kind)) in back.enumerate() {
            let (Some(a), Some(b)) = (
                self.stage(&stage_key(d, &l.from)),
                self.stage(&stage_key(d, &l.to)),
            ) else {
                continue;
            };
            let (from, to) = (self.row(&l.from).or(a.rows.last()), self.row(&l.to));
            let sy = from.map_or(a.header.y + 24.0, RowBox::cy);
            let cy = main_top - 14.0 - track as f64 * 16.0;
            let sx = a.r.right() + 6.0;
            let tx = to.map_or(b.r.x, |t| t.r.x) + 30.0;
            let ty = to
                .filter(|t| t.index > 0 && b.band != 1)
                .map_or(b.r.y, |t| t.r.y);
            let target = to.or(b.rows.first()).map_or(&b.id, |r| &r.id);
            flow.push(Route {
                kind: *kind,
                source: from.map_or(&a.id, |r| &r.id).clone(),
                target: target.clone(),
                label: l.label.clone(),
                dashed: true,
                pts: ortho(&[
                    pt(a.r.right(), sy),
                    pt(sx, sy),
                    pt(sx, cy),
                    pt(tx, cy),
                    pt(tx, ty),
                ]),
                arrow_end: true,
                label_at: pt((sx + tx) / 2.0, cy),
                ..Default::default()
            });
        }
        // Ways out: a short stub below the stage.
        let mut k = 0;
        for e in &d.doc.exits {
            let Some(s) = self.stage(&stage_key(d, &e.from)) else {
                continue;
            };
            let x = s.r.right() - 46.0 - (k % 2) as f64 * 70.0;
            k += 1;
            flow.push(Route {
                kind: Kind::Exit,
                source: self.row(&e.from).map_or(&s.id, |r| &r.id).clone(),
                label: e.label.clone(),
                how: e.note.clone(),
                pts: ortho(&[pt(x, s.r.bottom()), pt(x, s.r.bottom() + 26.0)]),
                label_at: pt(x, s.r.bottom() + 38.0),
                arrow_end: true,
                ..Default::default()
            });
        }
        self.flow = flow;
    }

    fn route_uses(&mut self, d: &MapData) {
        let docks_top = self.mods.iter().map(|m| m.r.y).fold(f64::MAX, f64::min);
        // One lane per module beside each column, and one above the docks.
        let mut order: Vec<&ModBox> = self.mods.iter().collect();
        order.sort_by(|a, b| {
            (a.dock, a.r.x, a.r.y)
                .partial_cmp(&(b.dock, b.r.x, b.r.y))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let channel: HashMap<&str, usize> = order
            .iter()
            .enumerate()
            .map(|(i, m)| (m.id.as_str(), i % 7))
            .collect();
        let mut trunks: HashMap<(usize, usize, &str), usize> = HashMap::new();
        let mut arrivals: HashMap<&str, i32> = HashMap::new();
        let mut uses = Vec::new();
        let mut links: Vec<_> = d.doc.resolved.links.iter().collect();
        links.sort_by_key(|kv| d.rank_of(kv.0));
        for (step, mods) in links {
            let Some(row) = self.row(step) else { continue };
            let s = &self.stages[row.stage];
            let mut mods: Vec<_> = mods.iter().collect();
            mods.sort_by_key(|kv| channel.get(kv.0.as_str()).copied().unwrap_or(0));
            for (id, info) in mods {
                let Some(m) = self.module(id) else { continue };
                let next = trunks.keys().filter(|k| k.0 == s.col).count();
                let slot = *trunks.entry((s.col, s.band, id)).or_insert(next);
                let gx = s.r.right() + 16.0 + (slot % 9) as f64 * 7.0;
                let cy = docks_top - 18.0 - channel[id.as_str()] as f64 * 5.0;
                let n = arrivals.entry(id).or_default();
                let nth = *n;
                *n += 1;
                let mut pts = vec![pt(row.r.right(), row.cy()), pt(gx, row.cy()), pt(gx, cy)];
                let down;
                if m.r.y - docks_top < 1.0 || m.dock == UNLINKED {
                    // The first row of a dock: straight down into the top of the box.
                    down = m.cx() + (nth % 5 - 2) as f64 * 6.0;
                    pts.extend([pt(down, cy), pt(down, m.r.y)]);
                } else {
                    // Deeper rows: down between the dock's two columns, then into the side.
                    down = col_left(m.dock) + MOD_W + MOD_GAP / 2.0 + (nth % 3 - 1) as f64 * 2.0;
                    let side = if m.r.x < down { m.r.right() } else { m.r.x };
                    let y = m.r.y + MOD_H / 2.0 + (nth % 3 - 1) as f64 * 5.0;
                    pts.extend([pt(down, cy), pt(down, y), pt(side, y)]);
                }
                let into = inbound(&info.how);
                uses.push(Route {
                    kind: Kind::Uses,
                    source: step.clone(),
                    target: id.clone(),
                    how: info.how.clone(),
                    label: how_shown(&info.how),
                    pts: ortho(&pts),
                    label_at: pt(down, cy),
                    arrow_end: !into,
                    arrow_start: into,
                    ..Default::default()
                });
            }
        }
        self.uses = uses;
    }

    fn route_via(&mut self, mod_bottom: f64) {
        let mut lane = 0;
        let mut found = Vec::new();
        for m in &self.mods {
            for bus in &m.via {
                let Some(b) = self.module(bus) else { continue };
                let y = m.r.y + MOD_H / 2.0;
                let (pts, label_at) = if m.dock == b.dock && (m.r.y - b.r.y).abs() < 1.0 {
                    let (from, to) = if m.r.x > b.r.x {
                        (m.r.x, b.r.right())
                    } else {
                        (m.r.right(), b.r.x)
                    };
                    (vec![pt(from, y), pt(to, y)], pt((from + to) / 2.0, y))
                } else if m.dock == b.dock && m.r.y > b.r.y {
                    (
                        vec![pt(m.r.x, y), pt(b.cx(), y), pt(b.cx(), b.r.bottom())],
                        pt(b.cx(), y),
                    )
                } else {
                    let y = mod_bottom + 16.0 + (lane % 4) as f64 * 7.0;
                    lane += 1;
                    (
                        vec![
                            pt(m.cx(), m.r.bottom()),
                            pt(m.cx(), y),
                            pt(b.cx(), y),
                            pt(b.cx(), b.r.bottom()),
                        ],
                        pt((m.cx() + b.cx()) / 2.0, y),
                    )
                };
                found.push(Route {
                    kind: Kind::Via,
                    source: m.id.clone(),
                    target: bus.clone(),
                    label: tr!("details-via"),
                    pts: ortho(&pts),
                    label_at,
                    dashed: true,
                    arrow_end: true,
                    far: m.dock != b.dock,
                    ..Default::default()
                });
            }
        }
        self.flow.extend(found);
    }
}
