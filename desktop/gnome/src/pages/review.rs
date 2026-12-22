//! The sheet looked over before work is handed out: who does what, which files each may change, the limits, and whether this
//! computer can hold them to it. A trial of the guide uses the same sheet in plainer words.

use crate::app::app;
use crate::model::host_types::{ProjectState, ReviewRole, ReviewState};
use crate::tr::joined;
use crate::ui::forms::{self, Bounds, Limits, banner};
use crate::ui::keyed::{Item, Keyed, item};
use crate::ui::kit::{self, LabelExt, go};
use crate::ui::tags::{Tag, Tags};
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

pub const AGENTS: [&str; 3] = ["codex", "claude", "gemini"];
pub const REVIEWERS: [&str; 4] = ["manual", "codex", "claude", "gemini"];
pub const EFFORTS: [&str; 5] = ["", "low", "medium", "high", "xhigh"];

pub fn word(value: &str) -> String {
    match value {
        "" => tr!("tasks-model-default"),
        "manual" => tr!("review-method-manual"),
        v if EFFORTS.contains(&v) => kit::effort_name(v),
        v => kit::provider(v),
    }
}
pub fn words(values: &[&str]) -> Vec<(String, String)> {
    values.iter().map(|v| ((*v).to_owned(), word(v))).collect()
}

pub struct Review {
    pub root: gtk::Widget,
    head: Keyed,
    content: Keyed,
    roles: Keyed,
    strips: RefCell<HashMap<String, Rc<Tags>>>,
    limits: RefCell<Option<Limits>>,
    /// What the service holds, and what the boxes last asked for.
    said: Cell<Bounds>,
    checked: RefCell<Option<String>>,
    turn: Cell<u64>,
    checking: Cell<bool>,
}

fn now() -> Option<ReviewState> {
    app().host.get("review")
}
fn own() -> Rc<Review> {
    app().pages().todo.review.clone()
}
fn set_role(
    role: &str,
    field: &'static str,
    value: String,
) -> impl std::future::Future<Output = bool> + 'static {
    let role = role.to_owned();
    async move {
        app()
            .ask(
                "setRole",
                json!({ "role": role, "field": field, "value": value }),
            )
            .await
    }
}

impl Review {
    pub fn new() -> Rc<Self> {
        let (head, content) = (Keyed::new(0), Keyed::new(12));
        let roles = Keyed::with(crate::ui::layout::columns(12, 2, 460, true));
        let body = kit::page_body(&col![24; &content.root, &roles.root], 1200);
        let root = col![0; &head.root, body];
        Rc::new(Review {
            root: root.upcast(),
            head,
            content,
            roles,
            strips: Default::default(),
            limits: Default::default(),
            said: Default::default(),
            checked: Default::default(),
            turn: Cell::new(0),
            checking: Cell::new(false),
        })
    }
    pub fn toggle(&self, index: usize) -> bool {
        let strips = self.strips.borrow();
        let held = strips
            .values()
            .find(|s| s.root.focus_child().is_some())
            .or_else(|| strips.values().next())
            .cloned();
        drop(strips);
        held.is_some_and(|s| s.toggle(index))
    }
    /// Whether there is a sheet to show.
    pub fn refresh(&self) -> bool {
        let Some(r) = now() else {
            self.head.clear();
            self.content.clear();
            self.roles.clear();
            self.strips.borrow_mut().clear();
            self.limits.borrow_mut().take();
            self.checked.borrow_mut().take();
            self.turn.set(self.turn.get() + 1);
            self.checking.set(false);
            return false;
        };
        self.auto_check(&r);
        self.show_head(&r);
        self.strips
            .borrow_mut()
            .retain(|id, _| r.roles.iter().any(|x| x.id == *id));

        let mut cards: Vec<Item> = Vec::new();
        let own = r.clone();
        cards.push(item(
            "state",
            version!(
                r.trial, r.revision, r.ready, r.busy, r.passed, r.problems, r.results
            ),
            move || status(&own),
        ));
        let (own, files) = (
            r.clone(),
            r.roles.iter().map(|x| &x.files).collect::<Vec<_>>(),
        );
        cards.push(item(
            "entries",
            version!(r.trial_groups, r.entries, r.base, r.branch, files),
            move || entries(&own),
        ));
        let own = r.clone();
        cards.push(item("limits", version!(r.trial), move || {
            self::own().limits_card(&own)
        }));
        self.content.show(cards);

        self.roles.show(
            r.roles
                .iter()
                .map(|x| {
                    let known = (
                        r.models.get(&x.setting.provider),
                        r.models.get(&x.setting.review_agent),
                    );
                    let (own, r) = (x.clone(), r.clone());
                    let version = version!(r.trial, x.name, x.setting, x.limits, x.steps, known);
                    item(x.id.clone(), version, move || role(&own, &r))
                })
                .collect(),
        );
        for x in &r.roles {
            let strip = self.strips.borrow().get(&x.id).cloned();
            if let Some(s) = strip {
                s.show(&x.id, tags(&r, x), None);
            }
        }
        self.sync_limits(&r);
        true
    }

