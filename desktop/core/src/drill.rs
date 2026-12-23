//! Below the map: the functions of a step, a stage, a file or an interface and how they call each other, placed as cards
//! with lines between them. Each window makes the cards from its own controls.

use crate::model::activity::{strings, text};
use crate::model::host_types::ProjectMapState;
use crate::model::map::{ACTIONS, MapData};
use crate::paint::{Pt, Rect, pt, rect};
use crate::tr;
use crate::tr::{data, joined};
use serde_json::{Value, json};
use std::collections::HashSet;

pub const CARD_W: f64 = 200.0;
pub const CARD_H: f64 = 60.0;
const GAP_X: f64 = 48.0;
const GAP_Y: f64 = 12.0;
const PAD: f64 = 32.0;
const HEAD_H: f64 = 28.0;
const FOLD_H: f64 = 34.0;

/// Where a card leads.
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// One level further in: what the background service is asked for.
    Into(Value),
    /// The step before or after, in this one's place.
    Sibling(String),
    Module(String),
    Nowhere,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Look {
    #[default]
    Card,
    /// The function everything else is about.
    Center,
    Heading,
    Hint,
    Link,
    /// Several functions behind one button.
    Folded,
    /// Something the map names that the code no longer has.
    Gone,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub key: String,
    pub look: Look,
    pub r: Rect,
    pub title: String,
    pub sub: String,
    pub detail: String,
    pub tip: String,
    /// What is read out.
    pub name: String,
    pub to: To,
    pub inside: Vec<(String, String, Value)>,
    /// Changed and not committed; an agent is changing it now.
    pub changed: bool,
    pub working: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dash {
    Solid,
    Handoff,
    /// Worked out from types alone.
    Guess,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub cards: Vec<Card>,
    pub lines: Vec<(Pt, Pt, Dash)>,
    pub width: f64,
    pub height: f64,
    pub summary: String,
    pub legend: String,
}

fn int(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map_or(&[], |l| l)
}
fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
pub fn place_of(f: &Value) -> String {
    let at = format!("{}:{}", base(text(f, "file")), int(f, "line"));
    let steps: Vec<String> = strings(f, "steps")
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    if steps.is_empty() {
        at
    } else {
        tr!("drill-text", join = joined(steps), at = at)
    }
}
pub fn target(f: &Value) -> Value {
    json!({ "kind": "function", "file": text(f, "file"), "name": text(f, "name"), "line": int(f, "line") })
}
pub fn lines_of(f: &Value) -> String {
    let (a, b) = (int(f, "line"), int(f, "endLine"));
    if b > a {
        tr!("drillin-lines", int = a, int2 = b)
    } else {
        tr!("drillin-line", int = a)
    }
}
fn guess(f: &Value) -> bool {
    f.get("guess") == Some(&Value::Bool(true))
}
/// How one function gets hold of another without calling it.
pub fn handoff(f: &Value, compact: bool) -> String {
    let ltr = |v: String| {
        if tr::current() == "ar" {
            format!("\u{2066}{v}\u{2069}")
        } else {
            v
        }
    };
    let via = joined(strings(f, "via").into_iter().map(ltr));
    let said = if via.is_empty() {
        tr!("drill-handoff-pointer")
    } else {
        tr!("drill-handoff-via", via = via)
    };
    match (guess(f), compact) {
        (false, _) => said,
        (true, true) => format!("{} · {said}", tr!("drill-by-type")),
        (true, false) => format!("{said} · {}", tr!("drill-handoff-guess")),
    }
}

struct Build<'a> {
    d: Option<&'a MapData>,
    s: Scene,
}

