//! Ways into a project: a map drafted from its code, the sample, a map with nothing in it yet; and what a drafted or
//! updated map still asks of the person.

use crate::app::{App, app};
use crate::model::host_types::*;
use crate::model::{file_name, same_path};
use crate::ui::keyed::{self, Item};
use crate::ui::kit::{self, LabelExt, Panel, go};
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use gtk::{Align, glib};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

/// A draft being made, and the panel that shows how far it is.
struct Making {
    asked: Cell<i64>,
    aside: Cell<bool>,
    reading: Cell<bool>,
    stopping: Cell<bool>,
    name: String,
    panel: Panel,
    progress: gtk::Label,
    stop: gtk::Button,
    steps: [Step; 2],
}
struct Step {
    root: gtk::Box,
    sign: adw::Bin,
    words: gtk::Label,
    name: String,
}
impl Step {
    fn new(name: String) -> Self {
        let (sign, words) = (adw::Bin::new(), kit::text(""));
        sign.set_size_request(16, 16);
        let s = Step {
            root: row![12; &sign, &words],
            sign,
            words,
            name,
        };
        s.set("waiting");
        s
    }
    fn set(&self, state: &str) {
        let sign: gtk::Widget = match state {
            "doing" => {
                let s = gtk::Spinner::new();
                s.start();
                s.upcast()
            }
            "done" => kit::icon("object-select-symbolic").upcast(),
            "failed" => kit::icon("window-close-symbolic").upcast(),
            "stopped" => kit::quiet_icon("media-playback-stop-symbolic", 16).upcast(),
            _ => kit::quiet_icon("media-record-symbolic", 8).upcast(),
        };
        self.sign.set_child(Some(&sign));
        let word = tr!(match state {
            "doing" => "tasks-in-progress",
            "done" => "run-done-2",
            "failed" => "entry-didn-t-succeed",
            "stopped" => "entry-stopped-word",
            _ => "run-waiting-2",
        });
        self.words
            .set_text(&tr!("entry-text-2", name = self.name.as_str(), word = word));
        if state == "waiting" {
            self.words.add_css_class("dim-label")
        } else {
            self.words.remove_css_class("dim-label")
        }
    }
}
impl Making {
    fn set_aside(&self, aside: bool) {
        self.aside.set(aside);
        if self.asked.get() > 0 {
            app().send(
                "createMapAside",
                json!({ "asked": self.asked.get(), "aside": aside }),
            );
        }
    }
    fn stop(&self) {
        if !self.reading.get() || self.stopping.replace(true) {
            return;
        }
        self.stop.set_sensitive(false);
        self.progress.set_text(&tr!("entry-stopping"));
        if self.asked.get() > 0 {
            app().send("cancelCreateMap", json!({ "asked": self.asked.get() }));
        }
    }
    fn announce(&self, words: &str) {
        if !self.aside.get() {
            app().announce(words);
        }
    }
}

#[derive(Default)]
pub struct Entry {
    making: RefCell<Option<Rc<Making>>>,
    /// A draft that ended while the person was doing something else, and whether it redrew the map in place.
    result: RefCell<Option<(CreatingState, bool)>>,
    dismissed: Cell<i64>,
    heard: RefCell<Vec<String>>,
    updates: RefCell<Option<Updates>>,
}

/// What came of asking for a map.
enum Made {
    /// The map; true when the project already had one.
    Map(String, bool),
    Stopped,
    /// Why not, and whether trying again can help.
    Failed(String, bool),
}

/// Starts from a code folder: a project with a map opens, one without gets a draft.
pub fn start(folder: Option<String>) {
    go(async move { create(folder, false, None).await });
}

pub fn rebuild() {
    if let Some(project) = app().project() {
        go(async move {
            create_with_source(Some(project.repo.clone()), true, None, Some(project)).await
        });
    }
}

pub async fn create(folder: Option<String>, redraw: bool, retry: Option<i64>) {
    create_with_source(folder, redraw, retry, None).await;
}

async fn create_with_source(
    folder: Option<String>,
    redraw: bool,
    retry: Option<i64>,
    copy_from: Option<ProjectState>,
) {
    let a = app();
    let busy = a.entry.making.borrow().clone();
    if let Some(now) = busy {
        if now.aside.get() {
            beside(folder, redraw).await;
        }
        return;
    }
    let Some(folder) = (match folder {
        Some(f) => Some(f),
        None => a.pick_folder(&tr!("menu-open-project")).await,
    }) else {
        return;
    };
    let mut retry = retry;
    while let Some(asked) = make(&folder, redraw, retry, copy_from.as_ref()).await {
        retry = redraw.then_some(asked);
    }
}

/// While one draft is being made in the background, a project that has a map can still be opened.
async fn beside(folder: Option<String>, redraw: bool) {
    let a = app();
    if redraw {
        a.message(&tr!("calls-map-being-made-for"), true);
        return;
    }
    let Some(repo) = (match folder {
        Some(f) => Some(f),
        None => a.pick_folder(&tr!("menu-open-project")).await,
    }) else {
        return;
    };
    if Path::new(&repo).join("docs/arch-map.json").is_file() {
        a.open_map(&repo, None, false).await;
        return;
    }
    let Some(reply) = a
        .call("createMap", json!({ "repo": repo, "reuseOnly": true }))
        .await
    else {
        return;
    };
    let checkout = reply["repo"].as_str().unwrap_or(&repo).to_owned();
    if let Some(p) = a
        .project()
        .filter(|p| reply["opened"] == true && same_path(&p.repo, &checkout))
    {
        a.open_map(&p.map, Some(&checkout), true).await;
        if a.is_open(&p.map) {
            a.message(&tr!("entry-repository-already-has-map"), false);
        }
    }
}

