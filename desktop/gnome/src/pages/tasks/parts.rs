//! What a phase holds, each under a row of its own: what was done, what changed, how it was reviewed and what it was set up with.

use super::{TaskState, Tasks, marks, report, run, some, who, with};
use crate::app::app;
use crate::model::activity;
use crate::model::host_types::{
    AcceptanceItemView, AcceptanceView, LogRow, RedlineView, StageView, StepsCompare, TaskInfoState,
};
use crate::tr::joined;
use crate::ui::keyed::{Keyed, item};
use crate::ui::kit::{self, Area, LabelExt, go};
use crate::ui::tags::Tag;
use crate::ui::{diff, markdown};
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::path::Path;
use std::rc::Rc;

fn count_of(n: usize) -> String {
    if n == 0 {
        tr!("tasks-no-changes")
    } else {
        tr!("tasks-text-6", n = n)
    }
}
pub fn legacy(t: &TaskState) -> Tag {
    let own = t.clone();
    Tag::new(
        "changes",
        "text-x-generic-symbolic",
        tr!("tasks-changed-files"),
        version!(t.changes),
        move || changes(&own, None),
    )
    .count(
        "neutral",
        t.changes
            .as_ref()
            .map_or(String::new(), |c| count_of(c.files.len())),
    )
}
/// In the order a person goes through a task: how it is going, what to check, and what it was set up with.
pub fn tags(page: &Tasks, t: &TaskState, s: &StageView) -> Vec<Tag> {
    let one = Rc::new((t.clone(), s.clone()));
    let red = t.redlines.as_ref();
    let state = red.map_or("", |r| r.state.as_str());
    let scope = red.and_then(|r| r.scope.as_deref());
    let any = |result: &str| red.is_some_and(|r| r.rows.iter().any(|x| x.result == result));
    let (failed, stale) = (any("failed") || state == "error", any("stale"));
    let files = t
        .changes
        .as_ref()
        .map(|c| &c.files)
        .or(s.delivery.as_ref().map(|d| &d.files))
        .map(Vec::len);
    let running = t.running.is_some();
    // That nothing went out of bounds is said only after it has been checked.
    let changed = match (files, scope) {
        (Some(n), Some("clean")) => tr!("tasks-none-out-bounds", files = count_of(n)),
        (Some(n), Some("violated")) => tr!("changed-files-outside", files = count_of(n)),
        (Some(n), _) => count_of(n),
        _ => tr!(if running {
            "tasks-running"
        } else {
            "tasks-not-yet"
        }),
    };
    let tests = t.tests.get(&s.id).cloned();
    let log = t.log.as_ref().map_or(0, |l| l.rows.len());
    let logged = match &t.log {
        Some(l) if log > 0 && l.pages > 1 => tr!("tasks-pages", pages = l.pages),
        _ if log > 0 => tr!("tasks-text-7", log = log),
        _ => tr!("tasks-no-records-yet"),
    };
    let manual = s.expected.as_deref() == Some("review")
        && matches!(s.review_provider.as_deref(), None | Some("manual"));
    let review_said = tr!(match &s.review {
        Some(r) if r.passed => "review-evidence-passed",
        Some(_) => "review-evidence-returned",
        None if manual => "tasks-waiting-for-your-review",
        None => "tasks-not-reviewed-yet",
    });
    let all_red = red.is_some_and(|r| r.state == "ready" && r.passed == r.total);
    let red_said = match (state, red) {
        ("ready", Some(r)) if all_red => tr!("redlines-all-passed", total = r.total),
        ("ready", Some(r)) => tr!("redlines-count-passed", total = r.total, passed = r.passed),
        ("error", _) => tr!("tasks-check-failed"),
        ("checking", _) => tr!("tasks-checking"),
        _ => tr!("tasks-not-checked-yet"),
    };
    let compared = match &t.compare {
        None => tr!("tasks-not-compared-yet"),
        Some(c) if c.pending => tr!("tasks-comparing"),
        Some(c) if !c.extra.is_empty() => tr!("tasks-outside-plan", count = c.extra.len()),
        _ => tr!("tasks-all-within-plan"),
    };
    let marked = page.marked.borrow().as_ref().is_some_and(|m| m.0 == t.id);
    let asked = page.tests.borrow().version();
    let (progress, check, setup) = (
        tr!("tasks-progress"),
        tr!("tasks-check"),
        tr!("tasks-setup"),
    );
    let of = |build: fn(&TaskState, &StageView) -> gtk::Widget| {
        let one = one.clone();
        move || build(&one.0, &one.1)
    };
    let id = &s.id;
    vec![
        Tag::new(
            "log",
            "power-profile-performance-symbolic",
            tr!("tasks-activity"),
            super::subject(t),
            || with(|t| t.log.view()),
        )
        .count(if running { "accent" } else { "neutral" }, logged)
        .group(&progress),
        Tag::new(
            "delivery",
            "package-x-generic-symbolic",
            tr!("tasks-delivery-note"),
            version!(id, s.delivery),
            of(|_, s| delivery(s)),
        )
        .count(
            if s.delivery.is_some() {
                "success"
            } else {
                "neutral"
            },
            tr!(if s.delivery.is_some() {
                "delivery-note-delivered"
            } else {
                "delivery-note-pending"
            }),
        )
        .group(&progress),
        Tag::new(
            "changes",
            "text-x-generic-symbolic",
            tr!("tasks-changed-files"),
            version!(
                id,
                t.changes,
                s.delivery.as_ref().map(|d| (&d.files, d.has_diff)),
                running
            ),
            of(|t, s| changes(t, Some(s))),
        )
        .count(
            match scope {
                Some("violated") => "danger",
                Some("clean") => "success",
                _ => "neutral",
            },
            changed,
        )
        .problem(scope == Some("violated"))
        .group(&check),
        Tag::new(
            "review",
            "security-high-symbolic",
            tr!("tasks-review-evidence"),
            version!(
                id,
                s.review,
                manual,
                t.stamp,
                t.review_blocked,
                running,
                report::outside(t),
                t.changes.as_ref().map(|c| c.files.len())
            ),
            of(review),
        )
        .count(
            match &s.review {
                Some(r) if r.passed => "success",
                Some(_) => "danger",
                None if manual => "warn",
                None => "neutral",
            },
            review_said,
        )
        .problem(s.review.as_ref().is_some_and(|r| !r.passed))
        .group(&check),
        Tag::new(
            "redlines",
            "dialog-warning-symbolic",
            tr!("tasks-red-lines"),
            version!(red),
            of(|t, _| redlines(t.redlines.as_ref())),
        )
        .count(
            if failed {
                "danger"
            } else if stale {
                "warn"
            } else if all_red {
                "success"
            } else {
                "neutral"
            },
            red_said,
        )
        .problem(failed || stale)
        .group(&check),
        Tag::new(
            "tests",
            "emblem-ok-symbolic",
            tr!("tasks-required-tests"),
            version!(id, s.required_tests, tests, running, asked),
            of(super::tests::view),
        )
        .count(
            "neutral",
            if s.required_tests.is_empty() {
                tr!("tests-none")
            } else {
                tr!("tasks-text-9", count = s.required_tests.len())
            },
        )
        .group(&check),
        Tag::new(
            "acceptance",
            "view-list-bullet-symbolic",
            tr!("tasks-item-by-item-review"),
            version!(t.acceptance),
            of(|t, _| acceptance(t.acceptance.as_ref())),
        )
        .count(
            acceptance_tone(t.acceptance.as_ref()),
            acceptance_count(t.acceptance.as_ref()),
        )
        .problem(
            t.acceptance
                .as_ref()
                .is_some_and(|a| a.rows.iter().any(|r| r.status == "failed")),
        )
        .group(&check),
        Tag::new(
            "compare",
            "view-dual-symbolic",
            tr!("tasks-steps-compared"),
            version!(t.id, t.compare, marked),
            of(|t, _| compare(t)),
        )
        .count(
            if t.compare.as_ref().is_some_and(|c| !c.extra.is_empty()) {
                "warn"
            } else {
                "neutral"
            },
            compared,
        )
        .group(&check),
        Tag::new(
            "frozen",
            "changes-prevent-symbolic",
            tr!("tasks-frozen-settings"),
            version!(s, t.plan_base),
            of(frozen),
        )
        .count("neutral", tr!("tasks-set-at-dispatch-they"))
        .group(&setup),
    ]
}

