//! What each part of an item's details holds.

use super::{Details, chips, edit, header, place, spaced};
use crate::app::app;
use crate::json::word;
use crate::model::activity::{self, StepDecision, StepRun};
use crate::model::host_types::{
    RequirementView, RequirementsState, TakePreviewState, TasksState, task_name,
};
use crate::model::map::{
    AnchorDiagnostic, MapData, Module, Step, get, how_rank, how_shown, split_anchor,
};
use crate::model::signals::{self as codes, SignalOverlay};
use crate::pages::signals;
use crate::tr::{data, joined};
use crate::ui::keyed::{Item, item};
use crate::ui::kit::{self, LabelExt, go};
use crate::ui::runs;
use crate::ui::tags::Tag;
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use gtk::Align;
use std::cmp::Reverse;
use std::rc::Rc;

// ---------------------------------------------------------------- what it is

pub fn head(
    d: &Rc<MapData>,
    id: &str,
    owners: Vec<String>,
    signals: Option<&SignalOverlay>,
) -> gtk::Widget {
    let (top, what) = match (d.step(id), d.module(id)) {
        (Some(n), _) => {
            let s = d.stage_of(id).cloned().unwrap_or_default();
            let mut bits = vec![
                data(&format!("{} {}", s.id, s.name)),
                data(&d.lane_name(d.lane_of(&s.lane))),
            ];
            bits.extend((!n.group.is_empty()).then(|| data(&n.group)));
            (
                header(
                    id,
                    &format!("lane-{}", d.slot(&s.lane) % 6),
                    &n.title,
                    &bits.join(" · "),
                ),
                n.what.clone(),
            )
        }
        (_, Some(m)) => {
            let from = if m.source.is_empty() {
                String::new()
            } else {
                tr!("details-from", source = m.source.as_str())
            };
            let sub = tr!(
                "details-interface-module",
                group = tr::kind_label(&m.group),
                kind = tr::kind_label(&m.kind)
            ) + &from;
            (
                header(&super::short_name(m), "interface", &m.name, &sub),
                m.what.clone(),
            )
        }
        _ => return col![0].upcast(),
    };
    let roles: Vec<gtk::Box> = owners
        .iter()
        .map(|r| kit::role(r, &tr!("todo-role-tip")))
        .collect();
    let what = (!what.is_empty()).then(|| kit::text(&what).selectable());
    col![12; top, (!roles.is_empty()).then(|| wrap![roles]), what, signals.and_then(|s| found(id, s))].upcast()
}

