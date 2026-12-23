//! Dispatched work: the tasks at the side, and for the open one what stands now, whose turn it is and what the person can do.
//! Its phases and everything recorded about each are below.

mod asks;
mod parts;
mod report;
mod tests;

use crate::app::app;
use crate::model::activity;
use crate::model::host_types::{
    DecisionItem, DecisionsState, MergeView, ProjectState, RevertView, RunningTask, StageView,
    StepsCompare, TaskCard, TaskRequirement, TaskState, TasksState, UsageView,
};
use crate::tr::{data, joined};
use crate::ui::forms::banner;
use crate::ui::keyed::{Item, Keyed, item};
use crate::ui::kit::{self, Area, Entry, LabelExt, go};
use crate::ui::layout;
use crate::ui::sections::Sections;
use crate::ui::tags::Tag;
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::path::Path;
use std::rc::Rc;

pub use parts::show_info;

pub struct Tasks {
    pub root: gtk::Widget,
    split: adw::NavigationSplitView,
    head: Keyed,
    cards: Keyed,
    body: gtk::Stack,
    none: Keyed,
    top: Keyed,
    stages: Keyed,
    tags: Rc<Sections>,
    log: parts::Log,
    picked: RefCell<Option<String>>,
    wanted: RefCell<Option<(String, String)>>,
    subject: RefCell<String>,
    /// What the person has written and not sent, by where they wrote it.
    reasons: RefCell<HashMap<String, String>>,
    verdicts: RefCell<HashMap<String, (Option<String>, String)>>,
    /// The task whose steps are marked on the map, and from which comparison.
    marked: RefCell<Option<(String, String)>>,
    diff_asked: RefCell<Option<String>>,
    tests: RefCell<tests::Asked>,
    seen: RefCell<HashMap<String, String>>,
    /// Where it says what to do now, for a task whose card a first hint can point at.
    pub now: RefCell<gtk::glib::WeakRef<gtk::Widget>>,
    /// What the agent is doing. It changes with every action, and the button to stop it beside it must not.
    doing: RefCell<gtk::glib::WeakRef<gtk::Label>>,
}

fn with<R>(act: impl FnOnce(&Tasks) -> R) -> R {
    act(&app().pages().tasks)
}
pub fn now() -> Option<TaskState> {
    app().host.get("task")
}
/// Acts on the task as it was shown; the service refuses when it has moved on since.
fn run(t: &TaskState, what: Value) -> impl Future<Output = bool> + use<> {
    let seen = json!({ "seen": { "task": t.id, "attempt": t.attempt }, "run": what });
    async move { app().ask("runTask", seen).await }
}
fn who(id: &str) -> String {
    match id {
        "" => String::new(),
        "human" | "manual" | "user" => tr!("tasks-you"),
        "codex" | "claude" | "gemini" => kit::provider(id),
        _ => app()
            .host
            .get::<ProjectState>("project")
            .map_or(id.into(), |p| p.role_name(id)),
    }
}
fn some(s: &Option<String>) -> Option<&str> {
    s.as_deref().filter(|s| !s.is_empty())
}
fn marks(c: &StepsCompare) -> HashMap<String, &'static str> {
    let planned = c.planned.iter().map(|id| {
        (
            id.clone(),
            if c.touched.contains(id) {
                activity::DONE
            } else {
                activity::PLANNED
            },
        )
    });
    planned
        .chain(c.extra.iter().map(|id| (id.clone(), activity::EXTRA)))
        .collect()
}