    fn show_head(&self, r: &ReviewState) {
        let (trial, busy) = (r.trial, r.busy || self.checking.get());
        let sub = if trial {
            tr!("guide-copy")
        } else {
            tr!(
                "review-branch",
                count = r.entries.len(),
                count2 = r.roles.len(),
                branch = r.branch.as_str()
            )
        };
        let failed = !r.problems.is_empty();
        let (ready, passed) = (r.ready, r.passed);
        self.head.show(vec![item("head", version!(trial, sub, busy, ready, passed, failed), move || {
            let back = kit::icon_button("go-previous-symbolic", &tr!("review-back-do"), move || {
                go(async move {
                    let a = app();
                    let map = a.map();
                    if a.ask("closeReview", Value::Null).await && trial && a.map() == map {
                        a.go_to("guide");
                    }
                });
            });
            let again = || kit::secondary_slow("view-refresh-symbolic", &tr!("review-check-again"), || {
                let own = own();
                let turn = own.next();
                async move { own.check(turn, None).await }
            });
            let side: gtk::Widget = if busy {
                let s = gtk::Spinner::new();
                s.start();
                let words = kit::hint(&tr!("review-checking-permissions-on-computer"));
                words.set_valign(gtk::Align::Center);
                row![8; s, words].upcast()
            } else if !passed && (ready || failed) {
                let b = again();
                b.set_sensitive(ready);
                b.upcast()
            } else {
                let b = kit::primary_slow("changes-prevent-symbolic", &tr!(if trial { "guide-confirm-copy" } else { "review-confirm-create-tasks" }),
                    || own().freeze());
                b.set_sensitive(passed);
                b.upcast()
            };
            let words = col![2; kit::title(&tr!(if trial { "guide-confirm" } else { "review-dispatch-review-sheet" })), kit::hint(&sub)];
            words.set_hexpand(true);
            let head = kit::split(&row![8; back, words], &side);
            kit::margins(&head, 14, 16, 6);
            head.upcast()
        })]);
    }

    // ------------------------------------------------------------ the check on this computer

    fn next(&self) -> u64 {
        self.turn.set(self.turn.get() + 1);
        self.turn.get()
    }
    /// Once for each version of the sheet, after a moment without changes.
    fn auto_check(&self, r: &ReviewState) {
        if !r.ready {
            if self.checking.get() {
                self.next();
                self.checking.set(false);
            }
            self.checked.borrow_mut().take();
            return;
        }
        if r.busy
            || r.passed
            || r.revision.is_empty()
            || self.checked.borrow().as_ref() == Some(&r.revision)
        {
            return;
        }
        *self.checked.borrow_mut() = Some(r.revision.clone());
        let (turn, revision) = (self.next(), r.revision.clone());
        self.checking.set(true);
        go(async move {
            gtk::glib::timeout_future(Duration::from_millis(500)).await;
            own().check(turn, Some(revision)).await;
        });
    }
    fn stale(&self, turn: u64, revision: Option<&str>) -> bool {
        turn != self.turn.get()
            || now().is_none_or(|r| {
                r.busy || r.passed || !r.ready || revision.is_some_and(|v| r.revision != v)
            })
    }
    async fn check(&self, turn: u64, revision: Option<String>) -> bool {
        let mut done = false;
        if !self.stale(turn, revision.as_deref()) {
            self.checking.set(true);
            self.redraw();
            if self.save_limits().await && !self.stale(turn, revision.as_deref()) {
                done = app().ask("checkReview", Value::Null).await;
            }
        }
        if turn == self.turn.get() && self.checking.replace(false) {
            self.redraw();
        }
        done
    }
    fn redraw(&self) {
        if let Some(r) = now() {
            self.show_head(&r);
        }
    }