/// Makes the map and opens it. Returns the draft to try again when the person asks for that.
async fn make(
    folder: &str,
    redraw: bool,
    retry: Option<i64>,
    copy_from: Option<&ProjectState>,
) -> Option<i64> {
    let a = app();
    let inside = Path::new(folder).join("docs/arch-map.json");
    if !redraw && inside.is_file() {
        a.open_map(folder, None, false).await;
        if a.is_open(&inside.to_string_lossy()) {
            a.message(&tr!("entry-repository-already-has-map"), false);
        }
        return None;
    }
    let name = file_name(folder);
    let panel = Panel::new(
        &tr!(if copy_from.is_some() {
            "guide-rebuild-map"
        } else {
            "entry-make-map-for-repository"
        }),
        480,
    );
    let stop = kit::ghost("media-playback-stop-symbolic", &tr!("chat-stop"), || {
        app().entry.stop()
    });
    let aside = kit::secondary("", &tr!("entry-keep-in-background"), {
        let d = panel.dialog.downgrade();
        move || {
            if let Some(d) = d.upgrade() {
                adw::prelude::AdwDialogExt::close(&d);
            }
        }
    });
    panel.button(&stop);
    panel.button(&aside);
    let result = kit::hint("").selectable();
    let making = Rc::new(Making {
        asked: Cell::new(0),
        aside: Cell::new(false),
        reading: Cell::new(true),
        stopping: Cell::new(false),
        name: name.clone(),
        panel: panel.clone(),
        progress: kit::hint(""),
        stop,
        steps: [
            Step::new(tr!("entry-read-code-draft-map")),
            Step::new(tr!("entry-open-map")),
        ],
    });
    let about = if name.is_empty() {
        tr!("menu-open-project-tip")
    } else {
        tr!("entry-repository-reads-code-only", repo = name.as_str())
    };
    for l in [kit::hint(&about), kit::hint(&tr!("entry-can-keep-working"))] {
        panel.body.append(&l);
    }
    panel
        .body
        .append(&col![8; &making.steps[0].root, &making.steps[1].root]);
    panel.body.append(&making.progress);
    panel.body.append(&result);
    let own = Rc::downgrade(&making);
    adw::prelude::AdwDialogExt::connect_closed(&panel.dialog, move |_| {
        if let Some(m) = own.upgrade().filter(|m| m.reading.get()) {
            m.set_aside(true);
            app().refresh();
        }
    });
    *a.entry.making.borrow_mut() = Some(making.clone());
    a.entry.heard.borrow_mut().clear();
    a.present(&panel.dialog);

    making.steps[0].set("doing");
    let made = read(&making, folder, redraw, retry, copy_from).await;
    making.reading.set(false);
    making.progress.set_text("");
    let state: Option<CreatingState> = a
        .host
        .get("creating")
        .filter(|c: &CreatingState| c.asked == making.asked.get());
    making.steps[0].set(match &made {
        Made::Map(..) => "done",
        Made::Stopped => "stopped",
        Made::Failed(..) => "failed",
    });
    if making.aside.get() || state.as_ref().is_some_and(|s| s.aside && !s.opened) {
        if !making.aside.get() {
            panel.close();
        }
        a.entry.making.borrow_mut().take();
        finish_aside(made, state, folder, redraw).await;
        a.refresh();
        return None;
    }

    kit::clear(&panel.buttons);
    let again = Rc::new(Cell::new(false));
    let said = match made {
        Made::Map(map, had) => {
            making.steps[1].set("doing");
            making.announce(&tr!("entry-text", names = tr!("entry-open-map")));
            panel.dialog.set_can_close(false);
            let repo = a
                .project()
                .map(|p| p.repo)
                .unwrap_or_else(|| folder.to_owned());
            a.open_map(&map, Some(&repo), true).await;
            panel.dialog.set_can_close(true);
            let opened = a.is_open(&map);
            making.steps[1].set(if opened { "done" } else { "failed" });
            let summary = state.as_ref().and_then(|s| s.summary.clone());
            let problem = state.and_then(|s| s.problem).filter(|p| !p.is_empty());
            if !opened {
                Some(tr!("entry-map-was-made-but"))
            } else if had {
                let words = tr!("entry-repository-already-has-map");
                a.message(
                    &problem.map_or(words.clone(), |p| format!("{words} {p}")),
                    false,
                );
                None
            } else if let Some(s) = summary {
                say_summary(&s);
                None
            } else {
                let mut why = problem.unwrap_or_else(|| tr!("entry-no-function-in-code"));
                if !why.ends_with(['。', '.']) {
                    why += &tr!("group-drawn-end");
                }
                let mut all = a.entry.heard.borrow().clone();
                all.push(tr!("entry-map-with-no-steps", why = why));
                Some(all.join("\n"))
            }
        }
        Made::Stopped => Some(tr!("entry-stopped-no-map-was")),
        Made::Failed(why, retry) => {
            if retry {
                let (own, d) = (again.clone(), panel.clone());
                panel.button(&kit::primary(
                    "view-refresh-symbolic",
                    &tr!("entry-read-again"),
                    move || {
                        own.set(true);
                        d.close();
                    },
                ));
            }
            let mut all = a.entry.heard.borrow().clone();
            all.push(why);
            Some(all.join("\n"))
        }
    };
    a.entry.making.borrow_mut().take();
    a.refresh();
    let Some(said) = said else {
        panel.close();
        return None;
    };
    result.set_text(&crate::words::error(&said));
    a.announce(&said);
    let d = panel.clone();
    panel.button(&kit::secondary("", &tr!("library-close"), move || {
        d.close()
    }));
    let (tell, closed) = futures_channel::oneshot::channel::<()>();
    let tell = Cell::new(Some(tell));
    adw::prelude::AdwDialogExt::connect_closed(&panel.dialog, move |_| {
        tell.take();
    });
    let _ = closed.await;
    again.get().then(|| making.asked.get())
}