impl Tasks {
    pub fn new() -> Self {
        let (head, cards, none, top, stages) = (
            Keyed::new(0),
            Keyed::new(4),
            Keyed::new(0),
            Keyed::new(12),
            Keyed::with(row![8]),
        );
        let tags = Sections::new(&["changes"]);
        kit::margins(&cards.root, 4, 10, 16);
        let scroll = kit::scroll(&cards.root);
        scroll.set_vexpand(true);
        let list = col![0; &head.root, scroll];
        let detail = kit::page_body(
            &col![20; &top.root, kit::scroll_code(&stages.root, 0), &tags.root],
            1200,
        );
        none.root.set_valign(gtk::Align::Center);
        let body = gtk::Stack::new();
        body.add_named(&detail, Some("task"));
        body.add_named(&none.root, Some("none"));

        let split = adw::NavigationSplitView::new();
        split.set_min_sidebar_width(270.0);
        split.set_max_sidebar_width(300.0);
        split.set_sidebar(Some(&adw::NavigationPage::new(&list, " ")));
        split.set_content(Some(&adw::NavigationPage::new(&body, " ")));
        let page = adw::BreakpointBin::new();
        page.set_size_request(320, 200);
        page.set_child(Some(&split));
        let narrow = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
            adw::BreakpointConditionLengthType::MaxWidth,
            780.0,
            adw::LengthUnit::Px,
        ));
        narrow.add_setter(&split, "collapsed", Some(&true.to_value()));
        page.add_breakpoint(narrow);
        split.connect_collapsed_notify(|_| kit::later(|| with(Tasks::refresh)));
        Tasks {
            root: page.upcast(),
            split,
            head,
            cards,
            body,
            none,
            top,
            stages,
            tags,
            log: parts::Log::new(),
            picked: Default::default(),
            wanted: Default::default(),
            subject: Default::default(),
            reasons: Default::default(),
            verdicts: Default::default(),
            marked: Default::default(),
            diff_asked: Default::default(),
            tests: Default::default(),
            seen: Default::default(),
            now: Default::default(),
            doing: Default::default(),
        }
    }
    /// Reads the tasks again, and opens the one under way when none is open.
    pub fn opened(&self) {
        go(async {
            let a = app();
            let same = a.project().zip(a.data()).is_some_and(|(p, d)| {
                crate::model::same_path(&p.map, &d.path)
                    && crate::model::same_path(&p.repo, d.repo())
            });
            if !same
                || !a.ask("refreshTasks", Value::Null).await
                || with(|t| t.split.is_collapsed())
                || now().is_some()
            {
                return;
            }
            let first = a.host.get::<TasksState>("tasks").and_then(|t| {
                t.cards
                    .into_iter()
                    .find(|c| matches!(c.group.as_str(), "running" | "waiting"))
            });
            if let Some(c) = first {
                a.ask("openTask", json!({ "id": c.id })).await;
            }
        });
    }
    pub fn toggle(&self, index: usize) -> bool {
        self.body.visible_child_name().as_deref() == Some("task") && self.tags.toggle(index)
    }
    pub fn pick_stage(&self, task: &str, stage: &str) {
        self.split.set_show_content(true);
        match now() {
            Some(t)
                if t.id == task
                    && *self.subject.borrow() == subject(&t)
                    && t.stages.iter().any(|s| s.id == stage) =>
            {
                self.wanted.borrow_mut().take();
                *self.picked.borrow_mut() = Some(stage.into());
                self.refresh();
            }
            _ => *self.wanted.borrow_mut() = Some((task.into(), stage.into())),
        }
    }
    fn stage<'a>(&self, t: &'a TaskState) -> Option<&'a StageView> {
        let find = |id: Option<&str>| t.stages.iter().find(|s| Some(s.id.as_str()) == id);
        find(self.picked.borrow().as_deref())
            .or_else(|| find(t.suggested.as_deref()))
            .or(t.stages.first())
    }

    pub fn refresh(&self) {
        let a = app();
        let (all, task) = (a.host.get::<TasksState>("tasks").unwrap_or_default(), now());
        self.show_list(&all, task.as_ref().map(|t| t.id.as_str()));
        let Some(t) = task else {
            self.subject.borrow_mut().clear();
            self.unmark();
            self.body.set_visible_child_name("none");
            let has = !all.cards.is_empty();
            return self.none.show(vec![item("none", version!(has), move || {
                let (title, more) = if has {
                    ("tasks-pick-task", "tasks-task-s-progress-its")
                } else {
                    ("tasks-no-tasks-yet", "tasks-in-do-list-tick")
                };
                let go = (!has).then(|| {
                    kit::secondary("view-list-symbolic", &tr!("tasks-open-do-list"), || {
                        app().go_to("todo")
                    })
                    .upcast()
                });
                kit::empty("emblem-system-symbolic", &tr!(title), &tr!(more), go, false).upcast()
            })]);
        };
        self.body.set_visible_child_name("task");
        self.show_task(&t);
    }

    // ------------------------------------------------------------ the tasks at the side

    fn show_list(&self, state: &TasksState, open: Option<&str>) {
        let said = match &state.error {
            Some(e) => tr!("tasks-couldn-t-read-tasks", error = e.as_str()),
            None if state.cards.is_empty() => tr!("tasks-project-has-no-tasks"),
            None => tr!("tasks-text", count = state.cards.len()),
        };
        self.head.show(vec![item("head", version!(said), move || {
            let again = kit::icon_button(
                "view-refresh-symbolic",
                &tr!("tasks-read-tasks-again"),
                || app().send("refreshTasks", Value::Null),
            );
            let head = kit::split(&kit::hint(&said), &again);
            kit::margins(&head, 8, 14, 0);
            head.upcast()
        })]);
        let waiting = app()
            .host
            .get::<DecisionsState>("decisions")
            .map_or(vec![], |d| d.items);
        let card_of = |i: &DecisionItem| {
            i.target
                .task
                .as_ref()
                .and_then(|t| state.cards.iter().find(|c| c.id == *t))
        };
        let mut rows: Vec<Item> = Vec::new();
        let mut decided: Vec<&str> = Vec::new();
        for w in &waiting {
            let card = card_of(w);
            if card.is_some_and(|c| decided.contains(&c.id.as_str())) {
                continue;
            }
            if rows.is_empty() {
                let count = waiting.len();
                rows.push(item("decisions", version!(count), move || {
                    let l = kit::strong(&tr!("tasks-waiting-for-you", count = count));
                    kit::margins(&l, 4, 8, 4);
                    l.upcast()
                }));
            }
            match card {
                Some(c) => {
                    decided.push(&c.id);
                    let more = waiting
                        .iter()
                        .filter(|o| o.target.task.as_ref() == Some(&c.id))
                        .count()
                        - 1;
                    rows.push(self.card(c, open, Some((w.clone(), more))));
                }
                None => {
                    let own = w.clone();
                    let d = app().data().map(|d| super::list::serial(&d));
                    rows.push(item(
                        format!("decision:{}", w.key),
                        version!(w, d),
                        move || crate::decisions::list(&[own], || {}).upcast(),
                    ));
                }
            }
        }
        let mut group = "";
        for c in state
            .cards
            .iter()
            .filter(|c| !decided.contains(&c.id.as_str()))
        {
            if c.group != group {
                group = &c.group;
                let name = tr!(match group {
                    "running" => "tasks-in-progress",
                    "waiting" => "tasks-waiting-for-you-2",
                    "closed" => "tasks-finished",
                    _ => "tasks-older-task",
                });
                rows.push(item(format!("group:{group}"), version!(name), move || {
                    let l = kit::hint(&name);
                    kit::margins(&l, 12, 8, 4);
                    l.upcast()
                }));
            }
            rows.push(self.card(c, open, None));
        }
        for w in &state.warnings {
            let own = w.clone();
            rows.push(item(format!("warning:{w}"), "", move || {
                kit::tone("warn", &own).selectable().upcast()
            }));
        }
        self.cards.show(rows);
    }
    fn card(&self, c: &TaskCard, open: Option<&str>, waits: Option<(DecisionItem, usize)>) -> Item {
        let on = open == Some(&c.id);
        let news = {
            let said = format!("{:?}{:?}", c.phase, c.attempt);
            let key = format!("{:?}|{}", app().map(), c.id);
            self.seen
                .borrow_mut()
                .insert(key, said.clone())
                .is_some_and(|before| before != said)
        };
        let own = c.clone();
        item(c.id.clone(), version!(c, on, waits), move || {
            task_card(&own, on, news, waits)
        })
    }

    // ------------------------------------------------------------ the open task

    fn unmark(&self) {
        if self.marked.borrow_mut().take().is_some() {
            activity::set_marks(None);
        }
    }
    fn show_task(&self, t: &TaskState) {
        let subject = subject(t);
        if *self.subject.borrow() != subject {
            *self.subject.borrow_mut() = subject.clone();
            let wanted = self.wanted.borrow_mut().take();
            *self.picked.borrow_mut() = wanted
                .filter(|w| w.0 == t.id && t.stages.iter().any(|s| s.id == w.1))
                .map(|w| w.1);
            self.diff_asked.borrow_mut().take();
            self.log.clear();
            *self.tests.borrow_mut() = Default::default();
        }
        // The marks follow the comparison while it is this task's, and leave with it.
        let compare = t.compare.as_ref().filter(|c| !c.pending);
        let marked = self.marked.borrow().clone();
        if let Some((task, version)) = marked {
            match compare {
                Some(c) if task == t.id && activity::view().marks.is_some() => {
                    let new = version!(c);
                    if new != version {
                        *self.marked.borrow_mut() = Some((task, new));
                        activity::set_marks(Some(marks(c)));
                    }
                }
                _ => self.unmark(),
            }
        }
        let stage = self.stage(t);
        let (report, outside) = (report::has(t), report::outside(t));
        let narrow = self.split.is_collapsed();
        let one = Rc::new((t.clone(), stage.cloned()));
        let mut rows: Vec<Item> = Vec::new();
        let own = one.clone();
        let running = t.running.as_ref().map(|r| &r.id);
        rows.push(item(
            "head",
            version!(
                narrow, t.id, t.title, t.attempt, t.phase, t.tone, t.path, t.legacy, t.merged,
                t.receipt, running
            ),
            move || head(&own.0, narrow),
        ));
        if let Some(r) = &t.revert {
            let (own, r) = (one.clone(), r.clone());
            rows.push(item("revert", version!(subject, r), move || {
                revert(&own.0, &r)
            }));
        }
        if report {
            let own = one.clone();
            let notes: Vec<_> = t
                .stages
                .iter()
                .map(|s| s.delivery.as_ref().map(|d| &d.note))
                .collect();
            let revision = app().guide().map(|g| g.doc.revision.clone());
            let version = version!(
                subject,
                t.stamp,
                t.merged,
                running,
                t.redlines,
                t.changes.as_ref().map(|c| &c.files),
                t.trial_goal,
                notes,
                revision
            );
            rows.push(item("acceptance", version, move || report::report(&own.0)));
        } else if let Some(goal) = some(&t.trial_goal).map(str::to_owned) {
            let own = one.clone();
            rows.push(item(
                "goal",
                version!(subject, goal, t.path, t.base),
                move || report::start(&own.0, &goal),
            ));
        }
        if !t.requirements.is_empty() {
            let origins = t.requirements.clone();
            rows.push(item("origin", version!(t.id, origins), move || {
                origin(&origins)
            }));
        }
        let own = one.clone();
        let mut running = t.running.clone();
        if let Some(r) = &mut running {
            r.current = None;
        }
        let version = version!(
            subject,
            t.next,
            running,
            t.outcome,
            t.merge.is_some(),
            t.receipt,
            t.merged,
            t.accept_blocked,
            t.review_blocked,
            stage.map(|s| (
                &s.id,
                &s.guidance,
                &s.start_blocked,
                &s.expected,
                &s.review_provider,
                &s.provider,
                &s.model,
                &s.reviewer
            )),
            t.legacy,
            t.revert.is_some(),
            t.can_prepare_revert,
            t.phase,
            outside
        );
        rows.push(item("now", version, move || stands(&own.0, own.1.as_ref())));
        if let Some(u) = t.usage.clone().filter(|u| !u.text.is_empty()) {
            rows.push(item("usage", version!(u), move || usage(&u)));
        }
        if let Some(m) = &t.merge {
            let (own, m) = (one.clone(), m.clone());
            rows.push(item("merge", version!(subject, m), move || {
                merge(&own.0, &m)
            }));
        }
        self.top.show(rows);
        if let (Some(r), Some(said)) = (&t.running, self.doing.borrow().upgrade()) {
            said.set_text(&doing_now(r));
        }
        self.show_stages(t, stage);
        self.log.show(t);
        let tags: Vec<Tag> = match stage {
            None => vec![parts::legacy(t)],
            Some(s) => parts::tags(self, t, s),
        };
        self.tags.show(
            &subject,
            tags,
            t.running.is_some().then_some("log"),
            t.trial_goal.is_some(),
        );
        self.ask_for_diff(t);
    }
    /// The changes are read once a run ends, and again after something new is recorded.
    fn ask_for_diff(&self, t: &TaskState) {
        let a = app();
        let key = format!(
            "{}|{:?}",
            self.subject.borrow(),
            t.log.as_ref().and_then(|l| l.rows.first()).map(|r| r.seq)
        );
        if t.changes.is_some()
            || t.running.is_some()
            || !a.host.connected()
            || self.diff_asked.borrow().as_ref() == Some(&key)
        {
            return;
        }
        *self.diff_asked.borrow_mut() = Some(key);
        a.send("taskDiff", Value::Null);
    }

    fn show_stages(&self, t: &TaskState, selected: Option<&StageView>) {
        let mut rows = Vec::new();
        for (i, s) in t.stages.iter().enumerate() {
            if i > 0 {
                rows.push(item(format!("arrow{i}"), "", || {
                    kit::quiet_icon("go-next-symbolic", 12).upcast()
                }));
            }
            let on = selected.is_some_and(|x| x.id == s.id);
            let own = s.clone();
            let version = version!(
                i,
                on,
                s.role,
                s.state,
                s.tone,
                s.provider,
                s.model,
                s.reviewer,
                s.review_provider,
                s.review_model,
                s.usage
            );
            rows.push(item(s.id.clone(), version, move || {
                stage_button(i, &own, on)
            }));
        }
        self.stages.root.set_visible(!rows.is_empty());
        self.stages.show(rows);
    }
    fn pick(&self, stage: &str) {
        *self.picked.borrow_mut() = Some(stage.into());
        if let Some(t) = now() {
            self.show_task(&t);
        }
    }
    fn redraw(&self, t: &TaskState) {
        if let Some(n) = now().filter(|n| n.id == t.id) {
            self.show_task(&n);
        }
    }
}

