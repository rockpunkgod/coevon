//! Writes down what the shared code makes of a map and of an agent's work: every word, order, card and line. The macOS window
//! has the same in Swift, and its test compares the two line by line. `trace FIXTURE [EXPORT...]`

use coevon_view::command::{self, Command};
use coevon_view::graph::layout::Layout;
use coevon_view::graph::{Act, Graph, Key, requirement_hint};
use coevon_view::json::Take;
use coevon_view::model::activity::{self, ActivitySnapshot, ProposalItem};
use coevon_view::model::guide::{Guide, GuideCheck, GuideDoc};
use coevon_view::model::host_types::{RequirementsState, TasksState, name_tasks};
use coevon_view::model::map::{
    ACTIONS, Basket, GOALS, HOW, MapData, MapDoc, goal_shown, how_shown,
};
use coevon_view::model::signals::{BoundaryRun, ProbeRun, report};
use coevon_view::model::team;
use coevon_view::paint::{Color, Font, Icon, Painter, Palette, Pt, Rect, pt, rgb};
use coevon_view::text::{diff, markdown};
use coevon_view::{drill, tr};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

/// Keys as a Mac names them. The command key does there what Ctrl does elsewhere.
fn mac_keys(words: String) -> String {
    if !["Ctrl", "Alt+", "Shift+", "Maj+", "Mayús+"]
        .iter()
        .any(|k| words.contains(k))
    {
        return words;
    }
    const KEYS: [(&str, &str); 14] = [
        // With Shift and a digit the system takes pictures of the screen.
        ("Ctrl+Shift+1", "⌥⌘1"),
        ("Ctrl+Maj+1", "⌥⌘1"),
        ("Ctrl+Mayús+1", "⌥⌘1"),
        ("Ctrl+Shift+", "⇧⌘"),
        ("Ctrl+Maj+", "⇧⌘"),
        ("Ctrl+Mayús+", "⇧⌘"),
        ("Ctrl+Y", "⇧⌘Z"),
        ("Ctrl+Enter", "⌘↩"),
        ("Ctrl+", "⌘"),
        ("Ctrl", "⌘"),
        ("Alt+", "⌥"),
        ("Shift+", "⇧"),
        ("Maj+", "⇧"),
        ("Mayús+", "⇧"),
    ];
    KEYS.iter().fold(words, |w, (from, to)| w.replace(from, to))
}

fn out(name: &str, words: impl AsRef<str>) {
    let words = mac_keys(words.as_ref().into())
        .replace('\\', "\\\\")
        .replace('\n', "\\n");
    println!("{name}\t{words}");
}
fn n(v: f64) -> String {
    let s = format!("{v:.2}");
    if s == "-0.00" { "0.00".into() } else { s }
}
fn r(r: Rect) -> String {
    [r.x, r.y, r.w, r.h].map(n).join(",")
}
fn p(p: Pt) -> String {
    format!("{},{}", n(p.x), n(p.y))
}
fn c(c: Color) -> String {
    format!("{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a)
}
fn f(f: Font) -> String {
    format!(
        "{}/{}{}{}",
        n(f.size),
        f.weight,
        if f.center { "c" } else { "" },
        if f.wrap { "w" } else { "" }
    )
}
fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v[key].as_array().map_or(&[], Vec::as_slice)
}
fn words(v: &Value) -> Vec<String> {
    Take::take(v.clone())
}

