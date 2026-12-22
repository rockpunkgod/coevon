//! What an agent left for the person on the map: its questions, its proposals, the evidence it attached, and how a review
//! went step by step.

use super::keyed::{Keyed, item};
use super::kit::{self, LabelExt, go, working};
use crate::app::app;
use crate::json::Take;
use crate::model::activity::{self, ActivityEvent, MapDifference, ProposalItem, StepJudgment, TaskActivity, strings, text};
use crate::model::host_types::task_name;
use crate::model::map::{Basket, MapData};
use crate::tr::{data, joined};
use crate::{col, engine, row, tr, version, wrap};
use gtk::Align;
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::path::{Component, Path};
use std::pin::Pin;
use std::rc::Rc;

pub fn say(note: &gtk::Label, words: &str, problem: bool) {
    note.set_text(words);
    for (class, on) in [("error", problem), ("dim-label", !problem)] {
        if on { note.add_css_class(class) } else { note.remove_css_class(class) }
    }
    note.set_visible(!words.is_empty());
    if !words.is_empty() {
        app().announce(words);
    }
}
fn note() -> gtk::Label {
    let l = kit::hint("").selectable();
    l.set_visible(false);
    l
}
fn who(e: &ActivityEvent) -> String {
    if e.self_report {
        tr!("panels-agent-says", agent = e.agent.as_str())
    } else if e.agent == "human" {
        tr!("tasks-you")
    } else {
        e.agent.clone()
    }
}
fn of_task(task: Option<&TaskActivity>) -> String {
    task.map_or(String::new(), |t| tr!("panels-task", of = data(&task_name(&t.id))))
}
pub fn when(at: &str) -> String {
    crate::tr::moment(at).map_or(at.into(), crate::tr::when)
}
fn listed(v: &Value, key: &str) -> String {
    joined(strings(v, key).iter().map(|s| data(s)))
}
/// A task keeps a map of its own, so its questions are answered there.
async fn map_of(task: Option<&TaskActivity>) -> Result<Rc<MapData>, String> {
    match task {
        None => app().data().ok_or_else(|| tr!("panels-open-map-first")),
        Some(t) => engine::load(&t.map, Some(&t.repo)).await.map(Rc::new),
    }
}

// ---------------------------------------------------------------- a question

pub fn question(q: &ActivityEvent, task: Option<&TaskActivity>) -> gtk::Widget {
    let steps = strings(&q.data, "steps");
    let head = tr!("panels-asked", who = data(&who(q)), join = listed(&q.data, "steps")) + &of_task(task) + &format!(" · {}", when(&q.at));
    let options = strings(&q.data, "options");
    let first = gtk::CheckButton::new();
    let choices: Vec<gtk::CheckButton> = options.iter().map(|o| {
        let c = gtk::CheckButton::new();
        c.set_child(Some(&kit::text(o)));
        c.set_group(Some(&first));
        c
    }).collect();
    let own = kit::Area::new("", &tr!(if options.is_empty() { "panels-write-answer" } else { "panels-or-write-your-own" }), 56, 160);
    let note = note();
    let submit = gtk::Button::with_label(&tr!("panels-answer-write-into-map"));
    submit.set_halign(Align::Start);
    submit.set_sensitive(false);
    let picked = {
        let choices = choices.clone();
        move || choices.iter().position(|c| c.is_active())
    };
    // An answer in the person's own words wins over an option picked before it.
    let check: Rc<dyn Fn()> = Rc::new({
        let (own, submit, picked, note) = (own.clone(), submit.clone(), picked.clone(), note.clone());
        move || {
            let written = !own.text().trim().is_empty();
            submit.set_sensitive(written || picked().is_some());
            let both = written && picked().is_some();
            say(&note, &if both { tr!("panels-you-picked-option-also") } else { String::new() }, false);
        }
    });
    own.on_change({
        let (check, first) = (check.clone(), first.clone());
        move |words| {
            if !words.trim().is_empty() {
                first.set_active(true);
            }
            check();
        }
    });
    for c in &choices {
        let check = check.clone();
        c.connect_toggled(move |c| {
            if c.is_active() {
                check();
            }
        });
    }
    let panel = col![8; kit::hint(&head), kit::strong(text(&q.data, "question")).selectable(), choices.clone(), &own, &submit, &note];
    let (q, task) = (q.clone(), task.cloned());
    submit.connect_clicked(move |b| {
        let words = own.text().trim().to_owned();
        let answer = if words.is_empty() { picked().map(|i| options[i].clone()).unwrap_or_default() } else { words };
        if answer.is_empty() {
            say(&note, &tr!("panels-pick-option-first-or"), true);
            return;
        }
        let (q, task, note, own, choices, steps) = (q.clone(), task.clone(), note.clone(), own.clone(), choices.clone(), steps.clone());
        let enable = move |on: bool| {
            own.view.set_sensitive(on);
            choices.iter().for_each(|c| c.set_sensitive(on));
        };
        go(working(b.clone(), {
            let b = b.clone();
            async move {
                enable(false);
                say(&note, &tr!("panels-writing-map-history"), false);
                let done = async {
                    let map = map_of(task.as_ref()).await?;
                    engine::answer(&map, &q, &answer).await
                }.await;
                match done {
                    Err(e) => {
                        enable(true);
                        say(&note, &(tr!("panels-not-written-map") + &e), true);
                        false
                    }
                    Ok(_) => {
                        b.set_visible(false);
                        let place = task.as_ref().map_or(tr!("panels-map-history"), |t| tr!("panels-map-history-task", of = task_name(&t.id)));
                        let said = tr!("panels-written-from-now-on", where = place, answer = answer, join = joined(&steps));
                        say(&note, &said, false);
                        let a = app();
                        a.message(&said, false);
                        a.pages().details.tell("details-answer-sent", &steps, &said);
                        if task.is_none() {
                            a.reload(false).await;
                        }
                        a.activity_soon();
                        true
                    }
                }
            }
        }));
    });
    panel.upcast()
}