impl Build<'_> {
    fn put(&mut self, mut c: Card, x: f64, y: f64) -> usize {
        c.r.x = x;
        c.r.y = y;
        self.s.width = self.s.width.max(x + CARD_W + PAD);
        self.s.height = self.s.height.max(y + c.r.h.max(CARD_H) + PAD);
        self.s.cards.push(c);
        self.s.cards.len() - 1
    }
    fn card(&self, look: Look, title: &str, sub: &str, name: String, tip: &str, to: To) -> Card {
        let h = match look {
            Look::Heading | Look::Hint => HEAD_H - 4.0,
            Look::Link | Look::Folded => FOLD_H,
            _ => CARD_H,
        };
        Card {
            key: name.clone(),
            look,
            r: rect(0.0, 0.0, CARD_W, h),
            title: title.into(),
            sub: sub.into(),
            detail: String::new(),
            tip: tip.into(),
            name,
            to,
            inside: vec![],
            changed: false,
            working: false,
        }
    }
    fn words(&mut self, look: Look, words: String, x: f64, y: f64) {
        let c = self.card(look, &words, "", words.clone(), "", To::Nowhere);
        self.put(c, x, y);
    }
    fn function(&self, f: &Value, center: bool, how: Option<&str>) -> Card {
        let (short, place) = (text(f, "short"), place_of(f));
        let changed = changed(f);
        let modules = joined(
            strings(f, "modules")
                .iter()
                .filter_map(|m| self.d?.module(m).map(|m| m.name.clone())),
        );
        let mut name = tr!("drill-function", shortName = short, where = place.as_str());
        let mut tip = tr!(
            "drill-lines",
            str = text(f, "name"),
            str2 = text(f, "file"),
            int = int(f, "line"),
            int2 = int(f, "endLine")
        );
        if !modules.is_empty() {
            tip += &tr!("drill-uses-interfaces", modules = modules);
        }
        if !changed.is_empty() {
            name += &tr!("drill-text-2", changed = changed.as_str());
            tip += &format!("\n{changed}");
        }
        let mut detail = String::new();
        if let Some(how) = how {
            detail = handoff(f, true);
            let full = handoff(f, false);
            name += &format!(" · {} · {full}", tr!(how));
            tip += &format!("\n{place}\n{full}");
        } else if !center {
            name += &tr!("drill-enter-see-what-calls");
        }
        let to = if center {
            To::Nowhere
        } else {
            To::Into(target(f))
        };
        let mut c = self.card(
            if center { Look::Center } else { Look::Card },
            short,
            &place,
            name,
            &tip,
            to,
        );
        c.key = format!(
            "{}:{}{}",
            text(f, "file"),
            int(f, "line"),
            how.unwrap_or("")
        );
        c.changed = text(f, "changed") == "work" && !center;
        c.working = text(f, "changed") == "task";
        if !detail.is_empty() {
            c.r.h += 18.0;
            c.detail = detail;
        }
        c
    }
    fn folded(&self, title: String, name: String, all: &[Value], how: Option<&str>) -> Card {
        let mut c = self.card(Look::Folded, &title, "", name.clone(), &name, To::Nowhere);
        c.inside = all
            .iter()
            .map(|f| {
                let mut label = tr!("drill-text-3", str = text(f, "short"), where = place_of(f));
                let mut open = tr!("drill-enter", str = text(f, "short"));
                if let Some(how) = how {
                    let detail = handoff(f, false);
                    label += &format!(" · {detail}");
                    open += &format!(" · {} · {detail}", tr!(how));
                }
                (label, open, target(f))
            })
            .collect();
        c
    }
    fn join(&mut self, a: usize, b: usize, dash: Dash) {
        let (a, b) = (self.s.cards[a].r, self.s.cards[b].r);
        self.s.lines.push((
            pt(a.right(), a.y + a.h / 2.0),
            pt(b.x, b.y + b.h / 2.0),
            dash,
        ));
    }
    fn count(&self, layer: &Value) -> String {
        let n = list(layer, "functions").len();
        if n == 0 {
            tr!("drill-no-functions-found")
        } else {
            tr!("drill-worked-out-from-code", n = n)
        }
    }

    /// Callers on the left, what they call to the right of them.
    fn graph(&mut self, layer: &Value, left: f64) -> Vec<usize> {
        let functions = list(layer, "functions");
        let n = functions.len();
        let calls: Vec<(usize, usize)> = list(layer, "calls")
            .iter()
            .filter_map(|c| Some((c.get(0)?.as_u64()? as usize, c.get(1)?.as_u64()? as usize)))
            .filter(|c| c.0 < n && c.1 < n)
            .collect();
        let mut next = vec![Vec::new(); n];
        let mut called = vec![false; n];
        for (a, b) in &calls {
            next[*a].push(*b);
            called[*b] = true;
        }
        let (mut depth, mut seen) = (vec![0usize; n], vec![0u8; n]);
        // An explicit stack: a long chain of calls must not use up the thread's own.
        let visit = |start: usize, depth: &mut Vec<usize>, seen: &mut Vec<u8>| {
            let mut stack = vec![(start, 0usize, false)];
            while let Some((i, at, leaving)) = stack.pop() {
                if leaving {
                    seen[i] = 2;
                    continue;
                }
                if seen[i] == 1 || at <= depth[i] && seen[i] == 2 {
                    continue;
                }
                depth[i] = depth[i].max(at);
                seen[i] = 1;
                stack.push((i, at, true));
                stack.extend(next[i].iter().rev().map(|j| (*j, at + 1, false)));
            }
        };
        (0..n)
            .filter(|i| !called[*i])
            .for_each(|i| visit(i, &mut depth, &mut seen));
        for i in 0..n {
            if seen[i] == 0 {
                visit(i, &mut depth, &mut seen);
            }
        }
        let mut rows = vec![0usize; depth.iter().max().map_or(0, |m| m + 1)];
        let placed: Vec<usize> = functions
            .iter()
            .zip(&depth)
            .map(|(f, at)| {
                let c = self.function(f, false, None);
                let y = PAD + rows[*at] as f64 * (CARD_H + GAP_Y);
                rows[*at] += 1;
                self.put(c, left + *at as f64 * (CARD_W + GAP_X), y)
            })
            .collect();
        calls
            .iter()
            .for_each(|(a, b)| self.join(placed[*a], placed[*b], Dash::Solid));
        placed
    }

    fn step(&mut self, layer: &Value) {
        let id = text(layer, "id").to_owned();
        let (prev, next) = match self.d {
            Some(d) => {
                let (a, b) = d.around(std::slice::from_ref(&id));
                let own = |s: Option<&crate::model::map::Step>| {
                    s.map(|s| (s.id.clone(), s.title.clone()))
                };
                (own(a), own(b))
            }
            None => (None, None),
        };
        let mut left = PAD;
        let from = prev.map(|(id, title)| {
            let name = tr!(
                "drill-previous-step-enter",
                id = id.as_str(),
                title = title.as_str()
            );
            let c = self.card(
                Look::Card,
                &tr!("drill-from", id = id.as_str()),
                &title,
                name,
                "",
                To::Sibling(id),
            );
            left += CARD_W + GAP_X;
            self.put(c, PAD, PAD)
        });
        let placed = self.graph(layer, left);
        let mut y = placed
            .iter()
            .map(|i| self.s.cards[*i].r.y)
            .reduce(f64::max)
            .map_or(PAD, |y| y + CARD_H + GAP_Y * 2.0);
        if let (Some(from), Some(first)) = (from, placed.first()) {
            self.join(from, *first, Dash::Solid);
        }
        if let Some((id, title)) = next {
            let x = placed
                .iter()
                .map(|i| self.s.cards[*i].r.x)
                .reduce(f64::max)
                .unwrap_or(left)
                + CARD_W
                + GAP_X;
            let name = tr!(
                "drill-next-step-enter",
                id = id.as_str(),
                title = title.as_str()
            );
            let c = self.card(
                Look::Card,
                &tr!("drill-text-4", id = id.as_str()),
                &title,
                name,
                "",
                To::Sibling(id),
            );
            let to = self.put(c, x, PAD);
            if let Some(last) = placed.last() {
                self.join(*last, to, Dash::Solid);
            }
        }
        for file in list(layer, "files") {
            let path = text(file, "file");
            let (name, n) = (base(path), int(file, "functions"));
            let c = self.card(
                Look::Card,
                name,
                &tr!("drill-whole-file", int = n),
                tr!("drill-file-enter", fileName = name, int = n),
                path,
                To::Into(json!({ "kind": "file", "file": path })),
            );
            self.put(c, left, y);
            y += CARD_H + GAP_Y;
        }
        for entry in list(layer, "entries") {
            let title = text(entry, "name");
            let c = match text(entry, "found") {
                "one" => continue,
                "none" => self.card(
                    Look::Gone,
                    title,
                    &tr!("drill-function-can-t-be"),
                    tr!("drill-function-can-t-be-2", title = title),
                    text(entry, "file"),
                    To::Nowhere,
                ),
                _ => {
                    let many = list(entry, "candidates");
                    self.folded(
                        tr!("drill-with-name", title = title, count = many.len()),
                        tr!(
                            "drill-functions-are-named-pick",
                            title = title,
                            count = many.len()
                        ),
                        many,
                        None,
                    )
                }
            };
            self.put(c, left, y);
            y += CARD_H + GAP_Y;
        }
        let mut parts = Vec::new();
        if !placed.is_empty() {
            parts.push(tr!("drill-text-5", count = placed.len()));
        }
        let files = list(layer, "files").len();
        if files > 0 {
            parts.push(tr!("drill-text-6", files = files));
        }
        self.s.summary = if parts.is_empty() {
            tr!("drill-step-has-no-code")
        } else {
            parts.join(&tr!("kit-duty-sep")) + &tr!("drill-worked-out-from-code-2")
        };
    }
    fn many(&mut self, layer: &Value, rest: &str) {
        self.graph(layer, PAD);
        self.s.summary = self.count(layer);
        let more = int(layer, "more");
        if more > 0 {
            self.s.summary += &tr!("drill-more-not-drawn", more = more);
            let y = self.s.height;
            self.words(Look::Hint, tr!(rest, more = more), PAD, y);
        }
    }
    fn module(&mut self, layer: &Value) {
        let (mut y, mut total) = (PAD, 0);
        for used in list(layer, "uses") {
            self.words(
                Look::Heading,
                format!(
                    "{} · {}",
                    text(used, "title"),
                    crate::model::map::how_shown(text(used, "how"))
                ),
                PAD,
                y,
            );
            y += HEAD_H;
            let functions = list(used, "functions");
            if functions.is_empty() {
                self.words(Look::Hint, tr!("drill-step-has-no-code-2"), PAD, y);
                y += HEAD_H;
                continue;
            }
            let mut x = PAD;
            for f in functions {
                if x + CARD_W > PAD + 4.0 * (CARD_W + GAP_Y) {
                    x = PAD;
                    y += CARD_H + GAP_Y;
                }
                let c = self.function(f, false, None);
                self.put(c, x, y);
                x += CARD_W + GAP_Y;
                total += 1;
            }
            y += CARD_H + GAP_Y * 2.0;
        }
        self.s.summary = if total == 0 {
            tr!("drill-no-step-uses-yet")
        } else {
            tr!(
                "drill-used-by-worked-out",
                list = list(layer, "uses").len(),
                total = total
            )
        };
    }

    fn around(&mut self, layer: &Value) {
        let none = Value::Null;
        let center = layer.get("function").unwrap_or(&none);
        let (callers, callees) = (
            layer.get("callers").unwrap_or(&none),
            layer.get("callees").unwrap_or(&none),
        );
        let (x0, x1, x2) = (PAD, PAD + CARD_W + GAP_X, PAD + 2.0 * (CARD_W + GAP_X));
        let top = PAD + HEAD_H + GAP_Y;
        let handed = |side: &str| {
            list(layer, side).len()
                + list(layer, &format!("{side}Tests")).len()
                + int(layer, &format!("{side}More")) as usize
        };
        let (from, to) = (handed("handedFrom"), handed("handsTo"));

        let (mut left, mut right, mut y) = (Vec::new(), Vec::new(), top);
        for group in list(callers, "groups") {
            self.words(Look::Heading, text(group, "title").into(), x0, y);
            y += HEAD_H;
            for f in list(group, "functions") {
                let c = self.function(f, false, None);
                left.push(self.put(c, x0, y));
                y += CARD_H + GAP_Y;
            }
        }
        y = self.extras(callers, x0, y, &tr!("drill-calls"));
        let (incoming, left_bottom) =
            self.handoffs(layer, "handedFrom", "drill-handed-from", x0, y);

        y = top + HEAD_H;
        for f in list(callees, "groups")
            .iter()
            .flat_map(|g| list(g, "functions"))
        {
            let c = self.function(f, false, None);
            right.push(self.put(c, x2, y));
            y += CARD_H + GAP_Y;
        }
        let common = list(callees, "common");
        if !common.is_empty() {
            let names = joined(common.iter().take(2).map(|f| text(f, "short")));
            let more = if common.len() > 2 {
                tr!("drill-more", count = common.len())
            } else {
                String::new()
            };
            let c = self.folded(
                tr!("drill-common", names = names, common = more),
                tr!("drill-called-from-many-places", count = common.len()),
                common,
                None,
            );
            self.put(c, x2, y);
            y += CARD_H + GAP_Y;
        }
        y = self.extras(callees, x2, y, &tr!("drill-calls-2"));
        let outside = int(callees, "outside");
        if outside > 0 {
            self.words(
                Look::Hint,
                tr!("drill-library-functions-or-code", outside = outside),
                x2,
                y,
            );
            y += HEAD_H;
        }
        let start = if y == top + HEAD_H { top } else { y };
        let (outgoing, y) = self.handoffs(layer, "handsTo", "drill-hands-to", x2, start);

        let me = self.function(center, true, None);
        let cy = top + HEAD_H;
        let me = self.put(me, x1, cy);
        let any = |side: &Value, keys: &[&str]| keys.iter().any(|k| !list(side, k).is_empty());
        let head = if !left.is_empty() || any(callers, &["tests", "maybe"]) {
            "drill-who-calls"
        } else if from > 0 {
            "drill-no-direct-caller"
        } else {
            "drill-nobody-found-calling"
        };
        self.words(Look::Heading, tr!(head), x0, PAD);
        let head = if !right.is_empty() || any(callees, &["common", "maybe", "tests"]) {
            "drill-what-calls"
        } else if to > 0 {
            "drill-no-direct-callee"
        } else {
            "drill-calls-no-function-in"
        };
        self.words(Look::Heading, tr!(head), x2, PAD);
        incoming
            .into_iter()
            .for_each(|(c, dash)| self.join(c, me, dash));
        outgoing
            .into_iter()
            .for_each(|(c, dash)| self.join(me, c, dash));
        left.iter().for_each(|c| self.join(*c, me, Dash::Solid));
        right.iter().for_each(|c| self.join(me, *c, Dash::Solid));

        let mut below = cy + CARD_H + GAP_Y;
        for id in strings(center, "modules") {
            let Some(name) = self.d.and_then(|d| d.module(&id)).map(|m| m.name.clone()) else {
                continue;
            };
            let said = tr!("drill-enter-interface-see-functions", name = name.as_str());
            let c = self.card(
                Look::Link,
                &tr!("drill-uses", name = name.as_str()),
                "",
                said.clone(),
                &said,
                To::Module(id),
            );
            self.put(c, x1, below);
            below += 40.0;
        }
        let unlinked = layer.get("unlinked") == Some(&Value::Bool(true));
        if unlinked {
            self.words(Look::Hint, tr!("drill-function-has-no-recorded"), x1, below);
        }
        self.s.summary = if unlinked {
            tr!("drill-code-only-no-calls")
        } else {
            tr!(
                "drill-called-from-calls-worked",
                callerCount =
                    left.len() as i64 + int(callers, "more") + list(callers, "tests").len() as i64,
                calleeCount = right.len() as i64 + common.len() as i64 + int(callees, "more")
            )
        };
        if from + to > 0 {
            self.s.summary += &format!(" · {}", tr!("drill-handoff-counts", from = from, to = to));
        }
        self.s.height = self.s.height.max(left_bottom.max(y) + PAD);
    }
    fn handoffs(
        &mut self,
        layer: &Value,
        side: &str,
        heading: &str,
        x: f64,
        mut at: f64,
    ) -> (Vec<(usize, Dash)>, f64) {
        let (direct, tests, more) = (
            list(layer, side),
            list(layer, &format!("{side}Tests")),
            int(layer, &format!("{side}More")),
        );
        let mut drawn = Vec::new();
        if direct.is_empty() && tests.is_empty() && more == 0 {
            return (drawn, at);
        }
        self.words(Look::Hint, tr!(heading), x, at);
        at += HEAD_H;
        for f in direct {
            let c = self.function(f, false, Some(heading));
            let h = c.r.h;
            drawn.push((
                self.put(c, x, at),
                if guess(f) { Dash::Guess } else { Dash::Handoff },
            ));
            at += h + GAP_Y;
        }
        if !tests.is_empty() {
            let name = tr!(
                "drill-folded-open-pick-one",
                verb = tr!(heading),
                count = tests.len()
            );
            let c = self.folded(
                tr!("drill-tests", count = tests.len()),
                name,
                tests,
                Some(heading),
            );
            self.put(c, x, at);
            at += FOLD_H + GAP_Y;
        }
        if more > 0 {
            self.words(
                Look::Hint,
                tr!("drill-more-not-drawn-2", more = more),
                x,
                at,
            );
            at += HEAD_H;
        }
        (drawn, at)
    }
    fn extras(&mut self, side: &Value, x: f64, mut y: f64, verb: &str) -> f64 {
        let tests = list(side, "tests");
        if !tests.is_empty() {
            let c = self.folded(
                tr!("drill-tests", count = tests.len()),
                tr!(
                    "drill-folded-open-pick-one",
                    verb = verb,
                    count = tests.len()
                ),
                tests,
                None,
            );
            self.put(c, x, y);
            y += FOLD_H + GAP_Y;
        }
        for maybe in list(side, "maybe") {
            let options = maybe.as_array().map_or(&[][..], |a| a);
            let names = options
                .iter()
                .take(2)
                .map(|f| text(f, "short"))
                .collect::<Vec<_>>()
                .join(&tr!("drill-or"));
            let c = self.folded(
                tr!("drill-maybe", names = names.as_str()),
                tr!(
                    "drill-function-may-be-code",
                    verb = verb,
                    names = names.as_str()
                ),
                options,
                None,
            );
            self.put(c, x, y);
            y += FOLD_H + GAP_Y;
        }
        let more = int(side, "more");
        if more > 0 {
            self.words(Look::Hint, tr!("drill-more-not-drawn-2", more = more), x, y);
            y += HEAD_H;
        }
        y
    }
}

