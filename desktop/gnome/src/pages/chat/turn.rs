//! One question and its reply: the words, the plan inside, what was sent, and what came of it.

use crate::app::app;
use crate::model::host_types::{ChatTurn, DiffLine, LiveTurn, PlanView, RequirementView};
use crate::tr::joined;
use crate::ui::kit::{self, LabelExt};
use crate::ui::markdown;
use crate::ui::tags::{Tag, Tags};
use crate::{col, row, tr, wrap};
use adw::prelude::*;
use gtk::{Align, pango};
use serde_json::json;

fn bubble(words: &str) -> gtk::Box {
    let b = col![0; kit::text(words).selectable()];
    b.add_css_class("said");
    b.set_halign(Align::End);
    b.set_margin_start(40);
    b.update_property(&[gtk::accessible::Property::Label(&tr!("tasks-you"))]);
    b
}
fn reply(body: &gtk::Box) -> gtk::Box {
    let b = kit::card(body);
    b.set_margin_end(8);
    b
}
fn numbered(title: &str, rows: &[String]) -> gtk::Box {
    let rows: Vec<gtk::Box> = rows
        .iter()
        .enumerate()
        .map(|(i, words)| {
            let n = kit::hint(&format!("{}.", i + 1));
            n.set_valign(Align::Start);
            row![8; n, kit::text(words).selectable().grow()]
        })
        .collect();
    col![4; (!title.is_empty()).then(|| kit::hint(title)), rows]
}

/// The reply being written.
pub struct Live {
    text: gtk::Label,
    now: gtk::Label,
}
impl Live {
    pub fn new(l: &LiveTurn) -> (Self, gtk::Widget) {
        let (text, now, clock) = (kit::text("").selectable(), kit::hint(""), kit::mono(""));
        clock.set_valign(Align::Center);
        let started = l.started_at;
        clock.set_text(&kit::since(started));
        let own = clock.downgrade();
        kit::every_second(&clock, move || {
            if let Some(c) = own.upgrade() {
                c.set_text(&kit::since(started));
            }
        });
        let model = if l.actual.is_empty() {
            tr!("chat-asked-for", requested = l.requested.as_str())
        } else {
            l.actual.clone()
        };
        let badge = wrap![
            kit::strong(&l.provider),
            kit::pill("accent", &tr!("tasks-running")),
            kit::pill("", &model)
        ];
        let view =
            col![8; bubble(&l.user), reply(&col![8; kit::split(&badge, &clock), &now, &text])];
        let live = Live { text, now };
        live.show(l);
        (live, view.upcast())
    }
    pub fn show(&self, l: &LiveTurn) {
        if self.text.text() != l.response {
            self.text.set_text(&l.response);
        }
        self.text.set_visible(!l.response.is_empty());
        let now = if l.stopping {
            tr!("tasks-stopping")
        } else if l.now.is_empty() {
            tr!("chat-waiting-for-reply")
        } else {
            l.now.clone()
        };
        if self.now.text() != now {
            self.now.set_text(&now);
        }
    }
}

pub fn view(t: ChatTurn, progress: Option<RequirementView>, history: bool) -> gtk::Widget {
    let model = if t.actual.is_empty() {
        kit::pill_tip(
            "",
            &tr!("chat-chose", requested = t.requested.as_str()),
            &tr!("chat-model-service-didn-t"),
        )
    } else {
        kit::pill_tip("", &t.actual, &tr!("chat-model-service-says-round"))
    };
    let kind = if t.proposal {
        let which = tr!(if t.current {
            "chat-current-plan"
        } else {
            "chat-past-plan"
        });
        Some(kit::pill(
            if t.current { "success" } else { "" },
            &tr!("chat-version", t = which, version = t.version),
        ))
    } else {
        history.then(|| kit::pill("", &t.mode_name))
    };
    let badge = wrap![
        kit::strong(&t.provider),
        model,
        t.failed
            .then(|| kit::pill("danger", &tr!("chat-not-finished"))),
        kind
    ];
    let words = t.response.clone();
    let copy = kit::icon_button(
        "edit-copy-symbolic",
        &tr!("chat-copy-original-text"),
        move || app().copy_text(&words, &tr!("chat-original-text-copied")),
    );
    copy.set_valign(Align::Start);
    let body = col![12; kit::split(&badge, &copy)];
    match &t.plan {
        Some(p) => {
            body.append(
                &col![4; kit::hint(&tr!("chat-business-goal")), kit::strong(&p.goal).selectable()],
            );
            body.append(&numbered(&tr!("chat-how-people-will-use"), &p.journey));
            body.append(&numbered(&tr!("chat-what-counts-as-done"), &p.acceptance));
        }
        None => body.append(&markdown::view(&t.response)),
    }
    let a = app();
    let own = &a.pages().chat;
    let tags = tags(&t);
    own.strips.borrow_mut().remove(&t.index);
    if !tags.is_empty() {
        let strip = Tags::new(1, &[]);
        strip.show(&t.index.to_string(), tags, None);
        body.append(&strip.root);
        own.strips.borrow_mut().insert(t.index, strip);
    }
    if t.proposal && !t.current {
        body.append(&kit::hint(&tr!("chat-past-versions-are-for")));
    }
    if let Some(p) = &progress {
        let block = under_way(p);
        body.append(&block);
        let now = format!("{:?}{:?}", p.status, p.tasks);
        if own
            .said
            .borrow_mut()
            .insert(t.index, now.clone())
            .is_some_and(|was| was != now)
        {
            crate::ui::keyed::light(block.upcast_ref());
        }
    }
    if let Some(u) = t.usage.as_ref().filter(|u| !u.text.is_empty()) {
        let spent = kit::hint(&tr!("chat-round-s-usage", line = u.line()));
        if u.line() != u.text {
            kit::tip(&spent, &u.text);
        }
        body.append(&spent);
    }
    let user = bubble(&t.user);
    if t.proposal && t.current {
        body.append(&next(t, progress.is_some()));
    }
    col![8; user, reply(&body)].upcast()
}