// ---------------------------------------------------------------- a proposal

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).map(Into::into).collect()
}
struct Form {
    root: gtk::Box,
    read: Box<dyn Fn() -> ProposalItem>,
}
enum Input {
    Line(gtk::Entry),
    Area(kit::Area),
}
impl Input {
    fn text(&self) -> String {
        match self {
            Input::Line(e) => e.text().trim().into(),
            Input::Area(a) => a.text().trim().into(),
        }
    }
}
/// The fields an operation has: its key in the map's file, what it is called, how it is written ("" one line, "~" several
/// lines, "[" a list, one entry on each line), and whether it may be left out.
fn fields_of(op: &str) -> &'static [(&'static str, &'static str, &'static str, bool)] {
    match op {
        "add_step" => &[("stage", "panels-stage-stage", "", false), ("id", "panels-step-id-id", "", false), ("title", "panels-title-title", "", false),
            ("what", "panels-what-does-what", "~", false), ("code", "panels-code-locations-one-per", "[", false),
            ("modules", "panels-modules-involved-optional-one", "[", true)],
        "add_module" => &[("id", "panels-module-id-id", "", false), ("name", "panels-name-name", "", false), ("kind", "panels-kind-optional-kind", "", true),
            ("group", "panels-group-optional-group", "", true), ("what", "panels-what-does-optional-what", "~", true),
            ("code", "panels-code-locations-optional-one", "[", true), ("via", "panels-via-modules-optional-one", "[", true)],
        "retire" => &[("id", "panels-step-id-retire-id", "", false), ("destination", "panels-moved-destination", "", false)],
        _ => &[("from", "panels-from-from", "", false), ("to", "panels-text", "", false), ("label", "panels-label-label", "", true)],
    }
}
fn form(of: &ProposalItem) -> Form {
    let op = of.op.clone();
    let root = col![8];
    let key = kit::entry(&of.key, "");
    root.append(&kit::field(&tr!("panels-difference-key-key"), &key));
    let flow = !matches!(op.as_str(), "add_step" | "add_module" | "retire");
    let group = Rc::new(RefCell::new(Some(of.field("group").unwrap_or("links").to_owned()).filter(|g| g != "").unwrap_or("links".into())));
    let area = |label: &str, value: &str, mono: bool| {
        let a = kit::Area::new(value, "", 52, 140);
        if mono {
            a.view.set_monospace(true);
        }
        a.view.update_property(&[gtk::accessible::Property::Label(label)]);
        a
    };
    let remove = gtk::CheckButton::with_label(&tr!("panels-remove-existing-flow-remove"));
    remove.set_active(of.flag("remove"));
    let mut to: Option<gtk::Widget> = None;
    let mut inputs = Vec::new();
    let kinds = if flow {
        let groups = ["links", "loops", "handoff"].map(|g| (g.to_owned(), g.to_owned()));
        let own = group.clone();
        let c = kit::choice(&groups, &group.borrow(), move |v| *own.borrow_mut() = v);
        root.append(&kit::field(&tr!("panels-kind-flow-group"), &c));
        Some(c)
    } else {
        None
    };
    for (name, label, shape, optional) in fields_of(&op) {
        let value = match *name {
            "id" => of.id.clone().unwrap_or_default(),
            "code" => of.code.clone().unwrap_or_default().join("\n"),
            _ if *shape == "[" => of.list(name).join("\n"),
            _ => of.field(name).unwrap_or("").into(),
        };
        let label = tr!(*label);
        let (widget, input) = if shape.is_empty() {
            let e = kit::entry(&value, "");
            (kit::field(&label, &e), Input::Line(e))
        } else {
            let a = area(&label, &value, *shape == "[");
            (col![4; kit::hint(&label), &a], Input::Area(a))
        };
        root.append(&widget);
        if flow && *name == "to" {
            to = Some(widget.upcast());
        }
        inputs.push((*name, *shape, *optional, input));
    }
    if let Some(c) = kinds {
        root.append(&remove);
        // A handoff only has words, no second end.
        let sync = {
            let (group, remove) = (group.clone(), remove.clone());
            move || {
                let both = *group.borrow() != "handoff";
                remove.set_visible(both);
                if let Some(to) = &to {
                    to.set_visible(both);
                }
            }
        };
        sync();
        c.connect_selected_notify(move |_| sync());
    }
    let deps_label = tr!("panels-keys-differences-depends-on");
    let deps = area(&deps_label, &of.list("depends_on").join("\n"), true);
    kit::Kid::put(col![4; kit::hint(&deps_label), &deps], &root);
    let read = move || {
        let mut next = ProposalItem::new(&key.text(), if flow { "flow" } else { &op });
        let handoff = flow && *group.borrow() == "handoff";
        if flow {
            next.fields.insert("group".into(), json!(*group.borrow()));
        }
        for (name, shape, optional, input) in &inputs {
            let value = input.text();
            match *name {
                "id" => next.id = Some(value),
                "code" => next.code = Some(lines(&value)).filter(|c| !optional || !c.is_empty()),
                "to" if handoff => {}
                _ if *optional && value.is_empty() && !(handoff && *name == "label") => {}
                _ => {
                    next.fields.insert((*name).into(), if *shape == "[" { json!(lines(&value)) } else { json!(value) });
                }
            }
        }
        if flow && !handoff && remove.is_active() {
            next.fields.insert("remove".into(), json!(true));
        }
        let deps = lines(&deps.text());
        if !deps.is_empty() {
            next.fields.insert("depends_on".into(), json!(deps));
        }
        next
    };
    Form { root, read: Box::new(read) }
}
fn pretty(i: &ProposalItem) -> String {
    serde_json::to_string_pretty(&i.json()).unwrap_or_default()
}
fn parse(words: &str) -> Result<ProposalItem, String> {
    let v: Value = serde_json::from_str(words).map_err(|e| e.to_string())?;
    if v.is_object() { Ok(ProposalItem::take(v)) } else { Err(tr!("panels-entry-empty")) }
}
/// One entry, as a form or as it stands in the map's file.
fn editor(of: &ProposalItem, apply: impl Fn(ProposalItem) + 'static, fail: impl Fn(String) + Clone + 'static) -> gtk::Box {
    let as_json = Rc::new(Cell::new(of.needs_json()));
    let shown = Rc::new(RefCell::new((!as_json.get()).then(|| form(of))));
    let place = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let words = kit::Area::new(&pretty(of), "", 96, 260);
    words.view.set_monospace(true);
    words.view.set_direction(gtk::TextDirection::Ltr);
    words.view.update_property(&[gtk::accessible::Property::Label(&tr!("panels-edit-json"))]);
    let mode = gtk::Button::new();
    let sync = {
        let (as_json, shown, place, words, mode) = (as_json.clone(), shown.clone(), place.clone(), words.clone(), mode.clone());
        move || {
            kit::clear(&place);
            match shown.borrow().as_ref().filter(|_| !as_json.get()) {
                Some(f) => place.append(&f.root),
                None => place.append(&words.root),
            }
            mode.set_label(&tr!(if as_json.get() { "panels-edit-as-form" } else { "panels-edit-json" }));
        }
    };
    sync();
    mode.connect_clicked({
        let (as_json, shown, words, fail) = (as_json.clone(), shown.clone(), words.clone(), fail.clone());
        move |_| {
            if as_json.get() {
                match parse(&words.text()) {
                    Err(e) => return fail(tr!("panels-json-can-t-be", message = e)),
                    Ok(i) if i.needs_json() => return fail(tr!("panels-entry-has-undefined-operation")),
                    Ok(i) => *shown.borrow_mut() = Some(form(&i)),
                }
            } else if let Some(f) = &*shown.borrow() {
                words.set_text(&pretty(&(f.read)()));
            }
            as_json.set(!as_json.get());
            sync();
        }
    });
    let use_it = kit::primary("", &tr!("panels-use-entry"), move || {
        let read = shown.borrow().as_ref().filter(|_| !as_json.get()).map(|f| (f.read)());
        match read.map_or_else(|| parse(&words.text()), Ok) {
            Ok(i) => apply(i),
            Err(e) => fail(tr!("panels-entry-can-t-be", message = e)),
        }
    });
    col![8; place, row![8; use_it, mode]]
}