/// Stands in for a window's graphics: every character is as wide as its font is large, times 0.6.
struct Pen(Vec<String>);
impl Painter for Pen {
    fn fill_round(&mut self, b: Rect, radius: f64, k: Color) {
        self.0.push(format!("fill {} {} {}", r(b), n(radius), c(k)));
    }
    fn stroke_round(&mut self, b: Rect, radius: f64, k: Color, w: f64, dash: bool) {
        self.0.push(format!(
            "stroke {} {} {} {} {dash}",
            r(b),
            n(radius),
            c(k),
            n(w)
        ));
    }
    fn fill_circle(&mut self, at: Pt, radius: f64, k: Color) {
        self.0.push(format!("dot {} {} {}", p(at), n(radius), c(k)));
    }
    fn stroke_circle(&mut self, at: Pt, radius: f64, k: Color, w: f64) {
        self.0
            .push(format!("ring {} {} {} {}", p(at), n(radius), c(k), n(w)));
    }
    fn path(&mut self, points: &[Pt], radius: f64, k: Color, w: f64, dash: bool) {
        let points: Vec<String> = points.iter().map(|q| p(*q)).collect();
        self.0.push(format!(
            "path {} {} {} {} {dash}",
            points.join(" "),
            n(radius),
            c(k),
            n(w)
        ));
    }
    fn polygon(&mut self, points: &[Pt], k: Color) {
        let points: Vec<String> = points.iter().map(|q| p(*q)).collect();
        self.0
            .push(format!("polygon {} {}", points.join(" "), c(k)));
    }
    fn text(&mut self, words: &str, b: Rect, k: Color, font: Font) {
        self.0
            .push(format!("text {words} {} {} {}", r(b), c(k), f(font)));
    }
    fn icon(&mut self, icon: Icon, b: Rect, size: f64, k: Color) {
        self.0.push(format!(
            "icon {} {} {} {}",
            format!("{icon:?}").to_lowercase(),
            r(b),
            n(size),
            c(k)
        ));
    }
    fn width(&mut self, words: &str, font: Font) -> f64 {
        words.chars().count() as f64 * font.size * 0.6
    }
    fn wrapped(&mut self, words: &str, font: Font, width: f64) -> (f64, f64) {
        let full = self.width(words, font);
        (
            full.min(width),
            (full / width).ceil().max(1.0) * font.size * 1.4,
        )
    }
    fn dots(&mut self, b: Rect, from: Pt, step: f64, radius: f64, k: Color) {
        self.0.push(format!(
            "dots {} {} {} {} {}",
            r(b),
            p(from),
            n(step),
            n(radius),
            c(k)
        ));
    }
}
fn draw(name: &str, g: &mut Graph) {
    let mut pen = Pen(vec![]);
    g.draw(&mut pen);
    // What a line of the picture is drawn over matters; the order of unrelated marks from a hash table does not.
    if g.look.matches.is_some() {
        pen.0.sort();
    }
    for line in pen.0 {
        out(name, line);
    }
    out(name, n(g.legend_height));
}

fn sentences() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n");
    for (code, _) in tr::LANGUAGES {
        tr::set(code);
        let text = std::fs::read_to_string(root.join(format!("{code}.ftl"))).unwrap();
        for id in text
            .lines()
            .filter_map(|l| l.split_once(" ="))
            .map(|l| l.0)
            .filter(|k| !k.starts_with([' ', '#']))
        {
            // Said for the system the program runs on.
            if ["menu-reveal", "tasks-open-in-file-explorer"].contains(&id) {
                continue;
            }
            let at = text.find(&format!("\n{id} =")).map_or(0, |i| i + 1);
            let body = &text[at..text[at..].find("\n\n").map_or(text.len(), |e| at + e)];
            let names: BTreeSet<&str> = regex_lite::Regex::new(r"\$([\w-]+)")
                .unwrap()
                .captures_iter(body)
                .map(|c| c.get(1).unwrap().as_str())
                .collect();
            for k in if names.is_empty() {
                &[0][..]
            } else {
                &[0i64, 1, 2, 3, 11, 21, 100, 1_000_000]
            } {
                let mut args = coevon_view::fluent_bundle::FluentArgs::new();
                names.iter().for_each(|name| args.set(name.to_string(), *k));
                out(&format!("say {code} {id} {k}"), tr::say(id, Some(&args)));
            }
        }
        for s in [0, 59, 3600, 7325] {
            out("span", tr::span(s));
        }
        for b in [0, 1023, 1536, 5 << 20] {
            out("size", tr::size(b));
        }
        out("reply", tr::reply_line());
        out("joined", tr::joined(["a", "b"]));
        out("data", tr::data("x"));
    }
}