fn subject(t: &TaskState) -> String {
    format!("{}|{}", t.id, t.attempt)
}

fn task_card(
    c: &TaskCard,
    on: bool,
    news: bool,
    waits: Option<(DecisionItem, usize)>,
) -> gtk::Widget {
    let state = match &c.phase {
        Some(p) => kit::status_pill(c.tone.as_deref().unwrap_or(""), p),
        None => kit::pill("neutral", &tr!("tasks-record-only")),
    };
    let name = match some(&c.title) {
        Some(t) => kit::strong(t),
        None => kit::mono(&c.id),
    }
    .one_line();
    let origin = c.requirements.first().map(|r| {
        let more = if c.requirements.len() > 1 {
            tr!("tasks-text-19", count = c.requirements.len())
        } else {
            String::new()
        };
        tr!("tasks-requirement", goal = r.goal.as_str(), wanted = more)
    });
    let waiting = waits.as_ref().map(|(w, more)| {
        if *more > 0 {
            tr!("tasks-text-2", title = w.title.as_str(), more = *more)
        } else {
            w.title.clone()
        }
    });
    let content = col![4; name, origin.as_ref().map(|o| kit::hint(o).one_line()),
        wrap![state, c.attempt.map(|n| kit::hint(&tr!("tasks-round", n = n)))],
        waits.as_ref().zip(waiting.as_ref()).map(|((w, _), said)| kit::tone(&w.tone, said))];
    let b = gtk::Button::new();
    b.set_child(Some(&content));
    b.add_css_class("flat");
    b.add_css_class("row-button");
    if on {
        b.add_css_class("picked");
    }
    let phase = c.phase.clone().unwrap_or_else(|| tr!("tasks-older-task"));
    let own = origin.map_or(String::new(), |o| format!(" {o}"));
    let mut said = tr!(
        "tasks-text-3",
        id = some(&c.title).unwrap_or(&c.id),
        card = phase,
        origin = own
    );
    if let Some((w, more)) = &waits {
        said += &tr!("tasks-waiting-for-you-3", title = w.title.as_str());
        if *more > 0 {
            said += &tr!("tasks-text-4", more = *more);
        }
    }
    b.update_property(&[gtk::accessible::Property::Label(&said)]);
    let id = c.id.clone();
    b.connect_clicked(move |_| {
        let a = app();
        with(|t| t.split.set_show_content(true));
        if let Some((w, _)) = &waits {
            a.open_decision(w);
        } else if now().is_none_or(|t| t.id != id) {
            a.send("openTask", json!({ "id": id }));
        }
    });
    if news {
        crate::ui::keyed::light(content.upcast_ref());
    }
    b.upcast()
}