// ---------------------------------------------------------------- what was done

/// The record of a task's work. It keeps its rows while new ones arrive.
pub struct Log {
    root: gtk::Box,
    pager: Keyed,
    rows: Keyed,
    place: RefCell<Option<gtk::Box>>,
    paging: Cell<bool>,
}
impl Log {
    pub fn new() -> Self {
        let (pager, rows) = (Keyed::new(0), Keyed::new(8));
        Log {
            root: col![8; &pager.root, &rows.root],
            pager,
            rows,
            place: Default::default(),
            paging: Cell::new(false),
        }
    }
    pub fn clear(&self) {
        self.rows.clear();
    }
    /// The one record, put into the row that has just opened.
    pub fn view(&self) -> gtk::Widget {
        let place = col![0];
        if let Some(old) = self.place.replace(Some(place.clone())) {
            old.remove(&self.root);
        }
        place.append(&self.root);
        place.upcast()
    }
    pub fn show(&self, t: &TaskState) {
        let log = t.log.clone().unwrap_or_default();
        if log.newer || log.older {
            let (newer, older, page, pages) = (log.newer, log.older, log.page, log.pages);
            self.pager.show(vec![item("pager", version!(newer, older, page, pages), move || {
                let turn = |icon: &str, words: &str, page: &'static str, on: bool| {
                    let b = kit::icon_button(icon, &tr!(words), move || go(with(|t| t.log.turn(page))));
                    b.set_sensitive(on);
                    b
                };
                let place = kit::hint(&if pages > 0 && page > 0 { tr!("tasks-page", page = page, pages = pages) } else { String::new() });
                place.set_wrap(false);
                row![4; turn("go-first-symbolic", "tasks-latest", "latest", newer), turn("go-previous-symbolic", "tasks-newer", "newer", newer), place,
                    turn("go-next-symbolic", "tasks-older", "older", older), turn("go-last-symbolic", "tasks-earliest", "earliest", older)].upcast()
            })]);
        } else {
            self.pager.show(vec![]);
        }
        if log.rows.is_empty() {
            let words = tr!(if t.running.is_some() {
                "tasks-waiting-for-first-action"
            } else {
                "tasks-no-records-yet"
            });
            return self.rows.show(vec![item("empty", words.clone(), move || {
                kit::hint(&words).upcast()
            })]);
        }
        self.rows.show(
            log.rows
                .into_iter()
                .map(|r| item(r.seq.to_string(), version!(r), move || log_row(&r)))
                .collect(),
        );
    }
    fn turn(&self, page: &'static str) -> impl Future<Output = ()> + use<> {
        let busy = self.paging.replace(true);
        async move {
            if !busy {
                app().ask("taskLog", json!({ "page": page })).await;
                with(|t| t.log.paging.set(false));
            }
        }
    }
}
fn log_row(r: &LogRow) -> gtk::Widget {
    let icon = kit::quiet_icon(kit::glyph(&r.icon), 16);
    icon.set_valign(gtk::Align::Start);
    icon.set_margin_top(4);
    let state = match &r.outcome {
        Some(o) => Some(kit::pill(&o.tone, &o.text)),
        None => r
            .live
            .then(|| kit::pill("accent", &tr!("tasks-in-progress"))),
    };
    let body = col![4; wrap![kit::strong(&r.title), state]];
    body.set_hexpand(true);
    if let Some(words) = some(&r.detail) {
        body.append(&if r.code {
            kit::code(words, true)
        } else {
            kit::hint(words).selectable()
        });
    }
    if !r.files.is_empty() {
        body.append(&kit::mono(&r.files.join("\n")).selectable());
        if r.more_files > 0 {
            body.append(&kit::hint(
                tr!("tasks-text-12", moreFiles = r.more_files).trim_start(),
            ));
        }
    }
    // The stored record is one click away, after the readable line.
    let raw = kit::link(&r.facts, || {});
    kit::tip(&raw, &tr!("todo-raw"));
    raw.update_property(&[gtk::accessible::Property::Label(&tr!(
        "tasks-see-raw-data",
        facts = r.facts.as_str()
    ))]);
    let own = r.clone();
    raw.connect_clicked(move |b| {
        let view = col![8; kit::strong(&own.kind), kit::code(&own.payload, true), own.payload_cut.then(|| kit::hint(&tr!("tasks-only-first-2-000")))];
        view.set_width_request(440);
        let s = kit::scroll_code(&view, 400);
        s.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        kit::popover(b, &s);
    });
    body.append(&raw);
    // Who did it is not a state, so it stays quiet; only what nobody checked keeps its warning.
    let source = kit::pill_tip(
        if r.source.tone == "warn" {
            "warn"
        } else {
            "neutral"
        },
        &r.source.text,
        &r.source.hint,
    );
    let at = r.at.as_deref().and_then(crate::tr::moment);
    let time = kit::hint(&at.map_or(r.time.clone(), crate::tr::clock));
    time.set_wrap(false);
    kit::tip(
        &time,
        &at.filter(|_| crate::tr::current() != "zh-CN")
            .map_or(r.full_time.clone(), crate::tr::when),
    );
    let side = row![8; source, time];
    side.set_valign(gtk::Align::Start);
    let line = row![12; icon, body, side];
    kit::margins(&line, 4, 0, 4);
    line.upcast()
}
fn delivery(s: &StageView) -> gtk::Widget {
    match &s.delivery {
        None => kit::hint(&tr!("tasks-phase-hasn-t-delivered")).upcast(),
        Some(d) => col![8; markdown::view(&d.note), kit::strong(&tr!("tasks-text-14", count = d.files.len())), kit::mono(&d.files.join("\n")).selectable()].upcast(),
    }
}