fn changed(f: &Value) -> String {
    match text(f, "changed") {
        "task" => tr!("drill-agent-changing"),
        "work" => tr!("group-dirty"),
        _ => String::new(),
    }
}

pub fn scene(layer: &Value, d: Option<&MapData>) -> Scene {
    let mut b = Build {
        d,
        s: Scene::default(),
    };
    match text(layer, "kind") {
        "step" => b.step(layer),
        "stage" => b.many(layer, "drill-stage-has-not-drawn"),
        "file" => b.many(layer, "drill-file-has-not-drawn"),
        "module" => b.module(layer),
        "function" => b.around(layer),
        _ => {}
    }
    let mut s = b.s;
    let has = |dash| s.lines.iter().any(|l| l.2 == dash);
    let mut marks = Vec::new();
    if has(Dash::Handoff) || has(Dash::Guess) {
        for (dash, id) in [
            (Dash::Solid, "drill-direct-lines"),
            (Dash::Handoff, "drill-handoff-lines"),
            (Dash::Guess, "drill-type-lines"),
        ] {
            if has(dash) {
                marks.push(tr!(id));
            }
        }
        marks.push(tr!("drill-unreviewed-links"));
    } else {
        marks.push(tr!("drill-lines-are-calls-worked-2"));
    }
    if s.cards.iter().any(|c| c.working) {
        marks.push(tr!("drill-glow-agent-changing"));
    }
    if s.cards.iter().any(|c| c.changed) {
        marks.push(tr!("drill-green-frame-uncommitted-changes"));
    }
    let end = tr!("group-drawn-end");
    s.legend = marks.join(&end) + &end;
    s.width = s.width.max(200.0);
    s.height = s.height.max(200.0);
    s
}