pub type Submit = Rc<dyn Fn(bool, Vec<ProposalItem>) -> Pin<Box<dyn Future<Output = bool>>>>;

struct Proposal {
    p: ActivityEvent,
    task: Option<TaskActivity>,
    submit: Option<Submit>,
    /// The map it would change; a task's own is read first.
    target: RefCell<Option<Rc<MapData>>>,
    failed: RefCell<Option<String>>,
    list: Keyed,
    problems: gtk::Label,
    note: gtk::Label,
    approve: gtk::Button,
    reject: gtk::Button,
    reset: gtk::Button,
    done: Cell<bool>,
    busy: Cell<bool>,
    editing: Cell<Option<usize>>,
    edits: Cell<u32>,
}
impl Proposal {
    fn items(&self) -> Vec<ProposalItem> {
        activity::proposal_items(&self.p)
    }
    fn check(&self) {
        let issues = match &*self.target.borrow() {
            Some(d) => activity::validate(d, &self.items()),
            None => vec![self.failed.borrow().clone().unwrap_or_else(|| tr!("panels-reading-map-proposal-s"))],
        };
        let free = !self.done.get() && !self.busy.get();
        let why = if issues.is_empty() { String::new() } else { tr!("panels-can-t-approve") + &issues.join(&tr!("assembly-warning-sep")) };
        self.problems.set_text(&why);
        self.problems.set_visible(!issues.is_empty() && !self.done.get());
        self.approve.set_sensitive(free && issues.is_empty());
        self.reject.set_sensitive(free);
        self.reset.set_visible(!self.done.get() && activity::view().drafts.contains_key(&self.p.id));
        self.reset.set_sensitive(free);
    }
    fn change(self: &Rc<Self>, items: Option<Vec<ProposalItem>>, said: &str) {
        self.editing.set(None);
        self.edits.set(self.edits.get() + 1);
        activity::set_draft(&self.p.id, items);
        say(&self.note, said, false);
        self.render();
    }
    fn render(self: &Rc<Self>) {
        let items = self.items();
        if items.is_empty() {
            self.list.show(vec![item("", version!(), || kit::hint(&tr!("panels-every-difference-has-been")).upcast())]);
        } else {
            let (done, editing, edits) = (self.done.get(), self.editing.get(), self.edits.get());
            self.list.show(items.into_iter().enumerate().map(|(n, i)| {
                let open = editing == Some(n);
                let own = self.clone();
                item(n.to_string(), version!(i, done, open, edits), move || own.entry(n, i, open, done).upcast())
            }).collect());
        }
        self.check();
    }
    fn entry(self: &Rc<Self>, n: usize, i: ProposalItem, open: bool, done: bool) -> gtk::Box {
        let words = kit::text(&tr!("panels-text-2", key = i.key.as_str(), describe = i.describe())).selectable();
        let detail = Some(i.detail()).filter(|d| !d.is_empty()).map(|d| kit::hint(&d).selectable());
        let own = self.clone();
        let edit = kit::ghost("", &tr!("panels-edit"), move || {
            own.editing.set((!open).then_some(n));
            own.render();
        });
        kit::tip(&edit, &tr!("panels-edit-entry"));
        let own = self.clone();
        let drop = kit::ghost("", &tr!("panels-delete"), move || {
            let mut items = own.items();
            if n < items.len() {
                items.remove(n);
                own.change(Some(items), &tr!("panels-one-entry-taken-out"));
            }
        });
        kit::tip(&drop, &tr!("panels-take-entry-out-proposal"));
        edit.set_sensitive(!done);
        drop.set_sensitive(!done);
        let editor = open.then(|| {
            let (own, note) = (self.clone(), self.note.clone());
            editor(&i, move |next| {
                let mut items = own.items();
                if n < items.len() {
                    items[n] = next;
                    own.change(Some(items), &tr!("panels-entry-edited-dashed-lines", index = n + 1));
                }
            }, move |e| say(&note, &tr!("panels-entry", index = n + 1, err = e), true))
        });
        col![4; kit::split(&col![4; words, detail], &row![0; edit, drop]), editor]
    }
    async fn review(self: Rc<Self>, yes: bool) -> bool {
        self.busy.set(true);
        self.check();
        say(&self.note, &tr!(if yes { "panels-approving" } else { "panels-rejecting" }), false);
        let items = self.items();
        let ok = match &self.submit {
            Some(submit) => {
                let sent = submit(yes, items).await;
                say(&self.note, &tr!(if sent { "panels-sent-waiting-for-result" } else { "panels-not-sent-what-you" }), !sent);
                sent
            }
            None => {
                let done = async {
                    let own = self.target.borrow().clone();
                    let map = match own {
                        Some(m) => m,
                        None => map_of(self.task.as_ref()).await?,
                    };
                    engine::review_proposal(&map, &self.p, yes, &items).await
                }.await;
                match done {
                    Err(e) => {
                        say(&self.note, &(tr!(if yes { "panels-not-approved" } else { "panels-not-rejected" }) + &e), true);
                        false
                    }
                    Ok(baskets) => {
                        self.approved(yes, &baskets, &items).await;
                        true
                    }
                }
            }
        };
        self.busy.set(false);
        self.done.set(self.done.get() || ok);
        self.render();
        ok
    }
    async fn approved(&self, yes: bool, baskets: &[Basket], items: &[ProposalItem]) {
        let a = app();
        if yes && !baskets.is_empty() {
            a.add_baskets(baskets).await;
        }
        let name = text(&self.p.data, "proposal");
        let said = if yes { tr!("panels-approved-proposal-added-do", name = name, count = baskets.len()) } else {
            tr!("panels-rejected-proposal-version-won", name = name)
        };
        // The panel may be gone from the map by the time the person looks.
        self.done.set(true);
        activity::set_draft(&self.p.id, None);
        say(&self.note, &said, false);
        a.message(&said, false);
        a.pages().details.tell("details-proposal-handled", &self.p.related(items), &said);
        a.activity_soon();
    }
}
/// `submit` sends the decision through the background service, for a conversation that belongs to it.
pub fn proposal(p: &ActivityEvent, task: Option<&TaskActivity>, submit: Option<Submit>) -> gtk::Widget {
    let named = |id: &str| gtk::Button::with_label(&tr!(id));
    let own = Rc::new(Proposal {
        p: p.clone(), task: task.cloned(), submit, target: RefCell::new(if task.is_none() { app().data() } else { None }),
        failed: Default::default(), list: Keyed::new(8), problems: kit::tone("danger", ""), note: note(), approve: named("panels-approve"),
        reject: named("panels-reject"), reset: named("panels-restore-original-proposal"), done: Cell::new(false), busy: Cell::new(false),
        editing: Cell::new(None), edits: Cell::new(0),
    });
    let title = tr!("panels-map-difference-proposal", name = data(text(&p.data, "proposal")))
        + &if p.version() > 0 { tr!("panels-version", version = p.version()) } else { String::new() };
    let head = tr!("panels-submitted-on", who = data(&who(p)), join = listed(&p.data, "steps")) + &of_task(task) + &format!(" · {}", when(&p.at));
    for (b, yes) in [(&own.approve, true), (&own.reject, false)] {
        let own = Rc::downgrade(&own);
        b.connect_clicked(move |b| {
            if let Some(own) = own.upgrade() {
                go(working(b.clone(), own.review(yes)));
            }
        });
    }
    let panel = col![8; kit::strong(&title), kit::hint(&head), &own.list.root, &own.problems, wrap![&own.approve, &own.reject, &own.reset], &own.note];
    let keep = own.clone();
    own.reset.connect_clicked({
        let own = Rc::downgrade(&own);
        move |_| {
            if let Some(own) = own.upgrade() {
                own.change(None, &tr!("panels-proposal-s-original-content"));
            }
        }
    });
    own.render();
    if own.target.borrow().is_none() {
        go(async move {
            match map_of(own.task.as_ref()).await {
                Ok(d) => *own.target.borrow_mut() = Some(d),
                Err(e) => {
                    let said = tr!("panels-can-t-read-map") + &e;
                    say(&own.note, &said, true);
                    *own.failed.borrow_mut() = Some(said);
                }
            }
            own.check();
        });
    }
    // The buttons lead back to the proposal, which lives as long as its panel does.
    let keep = RefCell::new(Some(keep));
    panel.connect_destroy(move |_| {
        keep.borrow_mut().take();
    });
    panel.upcast()
}