// ---------------------------------------------------------------- what to check

pub fn changes(t: &TaskState, s: Option<&StageView>) -> gtk::Widget {
    let read = kit::ghost_slow(
        "view-refresh-symbolic",
        &tr!(if t.changes.is_none() {
            "tasks-read-worktree-changes"
        } else {
            "menu-reload"
        }),
        || async { app().ask("taskDiff", Value::Null).await },
    );
    read.set_sensitive(t.running.is_none());
    let stage = s
        .filter(|s| s.delivery.as_ref().is_some_and(|d| d.has_diff))
        .map(|s| {
            let id = s.id.clone();
            let b = kit::ghost_slow(
                "package-x-generic-symbolic",
                &tr!("tasks-see-phase-s-changes"),
                move || {
                    let stage = json!({ "stage": id });
                    async move { app().ask("stageDiff", stage).await }
                },
            );
            kit::tip(&b, &tr!("tasks-files-phase-delivered"));
            b
        });
    let all = col![8; wrap![read, stage]];
    let Some(c) = &t.changes else {
        all.append(&kit::hint(&tr!(if t.running.is_some() {
            "tasks-changes-are-read-once"
        } else {
            "tasks-reading-actual-changes-since"
        })));
        return all.upcast();
    };
    if c.files.is_empty() {
        all.append(&kit::hint(&tr!("tasks-no-changes-2")));
    } else {
        all.append(
            &kit::mono(
                &c.files
                    .iter()
                    .take(100)
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
            .selectable(),
        );
    }
    if c.files.len() > 100 {
        all.append(&kit::hint(&tr!(
            "tasks-text-13",
            changes = c.files.len() - 100
        )));
    }
    if !c.diff.trim().is_empty() {
        all.append(&diff::view(&c.diff, c.truncated));
    }
    all.upcast()
}
pub fn redlines(red: Option<&RedlineView>) -> gtk::Widget {
    match red.map(|r| (r.state.as_str(), r)) {
        Some(("error", r)) => kit::tone("danger", &some(&r.error).map_or_else(|| tr!("tasks-check-failed"), str::to_owned)).selectable().upcast(),
        Some(("checking", _)) => kit::hint(&tr!("tasks-checking-task-s-evidence")).upcast(),
        Some(("ready", r)) => col![12; r.rows.iter().map(|x| {
            col![4; kit::pill(&x.tone, &x.title), (!x.detail.is_empty()).then(|| kit::hint(&x.detail).selectable())]
        }).collect::<Vec<_>>()].upcast(),
        _ => kit::hint(&tr!("tasks-red-lines-are-checked")).upcast(),
    }
}

fn verdicts() -> Vec<(String, String)> {
    [
        ("passed", "tasks-passed"),
        ("failed", "tasks-not-passed"),
        ("not_applicable", "tasks-not-relevant-phase"),
        ("unverifiable", "tasks-can-t-be-verified"),
    ]
    .map(|(v, words)| (v.into(), tr!(words)))
    .into()
}
fn applies(a: Option<&AcceptanceView>) -> Option<&AcceptanceView> {
    a.filter(|a| a.applies && !a.rows.is_empty())
}
fn acceptance_count(a: Option<&AcceptanceView>) -> String {
    let Some(a) = applies(a) else {
        return tr!("acceptance-none");
    };
    let done = a
        .rows
        .iter()
        .filter(|r| matches!(r.status.as_str(), "passed" | "waived"))
        .count();
    if done == a.rows.len() {
        tr!("tasks-text-10", count = done)
    } else {
        tr!("tasks-checked", count = a.rows.len(), done = done)
    }
}
fn acceptance_tone(a: Option<&AcceptanceView>) -> &'static str {
    let Some(a) = applies(a) else {
        return "neutral";
    };
    let any = |s: &str| a.rows.iter().any(|r| r.status == s);
    if any("failed") {
        "danger"
    } else if a
        .rows
        .iter()
        .all(|r| matches!(r.status.as_str(), "passed" | "waived"))
    {
        "success"
    } else if any("needs_reason") {
        "warn"
    } else {
        "neutral"
    }
}
fn acceptance(a: Option<&AcceptanceView>) -> gtk::Widget {
    let Some(a) = a.filter(|a| a.applies) else {
        return kit::hint(&tr!("tasks-task-has-no-item")).upcast();
    };
    let all = col![16; kit::explain(&tr!("tasks-when-does-item-pass"), &tr!("tasks-item-passes-when-at"))];
    for r in &a.rows {
        let (tone, words) = match r.status.as_str() {
            "passed" => ("success", "tasks-passed"),
            "failed" => ("danger", "tasks-not-passed"),
            "needs_reason" => ("warn", "tasks-needs-reason-at-sign"),
            "waived" => ("neutral", "tasks-reason-written"),
            _ => ("neutral", "tasks-verdict-missing"),
        };
        let said: Vec<_> = r
            .stages
            .iter()
            .map(|v| {
                let verdict = verdicts()
                    .into_iter()
                    .find(|x| x.0 == v.verdict)
                    .map_or_else(|| tr!("tasks-no-verdict-yet"), |x| x.1);
                let why = if v.reason.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", v.reason)
                };
                kit::hint(&tr!(
                    "tasks-text-11",
                    role = v.role.as_str(),
                    verdictLabel = verdict,
                    v = why
                ))
                .selectable()
            })
            .collect();
        all.append(&col![4; wrap![kit::pill(tone, &tr!(words)), kit::strong(&tr!("tasks-item", key = r.key.as_str()))], kit::text(&r.text).selectable(),
            r.stages.is_empty().then(|| kit::hint(&tr!("tasks-no-phase-has-given"))), said]);
    }
    all.upcast()
}

