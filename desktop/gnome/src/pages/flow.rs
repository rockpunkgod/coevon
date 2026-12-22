//! Every step in order, stage by stage, with what is going on at each.

use super::list::{self, Row, Rows, badge, colored, hops, palette, preview_badge};
use crate::app::app;
use crate::graph::layout::short_name;
use crate::graph::{requirement_hint, requirement_look, state_icon};
use crate::model::activity::{self, StepRun};
use crate::model::host_types::*;
use crate::model::map::{LinkInfo, MapData, Stage, Step, flow_link, how_rank};
use crate::paint::Icon;
use crate::tr::{data, joined};
use crate::ui::kit::{self, LabelExt};
use crate::{col, row, tr, version};
use adw::prelude::*;
use std::rc::Rc;

pub struct Flow {
    pub root: gtk::Widget,
    rows: Rc<Rows>,
}

/// The interfaces a step touches and how, as a sentence would say it.
fn links(d: &MapData, step: &str) -> String {
    let name = |id: &str| data(&d.module(id).map_or(id.to_owned(), short_name));
    let mut all: Vec<(&String, &LinkInfo)> = d.links_of(step).collect();
    all.sort_by_key(|l| how_rank(&l.1.how));
    let said: Vec<String> = if crate::tr::current() == "zh-CN" {
        all.iter()
            .map(|(m, l)| flow_link(&name(m), &l.how))
            .collect()
    } else {
        let mut by: Vec<(&str, Vec<String>)> = Vec::new();
        for (m, l) in all {
            match by.iter_mut().find(|b| b.0 == l.how) {
                Some(b) => b.1.push(name(m)),
                None => by.push((&l.how, vec![name(m)])),
            }
        }
        by.into_iter()
            .map(|(how, names)| flow_link(&joined(names), how))
            .collect()
    };
    said.join(" · ")
}
fn heading(d: &MapData, s: &Stage) -> gtk::Widget {
    let pal = palette();
    let slot = d.slot(&s.lane);
    let mut bits = vec![
        data(&d.lane_name(d.lane_of(&s.lane))),
        tr!("todo-steps", count = s.nodes.len()),
    ];
    if s.parallel {
        bits.push(tr!("flow-parallel"));
    }
    if !s.where_.is_empty() {
        bits.push(data(&s.where_));
    }
    if !s.handoff.is_empty() {
        bits.push(tr!("flow-hands-out", handoff = data(&s.handoff)));
    }
    let id = colored(&s.id, pal.lane(slot), true);
    id.add_css_class("id-chip");
    id.set_valign(gtk::Align::Center);
    let name = if s.main {
        s.name.clone()
    } else {
        data(&s.name) + &tr!("flow-off-main-path")
    };
    let head = row![12; id, col![0; kit::title(&name).one_line(), kit::hint(&bits.join(" · ")).one_line()]];
    kit::margins(&head, 18, 4, 8);
    head.upcast()
}
fn claim(run: &StepRun) -> String {
    let mut said = Vec::new();
    if !run.claims.is_empty() {
        said.push(tr!("details-claimed-agent-says") + &run.claims_line());
    }
    let progress = run.progress();
    if !progress.is_empty() {
        said.push(
            tr!(if run.claims.is_empty() {
                "graph-progress-agent-says"
            } else {
                "graph-progress"
            }) + &progress,
        );
    }
    said.join(" · ")
}
pub fn run_tip(run: &StepRun) -> String {
    let Some(f) = &run.failed else {
        return activity::label(run.kind().unwrap_or(""));
    };
    let failed = list::failed_count(run);
    let said = tr!(
        "graph-review",
        resultLabel = activity::result_label(&f.result),
        checkLabel = activity::check_label(&f.key),
        reason = f.reason.as_str()
    );
    if failed > 1 {
        said + &tr!("graph-not-passed-in-all", failedCount = failed)
    } else {
        said
    }
}
pub fn test_icon(test: &str) -> Icon {
    match test {
        "green" => Icon::Passed,
        "red" => Icon::Failed,
        _ => Icon::Expired,
    }
}

struct Seen {
    run: Option<StepRun>,
    requirement: Option<(RequirementStep, String)>,
    changed: bool,
    hops: Option<String>,
}