// ---------------------------------------------------------------- evidence

pub const FORMATS: [(&str, &str); 4] =
    [("log", "panels-log"), ("trace", "panels-call-trace"), ("serial", "panels-serial"), ("can", "panels-can-capture")];
pub fn format_label(key: &str) -> String {
    FORMATS.iter().find(|f| f.0.eq_ignore_ascii_case(key)).map_or(key.into(), |f| tr!(f.1))
}
/// A file as the engine names it: inside the repository, from its top.
pub fn relative(map: &MapData, input: &str) -> Result<String, String> {
    let words = input.trim().trim_matches('"');
    if words.is_empty() {
        return Err(tr!("panels-write-file-path-first"));
    }
    let path = Path::new(words);
    let inside = if path.is_absolute() {
        path.strip_prefix(map.repo()).map_err(|_| tr!("panels-file-must-be-in", repo = map.repo()))?
    } else {
        path
    };
    if inside.components().any(|c| c == Component::ParentDir) {
        return Err(tr!("panels-path-can-t-contain"));
    }
    let parts: Vec<_> = inside.components().filter(|c| *c != Component::CurDir).map(|c| c.as_os_str().to_string_lossy()).collect();
    if parts.is_empty() { Err(tr!("panels-write-file-path-first")) } else { Ok(parts.join("/")) }
}
pub fn evidence(rows: &[(ActivityEvent, Option<TaskActivity>)]) -> gtk::Widget {
    if rows.is_empty() {
        return kit::hint(&tr!("panels-no-evidence-attached-yet")).upcast();
    }
    let list = col![8];
    for (e, task) in rows {
        let name = kit::text(&format!("{} · {}", format_label(text(&e.data, "format")), text(&e.data, "file"))).one_line();
        let mut said = tr!("panels-from", who = who(e)) + &of_task(task.as_ref()) + &format!(" · {}", when(&e.at));
        if text(&e.data, "commit").is_empty() {
            said += &tr!("panels-not-known-which-commit");
        }
        let words = text(&e.data, "text").to_owned();
        let x = kit::disclosure("", move || kit::scroll_code(&kit::code(&words, false), 320).upcast());
        x.set_label_widget(Some(&col![4; name, kit::hint(&said)]));
        list.append(&x);
    }
    list.upcast()
}
pub fn attach_evidence(module: &str) -> gtk::Widget {
    let path = kit::entry("", &tr!("panels-file-in-workspace-such"));
    let kind = Rc::new(RefCell::new("log".to_owned()));
    let kinds = FORMATS.map(|f| (f.0.to_owned(), tr!(f.1)));
    let own = kind.clone();
    let format = kit::choice(&kinds, "log", move |v| *own.borrow_mut() = v);
    let note = note();
    let (said, input, module) = (note.clone(), path.clone(), module.to_owned());
    let attach = kit::secondary_slow("", &tr!("panels-attach"), move || {
        let (note, path, module, kind) = (said.clone(), input.clone(), module.clone(), kind.borrow().clone());
        async move {
            let a = app();
            let Some(map) = a.data() else {
                say(&note, &tr!("panels-open-map-first"), true);
                return false;
            };
            if !map.is_mod(&module) {
                say(&note, &tr!("panels-map-no-longer-has", module = module), true);
                return false;
            }
            let file = match relative(&map, &path.text()) {
                Ok(f) => f,
                Err(e) => {
                    say(&note, &e, true);
                    return false;
                }
            };
            say(&note, &tr!("panels-attaching"), false);
            let args = crate::args!["--repo", map.repo(), "attach-evidence", "--module", module.as_str(), "--format", kind, "--file", file];
            match engine::query(&map.path, &args).await {
                Ok(_) => {
                    path.set_text("");
                    say(&note, &tr!("panels-attached-refreshing-evidence-list", module = module), false);
                    a.activity_soon();
                    true
                }
                Err(e) => {
                    say(&note, &(tr!("panels-not-attached") + &e), true);
                    false
                }
            }
        }
    });
    attach.set_valign(Align::End);
    col![8; kit::field(&tr!("panels-attach-evidence-file"), &path), row![8; kit::field(&tr!("panels-kind"), &format), attach], note].upcast()
}