/// An interface as the background service is asked for it: with the steps that use it.
pub fn module_target(d: &MapData, id: &str) -> Value {
    let uses: Vec<Value> = d
        .users_of(id)
        .iter()
        .map(|(step, info)| json!({ "step": step, "how": info.how, "at": info.at }))
        .collect();
    json!({ "kind": "module", "id": id, "uses": uses })
}
pub fn target_of(d: &MapData, id: &str) -> Option<Value> {
    if let Some(stage) = id.strip_prefix("stage:") {
        return Some(json!({ "kind": "stage", "id": stage }));
    }
    if d.is_step(id) {
        return Some(json!({ "kind": "step", "id": id }));
    }
    d.is_mod(id).then(|| module_target(d, id))
}

/// The function's own steps, or the step it was reached from.
pub fn steps_of(f: &Value, path: &[Value], d: &MapData) -> Vec<String> {
    let mut steps: Vec<String> = strings(f, "steps")
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    if steps.is_empty() {
        steps.extend(
            path.first()
                .filter(|p| text(p, "kind") == "step")
                .map(|p| text(p, "id").to_owned()),
        );
    }
    steps.retain(|s| d.is_step(s));
    steps
}

/// Who calls a function and what it calls, for a change order.
fn relations(layer: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let sides = [
        (
            "callers",
            "handedFrom",
            "drill-who-calls",
            "drill-handed-from",
            "drill-no-direct-caller",
            "drill-nobody-found-calling",
        ),
        (
            "callees",
            "handsTo",
            "drill-what-calls",
            "drill-hands-to",
            "drill-no-direct-callee",
            "drill-calls-no-function-in",
        ),
    ];
    for (direct, transfers, label, transfer_label, no_direct, empty) in sides {
        let side = layer.get(direct).cloned().unwrap_or_default();
        let mut handed: Vec<String> = list(layer, transfers)
            .iter()
            .chain(list(layer, &format!("{transfers}Tests")))
            .map(|f| format!("{} ({})", text(f, "short"), handoff(f, false)))
            .collect();
        let more = int(layer, &format!("{transfers}More"));
        if more > 0 {
            handed.push(tr!("drill-brief-more", more = more));
        }
        let mut seen = HashSet::new();
        let names: Vec<String> = list(&side, "groups")
            .iter()
            .flat_map(|g| list(g, "functions"))
            .chain(list(&side, "common"))
            .chain(list(&side, "tests"))
            .map(|f| text(f, "short").to_owned())
            .filter(|n| seen.insert(n.clone()))
            .collect();
        let mut shown: Vec<String> = names.iter().take(10).cloned().collect();
        let more = (names.len() - shown.len()) as i64 + int(&side, "more");
        if more > 0 {
            shown.push(tr!("drill-brief-more", more = more));
        }
        for maybe in list(&side, "maybe") {
            let names: Vec<&str> = maybe
                .as_array()
                .into_iter()
                .flatten()
                .map(|f| text(f, "short"))
                .collect();
            shown.push(tr!("drill-maybe", names = names.join(&tr!("drill-or"))));
        }
        let outside = int(&side, "outside");
        if direct == "callees" && outside > 0 {
            shown.push(tr!("drill-brief-outside-calls", outside = outside));
        }
        if shown.is_empty() {
            shown.push(tr!(if handed.is_empty() { empty } else { no_direct }));
        }
        out.push(format!("【{}】{}", tr!(label), joined(shown)));
        if !handed.is_empty() {
            out.push(format!("【{}】{}", tr!(transfer_label), joined(handed)));
        }
    }
    let unverified = layer
        .get("callEvidence")
        .map_or(0, |e| int(e, "unverified"));
    if unverified > 0 {
        out.push(tr!("drill-unverified", count = unverified));
    }
    // Marks that keep two directions apart on screen mean nothing in a copied order.
    out.iter()
        .map(|l| {
            l.replace(
                [
                    '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{200E}', '\u{200F}',
                ],
                "",
            )
        })
        .collect()
}