fn head(t: &TaskState, narrow: bool) -> gtk::Widget {
    let back = narrow.then(|| {
        kit::icon_button("go-previous-symbolic", &tr!("tasks-back-task-list"), || {
            with(|t| t.split.set_show_content(false))
        })
    });
    let words = wrap![
        kit::title(some(&t.title).unwrap_or(&t.id)),
        kit::status_pill(
            t.tone.as_deref().unwrap_or(""),
            &t.phase.clone().unwrap_or_else(|| tr!("tasks-older-task"))
        ),
        (t.attempt > 0).then(|| kit::hint(&tr!("tasks-round-2", attempt = t.attempt)))
    ];
    words.set_hexpand(true);
    words.set_valign(gtk::Align::Center);
    let editor = kit::icon_button(
        "text-editor-symbolic",
        &tr!("tasks-open-task-worktree-in"),
        || app().send("openEditor", Value::Null),
    );
    let path = t.path.clone();
    let folder = kit::icon_button(
        "folder-open-symbolic",
        &tr!("tasks-open-in-file-explorer"),
        move || {
            if Path::new(&path).is_dir() {
                app().launch_uri(&gtk::gio::File::for_path(&path).uri());
            } else {
                app().message(&tr!("tasks-worktree-folder-no-longer"), true);
            }
        },
    );
    let more = kit::icon_button("view-more-symbolic", &tr!("tasks-more-task-actions"), || {});
    let own = t.clone();
    more.connect_clicked(move |b| {
        let t = Rc::new(own.clone());
        let idle = t.running.is_none();
        let path = t.path.clone();
        let mut all = vec![
            kit::item(
                "edit-copy-symbolic",
                tr!("tasks-copy-worktree-path"),
                move || app().copy_text(&path, &tr!("tasks-worktree-path-copied")),
            ),
            kit::item(
                "dialog-question-symbolic",
                tr!("tasks-task-questions-map-proposals"),
                || super::activity::show_task(),
            ),
        ];
        if t.legacy {
            all.push(kit::item(
                "document-open-recent-symbolic",
                tr!("tasks-past-task-records"),
                || go(parts::info(None)),
            ));
        } else {
            let on = |act: fn(TaskState)| {
                let t = t.clone();
                move || act((*t).clone())
            };
            all.extend([
                kit::item(
                    "mail-forward-symbolic",
                    tr!("tasks-hand-over-phase"),
                    on(|t| go(asks::handoff(t))),
                )
                .when(idle && !t.receipt && !t.merged),
                kit::item(
                    "edit-undo-symbolic",
                    tr!("tasks-send-back-start-new"),
                    on(|t| go(asks::retry(t))),
                )
                .when(idle && !t.merged),
                Entry::Line,
                kit::item(
                    "edit-copy-symbolic",
                    tr!("tasks-copy-task-summary"),
                    on(|t| {
                        go(async move {
                            run(&t, json!({ "action": "export" })).await;
                        })
                    }),
                )
                .when(idle),
                kit::item(
                    "insert-link-symbolic",
                    tr!("tasks-external-tracker-reference"),
                    on(|t| go(asks::board(t))),
                )
                .when(idle),
            ]);
        }
        kit::menu(b, None, all);
    });
    row![8; back, words, row![0; editor, folder, more]].upcast()
}
fn origin(list: &[TaskRequirement]) -> gtk::Widget {
    col![12; list.iter().map(|o| col![4;
        kit::hint(&tr!("tasks-from-requirement-version", version = o.version)),
        kit::inset(&kit::hint(&o.goal).selectable()),
        (!o.items.is_empty()).then(|| kit::hint(&(tr!("tasks-task-does") + &joined(&o.items))))
    ]).collect::<Vec<_>>()]
    .upcast()
}