/// What was read from the code of this step, the troubles first.
fn found(id: &str, layer: &SignalOverlay) -> Option<gtk::Box> {
    let mut sites: Vec<&codes::SignalNode> = layer.of_step(id).collect();
    if sites.is_empty() {
        return None;
    }
    let checked =
        |n: &codes::SignalNode| layer.checks.contains_key(&n.id) || layer.skipped.contains(&n.id);
    let b = col![4; kit::strong(&tr!("signals-title"))];
    if let Some(run) = layer
        .boundary
        .as_ref()
        .filter(|_| sites.iter().any(|n| checked(n)))
    {
        b.append(&signals::boundary_summary(run));
    }
    sites.sort_by_key(|n| {
        Reverse((
            layer
                .checks
                .get(&n.id)
                .is_some_and(|c| c.iter().any(|t| t.failed())),
            checked(n),
            layer.values.contains_key(&n.id),
            n.frames.len(),
            n.events.len(),
        ))
    });
    for n in sites
        .into_iter()
        .take(if layer.boundary.is_none() { 6 } else { 16 })
    {
        let (at, file) = (n.hits.first().copied().unwrap_or(n.line), n.file.clone());
        let open = kit::link(&format!("{} · {at}", n.name()), move || {
            app().open_code_at(&file, at)
        });
        kit::tip(&open, &n.file);
        b.append(&open);
        if checked(n) {
            b.append(&signals::boundary_details(layer, n));
        }
        if n.missing {
            b.append(&kit::tone("warn", &tr!("signals-missing")));
        }
        for v in layer.values.get(&n.id).into_iter().flatten().take(4) {
            b.append(&kit::mono(&v.display()));
        }
        let mut groups: Vec<(&codes::SignalEvent, Vec<i32>)> = Vec::new();
        for e in &n.events {
            match groups
                .iter_mut()
                .find(|(g, _)| g.kind == e.kind && g.key == e.key)
            {
                Some((_, lines)) => lines.push(e.line),
                None => groups.push((e, vec![e.line])),
            }
        }
        for (e, mut lines) in groups.into_iter().take(6) {
            let label = format!("{} · {}", codes::kind(&e.kind), e.key);
            if !matches!(e.kind.as_str(), "read" | "write") {
                b.append(&kit::tone(if e.risk() { "warn" } else { "" }, &label));
                continue;
            }
            lines.sort_unstable();
            lines.dedup();
            let times = if lines.len() > 1 {
                format!("  ×{}", lines.len())
            } else {
                String::new()
            };
            let key = e.key.clone();
            let look = kit::link(&(label + &times), move || signals::find(key.clone()));
            let lines: Vec<String> = lines.iter().take(16).map(ToString::to_string).collect();
            kit::tip(&look, &format!("{} · {}", n.file, lines.join(", ")));
            b.append(&look);
        }
        for e in layer.report.edges.iter().filter(|e| e.from == n.id).take(4) {
            let Some(target) = layer.node(e.to) else {
                continue;
            };
            let (steps, file, line) = (target.steps.clone(), target.file.clone(), e.target);
            let to = kit::link(
                &format!("→ {} · {}", target.name(), codes::kind(&e.kind)),
                move || match steps.as_slice() {
                    [step] => {
                        let a = app();
                        a.select(vec![step.clone()], None);
                        a.reveal(step, Some("graph"));
                    }
                    _ => app().open_code_at(&file, line),
                },
            );
            kit::tip(&to, &e.label);
            b.append(&to);
        }
    }
    Some(b)
}

// ---------------------------------------------------------------- the parts