fn body(d: &MapData, n: &Step, sub: Option<&str>, seen: Seen) -> gtk::Widget {
    let pal = palette();
    let slot = d.stage_of(&n.id).map_or(0, |s| d.slot(&s.lane));
    let id = row![4; colored("●", pal.lane(slot), false), kit::hint(&n.id)];
    id.set_width_request(56);
    id.set_valign(gtk::Align::Start);
    let two = |l: gtk::Label| {
        l.set_lines(2);
        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
        l
    };
    let some = |s: &str| (!s.is_empty()).then(|| s.to_owned());
    let run = seen.run.unwrap_or_default();
    let words = col![4;
        kit::strong(&n.title).one_line(),
        some(&n.what).map(|w| two(kit::hint(&w))),
        some(&links(d, &n.id)).map(|w| {
            let l = kit::tone("accent", &w).one_line();
            l
        }),
        some(&claim(&run)).map(|w| two(kit::hint(&w)))];
    words.set_hexpand(true);
    let marks = crate::wrap![];
    marks.set_valign(gtk::Align::Start);
    let put = |b: Option<gtk::Box>| b.iter().for_each(|b| marks.append(b));
    put(seen.requirement.map(|(r, tip)| {
        let (label, icon, tone) = requirement_look(&r.state);
        let b = badge(tone, Some(icon), &label, &tip);
        b.add_css_class("ringed");
        b
    }));
    put(preview_badge(&n.id).inspect(|b| b.add_css_class("ringed")));
    put(run
        .kind()
        .map(|k| badge(k, Some(state_icon(k)), &activity::label(k), &run_tip(&run))));
    if !run.questions.is_empty() {
        let ask = badge(
            "question",
            Some(Icon::Question),
            &tr!("flow-text", count = run.questions.len()),
            &tr!("flow-answer-tip"),
        );
        let b = gtk::Button::new();
        b.set_child(Some(&ask));
        b.add_css_class("flat");
        b.add_css_class("bare");
        b.set_valign(gtk::Align::Start);
        let id = n.id.clone();
        b.connect_clicked(move |b| {
            super::graph::questions(b, (b.width() as f64 / 2.0, b.height() as f64), &id)
        });
        marks.append(&b);
    }
    let put = |b: Option<gtk::Box>| b.iter().for_each(|b| marks.append(b));
    put(run.test.as_ref().map(|t| {
        let tip = match t.as_str() {
            "stale" => tr!("flow-tests-expired-code-changed"),
            "red" => tr!("flow-tests-failed-some-bound"),
            _ => tr!("flow-tests-passed-all-bound"),
        };
        let b = badge(t, Some(test_icon(t)), &activity::test_label(t), &tip);
        b.add_css_class("ringed");
        b
    }));
    put(seen.changed.then(|| {
        badge(
            "green",
            None,
            &format!("● {}", tr!("graph-changed")),
            &tr!("flow-changed-tip"),
        )
    }));
    put(d
        .recent
        .contains(&n.id)
        .then(|| badge("green", None, &tr!("graph-changed-2"), "")));
    put(seen.hops.map(|h| badge("accent", None, &h, "")));
    let line = row![12; id, words];
    let line = kit::split(&line, &marks);
    let all = col![4; sub.map(|s| {
        let l = kit::hint(s);
        l.add_css_class("heading");
        kit::margins(&l, 4, 0, 4);
        l.set_margin_start(68);
        l
    }), line];
    all.add_css_class("row-body");
    if let Some(k) = run.kind() {
        all.add_css_class(&format!("run-{k}"));
    }
    all.upcast()
}

impl Flow {
    pub fn new() -> Self {
        let rows = Rows::new();
        Flow {
            root: rows.root.clone().upcast(),
            rows,
        }
    }
    pub fn refresh(&self) {
        let a = app();
        let Some(d) = a.data() else { return };
        let runs = activity::steps(&d);
        let all: Option<RequirementsState> = a.host.get("requirements");
        let changed = a
            .host
            .get::<WorkspaceState>("workspace")
            .unwrap_or_default()
            .steps;
        let looking = activity::view();
        let mut items = Vec::new();
        for s in d.stages() {
            let mut sub = "";
            for (i, n) in s.nodes.iter().enumerate() {
                let group = (!n.group.is_empty() && n.group != sub).then(|| n.group.clone());
                sub = &n.group;
                let requirement = all
                    .as_ref()
                    .and_then(|r| r.steps.get(&n.id))
                    .map(|m| (m.clone(), requirement_hint(m, all.as_ref())));
                let seen = Seen {
                    run: runs.get(&n.id).cloned(),
                    requirement,
                    changed: changed.contains_key(&n.id),
                    hops: hops(&n.id),
                };
                let run = seen.run.as_ref();
                let version = version!(
                    list::serial(&d),
                    run.map(|r| (
                        r.kind(),
                        &r.failed,
                        list::failed_count(r),
                        claim(r),
                        &r.test,
                        r.questions.len()
                    )),
                    seen.requirement.as_ref().map(|r| (&r.0.state, &r.1)),
                    seen.changed,
                    seen.hops,
                    looking.preview.as_ref().is_some_and(|p| p.contains(&n.id)),
                    looking.marks.as_ref().and_then(|m| m.get(&n.id))
                );
                let name = match &seen.requirement {
                    Some((r, _)) => tr!(
                        "flow-requirement",
                        id = n.id.as_str(),
                        title = n.title.as_str(),
                        reqText = requirement_look(&r.state).0
                    ),
                    None => format!("{} {}", n.id, n.title),
                };
                let (d2, step) = (d.clone(), n.clone());
                items.push(Row {
                    id: n.id.clone(),
                    name,
                    head: (i == 0).then(|| heading(&d, s)),
                    version,
                    build: Box::new(move || body(&d2, &step, group.as_deref(), seen)),
                });
            }
        }
        self.rows.show(items);
    }
    pub fn reveal(&self, id: &str) {
        self.rows.reveal(id);
    }
    pub fn focus(&self) {
        self.rows.focus();
    }
}