    // ------------------------------------------------------------ the limits of a round

    fn limits_card(&self, r: &ReviewState) -> gtk::Widget {
        let bounds = r
            .limits
            .as_ref()
            .map_or((None, None), |l| (l.actions, l.minutes));
        self.said.set(bounds);
        let limits = Limits::new(bounds);
        limits.on_change(|| {
            go(async {
                own().save_limits().await;
            });
        });
        let card = kit::card(&col![8; kit::strong(&tr!("review-limits-for-each-round")),
            kit::explain(&tr!("review-what-happens-at-limit"), &tr!("review-when-one-reached-round")), &limits.root]);
        *self.limits.borrow_mut() = Some(limits);
        if !r.trial {
            return card.upcast();
        }
        kit::disclosure(&tr!("review-limits-for-each-round"), move || {
            card.clone().upcast()
        })
        .upcast()
    }
    /// Whether the service holds what the boxes say.
    async fn save_limits(&self) -> bool {
        let Some(wanted) = self.limits.borrow().as_ref().map(Limits::read) else {
            return true;
        };
        let before = self.said.replace(wanted);
        if before == wanted {
            return true;
        }
        let ok = app().ask("setLimits", Limits::body(wanted)).await;
        if !ok && self.said.get() == wanted {
            self.said.set(before);
        }
        ok
    }
    fn sync_limits(&self, r: &ReviewState) {
        let host = r
            .limits
            .as_ref()
            .map_or((None, None), |l| (l.actions, l.minutes));
        if let Some(l) = self
            .limits
            .borrow()
            .as_ref()
            .filter(|l| l.read() == self.said.get() && host != self.said.get())
        {
            self.said.set(host);
            l.set(host);
        }
    }
    fn freeze(self: Rc<Self>) -> impl std::future::Future<Output = bool> {
        async move {
            if !self.save_limits().await {
                return false;
            }
            match now() {
                Some(r) => {
                    app()
                        .ask("freezeReview", json!({ "revision": r.revision }))
                        .await
                }
                None => false,
            }
        }
    }
}

fn lines(all: Vec<String>) -> gtk::Widget {
    kit::mono(&all.join("\n\n")).selectable().upcast()
}
fn status(r: &ReviewState) -> gtk::Widget {
    if r.trial && r.ready && !r.busy && (r.passed || !r.problems.is_empty()) {
        let blocked: Vec<&ReviewRole> = r
            .roles
            .iter()
            .filter(|x| {
                !r.passed
                    && matches!(x.setting.provider.as_str(), "claude" | "gemini")
                    && x.limits.iter().any(|l| l.tone == "danger")
            })
            .collect();
        let evidence: Vec<String> = if r.passed {
            r.results
                .iter()
                .map(|x| {
                    x.detail
                        .as_ref()
                        .map_or(x.text.clone(), |d| format!("{}\n{d}", x.text))
                })
                .collect()
        } else {
            r.problems.clone()
        };
        let more = col![8];
        for x in &blocked {
            let (id, revision) = (x.id.clone(), r.revision.clone());
            more.append(&kit::secondary_slow(
                "object-flip-horizontal-symbolic",
                &tr!("guide-switch", role = x.name.as_str()),
                move || {
                    let (id, revision) = (id.clone(), revision.clone());
                    async move {
                        now().is_some_and(|r| r.trial && !r.busy && r.revision == revision)
                            && set_role(&id, "provider", "codex".into()).await
                    }
                },
            ));
        }
        more.append(&kit::disclosure(&tr!("guide-details"), move || {
            lines(evidence.clone())
        }));
        return if r.passed {
            banner(
                "success",
                &tr!("guide-preflight-ok"),
                "",
                Some(more.upcast()),
            )
        } else {
            let help = tr!(if blocked.is_empty() {
                "guide-preflight-help"
            } else {
                "guide-switch-help"
            });
            banner(
                "danger",
                &tr!("guide-preflight-failed"),
                &help,
                Some(more.upcast()),
            )
        };
    }
    if !r.problems.is_empty() {
        let list = col![4; r.problems.iter().map(|p| kit::text(&format!("• {p}")).selectable()).collect::<Vec<_>>()];
        return banner(
            "danger",
            &tr!("review-deal-with-first", count = r.problems.len()),
            "",
            Some(list.upcast()),
        );
    }
    if r.busy {
        return banner(
            "accent",
            &tr!("review-checking-permissions-on-computer-2"),
            &tr!("review-step-sends-no-model"),
            None,
        );
    }
    if r.passed {
        let list = (!r.results.is_empty()).then(|| {
            col![4; r.results.iter().map(|x| {
                let l = kit::hint(&x.text).selectable();
                kit::tip(&l, x.detail.as_deref().unwrap_or(""));
                l
            }).collect::<Vec<_>>()]
            .upcast()
        });
        return banner(
            "success",
            &tr!("review-permission-check-passed-on"),
            &tr!("review-freezing-only-creates-separate"),
            list,
        );
    }
    banner(
        "accent",
        &tr!("review-scope-complete"),
        &tr!("review-checking-permissions-on-computer-3"),
        None,
    )
}