// ---------------------------------------------------------------- how a review went

pub fn verdict(result: &str) -> gtk::Label {
    kit::pill(match result {
        "通过" => "success",
        "不通过" => "danger",
        _ => "warn",
    }, &activity::result_label(result))
}
pub fn checks(all: &[StepJudgment], title: Option<&str>) -> gtk::Widget {
    let failed: Vec<&StepJudgment> = all.iter().filter(|c| c.result != "通过").collect();
    let summary = if failed.is_empty() {
        kit::hint(&tr!("panels-text-3", count = all.len()))
    } else {
        let steps = failed.iter().any(|c| !c.key.starts_with("diff/"));
        kit::tone("danger", &(tr!("panels-items-didn-t-pass", count = all.len(), failed = failed.len())
            + &tr!(if steps { "panels-steps-didn-t-pass" } else { "group-drawn-end" })))
    };
    let mut sorted: Vec<&StepJudgment> = all.iter().collect();
    sorted.sort_by_key(|c| match c.result.as_str() {
        "不通过" => 0,
        "无法判定" => 1,
        _ => 2,
    });
    let rows: Vec<gtk::Box> = sorted.into_iter().map(|c| {
        let mark = verdict(&c.result);
        mark.set_valign(Align::Start);
        row![8; mark, col![4; kit::text(&activity::check_label(&c.key)), kit::hint(&c.reason).selectable()]]
    }).collect();
    col![8; title.map(kit::strong), summary, rows].upcast()
}