async fn read(
    m: &Making,
    folder: &str,
    redraw: bool,
    retry: Option<i64>,
    copy_from: Option<&ProjectState>,
) -> Made {
    let a = app();
    let failed = |id: &str| Made::Failed(tr!(id), false);
    if !a.host.connected() {
        a.connect().await;
    }
    if m.stopping.get() {
        return Made::Stopped;
    }
    if !a.host.connected() {
        return failed("entry-background-service-isn-t");
    }
    let map_language = a.choices.borrow().map_language.clone();
    let reply = if redraw {
        a.host
            .call(
                "draftFromCode",
                json!({ "aside": m.aside.get(), "retry": retry, "mapLanguage": map_language,
                    "copyFrom": copy_from.map(|p| json!({ "map": p.map, "repo": p.repo })) }),
            )
            .await
    } else {
        a.host
            .call(
                "createMap",
                json!({ "repo": folder, "aside": m.aside.get(), "mapLanguage": map_language }),
            )
            .await
    };
    let reply = match reply {
        Ok(r) => r,
        Err(e) => return Made::Failed(e, false),
    };
    let repo = reply["repo"].as_str().unwrap_or(folder).to_owned();
    let opened = |had: bool| match app()
        .project()
        .filter(|p| !p.map.is_empty() && same_path(&p.repo, &repo))
    {
        Some(p) => Made::Map(p.map, had),
        None => Made::Failed(tr!("entry-map-wasn-t-made-2"), false),
    };
    if reply["opened"] == true {
        return opened(true);
    }
    let asked = reply["asked"].as_i64().unwrap_or(0);
    if asked <= 0 {
        return failed("entry-map-wasn-t-made");
    }
    m.asked.set(asked);
    if m.stopping.get() {
        a.quietly("cancelCreateMap", json!({ "asked": asked }))
            .await;
    }
    if m.aside.get() {
        a.quietly("createMapAside", json!({ "asked": asked, "aside": true }))
            .await;
    }
    let started = crate::tr::now_ms();
    let mut announced = String::new();
    let state = loop {
        let now: Option<CreatingState> = a
            .host
            .get("creating")
            .filter(|c: &CreatingState| c.asked == asked);
        if !a.host.connected() {
            return failed("entry-background-service-disconnected-map");
        }
        match now {
            Some(c) if !matches!(c.state.as_str(), "reading" | "stopping") => break c,
            Some(CreatingState {
                stage: Some(stage), ..
            }) if !m.stopping.get() => {
                let part = tr!(format!("entry-stage-{stage}"));
                let mut words = tr!(
                    "entry-stage-now",
                    stage = part.as_str(),
                    time = kit::since(started)
                );
                if stage == "unreadable" {
                    words += &format!("\n{}", tr!("entry-stage-unreadable-why"));
                }
                m.progress.set_text(&words);
                if part != announced {
                    m.announce(&part);
                    announced = part;
                }
            }
            _ => {}
        }
        glib::timeout_future(Duration::from_millis(250)).await;
    };
    match state.state.as_str() {
        "cancelled" => Made::Stopped,
        "failed" if !state.opened => Made::Failed(
            state
                .problem
                .unwrap_or_else(|| tr!("entry-map-wasn-t-made")),
            state.retry,
        ),
        "failed" => opened(true),
        _ if m.aside.get() || state.aside && !state.opened => {
            Made::Map(state.map.unwrap_or_default(), false)
        }
        _ => opened(false),
    }
}

async fn finish_aside(made: Made, state: Option<CreatingState>, folder: &str, redraw: bool) {
    let a = app();
    let host_map = a.project().map(|p| p.map).unwrap_or_default();
    match (made, state) {
        (Made::Map(map, true), _) => {
            a.open_map(&map, a.project().map(|p| p.repo).as_deref(), true)
                .await;
            if a.is_open(&map) {
                a.message(&tr!("entry-repository-already-has-map"), false);
            }
        }
        (Made::Stopped, _) => a.message(&tr!("entry-stopped-no-map-was"), false),
        (_, Some(state)) if state.map.is_some() => {
            let map = state.map.clone().unwrap_or_default();
            let in_host = state.opened && same_path(&host_map, &map);
            if in_host && a.map().is_none_or(|m| same_path(&m, &map)) {
                a.open_map(&map, Some(state.repo.as_deref().unwrap_or(folder)), true)
                    .await;
                match (&state.summary, &state.problem) {
                    _ if !a.is_open(&map) => a.message(&tr!("entry-map-was-made-but"), true),
                    (Some(s), _) => say_summary(s),
                    (None, Some(p)) => a.message(p, false),
                    _ => {}
                }
                return;
            }
            match a.map().filter(|_| in_host) {
                Some(own) => a.open_in_host(&own).await,
                None => a.read_recent().await,
            }
            let name = state.name.clone().unwrap_or_default();
            a.announce(&match state.state.as_str() {
                "done" => tr!("entry-draft-ready-announce", name = name),
                "empty" => tr!("entry-draft-empty-what", name = name),
                _ => state.problem.clone().unwrap_or_default(),
            });
            *a.entry.result.borrow_mut() = Some((state, redraw));
        }
        (Made::Failed(why, _), _) => a.message(&why, true),
        _ => {}
    }
}

fn say_summary(s: &CreatingSummary) {
    let words = if s.overview {
        tr!("overview-choose-folder")
    } else {
        let share = if s.files > 0 {
            tr!(
                "entry-from-map-you-can",
                files = s.files,
                covered = s.covered
            )
        } else {
            String::new()
        };
        tr!(
            "entry-draft-made-was-worked",
            stages = s.stages,
            steps = s.steps,
            share = share
        )
    };
    app().message(&words, false);
}