fn compare(t: &TaskState) -> gtk::Widget {
    let Some(c) = &t.compare else {
        return kit::hint(&tr!("tasks-after-delivery-compares-steps")).upcast();
    };
    if c.pending {
        return kit::hint(&tr!("tasks-comparing-steps-actually-changed")).upcast();
    }
    let d = app().data();
    let group = |mark: &str, tone: &str, ids: Vec<&String>| {
        let chips = wrap![
            ids.iter()
                .map(|id| {
                    let known = d.as_ref().filter(|d| d.has(id));
                    let own = (*id).clone();
                    let b = kit::ghost(
                        "",
                        &known.map_or((*id).clone(), |d| format!("{id} {}", d.title(id))),
                        move || {
                            let a = app();
                            if a.data().is_some_and(|d| d.has(&own)) {
                                a.select(vec![own.clone()], None);
                                a.reveal(&own, None);
                            }
                        },
                    );
                    kit::tip(&b, &tr!("tasks-find-step-on-map"));
                    b
                })
                .collect::<Vec<_>>()
        ];
        let none = ids.is_empty().then(|| kit::hint(&tr!("tasks-none")));
        col![4; wrap![kit::pill(tone, &activity::mark_label(mark)), kit::hint(&tr!("todo-steps", count = ids.len()))], (!ids.is_empty()).then_some(chips), none]
    };
    let (done, untouched): (Vec<_>, Vec<_>) =
        c.planned.iter().partition(|id| c.touched.contains(id));
    let marked = with(|t2| t2.marked.borrow().as_ref().is_some_and(|m| m.0 == t.id));
    let toggle = {
        let (c, id): (StepsCompare, String) = (c.clone(), t.id.clone());
        kit::secondary(
            "mark-location-symbolic",
            &tr!(if marked {
                "tasks-clear-marks-on-map"
            } else {
                "tasks-see-these-steps-on"
            }),
            move || {
                // Marking shows the map, where the marks are. Clearing them stays here.
                let was = with(|t| {
                    let was = t.marked.borrow().as_ref().is_some_and(|m| m.0 == id);
                    if was {
                        t.unmark();
                    } else {
                        *t.marked.borrow_mut() = Some((id.clone(), version!(&c)));
                        activity::set_marks(Some(marks(&c)));
                    }
                    t.refresh();
                    was
                });
                if !was {
                    app().go_to("graph");
                }
            },
        )
    };
    toggle.set_halign(gtk::Align::Start);
    toggle.set_sensitive(marked || !marks(c).is_empty());
    col![16; group(activity::EXTRA, if c.extra.is_empty() { "neutral" } else { "warn" }, c.extra.iter().collect()),
        group(activity::DONE, "accent", done), group(activity::PLANNED, "neutral", untouched),
        kit::explain(&tr!("tasks-what-if-steps-outside"), &tr!("tasks-steps-changed-outside-plan")), toggle].upcast()
}