fn a_map(name: &str, doc: Value, extra: &Value) {
    let d = Rc::new(MapData::new(
        MapDoc::take(doc),
        "/tmp/shop/docs/arch-map.json",
    ));
    let ids: Vec<String> = d
        .nodes()
        .map(|n| n.id.clone())
        .chain(d.modules().iter().map(|m| m.id.clone()))
        .collect();
    out("project", format!("{} {} {}", d.project, d.repo(), d.root));
    for id in &ids {
        let (a, b) = d.around(std::slice::from_ref(id));
        out(
            id,
            format!(
                "{} {:?} {:?} {}",
                d.title(id),
                a.map(|s| &s.id),
                b.map(|s| &s.id),
                d.rank_of(id)
            ),
        );
        out(
            id,
            d.brief(std::slice::from_ref(id), "change", &[], "", true),
        );
    }
    let picks = [
        ids[..2.min(ids.len())].to_vec(),
        ids.iter().rev().step_by(2).cloned().collect(),
        ids.clone(),
    ];
    for (k, pick) in picks.iter().enumerate() {
        out("label", d.label(pick));
        let a = &ACTIONS[k];
        out(
            "brief",
            d.brief(pick, a.key, &[GOALS[k].0.into()], " do it \n", k == 1),
        );
        for up in [false, true] {
            out("reach", d.sort_ids(d.reach(pick, up).into_keys()).join(" "));
        }
        out("team", d.team_line(pick));
        out("files", d.scope_files(pick).join(" "));
    }
    out(
        "basket",
        d.basket_text(&[
            Basket {
                ids: picks[0].clone(),
                action: "ask".into(),
                ..Default::default()
            },
            Basket {
                difference: Some(ProposalItem::new("k", "retire")),
                note: "n".into(),
                ..Default::default()
            },
        ]),
    );
    for q in words(&extra["search"]) {
        out("search", d.sort_ids(d.search(&q)).join(" "));
    }
    let l = Layout::build(&d);
    out("bounds", r(l.bounds));
    l.stages
        .iter()
        .for_each(|s| out("stage", format!("{} {}", s.id, r(s.r))));
    l.mods
        .iter()
        .for_each(|m| out("module", format!("{} {} {}", m.id, m.short, r(m.r))));
    for x in l.flow.iter().chain(&l.uses) {
        let pts: Vec<String> = x.pts.iter().map(|q| p(*q)).collect();
        out(
            "route",
            format!(
                "{} {} {} {} {} {}",
                x.source,
                x.target,
                x.label,
                x.how,
                pts.join(" "),
                p(x.label_at)
            ),
        );
    }

    let mut g = Graph::new();
    g.look.motion = false;
    g.set_data(d.clone(), false);
    g.resize(1200.0, 800.0);
    g.tick(1.0);
    draw(&format!("{name} plain"), &mut g);
    let first = ids[0].clone();
    g.look.sel = vec![first.clone()];
    g.look.focus = Some(first.clone());
    g.look.keyboard = true;
    g.look.all_edges = true;
    g.look.palette = Palette::new(true, rgb(0x60CDFF), rgb(0x9AD8FF));
    g.look.trace = "down".into();
    g.look.traced = d.reach(&g.look.sel, false);
    g.look.highlight = Some(
        g.look
            .traced
            .keys()
            .cloned()
            .chain([first.clone()])
            .collect(),
    );
    g.look.changed = ids.iter().step_by(3).cloned().collect();
    g.look.unreviewed = d.stages().iter().take(1).map(|s| s.id.clone()).collect();
    g.sync();
    g.tick(2.0);
    for zoom in [0.3, 0.7, 1.0, 1.7] {
        g.zoom_at(zoom / g.zoom(), pt(300.0, 200.0), 2.0, 0.0);
        draw(&format!("{name} traced {zoom}"), &mut g);
    }
    let mut at = Some(first);
    for key in [
        Key::Down,
        Key::Right,
        Key::Down,
        Key::Down,
        Key::Down,
        Key::Down,
        Key::Down,
        Key::Right,
        Key::Left,
        Key::Up,
        Key::Up,
        Key::Left,
    ] {
        g.look.focus = at.clone();
        let act = g.key(key, false, true, 3.0);
        if let Some(Act::Focus(id)) = act {
            at = Some(id);
        }
        out("key", format!("{key:?} {}", at.as_deref().unwrap_or("")));
    }

    *d.overlay.borrow_mut() = Rc::new(ActivitySnapshot::take(extra["activity"].clone()));
    name_tasks(Some(&TasksState::take(extra["tasks"].clone())));
    let all: RequirementsState = Take::take(extra["requirements"].clone());
    for (id, s) in &all.steps {
        out(
            "requirement",
            format!("{id} {}", requirement_hint(s, Some(&all))),
        );
    }
    g.look.requirements = Some(all);
    g.look.highlight = None;
    g.look.trace.clear();
    g.look.traced.clear();
    for filter in [None, Some(activity::MAIN), Some("t1"), Some("t2")] {
        activity::set_filter(filter.map(Into::into));
        g.read_activity();
        g.tick(4.0);
        g.fit(4.0);
        for zoom in [0.5, 1.0, 1.6] {
            g.zoom_at(zoom / g.zoom(), pt(0.0, 0.0), 4.0, 0.0);
            draw(&format!("{name} {filter:?} {zoom}"), &mut g);
        }
        for y in (0..800).step_by(23) {
            for x in [40, 160, 330, 420, 640] {
                let (_, changed) = g.pointer_moved(pt(x as f64, y as f64));
                if changed {
                    out("hint", g.hint().unwrap_or_default());
                }
            }
        }
    }
    activity::set_filter(None);
    activity::set_marks(Some(
        ids.iter()
            .take(3)
            .cloned()
            .zip([activity::DONE, activity::PLANNED, activity::EXTRA])
            .collect(),
    ));
    g.read_activity();
    g.tick(5.0);
    draw(&format!("{name} marks"), &mut g);
    activity::set_marks(None);
    for (e, _) in activity::proposals(&d, true) {
        activity::validate(&d, &e.items())
            .iter()
            .for_each(|v| out("problem", v));
        out("related", e.related(&[]).join(" "));
        for i in e.items() {
            out(
                "item",
                format!(
                    "{} {} {} {}",
                    i.describe(),
                    i.detail(),
                    i.needs_json(),
                    i.json()
                ),
            );
        }
    }
    for x in ["db", &ids[0]] {
        activity::evidence(&d, x)
            .iter()
            .for_each(|e| out("evidence", &e.0.id));
        activity::decisions(&d, x)
            .iter()
            .for_each(|e| out("decision", format!("{} {}", e.question, e.at)));
    }
    let mut s = report(extra["signals"].clone());
    let targets: Vec<i32> = Take::take(extra["targets"].clone());
    for step in 0..3 {
        if step == 1 {
            s.attach(ProbeRun::take(extra["probe"].clone()), &targets);
        }
        if step == 2 {
            s.attach_boundary(BoundaryRun::take(extra["boundary"].clone()), &targets);
        }
        *d.signals.borrow_mut() = Some(Rc::new(s.clone()));
        g.look.matches = Some(HashSet::new());
        for zoom in [0.5, 1.2] {
            g.zoom_at(zoom / g.zoom(), pt(0.0, 0.0), 6.0, 0.0);
            draw(&format!("{name} signals {step} {zoom}"), &mut g);
        }
    }
    for x in list(extra, "layers") {
        let s = drill::scene(x, Some(&d));
        out(
            "scene",
            format!("{} {} {} {}", n(s.width), n(s.height), s.summary, s.legend),
        );
        for k in &s.cards {
            out(
                "card",
                format!(
                    "{} {} {}|{}|{}|{}|{} {} {}",
                    k.key,
                    r(k.r),
                    k.title,
                    k.sub,
                    k.detail,
                    k.tip,
                    k.name,
                    k.changed,
                    k.working
                ),
            );
            k.inside
                .iter()
                .for_each(|i| out("inside", format!("{}|{}|{}", i.0, i.1, i.2)));
        }
        s.lines.iter().for_each(|l| {
            out(
                "line",
                format!(
                    "{} {} {}",
                    p(l.0),
                    p(l.1),
                    format!("{:?}", l.2).to_lowercase()
                ),
            )
        });
        let own = drill::steps_of(
            &x["function"],
            &[json!({ "kind": "step", "id": ids[0] })],
            &d,
        );
        for steps in [&own[..], &[]] {
            out(
                "order",
                drill::brief(x, steps, &d, "ask", &[], "why").unwrap_or_default(),
            );
        }
    }
}