impl Entry {
    /// While a draft is being made in view, the service's remarks belong to it.
    pub fn overheard(&self, text: &str) -> bool {
        let here = self
            .making
            .borrow()
            .as_ref()
            .is_some_and(|m| m.reading.get() && !m.aside.get());
        if here {
            self.heard.borrow_mut().push(text.into());
        }
        here
    }
    pub fn forget(&self) {
        self.result.borrow_mut().take();
        self.dismissed.set(0);
    }
    pub fn drafting_aside(&self) -> Option<String> {
        let making = self
            .making
            .borrow()
            .as_ref()
            .filter(|m| m.aside.get() && m.reading.get())
            .map(|m| m.name.clone());
        making.or_else(|| {
            let c: CreatingState = app().host.get("creating")?;
            (c.aside && matches!(c.state.as_str(), "reading" | "stopping"))
                .then(|| c.name.unwrap_or_default())
        })
    }
    /// The draft that belongs on the strip: one going on in the background, or one that ended there.
    pub fn shown_draft(&self) -> Option<CreatingState> {
        let a = app();
        let now: Option<CreatingState> = a.host.get("creating");
        if let Some(c) = now
            .as_ref()
            .filter(|c| c.aside && matches!(c.state.as_str(), "reading" | "stopping"))
        {
            return Some(c.clone());
        }
        let done = self.result.borrow().as_ref().map(|r| r.0.clone())?;
        let current =
            now.is_some_and(|c| c.asked == done.asked) && done.asked != self.dismissed.get();
        let open = done.map.as_ref().is_some_and(|m| a.is_open(m))
            && matches!(done.state.as_str(), "done" | "empty");
        (current && !open).then_some(done)
    }
    pub fn expand(&self) {
        let m = self.making.borrow().clone();
        if let Some(m) = m.filter(|m| m.aside.get() && m.reading.get()) {
            m.set_aside(false);
            app().present(&m.panel.dialog);
            app().refresh();
        }
    }
    pub fn stop(&self) {
        let m = self.making.borrow().clone();
        match m {
            Some(m) => m.stop(),
            None => {
                if let Some(c) = app().host.get::<CreatingState>("creating") {
                    app().send("cancelCreateMap", json!({ "asked": c.asked }));
                }
            }
        }
    }
    pub fn retry(&self) {
        let last = self.result.borrow_mut().take();
        if let Some((c, redraw)) = last {
            let folder = c.source.clone().or(c.repo.clone());
            go(async move { create(folder, redraw, redraw.then_some(c.asked)).await });
        }
    }
    pub async fn open_draft(&self) {
        let Some((c, _)) = self.result.borrow().clone() else {
            return;
        };
        let (a, Some(map)) = (app(), c.map.clone()) else {
            return;
        };
        a.open_map(&map, c.repo.as_deref(), false).await;
        if a.is_open(&map) {
            self.dismiss(c.asked);
            match (&c.summary, &c.problem) {
                (Some(s), _) => say_summary(s),
                (None, Some(p)) => a.message(p, false),
                _ => {}
            }
        }
    }
    pub fn dismiss(&self, asked: i64) {
        self.dismissed.set(asked);
        self.result.borrow_mut().take_if(|r| r.0.asked == asked);
        app().refresh();
    }
}

/// A map of a project too large to draw at once names folders; each opens as a project of its own.
pub fn open_folder(options: Vec<(String, String)>) {
    go(async move {
        let a = app();
        let Some(project) = a.project() else { return };
        if options.is_empty() {
            a.message(&tr!("overview-folder-only"), false);
            return;
        }
        let list = gtk::ListBox::new();
        list.add_css_class("boxed-list");
        for (_, folder) in &options {
            let l = kit::text(folder);
            kit::margins(&l, 8, 12, 8);
            list.append(&l);
        }
        list.select_row(list.row_at_index(0).as_ref());
        if options.len() > 1 {
            let s = kit::scroll(&list);
            s.set_propagate_natural_height(true);
            s.set_max_content_height(320);
            if !a
                .form(
                    &tr!("overview-choose-folder"),
                    "",
                    Some(s.upcast_ref()),
                    &tr!("entry-open-map"),
                    true,
                )
                .await
            {
                return;
            }
        }
        let Some((id, folder)) = list
            .selected_row()
            .and_then(|r| options.get(r.index() as usize))
        else {
            return;
        };
        let asked = json!({ "revision": project.revision, "repo": project.repo, "id": id, "folder": folder });
        if let Some(source) = a
            .call("overviewFolder", asked)
            .await
            .and_then(|r| r["source"].as_str().map(str::to_owned))
        {
            create(Some(source), false, None).await;
        }
    });
}

fn open_sample() {
    go(async {
        let a = app();
        match crate::sample::write() {
            Ok(map) => {
                let map = map.to_string_lossy().into_owned();
                a.open_map(&map, None, false).await;
                if a.is_open(&map) {
                    a.message(&tr!("sample-sample-project-click-try"), false);
                }
            }
            Err(e) => a.message(
                &tr!("sample-sample-project-couldn-t", message = e.to_string()),
                true,
            ),
        }
    });
}

// ---------------------------------------------------------------- in place of the page

fn host_away() -> Option<String> {
    (!app().host.connected()).then(|| tr!("entry-background-service-isn-t-2"))
}
fn centered(w: &impl IsA<gtk::Widget>) {
    w.set_halign(Align::Center);
}