impl Details {
    pub(super) fn tags(&self, d: &Rc<MapData>, id: &str, run: Option<&StepRun>) -> Vec<Tag> {
        let mut out = Vec::new();
        let code = d.code_of(id).to_vec();
        let problem = d.problems().iter().any(|p| {
            ["：", ": ", " ·"]
                .iter()
                .any(|s| p.strip_prefix(id).is_some_and(|r| r.starts_with(s)))
        });
        let anchors: Vec<AnchorDiagnostic> = d
            .doc
            .resolved
            .anchors
            .iter()
            .filter(|x| {
                x.owner_id == id
                    && x.status != "verified"
                    && (problem || !x.flags.iter().any(|f| f == "legacy"))
            })
            .cloned()
            .collect();
        let asks = activity::proposals(d, true)
            .iter()
            .filter(|(p, _)| p.touches(id))
            .count()
            + run.map_or(0, |r| r.questions.len());
        if asks > 0 {
            out.push(
                Tag::new(
                    "asks",
                    "dialog-question-symbolic",
                    tr!("details-waiting-for-you"),
                    String::new(),
                    move || {
                        let a = app();
                        let p = &a.pages().details;
                        p.live(&p.asks, 20).upcast()
                    },
                )
                .count("warn", tr!("details-text-2", asks = asks))
                .problem(true),
            );
        }
        let count = if !anchors.is_empty() {
            tr!("details-count", count = anchors.len())
        } else if code.is_empty() {
            tr!("details-no-code-marked")
        } else {
            tr!("todo-places", count = code.len())
        };
        out.push(
            Tag::new(
                "code",
                "text-x-generic-symbolic",
                tr!("details-code-2"),
                version!(d.serial),
                {
                    let (d, code, anchors) = (d.clone(), code, anchors.clone());
                    move || {
                        let why: Vec<gtk::Box> = anchors
                            .iter()
                            .map(|x| {
                                let pill = kit::pill("warn", &runs::anchor_status(&x.status));
                                pill.set_halign(Align::Start);
                                col![4; pill, kit::hint(&x.reason).selectable()]
                            })
                            .collect();
                        let list = if code.is_empty() {
                            kit::hint(&tr!("details-no-code-location-recorded")).upcast()
                        } else {
                            code_list(&d, &code)
                        };
                        col![8; why, list].upcast()
                    }
                },
            )
            .count(
                if anchors.is_empty() {
                    "neutral"
                } else {
                    "warn"
                },
                count,
            ),
        );

        if let Some(n) = d.step(id) {
            self.step_tags(d, n, run, &mut out);
        } else if let Some(m) = d.module(id) {
            let users = d.users_of(id).len();
            let count = if users == 0 {
                tr!("details-no-steps")
            } else {
                tr!("todo-steps", count = users)
            };
            out.push(
                Tag::new(
                    "users",
                    "network-workgroup-symbolic",
                    tr!("details-used-by"),
                    version!(d.serial),
                    {
                        let (d, m) = (d.clone(), m.clone());
                        move || users_of(&d, &m)
                    },
                )
                .count("neutral", count),
            );
            let facts = m.config.len() + m.pins.len() + m.irq.len() + m.dma.len();
            if facts > 0 {
                let m = m.clone();
                out.push(
                    Tag::new(
                        "facts",
                        "dialog-information-symbolic",
                        tr!("details-settings"),
                        version!(d.serial),
                        move || module_facts(&m),
                    )
                    .count("neutral", tr!("details-facts", facts = facts)),
                );
            }
            let rows = activity::evidence(d, id).len();
            let count = if rows == 0 {
                tr!("details-none-2")
            } else {
                tr!("details-evidence", evidence = rows)
            };
            let id = id.to_owned();
            out.push(Tag::new("evidence", "mail-attachment-symbolic", tr!("details-run-evidence"), String::new(), move || {
                let a = app();
                let p = &a.pages().details;
                col![12; kit::hint(&tr!("details-saved-with-time-was")), p.live(&p.evidence, 0), runs::attach_evidence(&id)].upcast()
            }).count("neutral", count));
        }

        if d.is_step(id) && crate::group::shows_take_along() {
            let key = format!("{}|{}", place(d, id), d.serial);
            let known = self.takes.borrow().get(&key).cloned();
            let count = known.as_ref().map_or_else(
                || tr!("details-open-see"),
                |t| tr!("details-files", files = t.files, lines = t.lines),
            );
            let (d, id) = (d.clone(), id.to_owned());
            out.push(
                Tag::new(
                    "take",
                    "folder-symbolic",
                    tr!("details-taking-brings"),
                    version!(key, known.is_some()),
                    move || take_along(&d, &id, key.clone()),
                )
                .count("neutral", count),
            );
        }
        let ids = vec![id.to_owned()];
        let reaches = d.reach(&ids, false).len() + d.reach(&ids, true).len();
        let count = if reaches == 0 {
            tr!("details-reaches-nothing-else")
        } else {
            tr!("details-reach-2", reach = reaches)
        };
        let (d, seen) = (d.clone(), reach_version(d, &ids));
        out.push(
            Tag::new(
                "reach",
                "view-reveal-symbolic",
                tr!("details-reach"),
                seen,
                move || reach(&d, &ids),
            )
            .count("neutral", count),
        );
        out
    }