// ---------------------------------------------------------------- how a task changed the map

pub fn anchor_status(status: &str) -> String {
    match status {
        "changed" => tr!("panels-content-changed"),
        "relocated" => tr!("panels-moved"),
        "missing" => tr!("panels-can-t-be-found"),
        "ambiguous" => tr!("panels-ambiguous-needs-confirming"),
        "unverified" => tr!("tasks-can-t-be-verified"),
        "needs_review" => tr!("panels-needs-another-check"),
        "out_of_scope" => tr!("panels-out-scope"),
        other => other.into(),
    }
}
struct Difference {
    task: TaskActivity,
    body: gtk::Box,
    note: gtk::Label,
    busy: Cell<bool>,
}
impl Difference {
    async fn read(self: Rc<Self>) -> bool {
        self.work(tr!("panels-checking-task-worktree"), String::new(), "panels-couldn-t-read-map", |t| Box::pin(async move {
            let map = engine::load(&t.map, Some(&t.repo)).await?;
            Ok((map, engine::difference(&t.map, &t.repo, &t.base).await?))
        })).await
    }
    async fn classify(self: Rc<Self>, code: String, step: Option<String>) -> bool {
        let (before, after) = match &step {
            None => (tr!("panels-marking-as-not-part", code = code.as_str()), tr!("panels-marked-as-not-part", code = code.as_str())),
            Some(s) => (tr!("panels-adding", code = code.as_str(), step = s.as_str()), tr!("panels-added-s-in-task", step = s.as_str(), code = code.as_str())),
        };
        self.work(before, after, "panels-not-written-task-s", move |t| Box::pin(async move {
            let map = engine::load(&t.map, Some(&t.repo)).await?;
            let now = engine::classify(&t, &map, &code, step.as_deref()).await?;
            Ok((map, now))
        })).await
    }
    async fn work(
        self: &Rc<Self>, before: String, after: String, failed: &str,
        act: impl FnOnce(TaskActivity) -> Pin<Box<dyn Future<Output = Result<(MapData, MapDifference), String>>>>,
    ) -> bool {
        if self.busy.replace(true) {
            return false;
        }
        self.body.set_sensitive(false);
        say(&self.note, &before, false);
        let done = act(self.task.clone()).await;
        self.busy.set(false);
        self.body.set_sensitive(true);
        match done {
            Ok((map, now)) => {
                self.show(&map, &now);
                say(&self.note, &after, false);
                true
            }
            Err(e) => {
                say(&self.note, &(tr!(failed) + &e), true);
                false
            }
        }
    }
    fn show(self: &Rc<Self>, map: &MapData, diff: &MapDifference) {
        kit::clear(&self.body);
        let add = |w: gtk::Label| self.body.append(&w.selectable());
        add(kit::hint(&if diff.anchors.is_empty() { tr!("panels-code-locations-all-still") } else {
            tr!("panels-changed-code-locations", count = diff.anchors.len())
        }));
        for a in &diff.anchors {
            let flags = joined(a.flags.iter().filter_map(|f| Some(tr!(match f.as_str() {
                "body_changed" => "panels-implementation-changed",
                "signature_changed" => "panels-signature-changed",
                "relations_changed" => "panels-calls-changed",
                "moved" => "panels-moved-2",
                _ => return None,
            }))));
            let why: Vec<&str> = [flags.as_str(), &a.reason].into_iter().filter(|s| !s.trim().is_empty()).collect();
            let anchor = a.anchor_id.as_deref().filter(|i| !i.is_empty()).map(|i| format!(" · {i}")).unwrap_or_default();
            let said = tr!("panels-text-4", ownerId = a.owner_id.as_str(), anchorId = anchor, anchorStatus = anchor_status(&a.status));
            let why = if why.is_empty() { String::new() } else { format!(" · {}", why.join(&tr!("assembly-warning-sep"))) };
            add(kit::tone("warn", &(said + &why)));
        }
        if !diff.touched.is_empty() {
            add(kit::hint(&(tr!("panels-steps-modules-changed") + &joined(&diff.touched))));
        }
        if !diff.out_of_scope.is_empty() {
            add(kit::tone("danger", &tr!("panels-out-scope-these-files", join = joined(&diff.out_of_scope))));
        }
        add(kit::hint(&if diff.new_functions.is_empty() { tr!("panels-no-new-functions-off") } else {
            tr!("panels-new-functions-off-map", count = diff.new_functions.len())
        }));
        let stages: Rc<Vec<(String, Vec<(String, String)>)>> = Rc::new(map.stages().iter().filter(|s| !s.nodes.is_empty())
            .map(|s| (format!("{} {}", s.id, s.name), s.nodes.iter().map(|n| (n.id.clone(), n.title.clone())).collect())).collect());
        for code in &diff.new_functions {
            let (own, code2, steps) = (self.clone(), code.clone(), stages.clone());
            let into = kit::menu_button("", &tr!("panels-into-step"), move || {
                steps.iter().map(|(stage, nodes)| kit::Entry::More {
                    text: stage.clone(),
                    items: nodes.iter().map(|(id, title)| {
                        let (own, code, id) = (own.clone(), code2.clone(), id.clone());
                        kit::item("", format!("{id} {title}"), move || {
                            let work = own.clone().classify(code.clone(), Some(id.clone()));
                            go(async move {
                                work.await;
                            });
                        })
                    }).collect(),
                }).collect()
            });
            into.set_sensitive(!stages.is_empty());
            kit::tip(&into, &tr!("panels-write-function-into-chosen"));
            let (own, code2) = (self.clone(), code.clone());
            let outside = kit::ghost_slow("", &tr!("panels-not-part-flow"), move || own.clone().classify(code2.clone(), None));
            kit::tip(&outside, &tr!("panels-mark-as-not-part"));
            kit::Kid::put(col![4; kit::mono(code), row![8; into, outside]], &self.body);
        }
    }
}
pub fn map_difference(task: &TaskActivity) -> gtk::Widget {
    let own = Rc::new(Difference { task: task.clone(), body: col![8], note: note(), busy: Cell::new(false) });
    let again = {
        let own = own.clone();
        kit::ghost_slow("view-refresh-symbolic", &tr!("panels-check-again"), move || own.clone().read())
    };
    kit::tip(&again, &tr!("panels-work-out-again-from"));
    let panel = col![8; kit::split(&kit::strong(&tr!("panels-map-changes")), &again), kit::hint(&tr!("panels-task-s-map-compared")), &own.body, &own.note];
    go(async move {
        own.read().await;
    });
    panel.upcast()
}