pub fn empty_page() -> Option<Item> {
    let a = app();
    let Some(d) = a.data() else {
        if a.loading.get() {
            return Some(keyed::item("loading", version!(), || {
                let s = gtk::Spinner::new();
                s.set_size_request(32, 32);
                s.start();
                let b = col![12; s, kit::hint(&tr!("changes-reading")).centered()];
                centered(&b);
                b.upcast()
            }));
        }
        let problem = a.problem.borrow().clone();
        return Some(match problem {
            None => keyed::item("start", version!(), || {
                let open = kit::primary("folder-open-symbolic", &tr!("menu-open-project"), || {
                    start(None)
                });
                kit::tip(&open, &tr!("main-pick-folder-with-code"));
                let sample = kit::secondary(
                    "media-playback-start-symbolic",
                    &tr!("main-see-sample-project"),
                    open_sample,
                );
                let file = kit::link(
                    &tr!("main-open-map-file-kept"),
                    crate::window::open_map_file,
                );
                let buttons = row![8; open, sample];
                centered(&buttons);
                centered(&file);
                let b = kit::empty(
                    "coevon-map-symbolic",
                    &tr!("main-start-from-project"),
                    &tr!("main-pick-folder-with-code-2"),
                    None,
                    false,
                );
                buttons.set_margin_top(12);
                b.append(&buttons);
                b.append(&file);
                b.upcast()
            }),
            Some(why) => {
                let map = a.map().unwrap_or_default();
                let name = App::folder_name(&map, a.chosen_repo().as_deref());
                keyed::item("problem", version!(why, map), move || {
                    let b = kit::empty(
                        "dialog-error-symbolic",
                        &tr!("main-map-can-t-be"),
                        &tr!("main-file-wasn-t-changed"),
                        None,
                        false,
                    );
                    let own = map.clone();
                    let which = row![4; kit::hint(&tr!("main-project", folderName = name)), kit::icon_button("edit-copy-symbolic",
                        &tr!("main-copy-map-file-s"), move || app().copy_text(&own, &tr!("main-map-file-location-copied")))];
                    let reason = kit::tone("danger", &tr!("main-reason", problem = why))
                        .selectable()
                        .centered();
                    reason.set_max_width_chars(70);
                    let buttons = row![8; kit::primary("folder-open-symbolic", &tr!("main-open-another-project"), || start(None)),
                        kit::secondary("view-refresh-symbolic", &tr!("menu-reload"), || go(async { app().reload(false).await }))];
                    for w in [
                        which.upcast_ref::<gtk::Widget>(),
                        reason.upcast_ref(),
                        buttons.upcast_ref(),
                    ] {
                        centered(w);
                        b.append(w);
                    }
                    b.upcast()
                })
            }
        });
    };
    if !a.on_map() || d.nodes().next().is_some() {
        return None;
    }
    let state = a.project().and_then(|p| p.map_state);
    let drawing = state
        .as_ref()
        .is_some_and(|s| s.pending.as_deref() == Some("draft"));
    let queued = drawing && in_todo("draft");
    let from_code = state.is_some_and(|s| s.from_code) && (!drawing || queued);
    let away = host_away().filter(|_| !drawing || queued);
    Some(keyed::item(
        "no-steps",
        version!(drawing, queued, from_code, away),
        move || {
            let review = || {
                kit::primary(
                    "checkbox-checked-symbolic",
                    &tr!("todo-review"),
                    review_map_work,
                )
            };
            let draw = || {
                kit::primary_slow(
                    "system-run-symbolic",
                    &tr!("entry-have-agent-draw-map"),
                    draft_by_agent,
                )
            };
            let mut buttons = Vec::new();
            let (title, text) = if from_code {
                buttons.push(kit::primary(
                    "coevon-map-symbolic",
                    &tr!("entry-draft-from-code"),
                    || {
                        go(async {
                            if let Some(p) = app().project() {
                                create(Some(p.repo), true, None).await;
                            }
                        })
                    },
                ));
                buttons.push(if queued {
                    kit::ghost(
                        "checkbox-checked-symbolic",
                        &tr!("todo-review"),
                        review_map_work,
                    )
                } else {
                    kit::ghost_slow(
                        "system-run-symbolic",
                        &tr!("entry-have-agent-draw-map"),
                        draft_by_agent,
                    )
                });
                ("entry-map-has-no-steps", "entry-draft-from-code-or-agent")
            } else if !drawing {
                buttons.push(draw());
                (
                    "entry-map-has-no-steps",
                    "entry-agent-reads-code-architecture",
                )
            } else if queued {
                buttons.push(review());
                (
                    "entry-map-drawing-work-in",
                    "entry-once-you-review-dispatch",
                )
            } else {
                buttons.push(kit::primary(
                    "go-next-symbolic",
                    &tr!("entry-see-progress"),
                    || go_to_map_work("draft"),
                ));
                ("entry-map-being-drawn", "entry-once-agent-finishes-you")
            };
            let b = kit::empty("coevon-map-symbolic", &tr!(title), &tr!(text), None, false);
            for button in buttons {
                button.set_sensitive(away.is_none());
                centered(&button);
                b.append(&button);
            }
            if let Some(why) = &away {
                b.append(&kit::hint(why).centered());
            }
            b.upcast()
        },
    ))
}
fn in_todo(kind: &str) -> bool {
    app().host.get::<TodoState>("todos").is_some_and(|t| {
        t.items
            .iter()
            .any(|i| i.map.as_ref().is_some_and(|m| m.kind == kind))
    })
}
fn go_to_map_work(kind: &str) {
    app().go_to(if in_todo(kind) { "todo" } else { "tasks" });
}
fn review_map_work() {
    app().go_to("todo");
    app().send("prepareReview", json!({ "proposal": null }));
}
async fn draft_by_agent() -> bool {
    let a = app();
    let ok = a.ask("draftMap", Value::Null).await;
    if ok {
        a.message(&tr!("entry-draw-architecture-map-was"), false);
        a.go_to("todo");
    }
    ok
}

// ---------------------------------------------------------------- where map and code disagree

pub fn show_problems(on: &gtk::Button) {
    let a = app();
    let Some(d) = a
        .data()
        .filter(|d| !d.problems().is_empty() || d.doc.resolved.check_incomplete)
    else {
        return;
    };
    let holder: Rc<RefCell<Option<gtk::Popover>>> = Default::default();
    let hide = {
        let holder = holder.clone();
        move || {
            if let Some(p) = holder.borrow_mut().take() {
                p.popdown();
            }
        }
    };
    let list = |most: usize| {
        let all = d.problems();
        let mut text = all
            .iter()
            .take(most)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        if all.len() > most {
            text += &tr!("entry-more", shown = all.len() - most);
        }
        text
    };
    let mono = |text: String| {
        move || kit::scroll_code(&kit::code(&text, true), 240).upcast::<gtk::Widget>()
    };
    let pending = a
        .project()
        .and_then(|p| p.map_state?.pending)
        .unwrap_or_default();
    let away = host_away();
    let content = if d.doc.resolved.check_incomplete {
        let cause = d
            .doc
            .resolved
            .anchors
            .iter()
            .find(|x| x.flags.iter().any(|f| f == "index_unavailable"))
            .map(|x| x.reason.clone());
        let hint = tr!(match cause.as_deref().and_then(|c| c.split(':').next()) {
            Some("SOURCE_CHANGED") => "check-source-changed",
            Some("ENGINE_UNAVAILABLE") => "code-facts-code-reading-component-installed",
            Some("WORKSPACE_MISMATCH") => "code-facts-project-s-code-folder",
            Some("TIMEOUT") => "code-facts-reading-code-timed-out",
            _ => "code-facts-code-couldn-t-be",
        });
        let hide = hide.clone();
        col![12; kit::strong(&tr!("check-incomplete")), kit::hint(&hint), kit::disclosure(&tr!("guide-details"), mono(list(40))),
        kit::secondary("view-refresh-symbolic", &tr!("panels-check-again"), move || {
            hide();
            go(async {
                let a = app();
                a.quietly("refreshRepo", Value::Null).await;
                a.reload(false).await;
            });
        })]
    } else if d.nodes().next().is_none() {
        let act = if pending == "draft" {
            let hide = hide.clone();
            kit::secondary(
                "go-next-symbolic",
                &tr!("entry-map-drawing-work-already"),
                move || {
                    hide();
                    go_to_map_work("draft");
                },
            )
            .upcast()
        } else {
            let hide = hide.clone();
            kit::blocked(
                kit::primary_slow(
                    "system-run-symbolic",
                    &tr!("entry-have-agent-draw-map"),
                    move || {
                        let hide = hide.clone();
                        async move {
                            let ok = draft_by_agent().await;
                            if ok {
                                hide();
                            }
                            ok
                        }
                    },
                ),
                away.as_deref(),
            )
        };
        col![12; kit::strong(&tr!("entry-map-has-no-steps")), kit::hint(&tr!("entry-nothing-fix-yet-have")), act]
    } else {
        let act = if pending == "fix" {
            let hide = hide.clone();
            kit::secondary(
                "go-next-symbolic",
                &tr!("entry-map-fixing-work-already"),
                move || {
                    hide();
                    go_to_map_work("fix");
                },
            )
        } else {
            let hide = hide.clone();
            kit::primary_slow(
                "applications-engineering-symbolic",
                &tr!("entry-have-agent-fix-map"),
                move || {
                    let hide = hide.clone();
                    async move {
                        let a = app();
                        let ok = a.ask("fixMap", Value::Null).await;
                        if ok {
                            hide();
                            a.message(&tr!("entry-update-map-was-added"), false);
                            a.go_to("todo");
                        }
                        ok
                    }
                },
            )
        };
        act.set_sensitive(away.is_none());
        col![12; kit::strong(&tr!("entry-match-code", count = d.problems().len())), kit::hint(&tr!("entry-usually-function-was-renamed")),
            kit::disclosure(&tr!("entry-see-which-ones"), mono(list(40))), act, away.map(|w| kit::hint(&w))]
    };
    content.set_width_request(380);
    kit::margins(&content, 8, 8, 8);
    *holder.borrow_mut() = Some(kit::popover(on, &content));
}