fn entries(r: &ReviewState) -> gtk::Widget {
    let a = app();
    if r.trial {
        let mut files: Vec<String> = r
            .roles
            .iter()
            .flat_map(|x| x.files.iter().cloned())
            .collect();
        files.sort();
        files.dedup();
        let mut notes: Vec<&str> = Vec::new();
        for e in &r.entries {
            if !notes.contains(&e.note.as_str()) {
                notes.push(&e.note);
            }
        }
        let names = a
            .guide()
            .filter(|g| g.doc.revision == r.map_revision)
            .map_or(String::new(), |g| {
                joined(
                    g.doc
                        .groups
                        .iter()
                        .enumerate()
                        .filter(|(_, x)| r.trial_groups.contains(&x.id))
                        .map(|(i, _)| g.name(i)),
                )
            });
        let details = format!(
            "{}\n{}\n{}",
            r.branch,
            r.base,
            r.entries
                .iter()
                .map(|e| e.step.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        );
        let count = files.len();
        return kit::card(&col![8; kit::strong(&tr!("guide-original")), kit::text(&notes.join("\n")).selectable(),
            (!names.is_empty()).then(|| kit::tone("success", &tr!("guide-allowed", names = names.as_str()))),
            kit::hint(&tr!("guide-confirm-note")),
            kit::disclosure(&tr!("guide-file-count", count = count), move || kit::mono(&files.join("\n")).selectable().upcast()),
            kit::disclosure(&tr!("guide-details"), move || kit::mono(&details).selectable().upcast())]).upcast();
    }
    let all = col![8; kit::strong(&tr!("review-items-picked"))];
    let d = a.data();
    for e in &r.entries {
        let title = d
            .as_ref()
            .and_then(|d| d.step(&e.step))
            .map_or(e.step.clone(), |s| format!("{} {}", e.step, s.title));
        all.append(&col![4; kit::text(&title), (!e.note.is_empty()).then(|| kit::hint(&e.note).selectable())]);
    }
    kit::card(&all).upcast()
}

fn role(x: &ReviewRole, r: &ReviewState) -> gtk::Widget {
    let project = app().host.get::<ProjectState>("project");
    let s = &x.setting;
    let job = match s.reviewer.as_str() {
        "human" | "manual" | "user" | "" => tr!("tasks-you"),
        id => project.as_ref().map_or(id.into(), |p| p.role_name(id)),
    };
    let duty = kit::duty(
        &kit::agent_model(&s.provider, &s.model),
        &job,
        &kit::agent_model(&s.review_agent, &s.review_model),
    );
    let all = col![12; wrap![kit::strong(&x.name), kit::hint(&joined(&x.steps))], kit::hint(&duty)];
    for l in &x.limits {
        let title = tr!(if l.tone == "danger" {
            "review-agent-can-t-implement"
        } else {
            "review-how-review-works"
        });
        all.append(&banner(
            if matches!(l.tone.as_str(), "danger" | "warn") {
                &l.tone
            } else {
                "accent"
            },
            &title,
            &l.text,
            None,
        ));
    }
    let choose = |label: &str, field: &'static str, value: &str, values: &[&str]| {
        let id = x.id.clone();
        forms::pick(label, words(values), value, move |v| {
            let work = set_role(&id, field, v);
            go(async move {
                work.await;
            });
        })
    };
    let model = |label: &str, field: &'static str, value: &str, agent: &str| {
        let id = x.id.clone();
        forms::model(
            label,
            value,
            r.models.get(agent).cloned().unwrap_or_default(),
            move |v| Box::pin(set_role(&id, field, v)),
        )
    };
    let mut who: Vec<(String, String)> = project
        .iter()
        .flat_map(|p| p.roles.iter().map(|(id, n)| (id.clone(), n.clone())))
        .collect();
    who.sort();
    who.push(("human".into(), tr!("review-you")));
    let id = x.id.clone();
    let reviewer = forms::pick(&tr!("review-who-reviews"), who, &s.reviewer, move |v| {
        let work = set_role(&id, "reviewer", v);
        go(async move {
            work.await;
        });
    });
    let checked = s.review_agent != "manual";
    let controls = col![12;
        wrap![choose(&tr!("review-implementing-agent"), "provider", &s.provider, &AGENTS), model(&tr!("chat-model"), "model", &s.model, &s.provider),
            choose(&tr!("tasks-reasoning-effort"), "effort", &s.effort, &EFFORTS)],
        wrap![choose(&tr!("review-how-s-reviewed"), "reviewAgent", &s.review_agent, &REVIEWERS), reviewer,
            checked.then(|| model(&tr!("review-review-model"), "reviewModel", &s.review_model, &s.review_agent)),
            checked.then(|| choose(&tr!("review-review-effort"), "reviewEffort", &s.review_effort, &EFFORTS))]];
    let strip = Tags::new(1, &[]);
    controls.append(&strip.root);
    own().strips.borrow_mut().insert(x.id.clone(), strip);
    if r.trial {
        all.append(&kit::disclosure(&tr!("guide-role-details"), move || {
            controls.clone().upcast()
        }));
    } else {
        all.append(&controls);
    }
    kit::card(&all).upcast()
}