/// What the current plan can become.
fn next(t: ChatTurn, sent: bool) -> gtk::Box {
    let index = t.index;
    let review = move || async move {
        let ok = app()
            .ask("prepareReview", json!({ "proposal": index }))
            .await;
        if ok {
            app().go_to("todo");
        }
        ok
    };
    let words = tr!("todo-review");
    let review = if sent {
        kit::secondary_slow("view-list-symbolic", &words, review)
    } else {
        kit::primary_slow("view-list-symbolic", &words, review)
    };
    let feedback = kit::secondary_slow(
        "chat-message-new-symbolic",
        &tr!("chat-give-feedback"),
        move || async move {
            let ok = app().ask("chatFeedback", json!({ "index": index })).await;
            if ok {
                app().pages().chat.focus_input();
            }
            ok
        },
    );
    let todo = kit::secondary_slow("list-add-symbolic", &tr!("chat-move-do"), move || {
        let work = t
            .plan
            .as_ref()
            .filter(|_| t.mode == "Business")
            .map(|p| p.work.len());
        async move {
            let a = app();
            match work {
                None => a.ask("importPlan", json!({ "index": index })).await,
                Some(0) => {
                    a.message(&tr!("chat-plan-has-no-work"), true);
                    false
                }
                Some(n) => {
                    for item in 0..n {
                        if !a
                            .ask("importWork", json!({ "index": index, "item": item }))
                            .await
                        {
                            return false;
                        }
                    }
                    true
                }
            }
        }
    });
    wrap![review, feedback, todo]
}

/// The tasks handed out from this plan, and how they stand.
fn under_way(r: &RequirementView) -> gtk::Box {
    let head = wrap![kit::hint(&tr!("chat-dispatched"))];
    if let Some(s) = &r.status {
        head.append(&kit::status_pill(&s.tone, &s.text));
        if let Some(passed) = s.passed.filter(|_| s.total > 0) {
            head.append(&kit::hint(&tr!(
                "details-item-by-item-review",
                passed = passed,
                total = s.total
            )));
        }
    }
    let rows: Vec<gtk::Button> = r.tasks.iter().map(|t| {
        let name = t.title.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| tr!("details-task-dispatched-from-version", version = t.version));
        let next = t.next.clone().filter(|n| !n.is_empty());
        let l = kit::text(&name).one_line().grow();
        l.set_ellipsize(pango::EllipsizeMode::End);
        let b = gtk::Button::new();
        b.set_child(Some(&row![8; kit::pill(&t.tone, &t.state), l, next.as_ref().map(|n| kit::tone("warn", n))]));
        b.add_css_class("flat");
        b.add_css_class("row-button");
        let waits = next.map_or(String::new(), |n| tr!("kit-duty-sep") + &n);
        kit::name(&b, &tr!("chat-text-2", name = name, state = t.state.as_str(), task = waits));
        let id = t.task.clone();
        b.connect_clicked(move |_| app().open_task(&id));
        b
    }).collect();
    kit::inset(&col![8; head, col![4; rows]])
}