fn doing_now(r: &RunningTask) -> String {
    r.current.clone().unwrap_or_else(|| {
        tr!(if r.stoppable {
            "tasks-no-new-action-yet"
        } else {
            "tasks-step-quick-runs-end"
        })
    })
}
fn stands(t: &TaskState, s: Option<&StageView>) -> gtk::Widget {
    let (mut tone, mut title, mut hint) = match s {
        Some(s) => (
            s.guidance.tone.clone(),
            s.guidance.title.clone(),
            s.guidance.hint.clone(),
        ),
        None => (
            "neutral".into(),
            tr!("tasks-older-task-2"),
            tr!("tasks-you-can-see-its"),
        ),
    };
    let next = t.next.as_deref().unwrap_or("");
    if report::outside(t) && matches!(next, "review" | "accept" | "merge") {
        (tone, title, hint) = (
            "danger".into(),
            tr!("guide-resolve"),
            tr!("guide-scope-error"),
        );
    }
    let heading = wrap![kit::pill(&tone, &tr!("tasks-now")), kit::strong(&title)];
    heading.set_halign(gtk::Align::Start);
    let plain = t.trial_goal.is_none() && t.revert.is_none() && !report::has(t);
    *app().pages().tasks.now.borrow_mut() = if plain {
        heading.clone().upcast::<gtk::Widget>().downgrade()
    } else {
        Default::default()
    };
    let words = col![4; &heading, kit::hint(&hint)];
    if let Some(r) = &t.running {
        let said = kit::hint(&doing_now(r));
        *app().pages().tasks.doing.borrow_mut() = said.downgrade();
        words.append(&said);
    }
    if let Some(o) = &t.outcome {
        if Some(&o.text) != t.phase.as_ref() {
            words.append(&kit::pill(&o.tone, &o.text));
        }
        if let Some(r) = some(&o.reason) {
            words.append(&kit::text(r).selectable());
        }
    }
    let can = actions(t, s);
    let card = kit::card(&if can.is_empty() {
        words
    } else {
        // The buttons go under the words when there is no room beside them.
        words.set_hexpand(true);
        let b = layout::flow(8, 8);
        for w in can {
            b.append(&w);
        }
        col![12; words, b]
    });
    card.set_accessible_role(gtk::AccessibleRole::Status);
    card.upcast()
}
fn doing(icon: &str, words: &str, t: &TaskState, what: Value) -> gtk::Button {
    let t = t.clone();
    kit::primary_slow(icon, words, move || run(&t, what.clone()))
}
fn actions(t: &TaskState, s: Option<&StageView>) -> Vec<gtk::Widget> {
    let Some(s) = s.filter(|_| t.merge.is_none()) else {
        return vec![];
    };
    if let Some(r) = &t.running {
        if !r.stoppable {
            return vec![];
        }
        let id = t.id.clone();
        let stop = kit::secondary_slow(
            "media-playback-stop-symbolic",
            &tr!(if r.stopping {
                "tasks-stopping"
            } else {
                "tasks-stop-keep-worktree"
            }),
            move || {
                let id = id.clone();
                async move { app().ask("stopTask", json!({ "task": id })).await }
            },
        );
        stop.set_sensitive(!r.stopping);
        return vec![stop.upcast()];
    }
    let open = |icon: &str, words: &str, tag: &'static str, main: bool| -> gtk::Widget {
        let make = if main { kit::primary } else { kit::secondary };
        make(icon, &tr!(words), move || with(|t| t.tags.open(tag))).upcast()
    };
    let again = |words: &str| -> gtk::Widget {
        let t = t.clone();
        kit::primary("edit-undo-symbolic", &tr!(words), move || {
            go(asks::retry(t.clone()))
        })
        .upcast()
    };
    let what = tr!("tasks-review-what-will-be");
    let reviewing = s.expected.as_deref() == Some("review");
    match t.next.as_deref().unwrap_or("") {
        "review" | "accept" | "merge" if report::outside(t) => vec![
            open(
                "text-x-generic-symbolic",
                "tasks-see-phase-s-changes",
                "changes",
                false,
            ),
            again("tasks-send-back-start-new"),
        ],
        "recover" => vec![
            doing(
                "view-refresh-symbolic",
                &tr!("tasks-check-unfinished-runs"),
                t,
                json!({ "action": "recover" }),
            )
            .upcast(),
        ],
        "rework" => vec![again("tasks-start-new-round")],
        "accept" => {
            let own = t.clone();
            let b = kit::primary_slow("text-x-generic-symbolic", &what, move || {
                asks::accept(own.clone())
            });
            vec![kit::blocked(b, t.accept_blocked.as_deref())]
        }
        "merge" | "resolve" => vec![
            doing(
                "text-x-generic-symbolic",
                &what,
                t,
                json!({ "action": "prepareMerge" }),
            )
            .upcast(),
        ],
        "done" => {
            let undo = (t.can_prepare_revert && t.revert.is_none()).then(|| {
                let own = t.clone();
                let b = kit::secondary_slow("edit-undo-symbolic", &tr!("guide-undo"), move || {
                    run(&own, json!({ "action": "prepareRevert" }))
                });
                kit::tip(&b, &tr!("tasks-first-prepares-revert-commit"));
                b.upcast()
            });
            let todo = kit::secondary("view-list-symbolic", &tr!("tasks-open-do-list"), || {
                app().go_to("todo")
            })
            .upcast();
            undo.into_iter().chain([todo]).collect()
        }
        "start" | "review" if s.expected.is_none() && s.start_blocked.is_some() => {
            match t.suggested.as_ref().filter(|n| **n != s.id) {
                Some(next) => {
                    let name = t
                        .stages
                        .iter()
                        .find(|x| x.id == *next)
                        .map_or(next.clone(), |x| x.role.clone());
                    let next = next.clone();
                    vec![
                        kit::secondary(
                            "go-next-symbolic",
                            &tr!("tasks-go", next = name),
                            move || with(|t| t.pick(&next)),
                        )
                        .upcast(),
                    ]
                }
                None => vec![kit::hint(s.start_blocked.as_deref().unwrap_or("")).upcast()],
            }
        }
        "start" | "review" if !reviewing && s.start_blocked.is_none() => {
            let b = doing(
                "media-playback-start-symbolic",
                &tr!("tasks-start", provider = kit::provider(&s.provider)),
                t,
                json!({ "action": "implement", "stage": s.id }),
            );
            kit::tip(
                &b,
                &format!("{} · {} / {}", s.role, kit::provider(&s.provider), s.model),
            );
            vec![b.upcast()]
        }
        "review" if reviewing => {
            let by = s.review_provider.as_deref();
            let auto = (by != Some("manual")).then(|| {
                let b = doing(
                    "security-high-symbolic",
                    &tr!("tasks-start-independent-review"),
                    t,
                    json!({ "action": "review", "stage": s.id }),
                );
                kit::blocked(b, t.review_blocked.as_deref())
            });
            let own = match by {
                None => Some(open(
                    "avatar-default-symbolic",
                    "tasks-review-by-hand",
                    "review",
                    false,
                )),
                Some("manual") => Some(open(
                    "avatar-default-symbolic",
                    "tasks-review-by-hand-2",
                    "review",
                    true,
                )),
                _ => None,
            };
            auto.into_iter().chain(own).collect()
        }
        _ => vec![],
    }
}