fn review(t: &TaskState, s: &StageView) -> gtk::Widget {
    let manual = s.expected.as_deref() == Some("review")
        && matches!(s.review_provider.as_deref(), None | Some("manual"));
    let all = col![8];
    if let Some(r) = &s.review {
        all.append(&wrap![
            kit::pill(
                if r.passed { "success" } else { "danger" },
                &tr!(if r.passed {
                    "tasks-passed-3"
                } else {
                    "tasks-sent-back-2"
                })
            ),
            kit::hint(&tr!(
                "tasks-round-3",
                who = who(&r.reviewer),
                attempt = r.attempt
            ))
        ]);
        all.append(&markdown::view(&r.evidence));
    } else if !manual {
        all.append(&kit::hint(&tr!("tasks-phase-hasn-t-been")));
    }
    if manual && t.running.is_none() {
        all.append(&by_hand(t, s));
    }
    all.upcast()
}
/// The person's own review. Each acceptance item this phase is asked about gets a verdict and a reason of its own.
fn by_hand(t: &TaskState, s: &StageView) -> gtk::Widget {
    let key = format!("{}|{}", super::subject(t), s.id);
    let draft = |i: &AcceptanceItemView| format!("{key}|{}", i.key);
    let reason = Area::new(
        &with(|t| t.reasons.borrow().get(&key).cloned()).unwrap_or_default(),
        &tr!("tasks-say-what-you-checked"),
        80,
        260,
    );
    let seen = gtk::CheckButton::new();
    seen.set_child(Some(&kit::text(&tr!(
        "tasks-i-ve-checked-under",
        t = t.changes.as_ref().map_or(0, |c| c.files.len())
    ))));
    seen.set_sensitive(t.stamp.is_some());

    let items: Rc<Vec<(AcceptanceItemView, String)>> =
        Rc::new(s.acceptance.iter().map(|i| (i.clone(), draft(i))).collect());
    let written =
        |draft: &str| with(|t| t.verdicts.borrow().get(draft).cloned()).unwrap_or_default();
    let decide = |passed: bool| {
        let (t, stage, reason, items) = (t.clone(), s.id.clone(), reason.clone(), items.clone());
        let act = move || {
            let mut what = json!({ "action": "manual", "stage": stage, "reason": reason.text().trim(), "passed": passed, "stamp": t.stamp });
            if !items.is_empty() {
                what["items"] = items
                    .iter()
                    .map(|(i, draft)| {
                        let (verdict, why) = written(draft);
                        json!({ "key": i.key, "verdict": verdict, "reason": why.trim() })
                    })
                    .collect();
            }
            run(&t, what)
        };
        let (icon, words) = if passed {
            ("object-select-symbolic", "tasks-pass-by-hand")
        } else {
            ("edit-undo-symbolic", "tasks-send-back-by-hand")
        };
        kit::secondary_slow(icon, &tr!(words), act)
    };
    let (pass, back) = (decide(true), decide(false));
    let why = kit::hint("");
    let outside = report::outside(t);
    // The stamp ties the decision to the content on screen. If that changes, this form starts again unchecked.
    let check: Rc<dyn Fn()> = Rc::new({
        let (blocked, stamped) = (t.review_blocked.clone(), t.stamp.is_some());
        let (reason, seen, items, pass, back, why) = (
            reason.clone(),
            seen.clone(),
            items.clone(),
            pass.clone(),
            back.clone(),
            why.clone(),
        );
        move || {
            let all: Vec<_> = items.iter().map(|i| written(&i.1)).collect();
            let blocked = blocked.clone().or_else(|| {
                let missing = if !stamped {
                    "tasks-read-worktree-changes-first"
                } else if !seen.is_active() {
                    "tasks-check-changes-first-then"
                } else if all.iter().any(|(v, w)| v.is_none() || w.trim().is_empty()) {
                    "tasks-every-acceptance-condition-needs"
                } else if reason.text().trim().is_empty() {
                    "tasks-fill-in-reason-first"
                } else {
                    return None;
                };
                Some(tr!(missing))
            });
            let failed = all.iter().any(|(v, _)| v.as_deref() == Some("failed"));
            pass.set_sensitive(blocked.is_none() && !failed && !outside);
            back.set_sensitive(blocked.is_none());
            why.set_text(&if outside {
                tr!("guide-scope-error")
            } else {
                blocked.unwrap_or_else(|| {
                    if failed {
                        tr!("tasks-one-item-was-judged")
                    } else {
                        String::new()
                    }
                })
            });
        }
    });

    let form = col![12];
    let mut fields: Vec<(gtk::DropDown, Area)> = Vec::new();
    for (i, draft) in items.iter() {
        let (verdict, basis) = written(draft);
        let set = {
            let (draft, check) = (draft.clone(), check.clone());
            move |verdict: Option<Option<String>>, basis: Option<String>| {
                with(|t| {
                    let mut all = t.verdicts.borrow_mut();
                    let one = all.entry(draft.clone()).or_default();
                    if let Some(v) = verdict {
                        one.0 = v;
                    }
                    if let Some(b) = basis {
                        one.1 = b;
                    }
                });
                check();
            }
        };
        let mut options = vec![(String::new(), tr!("tasks-choose-verdict"))];
        options.extend(verdicts());
        let choice = kit::choice(&options, verdict.as_deref().unwrap_or(""), {
            let set = set.clone();
            move |v| set(Some(Some(v).filter(|v| !v.is_empty())), None)
        });
        choice.set_halign(gtk::Align::Start);
        choice.update_property(&[
            gtk::accessible::Property::Label(&tr!("tasks-verdict-for-item", key = i.key.as_str())),
            gtk::accessible::Property::Description(&i.text),
        ]);
        let because = Area::new(&basis, &tr!("tasks-basis-what-you-looked"), 40, 160);
        because.view.update_property(&[
            gtk::accessible::Property::Label(&tr!("tasks-basis-for-item", key = i.key.as_str())),
            gtk::accessible::Property::Description(&i.text),
        ]);
        because.on_change(move |w| set(None, Some(w)));
        form.append(&col![8; kit::strong(&tr!("tasks-item", key = i.key.as_str())), kit::text(&i.text).selectable(), &choice, &because]);
        fields.push((choice, because));
    }
    // When the rest hold for the same reason, one press records that for each item not judged otherwise.
    let rest = kit::ghost(
        "object-select-symbolic",
        &tr!("tasks-mark-rest-as-passed"),
        {
            let reason = reason.clone();
            move || {
                for (choice, because) in &fields {
                    if choice.selected() > 1 {
                        continue;
                    }
                    choice.set_selected(1);
                    if because.text().trim().is_empty() {
                        because.set_text(reason.text().trim());
                    }
                }
            }
        },
    );
    rest.set_halign(gtk::Align::Start);
    rest.set_sensitive(!reason.text().trim().is_empty());
    reason.on_change({
        let (check, rest) = (check.clone(), rest.clone());
        move |words| {
            rest.set_sensitive(!words.trim().is_empty());
            with(|t| t.reasons.borrow_mut().insert(key.clone(), words));
            check();
        }
    });
    seen.connect_toggled({
        let check = check.clone();
        move |_| check()
    });
    check();
    // The overall reason comes first, so the items can take it as their basis.
    let judged = (!items.is_empty()).then(|| col![8; kit::strong(&tr!("tasks-item-by-item-review")), (items.len() > 1).then_some(rest), form]);
    col![8; seen, kit::area_field(&tr!("tasks-reason-for-passing-or"), &reason), judged, wrap![pass, back], why].upcast()
}