/// A change order for one function: the step's own order with the function in it, or one of its own when no step has it.
pub fn brief(
    layer: &Value,
    steps: &[String],
    d: &MapData,
    action: &str,
    goals: &[String],
    note: &str,
) -> Option<String> {
    let f = layer.get("function")?;
    let mut own = vec![format!(
        "【{}】{}（{} {}）",
        tr!("drill-brief-function"),
        text(f, "name"),
        text(f, "file"),
        lines_of(f)
    )];
    own.extend(relations(layer));
    if steps.is_empty() {
        let line = ACTIONS
            .iter()
            .find(|a| a.key == action)
            .unwrap_or(&ACTIONS[0])
            .line;
        let what = if note.trim().is_empty() {
            "（见下面我的说明）"
        } else {
            note.trim()
        };
        let head = format!(
            "【改动位置】函数 {}（{} 架构地图，不在地图的任何一步里）\n【动作】{line}\n【要改的】{what}\n",
            text(f, "short"),
            d.project
        );
        return Some(head + &own.join("\n") + &tr::reply_line());
    }
    let order = d.brief(steps, action, goals, note, true);
    let mut lines: Vec<&str> = order.split('\n').collect();
    let at = lines
        .iter()
        .skip(1)
        .position(|l| l.starts_with('【'))
        .map_or(lines.len(), |i| i + 1);
    lines.splice(at..at, own.iter().map(String::as_str));
    Some(lines.join("\n"))
}
pub fn about(f: &Value) -> String {
    data(&tr!(
        "drillin-about-function",
        str = text(f, "short"),
        str2 = text(f, "file"),
        lines = lines_of(f)
    ))
}
/// Whether the project is only an overview of folders, which open as projects of their own.
pub fn overview(state: Option<&ProjectMapState>) -> bool {
    state.is_some_and(|s| s.overview.is_some())
}