    fn step_tags(&self, d: &Rc<MapData>, n: &Step, run: Option<&StepRun>, out: &mut Vec<Tag>) {
        let a = app();
        let id = n.id.clone();
        let mut links: Vec<_> = d
            .links_of(&id)
            .map(|(m, l)| (m.clone(), l.clone()))
            .collect();
        links.sort_by_key(|l| how_rank(&l.1.how));
        if !links.is_empty() {
            let (count, d2) = (links.len(), d.clone());
            out.push(
                Tag::new(
                    "links",
                    "network-wired-symbolic",
                    tr!("nav-modules"),
                    version!(d.serial),
                    move || {
                        chips(links.iter().map(|(m, l)| {
                            let tip = if l.auto {
                                tr!("details-found-automatically", at = l.at.as_str())
                            } else {
                                tr!("details-written-in-map")
                            };
                            (
                                m.clone(),
                                format!("{} · {}", d2.title(m), how_shown(&l.how)),
                                Some(tip),
                            )
                        }))
                        .upcast()
                    },
                )
                .count("neutral", tr!("details-text-3", count = count)),
            );
        }
        let facts = [&n.timing, &n.state, &n.records]
            .iter()
            .filter(|x| !x.is_empty())
            .count()
            + usize::from(!n.settings.is_empty());
        if facts > 0 {
            let n = n.clone();
            out.push(
                Tag::new(
                    "facts",
                    "dialog-information-symbolic",
                    tr!("details-conditions"),
                    version!(d.serial),
                    move || step_facts(&n),
                )
                .count("neutral", tr!("details-facts", facts = facts)),
            );
        }

        let kind = run.and_then(StepRun::kind).map(str::to_owned);
        let tasks = a
            .host
            .get::<TasksState>("tasks")
            .and_then(|mut t| t.steps.swap_remove(&id))
            .unwrap_or_default();
        let trouble = matches!(
            kind.as_deref(),
            Some("failed" | "undetermined" | "returned")
        );
        let count = match &kind {
            Some(k) => activity::label(k),
            None if !tasks.is_empty() => tr!("details-working", working = tasks.len()),
            None => tr!("details-none-2"),
        };
        let now = run.cloned().unwrap_or_default();
        let named: Vec<_> = tasks
            .iter()
            .map(|t| (t.clone(), task_name(&t.task)))
            .collect();
        let seen = version!(
            d.serial,
            named,
            kind,
            now.failed,
            now.claims,
            now.progress(),
            now.test,
            now.checks
        );
        out.push(
            Tag::new(
                "work",
                "system-run-symbolic",
                tr!("details-agent-work"),
                seen,
                {
                    let (n, now) = (n.clone(), now.clone());
                    move || {
                        let rows: Vec<gtk::Box> = named
                            .iter()
                            .map(|(t, name)| {
                                let id = t.task.clone();
                                kit::split(
                                    &wrap![kit::pill(&t.tone, &t.state), kit::hint(name)],
                                    &kit::ghost("", &tr!("details-view-task"), move || {
                                        app().open_task(&id)
                                    }),
                                )
                            })
                            .collect();
                        col![12; (!rows.is_empty()).then(|| col![4; rows]), edit::status(&n, &now)]
                            .upcast()
                    }
                },
            )
            .count(
                if trouble {
                    "danger"
                } else if kind.is_some() {
                    "accent"
                } else {
                    "neutral"
                },
                count,
            )
            .problem(trouble),
        );

        let (all, written) = (
            activity::CRITERIA.len(),
            activity::CRITERIA
                .iter()
                .filter(|c| n.criteria.get(c.0).is_some_and(|v| !v.trim().is_empty()))
                .count(),
        );
        let count = match written {
            0 => tr!("details-not-written-yet"),
            w if w == all => tr!("details-total", total = all),
            w => tr!("details-written", written = w, total = all),
        };
        out.push(
            Tag::new(
                "criteria",
                "checkbox-checked-symbolic",
                tr!("details-acceptance-criteria"),
                version!(n.criteria),
                {
                    let (d, n) = (d.clone(), n.clone());
                    move || edit::criteria(&app().pages().details, &d, &n)
                },
            )
            .count("neutral", count),
        );

        let test = now.test.clone();
        let count = match &test {
            Some(t) => activity::test_label(t),
            None if n.tests.is_empty() => tr!("tests-none"),
            None => tr!("details-text-3", count = n.tests.len()),
        };
        let tone = match test.as_deref() {
            Some("green") => "success",
            Some("red") => "danger",
            Some("stale") => "warn",
            _ => "neutral",
        };
        out.push(
            Tag::new(
                "tests",
                "emblem-ok-symbolic",
                tr!("compare-tests"),
                version!(n.tests),
                {
                    let (d, n) = (d.clone(), n.clone());
                    move || edit::tests(&app().pages().details, &d, &n)
                },
            )
            .count(tone, count)
            .problem(matches!(test.as_deref(), Some("red" | "stale"))),
        );

        let changes: Vec<(String, String, String)> = d
            .doc
            .history
            .iter()
            .filter(|h| h.kind != "decision" && h.ids.contains(&id))
            .map(|h| (h.at.clone(), h.by.clone(), h.note.clone()))
            .collect();
        let decisions = activity::decisions(d, &id);
        let wanted: Vec<RequirementView> = a
            .host
            .get::<RequirementsState>("requirements")
            .unwrap_or_default()
            .items
            .into_iter()
            .filter(|r| r.steps.contains(&id))
            .collect();
        let total = changes.len() + decisions.len() + wanted.len();
        if total > 0 {
            let names: Vec<String> = wanted
                .iter()
                .flat_map(|r| &r.tasks)
                .map(|t| task_name(&t.task))
                .collect();
            out.push(Tag::new("history", "document-open-recent-symbolic", tr!("details-history"), version!(changes, decisions, wanted, names), move || {
                let past: Vec<gtk::Box> = changes.iter().rev().take(8)
                    .map(|(at, by, note)| col![4; kit::hint(&format!("{at} {by}")), kit::text(note).selectable()]).collect();
                col![20; requirements(&wanted), (!past.is_empty()).then(|| col![12; past]), past_decisions(&id, &decisions)].upcast()
            }).count("neutral", tr!("details-count-2", count = total)));
        }
    }
}