fn stage_button(i: usize, s: &StageView, on: bool) -> gtk::Widget {
    let doer = kit::agent_model(&s.provider, &s.model);
    let checker = kit::agent_model(
        s.review_provider.as_deref().unwrap_or(""),
        s.review_model.as_deref().unwrap_or(""),
    );
    let (job, you) = (who(&s.reviewer), tr!("tasks-you"));
    let accepts = if checker.is_empty() {
        None
    } else if checker == you {
        Some(tr!("tasks-review-you"))
    } else if !job.is_empty() && job != you {
        Some(tr!(
            "tasks-review",
            job = data(&job),
            checker = data(&checker)
        ))
    } else {
        Some(tr!("tasks-review-2", checker = data(&checker)))
    };
    let plain = |l: gtk::Label| {
        l.set_wrap(false);
        l
    };
    let b = gtk::Button::new();
    b.set_child(Some(&col![4; row![8; kit::quiet_icon(kit::role_icon(&s.role), 16), plain(kit::strong(&format!("{}  {}", i + 1, s.role)))],
        row![8; kit::pill(&s.tone, &s.state), plain(kit::hint(&doer))], accepts.map(|a| plain(kit::hint(&a)))]));
    b.add_css_class("member");
    if on {
        b.add_css_class("chosen");
    }
    b.set_width_request(168);
    kit::margins(&b, 1, 0, 6);
    let duty = kit::duty(&doer, &job, &checker);
    let used = s
        .usage
        .as_ref()
        .filter(|u| !u.text.is_empty())
        .map(|u| tr!("tasks-phase-s-usage", text = u.text.as_str()));
    kit::tip(
        &b,
        &used.unwrap_or_else(|| tr!("tasks-text-5", role = s.role.as_str(), duty = duty.as_str())),
    );
    b.update_property(&[gtk::accessible::Property::Label(&tr!(
        "tasks-phase",
        role = s.role.as_str(),
        state = s.state.as_str(),
        duty = duty.as_str()
    ))]);
    let id = s.id.clone();
    b.connect_clicked(move |_| with(|t| t.pick(&id)));
    b.upcast()
}
fn usage(u: &UsageView) -> gtk::Widget {
    let b = row![6; kit::quiet_icon("power-profile-performance-symbolic", 14), kit::hint(&tr!("tasks-usage", line = u.line()))];
    kit::tip(&b, if u.line() == u.text { "" } else { &u.text });
    b.upcast()
}