fn main() {
    let mut files = std::env::args()
        .skip(1)
        .map(|p| serde_json::from_slice::<Value>(&std::fs::read(p).unwrap()).unwrap());
    let x = files.next().unwrap();
    sentences();
    for code in ["zh-CN", "ar", "en"] {
        tr::set(code);
        out("language", code);
        for how in HOW {
            out("how", how_shown(how.0));
        }
        out("goal", goal_shown("更快"));
        a_map("fixture", x["map"].clone(), &x);
        let run = BoundaryRun::take(x["boundary"].clone());
        out("boundary", format!("{} {}", run.summary(), run.source()));
        for k in &run.cases {
            out(
                "case",
                format!("{} {} {}", k.badge(), k.basis_text(), k.details()),
            );
        }
        for s in &ProbeRun::take(x["probe"].clone()).samples {
            out("sample", format!("{} {}", s.badge(), s.display()));
        }
        let (before, rounds) = team::rounds(&x["team"], "make it");
        out("before", before.join("|"));
        for k in rounds {
            let parts: Vec<String> = k.parts.iter().map(|p| format!("{}={}", p.0, p.1)).collect();
            let usage = k
                .usage
                .map(|u| format!("{}/{}", u.0, u.1))
                .unwrap_or_default();
            out(
                "round",
                format!(
                    "{} {} {} {} {} {} {}",
                    k.number,
                    k.title,
                    k.active,
                    parts.join("|"),
                    usage,
                    k.rejected.unwrap_or_default(),
                    k.warnings.join("|")
                ),
            );
        }
        words(&x["safe"])
            .iter()
            .for_each(|s| out("safe", team::safe(s)));
        for m in list(&x["team"], "members") {
            out(
                "member",
                format!("{} {} {}", team::name(m), team::role(m), team::model(m)),
            );
        }
        let spans = |s: &markdown::Spans| -> String {
            s.iter()
                .map(|(t, k)| {
                    let k = match k {
                        markdown::Style::Link(u) => format!("link {u}"),
                        other => format!("{other:?}").to_lowercase(),
                    };
                    format!("[{k}:{t}]")
                })
                .collect()
        };
        for m in words(&x["markdown"]) {
            use markdown::Block::*;
            for b in markdown::blocks(&m) {
                out(
                    "block",
                    match &b {
                        Heading(l, s) => format!("heading {l} {}", spans(s)),
                        Text(s) => format!("text {}", spans(s)),
                        Quote(s) => format!("quote {}", spans(s)),
                        Item { depth, mark, text } => {
                            format!("item {depth} {mark} {}", spans(text))
                        }
                        Code { language, text } => format!("code {language} {text}"),
                        Table(rows) => rows
                            .iter()
                            .map(|r| r.iter().map(spans).collect::<Vec<_>>().join("|"))
                            .collect::<Vec<_>>()
                            .join("\n"),
                        Rule => "rule".into(),
                        Note(s) => format!("note {s}"),
                    },
                );
            }
        }
        for t in words(&x["diff"]) {
            use diff::Row::*;
            for row in diff::rows(&t) {
                out(
                    "diff",
                    match row {
                        File { path, note, was } => {
                            format!("file {path} {note} {}", was.unwrap_or_default())
                        }
                        Caption(a, b) => format!("caption {a} {b}"),
                        Added(l) => format!("added {l}"),
                        Removed(l) => format!("removed {l}"),
                        Plain(l) => format!("plain {l}"),
                    },
                );
            }
        }
        let g = Guide::new(GuideDoc::take(x["guide"].clone()));
        for i in 0..g.doc.groups.len() {
            out(
                "group",
                format!(
                    "{} | {} | {:?} | {}",
                    g.name(i),
                    g.description(i, None),
                    g.next(i),
                    g.doc.groups[i].drill()
                ),
            );
        }
        for pick in [vec![0], vec![0, 1], vec![4, 5], vec![2, 3]] {
            let set: BTreeSet<usize> = pick.iter().copied().collect();
            let s = g.scope(&set);
            let mut blocked: Vec<usize> = s.blocked.into_iter().collect();
            blocked.sort();
            out(
                "scope",
                format!(
                    "{} | {} | {:?} | {blocked:?} | {:?}",
                    s.files.join(" "),
                    s.shared.join(" "),
                    s.locked_by,
                    g.affected(&set)
                ),
            );
            out(
                "diagram",
                format!("{:?}", g.diagram(&pick.into_iter().chain([1, 0]).collect())),
            );
        }
        for k in list(&x, "checks") {
            let k = GuideCheck::take(k.clone());
            out(
                "check",
                format!(
                    "{} {:?}",
                    k.is_translation(),
                    ["foo", "BAR", "r.PY", "zz", ""].map(|q| k.matches(q))
                ),
            );
        }
        for t in words(&x["times"]) {
            let at = tr::moment(&t);
            out(
                "time",
                format!(
                    "{} {}",
                    at.unwrap_or(-1),
                    at.map(|t| tr::when(t) + " " + &tr::clock(t))
                        .unwrap_or_default()
                ),
            );
        }
    }
    for a in list(&x, "commands") {
        let c = Command {
            program: "p".into(),
            args: words(a),
            timeout: 5,
        };
        out(
            "command",
            format!("{} {} {}", c.args_line(), c.secret(), c.json()),
        );
    }
    for l in words(&x["lines"]) {
        out(
            "split",
            command::split(&l).map_or("-".into(), |w| w.join("|")),
        );
    }
    tr::set("en");
    for export in files {
        a_map("map", export, &x);
    }
}