/// The questions and proposals that wait for the person here.
pub fn asks(d: &MapData, id: &str, run: &StepRun) -> Vec<Item> {
    let mut out = Vec::new();
    if !run.questions.is_empty() {
        let count = run.questions.len();
        out.push(item("questions", version!(count), move || {
            kit::strong(&tr!("details-open-questions", count = count)).upcast()
        }));
    }
    for (q, task) in run.questions.clone() {
        out.push(item(format!("question {}", q.id), version!(), move || {
            runs::question(&q, task.as_ref())
        }));
    }
    let proposals: Vec<_> = activity::proposals(d, true)
        .into_iter()
        .filter(|(p, _)| p.touches(id))
        .collect();
    if !proposals.is_empty() {
        let count = proposals.len();
        out.push(item("proposals", version!(count), move || {
            kit::strong(&tr!("details-related-map-proposals-waiting", count = count)).upcast()
        }));
    }
    for (p, task) in proposals {
        out.push(item(format!("proposal {}", p.id), version!(), move || {
            runs::proposal(&p, task.as_ref(), None)
        }));
    }
    out
}

pub fn code_list(d: &Rc<MapData>, anchors: &[String]) -> gtk::Widget {
    let rows: Vec<gtk::Box> = anchors.iter().take(16).map(|anchor| {
        let (file, name) = split_anchor(anchor);
        let last = file.rsplit('/').next().unwrap_or(&file).to_owned();
        let words = col![0; kit::mono(if name.is_empty() { &last } else { &name }).one_line(), kit::hint(&file).one_line()];
        let open = gtk::Button::new();
        open.set_child(Some(&words));
        open.add_css_class("flat");
        open.add_css_class("row-button");
        kit::name(&open, &tr!("details-open-code", a = anchor.as_str()));
        let full = d.full_path(&file);
        kit::tip(&open, &tr!("details-open", fullPath = full.as_str()));
        let at = anchor.clone();
        open.connect_clicked(move |_| app().open_code(&at));
        let copy = kit::icon_button("edit-copy-symbolic", &tr!("details-copy-code-location", a = anchor.as_str()), move || {
            let said = if name.is_empty() { full.clone() } else { format!("{full}  {name}") };
            app().copy_text(&said, &tr!("details-code-location-copied"));
        });
        kit::tip(&copy, &tr!("details-copy-code-location-2"));
        let r = kit::split(&open, &copy);
        r.set_spacing(4);
        r
    }).collect();
    let more = (anchors.len() > 16)
        .then(|| kit::hint(&tr!("details-anchors", anchors = anchors.len() - 16)));
    col![2; rows, more].upcast()
}