// ---------------------------------------------------------------- above the map: a draft to look over, an update to decide

fn note(
    key: &str,
    version: String,
    icon: &'static str,
    words: gtk::Box,
    buttons: gtk::Box,
) -> Item {
    keyed::item(key, version, move || {
        let i = kit::icon(icon);
        i.set_valign(Align::Start);
        i.set_margin_top(2);
        words.append(&buttons);
        words.set_hexpand(true);
        buttons.set_margin_top(6);
        kit::card(&row![12; i, words]).upcast()
    })
}

pub fn notes(view: &str, below: bool) -> Vec<Item> {
    let a = app();
    let mut out = Vec::new();
    let on = a.host.connected();
    let map_state = a
        .project()
        .and_then(|p| p.map_state)
        .filter(|_| a.data().is_some());
    let update: Option<MapUpdateState> = a.host.get("mapUpdate").filter(|_| a.data().is_some());
    a.entry.show_updates(update.as_ref());
    if let Some(draft) = map_state
        .and_then(|m| m.draft)
        .filter(|_| (view == "flow" || view == "graph" && !below) && empty_page().is_none())
    {
        let c = draft.coverage.clone();
        let mut reach = c
            .as_ref()
            .filter(|c| c.files > 0)
            .map(|c| {
                tr!(
                    "draft-map-s-steps-reach",
                    files = c.files,
                    covered = c.covered,
                    files2 = c.covered * 100 / c.files
                )
            })
            .unwrap_or_default();
        if let Some(c) = c.as_ref().filter(|c| !c.unreadable.is_empty()) {
            let groups = places(&c.unreadable, false).into_iter().map(|(top, all)| {
                tr!(
                    "draft-unreadable-in",
                    top = top.unwrap_or_else(|| tr!("draft-unreadable-root")),
                    count = all.len()
                )
            });
            reach += &tr!("draft-unreadable", count = c.unreadable.len(), where = crate::tr::joined(groups));
        }
        let left = if draft.unreviewed.is_empty() {
            String::new()
        } else {
            tr!("draft-not-reviewed-yet", count = draft.unreviewed.len())
        };
        let words = col![2; kit::strong(&tr!("draft-draft-worked-out-from")), kit::hint(&tr!("draft-open-step-see-its", left = left, reach = reach))];
        let v = version!(draft, on);
        let outside = kit::ghost(
            "dialog-information-symbolic",
            &tr!("draft-where-doesn-t-reach"),
            || {},
        );
        kit::tip(&outside, &tr!("draft-see-which-code-map"));
        outside.connect_clicked(move |b| show_left_out(b, c.as_ref()));
        let improve = kit::secondary_slow(
            "document-edit-symbolic",
            &tr!("draft-have-agent-improve"),
            copy_improve_order,
        );
        kit::tip(&improve, &tr!("draft-copy-order-for-your"));
        let all = kit::secondary("object-select-symbolic", &tr!("draft-all-reviewed"), || {
            go(async { review_draft(&[]).await })
        });
        kit::tip(&all, &tr!("draft-mark-whole-map-as"));
        improve.set_sensitive(on);
        all.set_sensitive(on);
        out.push(note(
            "draft",
            v,
            "dialog-warning-symbolic",
            words,
            wrap![outside, improve, all],
        ));
    }
    let Some(u) = update.filter(|u| {
        (!u.items.is_empty() || u.problem.as_ref().is_some_and(|p| !p.is_empty())) && a.on_map()
    }) else {
        return out;
    };
    let v = version!(u, on);
    if let Some(problem) = u.problem.as_ref().filter(|p| !p.is_empty()) {
        let revision = u.revision.clone();
        let drop = kit::ghost("window-close-symbolic", &tr!("mapupdate-drop"), move || {
            app().send("leaveUpdate", json!({ "keys": [], "revision":revision }))
        });
        kit::tip(&drop, &tr!("mapupdate-delete-map-update-map"));
        drop.set_sensitive(on);
        out.push(note(
            "update",
            v,
            "document-edit-symbolic",
            col![2; kit::strong(&tr!("mapupdate-map-update-agent-handed")), kit::hint(problem)],
            wrap![drop],
        ));
        return out;
    }
    let refused: Vec<&String> = u
        .items
        .iter()
        .filter_map(|i| i.refused.as_ref())
        .filter(|r| !r.is_empty())
        .collect();
    let words = col![2; kit::strong(&tr!("mapupdate-agent-handed-in-map", count = u.items.len())), kit::hint(&tr!("mapupdate-look-before-deciding-which")),
        refused.first().map(|r| kit::tone("warn", &tr!("mapupdate-be-accepted", count = refused.len(), refused = r.as_str())))];
    let (take_revision, leave_revision) = (u.revision.clone(), u.revision.clone());
    let take = kit::secondary_slow(
        "object-select-symbolic",
        &tr!("mapupdate-accept-all"),
        move || decide("takeUpdate", Vec::new(), take_revision.clone()),
    );
    kit::tip(&take, &tr!("mapupdate-accept-every-change"));
    let leave = kit::ghost_slow(
        "window-close-symbolic",
        &tr!("mapupdate-drop-all"),
        move || decide("leaveUpdate", Vec::new(), leave_revision.clone()),
    );
    kit::tip(&leave, &tr!("mapupdate-keep-none-them-map"));
    take.set_sensitive(on);
    leave.set_sensitive(on);
    let see = kit::primary(
        "view-list-symbolic",
        &tr!("mapupdate-go-through-them"),
        || app().entry.open_updates(),
    );
    out.push(note(
        "update",
        v,
        "document-edit-symbolic",
        words,
        wrap![see, take, leave],
    ));
    out
}
pub async fn review_draft(stages: &[String]) {
    let a = app();
    if a.ask("reviewDraft", json!({ "stages": stages })).await {
        a.message(
            &if stages.is_empty() {
                tr!("draft-whole-map-marked-as")
            } else {
                tr!(
                    "draft-stages-marked-as-reviewed",
                    join = crate::tr::joined(stages)
                )
            },
            false,
        );
    }
}
pub async fn copy_improve_order() -> bool {
    let a = app();
    match a.call("improveOrder", Value::Null).await {
        Some(Value::String(order)) => {
            a.copy_text(&order, &tr!("mapupdate-copied-order-for-agent"));
            true
        }
        _ => false,
    }
}