fn tags(t: &ChatTurn) -> Vec<Tag> {
    let mut out = Vec::new();
    let mut add = |id, icon, name: String, count: usize, build: Box<dyn Fn() -> gtk::Widget>| {
        let count = if count > 0 {
            count.to_string()
        } else {
            String::new()
        };
        out.push(Tag::new(id, icon, name, String::new(), build).count("neutral", count));
    };
    if let Some(p) = t.plan.as_ref().filter(|p| !p.work.is_empty()) {
        let (plan, index, current) = (p.clone(), t.index, t.current);
        add(
            "work",
            "view-list-symbolic",
            tr!("chat-technical-breakdown"),
            p.work.len(),
            Box::new(move || work(&plan, index, current)),
        );
        if !p.alternatives.is_empty() {
            let rows = p.alternatives.clone();
            add(
                "other",
                "object-flip-horizontal-symbolic",
                tr!("chat-alternatives"),
                rows.len(),
                Box::new(move || numbered("", &rows).upcast()),
            );
        }
    }
    if let Some(diff) = t.diff.clone() {
        add(
            "diff",
            "document-edit-symbolic",
            tr!("chat-differences-between-versions"),
            diff.len(),
            Box::new(move || difference(&diff)),
        );
    }
    let sent = t.steps.len() + t.files.len();
    if sent > 0 || t.proposal {
        let t = t.clone();
        add(
            "sent",
            "mail-send-symbolic",
            tr!("chat-what-was-sent"),
            sent,
            Box::new(move || {
                let effort = if t.effort.is_empty() {
                    tr!("tasks-default-effort")
                } else {
                    t.effort.clone()
                };
                let listed = |rows: &[String]| {
                    if rows.is_empty() {
                        tr!("details-none")
                    } else {
                        joined(rows)
                    }
                };
                col![8; kit::hint(&tr!("chat-requested-model", requested = t.requested.as_str(), t = effort)),
                kit::hint(&(tr!("chat-selected-steps") + &listed(&t.steps))), kit::hint(&(tr!("chat-attachments") + &listed(&t.files)))].upcast()
            }),
        );
    }
    if !t.evidence.is_empty() {
        let rows = t.evidence.clone();
        let name = tr!(if t.proposal {
            "chat-run-evidence"
        } else {
            "chat-records-looked-at"
        });
        add(
            "evidence",
            "system-search-symbolic",
            name,
            rows.len(),
            Box::new(move || kit::code(&rows.join("\n"), true).selectable().upcast()),
        );
    }
    out.into_iter()
        .map(|t| {
            if t.id == "work" {
                t.pin_tip(tr!("pin-breakdown"))
            } else {
                t
            }
        })
        .collect()
}
fn work(plan: &PlanView, index: i32, current: bool) -> gtk::Widget {
    let d = app().data();
    let rows: Vec<gtk::Box> = plan.work.iter().enumerate().map(|(i, w)| {
        let targets = wrap![];
        for id in &w.targets {
            let to = id.clone();
            let at = kit::ghost("mark-location-symbolic", id, move || {
                let a = app();
                a.select(vec![to.clone()], None);
                a.reveal(&to, Some("graph"));
            });
            kit::tip(&at, &tr!("chat-find-on-map", id = id.as_str()));
            at.set_sensitive(d.as_ref().is_some_and(|d| d.has(id)));
            targets.append(&at);
        }
        if w.targets.is_empty() {
            targets.append(&kit::hint(&tr!("chat-item-isn-t-tied")));
        }
        let (tone, writes) = if w.writes_map { ("accent", "todo-writes-map") } else { ("", "todo-keeps-map") };
        let files = if w.files.is_empty() { kit::hint(&tr!("chat-after-adding-do-list")) } else { kit::code(&w.files.join("\n"), true).selectable() };
        let add = current.then(|| kit::ghost_slow("list-add-symbolic", &tr!("chat-add-only-item-do"), move || async move {
            app().ask("importWork", json!({ "index": index, "item": i })).await
        }));
        col![8; wrap![kit::strong(&w.title), kit::role(&w.role, ""), kit::pill(tone, &tr!(writes))], kit::hint(&w.detail).selectable(), targets, files, add]
    }).collect();
    col![16; rows].upcast()
}
fn difference(diff: &[DiffLine]) -> gtk::Widget {
    if diff.is_empty() {
        return kit::hint(&tr!("chat-version-same")).upcast();
    }
    let rows: Vec<gtk::Label> = diff
        .iter()
        .map(|l| {
            let (tone, mark) = if l.added {
                ("success", "＋")
            } else {
                ("danger", "－")
            };
            kit::tone(tone, &format!("{mark} {}", l.text)).selectable()
        })
        .collect();
    col![0; rows].upcast()
}