fn tags(r: &ReviewState, x: &ReviewRole) -> Vec<Tag> {
    let candidates = if x.candidates.is_empty() {
        x.files.clone()
    } else {
        x.candidates.clone()
    };
    let others: Vec<(String, String)> = r
        .roles
        .iter()
        .filter(|o| o.id != x.id)
        .map(|o| (o.id.clone(), o.name.clone()))
        .collect();
    let none = x.files.is_empty();
    let count = format!("{}/{}", x.files.len(), candidates.len());
    let (f, t, d, s) = (x.clone(), x.clone(), x.clone(), x.clone());
    vec![
        Tag::new(
            "files",
            "folder-symbolic",
            tr!("tasks-allowed-files"),
            version!(x.files, candidates),
            move || files(&f, &candidates),
        )
        .count(if none { "danger" } else { "neutral" }, count)
        .problem(none),
        Tag::new(
            "tests",
            "emblem-ok-symbolic",
            tr!("tasks-required-tests"),
            version!(x.tests),
            move || tests(&t),
        )
        .count("neutral", x.tests.len()),
        Tag::new(
            "depends",
            "view-sort-ascending-symbolic",
            tr!("review-order"),
            version!(x.depends_on, others),
            move || depends(&d, &others),
        )
        .count("neutral", x.depends_on.len()),
        Tag::new(
            "sent",
            "mail-send-symbolic",
            tr!("review-what-s-sent"),
            version!(x.setting, x.prompt, x.reviewer),
            move || sent(&s),
        ),
    ]
}
/// A tick that goes back when the service refuses it.
fn tick(
    words: &gtk::Label,
    on: bool,
    ask: impl Fn(bool) -> (&'static str, Value) + 'static,
) -> gtk::CheckButton {
    let c = gtk::CheckButton::new();
    c.set_child(Some(words));
    c.set_active(on);
    let held = Rc::new(Cell::new(false));
    c.connect_toggled(move |c| {
        if held.get() {
            return;
        }
        let on = c.is_active();
        let ((method, params), c, held) = (ask(on), c.clone(), held.clone());
        go(async move {
            if !app().ask(method, params).await {
                held.set(true);
                c.set_active(!on);
                held.set(false);
            }
        });
    });
    c
}
fn files(x: &ReviewRole, candidates: &[String]) -> gtk::Widget {
    let all = col![4; kit::hint(&tr!("review-role-may-change-only"))];
    for file in candidates {
        let (id, own) = (x.id.clone(), file.clone());
        all.append(&tick(&kit::mono(file), x.files.contains(file), move |on| {
            ("setScope", json!({ "role": id, "file": own, "on": on }))
        }));
    }
    if candidates.is_empty() {
        all.append(&kit::hint(&tr!("review-no-files-pick-go")));
    }
    all.upcast()
}
fn tests(x: &ReviewRole) -> gtk::Widget {
    let all = col![8; x.tests.iter().map(|t| kit::mono(t)).collect::<Vec<_>>(), x.tests.is_empty().then(|| kit::hint(&tr!("review-no-required-tests-add")))];
    let e = kit::entry("", &tr!("review-test-name-for-example"));
    e.update_property(&[gtk::accessible::Property::Label(&tr!(
        "review-add-required-test",
        name = x.name.as_str()
    ))]);
    let id = x.id.clone();
    let own = e.clone();
    let add = Rc::new(move || {
        let name = own.text().trim().to_owned();
        if !name.is_empty() {
            app().send("requireTest", json!({ "role": id, "name": name }));
        }
    });
    let act = add.clone();
    e.connect_activate(move |_| act());
    e.set_hexpand(true);
    all.append(
        &row![8; e, kit::secondary("list-add-symbolic", &tr!("modules-add"), move || add())],
    );
    all.upcast()
}
fn depends(x: &ReviewRole, others: &[(String, String)]) -> gtk::Widget {
    if others.is_empty() {
        return kit::hint(&tr!("review-only-one-role-so")).upcast();
    }
    let all = col![4; kit::hint(&tr!("review-once-ticked-role-starts"))];
    for (id, name) in others {
        let (role, stage) = (x.id.clone(), id.clone());
        all.append(&tick(
            &kit::text(name),
            x.depends_on.contains(id),
            move |on| {
                (
                    "setDependency",
                    json!({ "role": role, "stage": stage, "on": on }),
                )
            },
        ));
    }
    all.upcast()
}
fn sent(x: &ReviewRole) -> gtk::Widget {
    let s = &x.setting;
    let prompt = x.prompt.clone();
    let all = col![8;
    kit::strong(&tr!("review-implementation", provider = kit::provider(&s.provider), model = s.model.as_str())),
    kit::hint(&tr!("review-at-start-gets-work")),
    kit::disclosure(&tr!("review-see-implementation-prompt-will"), move || {
        let own = prompt.clone();
        col![8; kit::ghost("edit-copy-symbolic", &tr!("review-copy-prompt"), move || app().copy_text(&own, &tr!("review-prompt-copied"))),
            kit::mono(&prompt).selectable()].upcast()
    })];
    if s.review_agent == "manual" {
        all.append(&kit::strong(&tr!("review-review-by-hand")));
        all.append(&kit::hint(&tr!("review-you-look-at-delivery")));
        return all.upcast();
    }
    all.append(&kit::strong(&tr!(
        "review-review",
        provider = kit::provider(&s.review_agent),
        reviewModel = s.review_model.as_str()
    )));
    all.append(&kit::hint(&tr!("review-at-review-gets-phase")));
    all.append(&kit::hint(&tr!(if s.review_agent == "codex" {
        "review-looks-at-code-directly"
    } else {
        "review-sees-only-what-s"
    })));
    all.upcast()
}