/// A field that must be written before the button can be used, and why it cannot be yet.
fn needs(field: &Area, button: &gtk::Button, missing: &'static str) -> gtk::Label {
    let why = kit::hint("");
    why.set_valign(gtk::Align::Center);
    let (b, w) = (button.clone(), why.clone());
    let check = move |text: String| {
        let ok = !text.trim().is_empty();
        b.set_sensitive(ok);
        w.set_text(&if ok { String::new() } else { tr!(missing) });
    };
    check(field.text());
    field.on_change(check);
    why
}
fn listed(words: String, files: &[String]) -> gtk::Expander {
    let all = files.join("\n");
    kit::disclosure(&words, move || kit::mono(&all).selectable().upcast())
}

fn merge(t: &TaskState, m: &MergeView) -> gtk::Widget {
    let map_only = m.external.is_some() && m.files.is_empty();
    let note = Area::new(t.title.as_deref().unwrap_or(""), "", 64, 200);
    let (title, verb) = match (&m.external, m.files.is_empty()) {
        (Some(_), true) => ("tasks-apply-map-update", "tasks-apply-confirmed-map-update"),
        (Some(_), false) => (
            "tasks-commit-merge-update-external",
            "tasks-commit-merge-update-external",
        ),
        _ => (
            "tasks-commit-fast-forward-merge",
            "tasks-confirm-commit-fast-forward",
        ),
    };
    let (own, m2, said) = (t.clone(), m.clone(), note.clone());
    let confirm = kit::primary_slow("object-select-symbolic", &tr!(verb), move || {
        run(
            &own,
            json!({ "action": "merge", "snapshot": m2.snapshot, "message": said.text().trim(), "external": m2.external.is_some() }),
        )
    });
    let why = needs(&note, &confirm, "tasks-fill-in-message-first");
    let round = kit::hint(&tr!("tasks-round-2", attempt = m.attempt));
    let where_to = if map_only {
        wrap![round, kit::hint(&tr!("tasks-applies-only-confirmed-map"))]
    } else {
        wrap![
            kit::pill(
                "accent",
                &tr!("tasks-target-branch", target = m.target.as_str())
            ),
            round,
            kit::hint(&tr!("tasks-merges-only-what-was"))
        ]
    };
    let external = m.external.as_ref().map(|e| {
        let own = e.clone();
        kit::inset(&col![8; kit::strong(&tr!(if map_only { "tasks-external-map" } else { "tasks-external-map-updated-too" })), kit::mono(&e.target),
            kit::hint(&tr!("tasks-original-backed-up-task")),
            kit::disclosure(&tr!("tasks-see-map-changes"), move || crate::ui::diff::view(&own.diff, own.truncated).upcast())])
    });
    let cancel = kit::secondary_slow(
        "",
        &tr!(if map_only {
            "group-cancel"
        } else {
            "tasks-cancel-merge"
        }),
        || async { app().ask("cancelMerge", Value::Null).await },
    );
    kit::card(&col![12; kit::strong(&tr!(title)), where_to,
        (!m.files.is_empty()).then(|| listed(tr!("tasks-text-17", count = m.files.len()), &m.files)), external,
        kit::area_field(&tr!(if map_only { "tasks-update-note" } else { "tasks-commit-message" }), &note), wrap![confirm, cancel, why]]).upcast()
}
fn revert(t: &TaskState, r: &RevertView) -> gtk::Widget {
    let own = t.clone();
    let cancel = move |words: &str| {
        let t = own.clone();
        kit::secondary_slow("", &tr!(words), move || {
            run(&t, json!({ "action": "cancelRevert" }))
        })
    };
    if !r.ready {
        let all = col![12; kit::strong(&tr!("tasks-revert-merge-2")), banner("danger", &tr!("tasks-can-t-revert-now"), &r.why, None)];
        for c in &r.conflicts {
            all.append(&kit::inset(&col![4; kit::mono(&c.file),
                c.commits.iter().map(|x| kit::hint(&tr!("tasks-text-18", when = x.when.as_str(), subject = x.subject.as_str()))).collect::<Vec<_>>()]));
        }
        if !r.conflicts.is_empty() {
            all.append(&kit::hint(&tr!("tasks-these-files-were-changed")));
        }
        all.append(&report::details(t));
        all.append(&cancel("library-close"));
        return kit::card(&all).upcast();
    }
    let note = Area::new("", &tr!("tasks-for-example-after-release"), 48, 160);
    let (own, form, said) = (t.clone(), r.form.clone(), note.clone());
    let confirm = kit::primary_slow(
        "edit-undo-symbolic",
        &tr!("tasks-confirm-reverting-merge"),
        move || {
            let work = run(
                &own,
                json!({ "action": "revert", "form": form, "message": said.text().trim() }),
            );
            async move {
                let ok = work.await;
                if ok {
                    app().announce(&tr!("tasks-merge-was-reverted"));
                }
                ok
            }
        },
    );
    let why = needs(&note, &confirm, "tasks-write-why-you-re");
    kit::card(&col![12; kit::strong(&tr!("tasks-revert-merge-2")),
        wrap![kit::pill("warn", &tr!("tasks-changes-target-branch")), kit::hint(&tr!("tasks-target-branch", target = r.target.as_str()))],
        kit::text(&tr!(if r.files.is_empty() { "tasks-merge-put-back-before" } else { "tasks-revert-commit-added-on" })),
        (!r.files.is_empty()).then(|| listed(tr!("tasks-put-back", count = r.files.len()), &r.files)),
        r.external.then(|| kit::hint(&tr!("tasks-external-map-also-goes"))),
        (!r.message.is_empty()).then(|| wrap![kit::hint(&tr!("tasks-revert-commit-will-say")), kit::strong(&r.message).selectable()]),
        kit::hint(&tr!("tasks-revert-commit-ordinary-commit")),
        kit::area_field(&tr!("tasks-why-you-re-reverting"), &note), wrap![confirm, cancel("group-cancel"), why]]).upcast()
}