/// Paths by the folder they start in, with the rest of each; no folder for files at the root.
fn places(paths: &[String], folders: bool) -> BTreeMap<Option<String>, Vec<(String, Vec<String>)>> {
    let mut out: BTreeMap<Option<String>, Vec<(String, Vec<String>)>> = BTreeMap::new();
    for path in paths {
        let parts: Vec<String> = path
            .split('/')
            .filter(|p| !p.is_empty())
            .map(Into::into)
            .collect();
        let (top, tail) = match parts.split_first() {
            None => (None, vec![]),
            Some(_) if path == "（仓库根目录）" => (None, vec![]),
            Some(_) if parts.len() == 1 && !folders => (None, parts),
            Some((first, rest)) => (Some(first.clone()), rest.to_vec()),
        };
        let group = out.entry(top).or_default();
        if group.iter().all(|e| e.0 != *path) {
            group.push((path.clone(), tail));
        }
    }
    out
}
/// The end of the path, as long as it takes to tell it from the others in its group.
fn short_name(top: &Option<String>, tail: &[String], group: &[(String, Vec<String>)]) -> String {
    if tail.is_empty() {
        return top.clone().unwrap_or_else(|| tr!("draft-left-root"));
    }
    let end = |t: &[String], n: usize| t[t.len().saturating_sub(n)..].to_vec();
    let mut n = 1;
    while n < tail.len()
        && group
            .iter()
            .any(|o| o.1 != tail && end(&o.1, n) == end(tail, n))
    {
        n += 1;
    }
    end(tail, n).join("/")
}
fn show_left_out(on: &gtk::Button, c: Option<&DraftCoverage>) {
    let list = col![6];
    let c = c.cloned().unwrap_or_default();
    let say = |w: gtk::Label| list.append(&w);
    let head = |w: &str| {
        let l = kit::strong(w);
        l.set_margin_top(4);
        list.append(&l);
    };
    say(kit::hint(&match c.indexed {
        Some(n) => tr!(
            "draft-inventory",
            indexed = n,
            anchored = c.anchored,
            via = c.via_calls
        ),
        None => tr!("draft-reach-counts"),
    }));
    for (label, paths) in [
        ("draft-without-functions", &c.without_functions),
        ("draft-unreached-functions", &c.unreached),
    ] {
        if paths.is_empty() {
            continue;
        }
        head(&tr!(label, count = paths.len()));
        paths.iter().take(8).for_each(|p| say(kit::hint(p)));
        if paths.len() > 8 {
            say(kit::hint(&tr!("drill-brief-more", more = paths.len() - 8)));
        }
    }
    if c.left.is_empty() {
        say(kit::hint(&tr!("draft-map-s-steps-reach-2")));
    } else {
        head(&tr!("draft-files-calls-don-t"));
        let dirs: Vec<String> = c.left.iter().take(8).map(|l| l.dir.clone()).collect();
        for (top, group) in places(&dirs, true) {
            for (path, tail) in &group {
                let name = short_name(&top, tail, &group);
                let label = if tail.is_empty() {
                    name
                } else {
                    tr!(
                        "draft-place",
                        top = top.clone().unwrap_or_else(|| tr!("draft-left-root")),
                        name = name
                    )
                };
                let files = c
                    .left
                    .iter()
                    .find(|l| l.dir == *path)
                    .map_or(0, |l| l.files);
                say(kit::hint(&tr!("draft-text", dir = label, files = files)));
            }
        }
        let shown = c.left.len().min(8) as i32;
        if c.left_dirs > shown {
            say(kit::hint(&tr!(
                "draft-not-listed",
                count = c.left_dirs - shown
            )));
        }
    }
    if !c.aside.is_empty() {
        head(&tr!("draft-not-drawn-into-map"));
        let kinds: Vec<String> = c
            .aside
            .iter()
            .map(|x| {
                let why = match x.why.as_str() {
                    "测试" => tr!("draft-aside-tests"),
                    "示例" => tr!("draft-aside-examples"),
                    "第三方" => tr!("draft-aside-others"),
                    "文档" => tr!("draft-aside-docs"),
                    "生成的" => tr!("draft-aside-generated"),
                    "构建脚本" => tr!("draft-aside-build"),
                    other => other.into(),
                };
                tr!("draft-text-2", why = why, files = x.files)
            })
            .collect();
        say(kit::hint(
            &(kinds.join(&tr!("kit-duty-sep")) + &tr!("group-drawn-end")),
        ));
    }
    if !c.unreadable.is_empty() {
        head(&tr!("draft-unreadable-title"));
        let mut room = 8;
        for (top, group) in places(&c.unreadable, false) {
            let names: Vec<String> = group
                .iter()
                .take(room)
                .map(|e| short_name(&top, &e.1, &group))
                .collect();
            say(kit::strong(&top.unwrap_or_else(|| tr!("draft-left-root"))));
            say(kit::hint(&crate::tr::joined(&names)));
            room -= names.len();
            if room == 0 {
                break;
            }
        }
        say(kit::hint(&tr!("draft-unreadable-why")));
    }
    let last = kit::hint(&tr!("draft-draw-them-in-add"));
    last.set_margin_top(4);
    say(last);
    kit::margins(&list, 8, 8, 8);
    let s = kit::scroll(&list);
    s.set_size_request(360, -1);
    s.set_propagate_natural_height(true);
    s.set_max_content_height(480);
    kit::popover(on, &s);
}