// ---------------------------------------------------------------- what it was set up with

fn frozen(t: &TaskState, s: &StageView) -> gtk::Widget {
    let grid = gtk::Grid::new();
    grid.set_column_spacing(16);
    grid.set_row_spacing(8);
    let line = Cell::new(0);
    let add = |name: &str, value: gtk::Label| {
        let label = kit::hint(&tr!(name));
        label.set_wrap(false);
        label.set_valign(gtk::Align::Start);
        value.set_hexpand(true);
        grid.attach(&label, 0, line.get(), 1, 1);
        grid.attach(&value.selectable(), 1, line.get(), 1, 1);
        line.set(line.get() + 1);
    };
    let effort = |e: &str| {
        if e.is_empty() {
            tr!("tasks-default-effort")
        } else {
            e.to_owned()
        }
    };
    let review = match some(&s.review_provider) {
        None => String::new(),
        Some("manual" | "human" | "user") => tr!("review-method-manual"),
        Some(p) => tr!(
            "tasks-text-15",
            provider = kit::provider(p),
            reviewModel = s.review_model.as_deref().unwrap_or(""),
            s = effort(s.review_effort.as_deref().unwrap_or(""))
        ),
    };
    add("tasks-role", kit::text(&s.role));
    add(
        "tasks-implementation",
        kit::text(&tr!(
            "tasks-text-16",
            provider = kit::provider(&s.provider),
            model = s.model.as_str(),
            s = effort(&s.effort)
        )),
    );
    add(
        "tasks-review-3",
        kit::text(
            &[who(&s.reviewer), review]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
        ),
    );
    add("library-kind-step", kit::mono(&joined(&s.steps)));
    if !s.depends_on.is_empty() {
        let names = s.depends_on.iter().map(|id| {
            t.stages
                .iter()
                .find(|x| x.id == *id)
                .map_or(id, |x| &x.role)
        });
        add("tasks-delivered-first", kit::text(&joined(names)));
    }
    add("tasks-allowed-files", kit::mono(&s.files.join("\n")));
    let id = s.id.clone();
    let see = kit::ghost(
        "text-x-generic-symbolic",
        &tr!("tasks-see-frozen-prompt-settings"),
        move || go(info(Some(id.clone()))),
    );
    see.set_halign(gtk::Align::Start);
    col![12; kit::hint(&tr!("tasks-frozen-at-dispatch-they")), grid, see].upcast()
}