// ---------------------------------------------------------------- facts

struct Facts(gtk::Grid, i32);
impl Facts {
    fn new() -> Self {
        let g = gtk::Grid::new();
        g.set_column_spacing(12);
        g.set_row_spacing(8);
        Facts(g, 0)
    }
    fn put(&mut self, label: &str, value: &impl IsA<gtk::Widget>) {
        let l = kit::hint(label);
        l.set_valign(Align::Start);
        l.set_size_request(52, -1);
        l.set_max_width_chars(10);
        value.set_hexpand(true);
        self.0.attach(&l, 0, self.1, 1, 1);
        self.0.attach(value, 1, self.1, 1, 1);
        self.1 += 1;
    }
    fn text(&mut self, label: &str, value: &str) {
        if !value.is_empty() {
            self.put(label, &kit::text(value).selectable());
        }
    }
}
fn plain(words: Vec<String>) -> gtk::Box {
    wrap![words.iter().map(|w| kit::pill("", w)).collect::<Vec<_>>()]
}
fn step_facts(n: &Step) -> gtk::Widget {
    let mut f = Facts::new();
    f.text(&tr!("details-timing"), &n.timing);
    f.text(&tr!("details-state"), &n.state);
    if !n.settings.is_empty() {
        f.put(&tr!("details-settings-2"), &plain(n.settings.clone()));
    }
    f.text(&tr!("details-records"), &n.records);
    f.0.upcast()
}
fn module_facts(m: &Module) -> gtk::Widget {
    let mut f = Facts::new();
    if !m.config.is_empty() {
        let rows: Vec<gtk::Label> = m
            .config
            .iter()
            .take(24)
            .map(|(k, v)| kit::text(&format!("{k} = {}", word(v))).selectable())
            .collect();
        f.put(&tr!("details-settings"), &col![4; rows]);
    }
    if !m.pins.is_empty() {
        f.put(
            &tr!("details-pins"),
            &plain(
                m.pins
                    .iter()
                    .map(|p| format!("{} {}", get(p, "pin"), get(p, "signal")))
                    .collect(),
            ),
        );
    }
    let irq: Vec<String> = m
        .irq
        .iter()
        .map(|q| {
            tr!(
                "details-priority",
                get = get(q, "name"),
                get2 = get(q, "priority")
            )
        })
        .collect();
    f.text(&tr!("details-interrupts"), &irq.join("\n"));
    let dma: Vec<String> = m
        .dma
        .iter()
        .map(|x| x.values().map(word).collect::<Vec<_>>().join(" · "))
        .collect();
    f.text("DMA", &dma.join("\n"));
    f.0.upcast()
}
fn users_of(d: &MapData, m: &Module) -> gtk::Widget {
    let mut f = Facts::new();
    let mut users = d.users_of(&m.id).to_vec();
    users.sort_by_key(|u| d.rank_of(&u.0));
    if users.is_empty() {
        f.put(
            &tr!("library-kind-step"),
            &kit::hint(&tr!("details-no-step-uses-yet")),
        );
    } else {
        f.put(
            &tr!("library-kind-step"),
            &chips(users.iter().map(|(s, l)| {
                (
                    s.clone(),
                    format!("{s} · {}", how_shown(&l.how)),
                    Some(d.title(s)),
                )
            })),
        );
    }
    if !m.via.is_empty() {
        f.put(
            &tr!("details-via"),
            &chips(m.via.iter().map(|v| (v.clone(), d.title(v), None))),
        );
    }
    let devices: Vec<&Module> = d
        .modules()
        .iter()
        .filter(|x| x.via.contains(&m.id))
        .collect();
    if !devices.is_empty() {
        f.put(
            &tr!("details-attached"),
            &chips(devices.iter().map(|x| (x.id.clone(), x.name.clone(), None))),
        );
    }
    f.0.upcast()
}