struct Updates {
    panel: Panel,
    list: keyed::Keyed,
    error: gtk::Label,
    all: gtk::Button,
    acted: Cell<bool>,
    revision: Rc<RefCell<Option<String>>>,
}

async fn decide(method: &'static str, keys: Vec<String>, revision: Option<String>) -> bool {
    let a = app();
    let done = a
        .host
        .call(method, json!({ "keys": keys, "revision": revision }))
        .await;
    let open = a.entry.updates.borrow();
    match (&done, open.as_ref()) {
        (Ok(_), Some(u)) => {
            u.acted.set(true);
            u.error.set_visible(false);
        }
        (Err(e), Some(u)) => {
            u.error.set_text(e);
            u.error.set_visible(true);
        }
        (Err(e), None) => a.message(e, true),
        _ => {}
    }
    done.is_ok()
}

impl Entry {
    fn open_updates(&self) {
        let panel = Panel::new(&tr!("mapupdate-map-update"), 720);
        let error = kit::tone("warn", "");
        error.set_visible(false);
        let list = keyed::Keyed::new(12);
        panel.body.append(&error);
        panel.body.append(&list.root);
        let revision = Rc::new(RefCell::new(None::<String>));
        let shown = revision.clone();
        let all = kit::primary_slow(
            "object-select-symbolic",
            &tr!("mapupdate-accept-all"),
            move || decide("takeUpdate", Vec::new(), shown.borrow().clone()),
        );
        panel.button(&all);
        adw::prelude::AdwDialogExt::connect_closed(&panel.dialog, |_| {
            kit::later(|| {
                app().entry.updates.borrow_mut().take();
            });
        });
        app().present(&panel.dialog);
        *self.updates.borrow_mut() = Some(Updates {
            panel,
            list,
            error,
            all,
            acted: Cell::new(false),
            revision,
        });
        app().refresh();
    }
    fn show_updates(&self, update: Option<&MapUpdateState>) {
        let a = app();
        let open = self.updates.borrow();
        let Some(u) = open.as_ref() else { return };
        let items = update.map(|u| u.items.clone()).unwrap_or_default();
        let on = a.host.connected();
        if items.is_empty() {
            let problem = update
                .and_then(|u| u.problem.clone())
                .filter(|p| !p.is_empty());
            let acted = u.acted.get();
            let panel = u.panel.clone();
            drop(open);
            kit::later(move || panel.close());
            match problem {
                Some(p) => a.message(&p, true),
                None => a.message(
                    &tr!(if acted {
                        "mapupdate-all-map-updates-are"
                    } else {
                        "mapupdate-agent-withdrew-map-update"
                    }),
                    false,
                ),
            }
            return;
        }
        let revision = update.and_then(|u| u.revision.clone());
        u.revision.replace(revision.clone());
        u.all.set_sensitive(on);
        u.list.show(
            items
                .into_iter()
                .map(|i| {
                    let revision = revision.clone();
                    keyed::item(i.key.clone(), version!(i, on, revision), move || {
                        update_card(&i, on, revision)
                    })
                })
                .collect(),
        );
    }
}
fn update_card(i: &MapUpdateItem, on: bool, revision: Option<String>) -> gtk::Widget {
    let side = |label: &str, lines: &[String]| {
        let b = col![2; kit::hint(&tr!(label))];
        if lines.is_empty() {
            b.append(&kit::hint(&tr!("mapupdate-none")));
        }
        lines
            .iter()
            .for_each(|l| b.append(&kit::text(l).selectable()));
        b.set_hexpand(true);
        b
    };
    let sides = row![16; side("mapupdate-before", &i.before), side("mapupdate-after", &i.after)];
    sides.set_homogeneous(true);
    let (k1, k2) = (i.key.clone(), i.key.clone());
    let take_revision = revision.clone();
    let take = kit::secondary_slow(
        "object-select-symbolic",
        &tr!("mapupdate-accept"),
        move || decide("takeUpdate", vec![k1.clone()], take_revision.clone()),
    );
    let leave = kit::ghost_slow(
        "window-close-symbolic",
        &tr!("mapupdate-drop-2"),
        move || decide("leaveUpdate", vec![k2.clone()], revision.clone()),
    );
    kit::tip(&take, &tr!("mapupdate-accept-2", title = i.title.as_str()));
    kit::tip(&leave, &tr!("mapupdate-drop-3", title = i.title.as_str()));
    take.set_sensitive(on);
    leave.set_sensitive(on);
    let why = i
        .refused
        .as_ref()
        .filter(|r| !r.is_empty())
        .map(|r| kit::tone("warn", r));
    kit::card(&col![8; kit::strong(&i.title), sides, why, wrap![take, leave]]).upcast()
}

/// The folders behind an item of an overview map: those of one step, or of every step in a stage.
pub fn overview_folders(id: &str) -> Option<Vec<(String, String)>> {
    let a = app();
    let folders = a.project()?.map_state?.overview?;
    let d = a.data()?;
    let ids: Vec<String> = match id.strip_prefix("stage:").and_then(|s| d.stage(s)) {
        Some(s) => s.nodes.iter().map(|n| n.id.clone()).collect(),
        None => vec![id.into()],
    };
    Some(
        ids.iter()
            .flat_map(|i| {
                folders
                    .get(i)
                    .into_iter()
                    .flatten()
                    .map(|f| (i.clone(), f.clone()))
            })
            .collect(),
    )
}