thread_local!(static INFO: RefCell<Option<gtk::Label>> = const { RefCell::new(None) });

/// The prompt and settings of one phase, or everything recorded about an older task.
pub async fn info(stage: Option<String>) {
    let a = app();
    if !a.ask("taskInfo", json!({ "stage": stage })).await {
        return;
    }
    let words = kit::mono("").selectable();
    let title = a
        .host
        .get::<TaskInfoState>("taskInfo")
        .map(|i| i.title)
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| tr!("tasks-task-record"));
    let p = kit::Panel::new(&title, 720);
    p.body.append(&words);
    let own = words.clone();
    p.button(&kit::secondary(
        "edit-copy-symbolic",
        &tr!("tasks-copy"),
        move || app().copy_text(&own.text(), &tr!("tasks-copied-what-s-shown")),
    ));
    INFO.with(|i| *i.borrow_mut() = Some(words.clone()));
    show_info();
    p.dialog.connect_closed(move |_| {
        let ours = INFO.with(|i| {
            let ours = i.borrow().as_ref() == Some(&words);
            if ours {
                i.borrow_mut().take();
            }
            ours
        });
        if ours {
            go(async { app().quietly("closeTaskInfo", Value::Null).await });
        }
    });
    a.present(&p.dialog);
}
pub fn show_info() {
    let Some(l) = INFO.with(|i| i.borrow().clone()) else {
        return;
    };
    let said = match app().host.get::<TaskInfoState>("taskInfo") {
        None => String::new(),
        Some(i) if i.busy => tr!("tasks-reading"),
        Some(i) => i.text,
    };
    if l.text() != said {
        l.set_text(&said);
    }
}
/// The name a report file goes by; its folder shows on hover.
pub fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or(path.into(), |n| n.to_string_lossy().into_owned())
}