// ---------------------------------------------------------------- what it would take along

fn take_along(d: &Rc<MapData>, id: &str, key: String) -> gtk::Widget {
    let a = app();
    let own = &a.pages().details;
    let known = own.takes.borrow().get(&key).cloned();
    if let Some(t) = known {
        return taken(d, &t);
    }
    let said = kit::hint(&tr!("details-working-out"));
    let (l, id) = (said.clone(), id.to_owned());
    go(async move {
        match crate::group::take_along(None, &id).await {
            None => l.set_text(&tr!("details-can-t-be-worked")),
            Some(t) if t.state != "ready" => l.set_text(
                &t.problem
                    .unwrap_or_else(|| tr!("details-can-be-worked-out")),
            ),
            Some(t) => {
                app().pages().details.takes.borrow_mut().insert(key, t);
                app().refresh();
            }
        }
    });
    said.upcast()
}
fn taken(d: &MapData, t: &TakePreviewState) -> gtk::Widget {
    let outside = if t.outside > 0 {
        tr!("details-uses-outside", outside = t.outside)
    } else {
        String::new()
    };
    let needs = tr!(if t.needs.is_empty() {
        "details-depends-on-no-other"
    } else {
        "details-also-needs-these-steps"
    });
    let said = tr!(
        "details-files-2",
        files = t.files,
        lines = t.lines,
        t = t.functions.len()
    ) + &outside
        + &needs;
    let rows = t
        .needs
        .iter()
        .map(|s| (s.clone(), format!("{s} {}", d.title(s)), None));
    col![6; kit::hint(&said), (!t.needs.is_empty()).then(|| chips(rows))].upcast()
}

// ---------------------------------------------------------------- how far it reaches

pub fn reach_version(d: &MapData, ids: &[String]) -> String {
    let a = app();
    let p = a.picked.borrow();
    version!(d.serial, ids, p.trace, p.traced.len())
}
pub fn reach(d: &MapData, ids: &[String]) -> gtk::Widget {
    let a = app();
    let (now, traced) = {
        let p = a.picked.borrow();
        (p.trace.clone(), p.traced.clone())
    };
    let side = |icon: &str, label: &str, way: &'static str, tip: &str| {
        let n = d.reach(ids, way == "up").len();
        let label = tr!(label);
        let b = gtk::ToggleButton::new();
        b.set_child(Some(&row![8; kit::icon(icon), kit::text(&tr!("details-text-5", text = label.as_str(), n = n))]));
        b.set_active(now == way);
        b.set_sensitive(n > 0 || now == way);
        kit::name(&b, &tr!("details-trace-n", text = label, n = n));
        kit::tip(&b, &tr!(tip));
        b.connect_clicked(move |_| app().set_trace(way));
        b
    };
    let b = col![8; kit::hint(&tr!("details-trace-along-data-control")), wrap![
        side("go-down-symbolic", "details-downstream", "down", "details-what-changing-would-reach"),
        side("go-up-symbolic", "details-upstream", "up", "details-what-depends-on-u")]];
    if !now.is_empty() {
        let mut levels: std::collections::BTreeMap<i32, Vec<String>> = Default::default();
        for (id, level) in traced {
            levels.entry(level).or_default().push(id);
        }
        for (level, mut ids) in levels.into_iter().take(6) {
            ids.sort_by_key(|i| d.rank_of(i));
            let all = if ids.len() > 12 {
                tr!("details-in-all", count = ids.len())
            } else {
                String::new()
            };
            b.append(&kit::hint(&tr!(
                "details-level",
                key = level,
                join = joined(ids.iter().take(12)),
                ids = all
            )));
        }
    }
    b.upcast()
}

// ---------------------------------------------------------------- what was asked for and decided

fn requirements(rows: &[RequirementView]) -> Option<gtk::Box> {
    if rows.is_empty() {
        return None;
    }
    let cards: Vec<gtk::Box> = rows.iter().map(|r| {
        let status = r.status.as_ref().map(|s| {
            let passed = s.passed.filter(|_| s.total > 0).map(|p| kit::hint(&tr!("details-item-by-item-review", passed = p, total = s.total)));
            wrap![kit::status_pill(&s.tone, &s.text), passed]
        });
        let accepted = (!r.acceptance.is_empty()).then(|| {
            let shown: Vec<String> = r.acceptance.iter().take(5).enumerate().map(|(i, t)| format!("{}. {t}", i + 1)).collect();
            let more = if r.acceptance.len() > 5 { tr!("details-n-r", r = r.acceptance.len() - 5) } else { String::new() };
            col![4; kit::hint(&tr!("details-acceptance-conditions")), kit::hint(&(shown.join("\n") + &more)).selectable()]
        });
        let tasks: Vec<gtk::Box> = r.tasks.iter().map(|t| {
            let titled = task_name(&t.task);
            let name = if titled == t.task { tr!("details-task-dispatched-from-version", version = t.version) } else {
                tr!("details-version-2", version = t.version, titled = data(&titled))
            };
            let id = t.task.clone();
            let open = kit::ghost("", &tr!("details-view-task"), move || app().open_task(&id));
            kit::name(&open, &tr!("details-view-task-2", name = name.as_str(), state = t.state.as_str()));
            kit::split(&wrap![kit::pill(&t.tone, &t.state), kit::hint(&name)], &open)
        }).collect();
        let none = tasks.is_empty().then(|| kit::hint(&tr!("details-not-dispatched-yet")));
        col![8; wrap![kit::strong(&r.goal).selectable(), kit::hint(&tr!("details-version", version = r.version))], status, accepted, none, tasks]
    }).collect();
    Some(col![16; kit::strong(&tr!("details-requirements", count = rows.len())), cards])
}

fn past_decisions(id: &str, all: &[StepDecision]) -> Option<gtk::Box> {
    if all.is_empty() {
        return None;
    }
    let rows: Vec<gtk::Box> = all.iter().map(|h| {
        let who = match h.agent.as_str() {
            "human" => tr!("details-your-note"),
            "" => tr!("details-question"),
            agent => tr!("details-asked", provider = kit::provider(agent)),
        };
        let mut bits = vec![who];
        bits.extend(Some(runs::when(&h.at)).filter(|t| !t.is_empty()));
        if let Some(task) = h.task.as_ref().filter(|t| !t.is_empty()) {
            let named = task_name(task);
            bits.push(if &named == task { tr!("details-asked-in-task-2") } else { tr!("details-asked-in-task", named = named) });
        }
        let others: Vec<&String> = h.ids.iter().filter(|x| *x != id).collect();
        if !others.is_empty() {
            bits.push(tr!("details-also-on", join = joined(others)));
        }
        let options = (!h.options.is_empty()).then(|| kit::hint(&(tr!("details-options") + &h.options.join(" / "))));
        col![4; kit::text(&(tr!("details-q") + &h.question)).selectable(), options, kit::strong(&(tr!("details-text-4") + &h.answer)).selectable(),
            kit::hint(&bits.join(" · "))]
    }).collect();
    let b = col![12; kit::strong(&tr!("details-past-decisions", count = all.len())), rows];
    spaced(&b, 0);
    Some(b)
}
