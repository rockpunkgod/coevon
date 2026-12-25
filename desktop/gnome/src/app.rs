//! What the window is showing and what the person picked. Pages read it from here and ask for changes here, so every page
//! says the same thing; when anything changes, whatever is on screen is told once to look again.

use crate::host::{Event, Host};
use crate::json::Take;
use crate::model::activity::{self, ActivitySnapshot};
use crate::model::guide::Guide;
use crate::model::host_types::*;
use crate::model::map::{Basket, MapData, split_anchor};
use crate::model::state::{MapState, WindowState};
use crate::model::{file_name, full, same_path};
use crate::pages::Pages;
use crate::ui::kit::{self, Timer, go};
use crate::window::Chrome;
use crate::{args, engine, tr};
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use serde_json::{Value, json};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

/// How the window was asked to start, for the command line and for pictures of it.
#[derive(Default, Clone)]
pub struct Launch {
    pub map: Option<String>,
    pub repo: Option<String>,
    pub view: Option<String>,
    pub select: Option<String>,
    pub trace: Option<String>,
    pub agent: bool,
}

#[derive(Default, Clone)]
pub struct Picked {
    pub sel: Vec<String>,
    pub set: HashSet<String>,
    pub focus: Option<String>,
    pub anchor: Option<String>,
    /// "down", "up" or nothing.
    pub trace: String,
    pub traced: HashMap<String, i32>,
    pub matches: Option<HashSet<String>>,
    pub highlight: Option<HashSet<String>>,
}

pub struct App {
    pub gtk: adw::Application,
    pub window: adw::ApplicationWindow,
    pub toasts: adw::ToastOverlay,
    pub host: Rc<Host>,
    pub choices: RefCell<WindowState>,
    pub state: RefCell<MapState>,
    pub picked: RefCell<Picked>,
    pub launch: RefCell<Launch>,
    data: RefCell<Option<Rc<MapData>>>,
    /// The map's file and, where it was chosen apart from it, the code repository.
    opened: RefCell<Option<(String, Option<String>)>>,
    pub view: Cell<&'static str>,
    pub problem: RefCell<Option<String>>,
    pub query: RefCell<String>,
    pub recent: RefCell<Vec<RecentMap>>,
    pub loading: Cell<bool>,
    reading: Cell<u64>,
    first: Cell<bool>,
    new_module: RefCell<Option<String>>,
    host_revision: RefCell<Option<String>>,
    shared: RefCell<Option<String>>,
    last_activity: RefCell<Option<String>>,
    watched: RefCell<(String, Vec<gio::FileMonitor>)>,
    pub lost: RefCell<Option<String>>,
    asking: Cell<bool>,
    panel: RefCell<Option<adw::Dialog>>,
    close_confirmed: Cell<bool>,
    decisions_seen: RefCell<Option<HashSet<String>>>,
    toast: RefCell<Option<adw::Toast>>,
    refreshing: Cell<bool>,
    pages: OnceCell<Pages>,
    chrome: RefCell<Option<Rc<Chrome>>>,
    timers: OnceCell<Timers>,
    pub entry: crate::entry::Entry,
    pub trail: RefCell<crate::group::Trail>,
}
struct Timers {
    reload: Timer,
    save: Timer,
    activity: Timer,
}

thread_local!(static APP: OnceCell<Rc<App>> = const { OnceCell::new() });

pub fn app() -> Rc<App> {
    APP.with(|a| a.get().expect("the window exists before its parts").clone())
}
pub fn motion_choice() -> String {
    APP.with(|a| a.get().map(|a| a.choices.borrow().motion.clone()))
        .unwrap_or_default()
}

pub const VIEWS: [&str; 8] = [
    "guide", "graph", "flow", "modules", "todo", "changes", "tasks", "team",
];

pub fn start(gtk_app: &adw::Application, launch: Launch) {
    if let Some(a) = APP.with(|a| a.get().cloned()) {
        a.window.present();
        if let Some(map) = launch.map {
            go(async move { a.open_map(&map, launch.repo.as_deref(), false).await });
        }
        return;
    }
    let choices = WindowState::load();
    let window = adw::ApplicationWindow::new(gtk_app);
    window.set_default_size(choices.width, choices.height);
    window.set_size_request(420, 420);
    window.set_icon_name(Some("io.github.rockpunkgod.Coevon"));
    if choices.maximized {
        window.maximize();
    }
    let toasts = adw::ToastOverlay::new();
    window.set_content(Some(&toasts));
    let app = Rc::new(App {
        gtk: gtk_app.clone(),
        window,
        toasts,
        host: Default::default(),
        choices: RefCell::new(choices),
        state: Default::default(),
        picked: Default::default(),
        launch: RefCell::new(launch.clone()),
        data: Default::default(),
        opened: Default::default(),
        view: Cell::new("guide"),
        problem: Default::default(),
        query: Default::default(),
        recent: Default::default(),
        loading: Cell::new(false),
        reading: Cell::new(0),
        first: Cell::new(true),
        new_module: Default::default(),
        host_revision: Default::default(),
        shared: Default::default(),
        last_activity: Default::default(),
        watched: Default::default(),
        lost: Default::default(),
        asking: Cell::new(false),
        panel: Default::default(),
        close_confirmed: Cell::new(false),
        decisions_seen: Default::default(),
        toast: Default::default(),
        refreshing: Cell::new(false),
        pages: OnceCell::new(),
        chrome: Default::default(),
        timers: OnceCell::new(),
        entry: Default::default(),
        trail: Default::default(),
    });
    APP.with(|a| a.set(app.clone()).ok().expect("one window"));
    let _ = app.timers.set(Timers {
        reload: Timer::new(450, || go(async { crate::app::app().reload(true).await })),
        save: Timer::new(800, || crate::app::app().save()),
        activity: Timer::new(350, || {
            go(async { crate::app::app().read_activity().await })
        }),
    });
    let _ = app.pages.set(Pages::new());
    app.set_theme();
    app.build();
    app.wire();
    if let Some(v) = &launch.view {
        app.go_to(if v == "diagnose" { "guide" } else { v });
    }
    app.window.present();
    #[cfg(debug_assertions)]
    crate::drive::start();
    go(async move {
        match launch.map {
            Some(map) => app.open_map(&map, launch.repo.as_deref(), false).await,
            None => app.open_last().await,
        }
        if launch.view.as_deref() == Some("diagnose") {
            app.pages().guide.diagnose_when_ready();
        }
    });
}

impl App {
    pub fn pages(&self) -> &Pages {
        self.pages.get().expect("made at start")
    }
    pub fn chrome(&self) -> Rc<Chrome> {
        self.chrome.borrow().clone().expect("made at start")
    }
    pub fn data(&self) -> Option<Rc<MapData>> {
        self.data.borrow().clone()
    }
    pub fn guide(&self) -> Option<Rc<Guide>> {
        self.data()?.features.borrow().clone()
    }
    pub fn map(&self) -> Option<String> {
        self.opened.borrow().as_ref().map(|o| o.0.clone())
    }
    pub fn chosen_repo(&self) -> Option<String> {
        self.opened.borrow().as_ref()?.1.clone()
    }
    pub fn sel(&self) -> Vec<String> {
        self.picked.borrow().sel.clone()
    }
    pub fn has_sel(&self) -> bool {
        !self.picked.borrow().sel.is_empty()
    }
    pub fn on_map(&self) -> bool {
        matches!(self.view.get(), "graph" | "flow" | "modules")
    }
    pub fn strict(&self) -> bool {
        self.host
            .get::<ExtensionsState>("extensions")
            .is_some_and(|e| e.strict)
    }
    pub fn team(&self) -> bool {
        self.host
            .get::<ExtensionsState>("extensions")
            .is_some_and(|e| e.team)
    }
    pub fn project(&self) -> Option<ProjectState> {
        self.host.get("project")
    }
    pub fn views(&self) -> Vec<&'static str> {
        VIEWS[1..]
            .iter()
            .copied()
            .filter(|v| match *v {
                "tasks" => self.strict(),
                "team" => self.team(),
                _ => true,
            })
            .collect()
    }

    /// The window's frame is made again for another language; the pages stay and say their words again.
    fn build(self: &Rc<Self>) {
        gtk::Widget::set_default_direction(if crate::tr::current() == "ar" {
            gtk::TextDirection::Rtl
        } else {
            gtk::TextDirection::Ltr
        });
        if let Some(old) = self.chrome.borrow_mut().take() {
            old.dismantle();
        }
        let chrome = Chrome::new();
        self.toasts.set_child(Some(&chrome.root));
        *self.chrome.borrow_mut() = Some(chrome);
        self.refresh_now();
    }
    pub fn set_language(self: &Rc<Self>, choice: &str) {
        crate::tr::choose(choice);
        self.choices.borrow_mut().language = choice.into();
        self.save_window();
        let own = self.clone();
        let code = crate::tr::current();
        // Built after the menu that asked for it has closed.
        kit::later(move || {
            own.build();
            own.pages().graph.relayout();
            go(async move { own.quietly("setLanguage", json!({ "code": code })).await });
        });
    }
    pub fn set_theme(&self) {
        let asked =
            std::env::var("ARCHMAP_THEME").unwrap_or_else(|_| self.choices.borrow().theme.clone());
        adw::StyleManager::default().set_color_scheme(match asked.as_str() {
            "light" => adw::ColorScheme::ForceLight,
            "dark" => adw::ColorScheme::ForceDark,
            _ => adw::ColorScheme::Default,
        });
    }

    /// Whatever is on screen looks again, once, after everything that changes now has changed.
    pub fn refresh(self: &Rc<Self>) {
        if self.refreshing.replace(true) {
            return;
        }
        let own = self.clone();
        kit::later(move || own.refresh_now());
    }
    fn refresh_now(self: &Rc<Self>) {
        self.refreshing.set(false);
        if let Some(chrome) = self.chrome.borrow().clone() {
            chrome.refresh();
            self.pages().refresh(self.view.get());
            chrome.refresh_pane();
        }
    }

    fn wire(self: &Rc<Self>) {
        let own = self.clone();
        self.host.listen(move |e| own.heard(e));
        activity::on_change(|| app().refresh());
        self.window.connect_is_active_notify(|w| {
            let a = app();
            if w.is_active() && a.map().is_some() {
                a.gtk.withdraw_notification("decisions");
                a.activity_soon();
                go(async move { a.quietly("refreshRepo", Value::Null).await });
            }
        });
        self.window.connect_close_request(|_| {
            let a = app();
            if a.may_close() {
                a.closing()
            } else {
                glib::Propagation::Stop
            }
        });
        let style = adw::StyleManager::default();
        style.connect_dark_notify(|_| app().refresh());
        let show = gio::SimpleAction::new("decisions", None);
        show.connect_activate(|_, _| {
            let a = app();
            a.window.present();
            kit::later(move || a.chrome().show_decisions());
        });
        self.gtk.add_action(&show);
        crate::keys::wire(self);
    }

    // ------------------------------------------------------------ opening

    pub async fn open_map(self: &Rc<Self>, path: &str, repo: Option<&str>, in_host: bool) {
        let mut p = full(path);
        if p.is_dir() {
            p = p.join("docs/arch-map.json");
        }
        let p = p.to_string_lossy().into_owned();
        if self.map().is_some() {
            self.pages().chat.save_draft();
            self.save();
        }
        self.last_activity.borrow_mut().take();
        self.new_module.borrow_mut().take();
        let repo = repo
            .filter(|r| !r.trim().is_empty())
            .map(|r| full(r).to_string_lossy().into_owned());
        *self.opened.borrow_mut() = Some((p.clone(), repo.clone()));
        self.trail.borrow_mut().step(&p, repo.as_deref());
        *self.data.borrow_mut() = None;
        *self.picked.borrow_mut() = Picked::default();
        activity::set_preview(None);
        activity::set_filter(None);
        activity::clear_drafts();
        self.pages().guide.clear();
        let mut state = MapState::load(&p);
        let launch = self.launch.borrow().clone();
        state.details |= launch.agent;
        let first_view = if launch.select.is_some() || launch.trace.is_some() {
            "graph".into()
        } else {
            state.view.clone()
        };
        *self.state.borrow_mut() = state;
        self.first.set(true);
        if launch.view.is_none() {
            self.go_to(&first_view);
        }
        if launch.agent {
            self.chrome().set_tab("chat");
        }
        let load = self.reload(false);
        let host = async {
            if !self.host.connected() {
                self.connect().await;
            } else if in_host {
                *self.host_revision.borrow_mut() = self.project().map(|p| p.revision);
                self.read_recent().await;
            } else {
                self.open_in_host(&p).await;
            }
        };
        both(load, host).await;
        // The file changed meanwhile, so it is being read once more and that reading opens it.
        while self.loading.get() && self.data().is_none() && self.map().as_deref() == Some(&p) {
            glib::timeout_future(Duration::from_millis(50)).await;
        }
        if self.view.get() == "tasks" && self.map().as_deref() == Some(&p) && self.data().is_some()
        {
            self.pages().tasks.opened();
        }
    }
    pub fn is_open(&self, path: &str) -> bool {
        self.data().is_some() && self.map().is_some_and(|m| same_path(&m, path))
    }

    pub async fn reload(self: &Rc<Self>, external: bool) {
        let Some((path, repo)) = self.opened.borrow().clone() else {
            return;
        };
        let mine = self.reading.get() + 1;
        self.reading.set(mine);
        self.loading.set(self.data().is_none());
        self.problem.borrow_mut().take();
        self.refresh();
        let read = engine::load(&path, repo.as_deref()).await;
        if self.reading.get() != mine {
            return;
        }
        self.loading.set(false);
        match read {
            Ok(d) => self.apply(Rc::new(d), external),
            Err(e) if self.data().is_none() => {
                *self.problem.borrow_mut() = Some(e);
                self.refresh();
            }
            Err(e) => self.message(&tr!("main-reading-again-failed-so", message = e), true),
        }
    }

    fn apply(self: &Rc<Self>, d: Rc<MapData>, external: bool) {
        let first = self.first.replace(false);
        let (select, trace) = {
            let mut l = self.launch.borrow_mut();
            (
                l.select.take().filter(|_| first),
                l.trace.take().filter(|_| first),
            )
        };
        // Evidence laid over the code stays with the code it was read from.
        if let Some(old) = self
            .data()
            .filter(|o| o.doc.revision == d.doc.revision && o.path == d.path)
        {
            d.features.replace(old.features.borrow().clone());
            d.signals.replace(old.signals.borrow().clone());
        }
        d.set_display_roles(self.project().as_ref());
        *self.data.borrow_mut() = Some(d.clone());
        self.last_activity.borrow_mut().take();
        self.watch_activity();
        self.activity_soon();
        let before = if first {
            self.state.borrow().sel.clone()
        } else {
            self.sel()
        };
        let mut keep: Vec<String> = before.into_iter().filter(|i| d.has(i)).collect();
        if let Some(s) = &select {
            keep = expand(&d, s);
        }
        if first && keep.is_empty() {
            let start = Some(d.doc.start.clone()).filter(|s| d.has(s));
            let start = start
                .or_else(|| d.main_nodes().next().map(|n| n.id.clone()))
                .or_else(|| d.nodes().next().map(|n| n.id.clone()));
            keep.extend(start);
        }
        let sel = d.sort_ids(&keep);
        {
            let mut p = self.picked.borrow_mut();
            if let Some(t) = trace.filter(|t| t == "down" || t == "up") {
                p.trace = t;
            }
            p.set = sel.iter().cloned().collect();
            p.anchor = sel.first().cloned();
            p.focus = sel.first().cloned();
            p.sel = sel.clone();
        }
        self.state.borrow_mut().sel = sel.clone();
        self.pages().set_data(&d, !first);
        self.search_again();
        self.recompute();
        if external {
            self.message(&tr!("main-map-file-changed-was"), false);
        }
        if let Some(id) = sel.first().filter(|_| select.is_some()) {
            if self.view.get() == "graph" {
                self.pages().graph.open_at(id)
            } else {
                self.reveal(id, None)
            }
        }
        let added = self.new_module.borrow_mut().take_if(|m| d.is_mod(m));
        if let Some(m) = added {
            self.select(vec![m.clone()], Some(&m));
            self.reveal(&m, Some("modules"));
        }
        if first {
            self.save_later();
        }
        self.refresh();
    }
    pub async fn module_added(self: &Rc<Self>, map: &str, id: &str) {
        if self.map().is_some_and(|m| same_path(&m, map)) {
            *self.new_module.borrow_mut() = Some(id.into());
            self.reload(false).await;
        }
    }
    async fn open_last(self: &Rc<Self>) {
        self.loading.set(true);
        self.refresh();
        self.connect().await;
        self.read_recent().await;
        self.loading.set(false);
        if self.map().is_some() {
            return;
        }
        let last = self.recent.borrow().first().cloned();
        match last {
            Some(last) => self.open_map(&last.map, last.repo.as_deref(), false).await,
            None => self.refresh(),
        }
    }
    pub async fn read_recent(&self) {
        if let Ok(rows) = self.host.call("recent", Value::Null).await {
            *self.recent.borrow_mut() = Vec::take(rows);
        }
    }

    // ------------------------------------------------------------ the background service

    pub async fn connect(self: &Rc<Self>) {
        match self.host.start().await {
            Err(e) => *self.lost.borrow_mut() = Some(e),
            Ok(()) => {
                self.lost.borrow_mut().take();
                if crate::tr::current() != "zh-CN" {
                    self.quietly("setLanguage", json!({ "code": crate::tr::current() }))
                        .await;
                }
                if let Some(map) = self.map() {
                    self.open_in_host(&map).await;
                }
            }
        }
        self.refresh();
    }
    pub async fn open_in_host(self: &Rc<Self>, path: &str) {
        if !self.host.connected() {
            return;
        }
        self.host_revision.borrow_mut().take();
        let asked = self
            .ask(
                "openProject",
                json!({ "map": path, "repo": self.chosen_repo() }),
            )
            .await;
        if asked && self.map().as_deref() == Some(path) {
            *self.host_revision.borrow_mut() = self.project().map(|p| p.revision);
        }
        self.read_recent().await;
    }
    /// Asks the service; a refusal is shown. Whether it was done.
    pub async fn ask(self: &Rc<Self>, method: &str, params: Value) -> bool {
        self.call(method, params).await.is_some()
    }
    pub async fn call(self: &Rc<Self>, method: &str, params: Value) -> Option<Value> {
        self.host
            .call(method, params)
            .await
            .map_err(|e| self.message(&e, true))
            .ok()
    }
    pub async fn quietly(&self, method: &str, params: Value) {
        let _ = self.host.call(method, params).await;
    }
    /// The same without waiting, for a click that needs nothing back.
    pub fn send(self: &Rc<Self>, method: &'static str, params: Value) {
        let own = self.clone();
        go(async move {
            own.ask(method, params).await;
        });
    }

    fn heard(self: &Rc<Self>, event: Event) {
        match event {
            Event::Message { tone, text } => {
                if !self.entry.overheard(&text) {
                    self.message(&text, matches!(tone.as_str(), "danger" | "warn"));
                }
            }
            Event::Copy(text) => self.copy_text(&text, &tr!("hostui-copied")),
            Event::Navigate { page, trial } => {
                if trial {
                    self.pages().guide.finish_trial();
                }
                self.go_to(&page);
            }
            Event::Lost(why) => {
                self.shared.borrow_mut().take();
                self.entry.forget();
                *self.lost.borrow_mut() = Some(why);
            }
            Event::State(scope) => self.state_changed(&scope),
        }
        self.refresh();
    }
    fn state_changed(self: &Rc<Self>, scope: &str) {
        match scope {
            "project" => {
                let project = self.project();
                if let Some(d) = self.data() {
                    if d.set_display_roles(project.as_ref()) {
                        self.pages().graph.relayout();
                    }
                }
                let mut known = self.host_revision.borrow_mut();
                if let (Some(was), Some(p)) = (known.as_mut(), &project) {
                    if *was != p.revision {
                        self.timers().reload.restart();
                        *was = p.revision.clone();
                    }
                }
                drop(known);
                let now = project
                    .as_ref()
                    .map(|p| format!("{}\n{}\n{}", p.map, p.repo, p.revision));
                let before = self.shared.replace(now.clone());
                if now != before {
                    let map = |s: &Option<String>| {
                        s.as_ref()
                            .and_then(|s| s.split('\n').next().map(str::to_owned))
                    };
                    if map(&now) != map(&before) {
                        self.decisions_seen.borrow_mut().take();
                    }
                    self.last_activity.borrow_mut().take();
                    if now.is_some() {
                        self.activity_soon();
                    }
                }
                self.watch_activity();
                self.pages()
                    .graph
                    .drill
                    .for_map(project.as_ref().map(|p| p.map.as_str()));
            }
            "tasks" => name_tasks(self.host.get("tasks").as_ref()),
            "extensions" => {
                let v = self.view.get();
                if v == "tasks" && !self.strict() || v == "team" && !self.team() {
                    self.go_to("changes");
                }
            }
            "drill" => self.pages().graph.drill.changed(),
            "activity" => crate::pages::activity::refresh(),
            "taskInfo" => crate::pages::tasks::show_info(),
            "chat" => self.pages().chat.changed(),
            "repoGroup" | "systemMap" | "assembly" | "takePreview" => self.group_changed(scope),
            "decisions" => self.decisions_changed(),
            _ => {}
        }
    }
    fn timers(&self) -> &Timers {
        self.timers.get().expect("made at start")
    }
    pub fn activity_soon(&self) {
        self.timers().activity.restart();
    }

    // ------------------------------------------------------------ what agents did

    async fn read_activity(self: &Rc<Self>) {
        let Some(map) = self.data() else { return };
        let same = || self.data().is_some_and(|d| Rc::ptr_eq(&d, &map));
        match engine::run(&map.path, &args!["--repo", map.repo(), "overlay"], None).await {
            _ if !same() => {}
            Ok(text) => {
                if self.last_activity.borrow().as_ref() == Some(&text) {
                    return;
                }
                let Ok(value) = serde_json::from_str::<Value>(&text) else {
                    return;
                };
                *map.overlay.borrow_mut() = Rc::new(ActivitySnapshot::take(value.clone()));
                *self.last_activity.borrow_mut() = Some(text);
                self.pages().graph.read_activity();
                self.refresh();
                self.share_activity(&map, value).await;
            }
            Err(e) => {
                let said = self.last_activity.replace(Some(e.clone()));
                if said.as_ref() != Some(&e) {
                    self.message(&e, true);
                }
            }
        }
    }
    /// The service lists what waits for the person from the same reading.
    pub async fn share_activity(&self, map: &MapData, overlay: Value) {
        let Some(p) = self
            .project()
            .filter(|p| same_path(&map.path, &p.map) && same_path(map.repo(), &p.repo))
        else {
            return;
        };
        self.quietly(
            "setDecisionEvidence",
            json!({ "revision": p.revision, "repo": p.repo, "overlay": overlay }),
        )
        .await;
    }
    fn watch_activity(self: &Rc<Self>) {
        let Some(root) = self
            .project()
            .and_then(|p| p.activity_root)
            .filter(|r| !r.is_empty())
        else {
            return;
        };
        if self.watched.borrow().0 == root {
            return;
        }
        let _ = std::fs::create_dir_all(&root);
        *self.watched.borrow_mut() = (root.clone(), Vec::new());
        self.watch_folder(PathBuf::from(root), 0);
    }
    fn watch_folder(self: &Rc<Self>, folder: PathBuf, depth: usize) {
        if depth > 4 || self.watched.borrow().1.len() > 400 {
            return;
        }
        match gio::File::for_path(&folder).monitor_directory(
            gio::FileMonitorFlags::WATCH_MOVES,
            None::<&gio::Cancellable>,
        ) {
            Ok(m) => {
                m.connect_changed(move |_, file, _, event| {
                    let a = app();
                    a.activity_soon();
                    let path = file
                        .path()
                        .filter(|p| event == gio::FileMonitorEvent::Created && p.is_dir());
                    if let Some(p) = path {
                        a.watch_folder(p, depth + 1);
                    }
                });
                self.watched.borrow_mut().1.push(m);
            }
            Err(e) if depth == 0 => self.message(
                &tr!("hostui-can-t-watch-agent", message = e.to_string()),
                true,
            ),
            Err(_) => {}
        }
        for e in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                self.watch_folder(e.path(), depth + 1);
            }
        }
    }

    // ------------------------------------------------------------ picking

    pub fn select(self: &Rc<Self>, ids: Vec<String>, focus: Option<&str>) {
        self.pick(ids, focus, false);
    }
    fn pick(self: &Rc<Self>, ids: Vec<String>, focus: Option<&str>, keep_anchor: bool) {
        let Some(d) = self.data() else { return };
        let sel = d.sort_ids(&ids);
        {
            let mut p = self.picked.borrow_mut();
            p.set = sel.iter().cloned().collect();
            if !keep_anchor {
                p.anchor = sel.first().cloned();
            }
            p.focus = focus.map(Into::into).or_else(|| sel.first().cloned());
            p.sel = sel.clone();
        }
        self.state.borrow_mut().sel = sel;
        self.recompute();
        self.pages().chat.selection_changed();
        self.save_later();
        self.refresh();
    }
    pub fn click(self: &Rc<Self>, id: &str, shift: bool, ctrl: bool) {
        let Some(d) = self.data().filter(|d| d.has(id)) else {
            return;
        };
        let anchor = self.picked.borrow().anchor.clone().filter(|_| shift);
        if let Some(anchor) = anchor {
            let line = d.line_of(id);
            let at = |x: &str| line.iter().position(|i| i == x);
            if let (Some(a), Some(b)) = (at(&anchor), at(id)) {
                self.pick(line[a.min(b)..=a.max(b)].to_vec(), Some(id), true);
                return;
            }
        }
        if ctrl {
            let mut ids = self.sel();
            match ids.iter().position(|i| i == id) {
                Some(i) => {
                    ids.remove(i);
                }
                None => ids.push(id.into()),
            }
            self.select(ids, Some(id));
            self.picked.borrow_mut().anchor = Some(id.into());
        } else {
            self.select(vec![id.into()], Some(id));
        }
    }
    pub fn focus_on(self: &Rc<Self>, id: &str) {
        self.picked.borrow_mut().focus = Some(id.into());
        self.refresh();
    }
    pub fn select_stage(self: &Rc<Self>, step: &str) {
        let Some(d) = self.data() else { return };
        if let Some(s) = d.stage_of(step) {
            self.select(s.nodes.iter().map(|n| n.id.clone()).collect(), Some(step));
        }
    }
    pub fn clear_selection(self: &Rc<Self>) {
        self.select(Vec::new(), None);
    }
    pub fn clear_all(self: &Rc<Self>) {
        self.chrome().clear_search();
        self.query.borrow_mut().clear();
        {
            let mut p = self.picked.borrow_mut();
            p.matches = None;
            p.trace.clear();
        }
        self.clear_selection();
    }
    pub fn set_trace(self: &Rc<Self>, direction: &str) {
        {
            let mut p = self.picked.borrow_mut();
            p.trace = if p.trace == direction {
                String::new()
            } else {
                direction.into()
            };
        }
        self.recompute();
        let p = self.picked.borrow().clone();
        if !p.trace.is_empty() && !p.sel.is_empty() && p.traced.is_empty() {
            let others = if p.sel.len() > 3 {
                tr!("main-others")
            } else {
                String::new()
            };
            self.message(
                &tr!(
                    "main-no-2",
                    join = crate::tr::joined(p.sel.iter().take(3)),
                    sel = others,
                    traceName = self.trace_name()
                ),
                false,
            );
        }
        self.refresh();
    }
    pub fn trace_name(&self) -> String {
        tr!(if self.picked.borrow().trace == "down" {
            "details-downstream"
        } else {
            "details-upstream"
        })
    }
    fn recompute(&self) {
        let mut p = self.picked.borrow_mut();
        p.traced = match self.data() {
            Some(d) if !p.trace.is_empty() && !p.sel.is_empty() => d.reach(&p.sel, p.trace == "up"),
            _ => HashMap::new(),
        };
        p.highlight = if p.traced.is_empty() {
            p.matches.clone()
        } else {
            Some(p.sel.iter().chain(p.traced.keys()).cloned().collect())
        };
    }
    pub fn search(self: &Rc<Self>, words: &str) {
        *self.query.borrow_mut() = words.trim().into();
        self.search_again();
        self.recompute();
        self.refresh();
    }
    fn search_again(&self) {
        let q = self.query.borrow().clone();
        let guide = self.view.get() == "guide";
        self.picked.borrow_mut().matches = self
            .data()
            .filter(|_| !q.is_empty() && !guide)
            .map(|d| d.search(&q));
    }
    /// The best matches, in the map's order.
    pub fn found(&self) -> Vec<String> {
        let (Some(d), Some(m)) = (self.data(), self.picked.borrow().matches.clone()) else {
            return Vec::new();
        };
        let mut ids: Vec<String> = m.into_iter().collect();
        ids.sort_by_key(|i| d.rank_of(i));
        ids
    }

    /// Shows an item on a page: the one in view if it has it, else the item's own.
    pub fn reveal(self: &Rc<Self>, id: &str, on: Option<&str>) {
        let Some(d) = self.data() else { return };
        self.pages().graph.drill.leave();
        let own = if d.is_mod(id) { "modules" } else { "flow" };
        let target = on.unwrap_or(if self.view.get() == "graph" {
            "graph"
        } else {
            own
        });
        self.go_to(target);
        let (own, id, target) = (self.clone(), id.to_owned(), target.to_owned());
        // The page has its place and its rows by then.
        glib::timeout_add_local_once(Duration::from_millis(30), move || match target.as_str() {
            "graph" => own.pages().graph.reveal(&id),
            "flow" => own.pages().flow.reveal(&id),
            _ => own.pages().modules.reveal(&id),
        });
    }

    // ------------------------------------------------------------ going places

    pub fn go_to(self: &Rc<Self>, page: &str) {
        let mut key = VIEWS.into_iter().find(|v| *v == page).unwrap_or("graph");
        // Until the service has said which parts are on, the page asked for stands.
        if key == "team"
            && self
                .host
                .get::<ExtensionsState>("extensions")
                .is_some_and(|e| !e.team)
        {
            key = "changes";
        }
        let before = self.view.replace(key);
        self.state.borrow_mut().view = key.into();
        if before != key {
            crate::tips::close();
        }
        if (before == "guide") != (key == "guide") {
            self.search_again();
            self.recompute();
        }
        let ready = self.data().is_some();
        match key {
            "guide" => self.pages().guide.opened(),
            "team" => self.pages().team.opened(),
            "changes" => self.pages().changes.opened(),
            "tasks" if ready => {
                self.pages().guide.opened();
                self.pages().tasks.opened();
            }
            _ => {}
        }
        self.save_later();
        self.refresh();
    }
    pub fn show_changes(self: &Rc<Self>, step: Option<&str>) {
        self.go_to("changes");
        self.pages().changes.show(step);
    }
    pub fn open_task(self: &Rc<Self>, id: &str) {
        self.go_to("tasks");
        if self
            .host
            .get::<TaskState>("task")
            .is_none_or(|t| t.id != id)
        {
            self.send("openTask", json!({ "id": id }));
        }
    }
    pub fn open_chat(self: &Rc<Self>, mode: Option<&str>) {
        self.chrome().open_pane("chat");
        let (own, mode) = (self.clone(), mode.map(str::to_owned));
        go(async move {
            let now = own.host.get::<ChatState>("chat").map(|c| c.mode);
            if let Some(m) = mode.filter(|m| now.as_ref() != Some(m)) {
                if !own.ask("setChat", json!({ "mode": m })).await {
                    return;
                }
            }
            own.pages().chat.focus_input();
        });
    }
    pub fn show_details(self: &Rc<Self>) {
        let chrome = self.chrome();
        if !chrome.pane_open() {
            chrome.open_pane("details");
        }
    }
    /// Starts a question (or a requirement) about what is selected.
    pub async fn ask_about(self: &Rc<Self>, mode: &str) {
        if self.asking.get() || self.data().is_none() || !self.has_sel() {
            return;
        }
        let Some(now) = self.host.get::<ChatState>("chat") else {
            return;
        };
        if now.live.is_some() {
            self.message(&tr!("hostui-reply-being-written-ask"), false);
            self.open_chat(None);
            return;
        }
        self.asking.set(true);
        let done = self.ask_with(mode, self.sel()).await;
        self.asking.set(false);
        if done.is_some() {
            self.open_chat(Some(mode));
        }
    }
    async fn ask_with(self: &Rc<Self>, mode: &str, ids: Vec<String>) -> Option<()> {
        self.call("chatPage", json!({ "page": 0 })).await?;
        self.call("setChat", json!({ "mode": mode })).await?;
        let mut chat: ChatState = self.host.get("chat")?;
        // A requirement already being talked about stays its own conversation.
        if mode == "Business" && chat.turns.iter().any(|t| t.mode == "Business" && t.current) {
            self.call("newChat", Value::Null).await?;
            self.call("setChat", json!({ "mode": mode })).await?;
            chat = self.host.get("chat")?;
        }
        for step in chat.steps.iter().filter(|s| !ids.contains(s)) {
            self.call("chatContext", json!({ "removeStep": step }))
                .await?;
        }
        for id in ids.iter().filter(|i| !chat.steps.contains(i)) {
            self.call("chatContext", json!({ "addStep": id })).await?;
        }
        Some(())
    }

    // ------------------------------------------------------------ orders and the to-do list

    pub fn copy_text(&self, text: &str, message: &str) {
        self.window.clipboard().set_text(text);
        self.message(message, false);
    }
    pub fn copy_brief(self: &Rc<Self>) {
        let (Some(d), sel) = (self.data(), self.sel()) else {
            return;
        };
        if sel.is_empty() {
            return;
        }
        let text = {
            let s = self.state.borrow();
            d.brief(&sel, &s.action, &s.goals, &s.note, true)
        };
        let label = d.label(&sel);
        self.copy_order(
            &text,
            &sel,
            &label,
            &tr!("main-copied-change-order-for", label = label.as_str()),
            &[],
        );
    }
    /// The service then watches whether the changes stay inside what the order was for.
    pub fn copy_order(
        self: &Rc<Self>,
        text: &str,
        ids: &[String],
        label: &str,
        message: &str,
        files: &[String],
    ) {
        self.copy_text(text, message);
        let (Some(d), true) = (self.data(), self.project().is_some()) else {
            return;
        };
        let mut scope: Vec<String> = Vec::new();
        for f in d.scope_files(ids).into_iter().chain(files.iter().cloned()) {
            if !f.is_empty() && !scope.contains(&f) {
                scope.push(f);
            }
        }
        if !scope.is_empty() {
            let (own, label) = (self.clone(), label.to_owned());
            go(async move {
                own.quietly("orderScope", json!({ "files": scope, "label": label }))
                    .await
            });
        }
    }
    pub async fn add_baskets(self: &Rc<Self>, items: &[Basket]) -> bool {
        let items: Vec<Value> = items.iter().map(Basket::json).collect();
        if !self.ask("addBaskets", json!({ "items": items })).await {
            return false;
        }
        let n = self
            .host
            .get::<TodoState>("todos")
            .map_or(0, |t| t.items.len());
        self.message(&tr!("hostui-added-do-list-in", host = n), false);
        true
    }
    pub async fn add_to_todo(self: &Rc<Self>) -> bool {
        if self.data().is_none() || !self.has_sel() {
            return false;
        }
        let basket = {
            let s = self.state.borrow();
            Basket {
                ids: self.sel(),
                action: s.action.clone(),
                goals: s.goals.clone(),
                note: s.note.clone(),
                ..Default::default()
            }
        };
        let note = basket.note.clone();
        if !self.add_baskets(&[basket]).await {
            return false;
        }
        if self.state.borrow().note == note {
            self.state.borrow_mut().note.clear();
            self.pages().details.sync_composer();
            self.save();
        }
        true
    }

    // ------------------------------------------------------------ files

    pub fn open_code(self: &Rc<Self>, anchor: &str) {
        let Some(d) = self.data() else { return };
        let (file, name) = split_anchor(anchor);
        let path = d.disk_path(&file);
        let last = name.rsplit(['.', ':']).next().unwrap_or("");
        let line = if last.is_empty() {
            0
        } else {
            std::fs::read_to_string(&path).map_or(0, |t| line_of(&t, last))
        };
        self.open_file(&path, line);
    }
    pub fn open_code_at(self: &Rc<Self>, repo_file: &str, line: i32) {
        let Some(d) = self.data() else { return };
        self.open_file(&Path::new(d.repo()).join(repo_file).to_string_lossy(), line);
    }
    /// In VS Code when it is installed, since it goes to the line; otherwise in the program the person opens such files with.
    pub fn open_file(self: &Rc<Self>, path: &str, line: i32) {
        if !Path::new(path).is_file() {
            self.message(&tr!("main-file-not-found", path = path), true);
            return;
        }
        if let Some(code) = ["code", "codium"]
            .into_iter()
            .find_map(glib::find_program_in_path)
        {
            let place = if line > 0 {
                format!("{path}:{line}")
            } else {
                path.to_owned()
            };
            let started = gio::Subprocess::newv(
                &[code.as_os_str(), "-g".as_ref(), place.as_ref()],
                gio::SubprocessFlags::STDOUT_SILENCE | gio::SubprocessFlags::STDERR_SILENCE,
            );
            if started.is_ok() {
                return;
            }
        }
        self.launch_uri(&gio::File::for_path(path).uri());
    }
    pub fn launch_uri(self: &Rc<Self>, uri: &str) {
        let (own, uri) = (self.clone(), uri.to_owned());
        go(async move {
            if let Err(e) = gtk::UriLauncher::new(&uri)
                .launch_future(Some(&own.window))
                .await
            {
                own.message(&tr!("main-can-t-open", message = e.message()), true);
            }
        });
    }
    /// Shows a file or folder where it is, in the person's file manager.
    pub fn show_in_files(self: &Rc<Self>, path: &str) {
        let (own, file) = (self.clone(), gio::File::for_path(path));
        go(async move {
            let shown = gtk::FileLauncher::new(Some(&file))
                .open_containing_folder_future(Some(&own.window))
                .await;
            if let Err(e) = shown {
                own.message(&tr!("main-can-t-open", message = e.message()), true);
            }
        });
    }
    pub async fn pick_folder(&self, title: &str) -> Option<String> {
        if let Some(chosen) = std::env::var("ARCHMAP_TEST_PICK_FOLDER")
            .ok()
            .filter(|c| !c.is_empty())
        {
            return Some(chosen);
        }
        let d = gtk::FileDialog::builder().title(title).modal(true).build();
        let folder = d.select_folder_future(Some(&self.window)).await.ok()?;
        Some(folder.path()?.to_string_lossy().into_owned())
    }
    /// A file to read, or a new one to write; `kinds` are the endings it may have.
    pub async fn pick_file(
        &self,
        title: &str,
        kinds: &[&str],
        save_as: Option<&str>,
    ) -> Option<String> {
        if let Some(chosen) = std::env::var("ARCHMAP_TEST_PICK_FILE")
            .ok()
            .filter(|c| !c.is_empty())
        {
            return Some(chosen);
        }
        let d = gtk::FileDialog::builder().title(title).modal(true).build();
        if !kinds.is_empty() {
            let f = gtk::FileFilter::new();
            f.set_name(Some(
                &kinds
                    .iter()
                    .map(|k| format!("*.{k}"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
            kinds.iter().for_each(|k| f.add_suffix(k));
            let all = gio::ListStore::new::<gtk::FileFilter>();
            all.append(&f);
            d.set_filters(Some(&all));
        }
        let file = match save_as {
            Some(name) => {
                d.set_initial_name(Some(name));
                d.save_future(Some(&self.window)).await
            }
            None => d.open_future(Some(&self.window)).await,
        };
        Some(file.ok()?.path()?.to_string_lossy().into_owned())
    }

    // ------------------------------------------------------------ saying things

    /// A result that needs no answer. A problem stays longer.
    pub fn message(&self, text: &str, problem: bool) {
        #[cfg(debug_assertions)]
        crate::drive::said(text);
        let toast = adw::Toast::new("");
        toast.set_use_markup(false);
        toast.set_title(&crate::words::error(text));
        toast.set_timeout(if problem { 9 } else { 3 });
        if problem {
            toast.set_priority(adw::ToastPriority::High);
        }
        let old = self.toast.replace(Some(toast.clone()));
        self.toasts.add_toast(toast);
        if let Some(old) = old {
            old.dismiss();
        }
    }
    pub fn announce(&self, words: &str) {
        // GTK itself fails here when the desktop has no screen reader service to talk to.
        if self.window.at_context().type_().name() == "GtkAtSpiContext" {
            self.window
                .announce(words, gtk::AccessibleAnnouncementPriority::Medium);
        }
    }
    pub async fn confirm(&self, title: &str, text: &str, action: &str) -> bool {
        self.form(title, text, None, action, false).await
    }
    /// A question with fields of its own below the words. `sure` makes the action the one Enter picks.
    pub async fn form(
        &self,
        title: &str,
        text: &str,
        fields: Option<&gtk::Widget>,
        action: &str,
        sure: bool,
    ) -> bool {
        let d = adw::AlertDialog::new(Some(title), Some(text));
        d.set_extra_child(fields);
        d.add_response("no", &tr!("group-cancel"));
        d.add_response("yes", action);
        d.set_response_appearance("yes", adw::ResponseAppearance::Suggested);
        d.set_default_response(Some(if sure { "yes" } else { "no" }));
        d.set_close_response("no");
        d.choose_future(Some(&self.window)).await == "yes"
    }
    /// A panel over the window, in place of the one that was there.
    pub fn present(&self, dialog: &adw::Dialog) {
        let old = self
            .panel
            .replace(Some(dialog.clone()))
            .filter(|o| o != dialog);
        if let Some(old) = old {
            old.force_close();
        }
        dialog.present(Some(&self.window));
    }
    pub fn dialog_open(&self) -> bool {
        self.window.visible_dialog().is_some()
    }

    // ------------------------------------------------------------ what waits for the person

    fn decisions_changed(self: &Rc<Self>) {
        if self.project().is_none() {
            return;
        }
        let items = self
            .host
            .get::<DecisionsState>("decisions")
            .unwrap_or_default()
            .items;
        let keys: HashSet<String> = items.iter().map(|i| i.key.clone()).collect();
        let Some(before) = self.decisions_seen.replace(None) else {
            *self.decisions_seen.borrow_mut() = Some(keys);
            return;
        };
        let fresh: Vec<&DecisionItem> = items.iter().filter(|i| !before.contains(&i.key)).collect();
        *self.decisions_seen.borrow_mut() = Some(before.union(&keys).cloned().collect());
        let Some(first) = fresh.first() else { return };
        self.announce(&tr!(
            "notify-waiting-for-you-new",
            count = fresh.len(),
            count2 = items.len()
        ));
        if self.window.is_active() || std::env::var("ARCHMAP_NOTIFY").is_ok_and(|v| v == "0") {
            return;
        }
        let title = if fresh.len() == 1 {
            tr!("notify-something-new-waiting-for", count = items.len())
        } else {
            tr!(
                "notify-new-things-are-waiting",
                count = fresh.len(),
                count2 = items.len()
            )
        };
        let about: Vec<&str> = [first.title.as_str(), &first.why]
            .into_iter()
            .filter(|s| !s.trim().is_empty())
            .collect();
        let note = gio::Notification::new(&title);
        note.set_body(Some(&if about.is_empty() {
            tr!("notify-open-archmap-see")
        } else {
            about.join(&tr!("graph-text-3"))
        }));
        note.set_default_action("app.decisions");
        self.gtk.send_notification(Some("decisions"), &note);
    }
    pub fn open_decision(self: &Rc<Self>, item: &DecisionItem) {
        let t = &item.target;
        match (t.page.as_str(), &t.task) {
            ("tasks", Some(task)) => {
                self.open_task(task);
                if let Some(stage) = &t.stage {
                    self.pages().tasks.pick_stage(task, stage);
                }
            }
            ("activity", _) => {
                let step = self
                    .data()
                    .and_then(|d| item.steps.iter().find(|s| d.has(s)).cloned());
                let Some(step) = step else {
                    crate::pages::activity::show();
                    return;
                };
                if !self.on_map() {
                    self.go_to("graph");
                }
                self.select(vec![step.clone()], None);
                self.reveal(&step, None);
                self.chrome().open_pane("details");
                self.pages().details.open_tag("asks");
            }
            ("chat", _) => self.open_chat(Some("Business")),
            ("todo", _) => self.go_to("todo"),
            _ => self.go_to("tasks"),
        }
    }

    // ------------------------------------------------------------ keeping and leaving

    pub fn save_later(&self) {
        self.timers().save.restart();
    }
    pub fn save(&self) {
        if let Some(map) = self.map().filter(|_| !self.first.get()) {
            self.state.borrow().save(&map);
        }
    }
    pub fn save_window(&self) {
        let mut c = self.choices.borrow_mut();
        c.maximized = self.window.is_maximized();
        if !c.maximized && self.window.width() > 0 {
            (c.width, c.height) = self.window.default_size();
        }
        c.save();
    }
    /// Asks first when closing would stop work.
    fn may_close(self: &Rc<Self>) -> bool {
        if self.close_confirmed.get() || !self.host.connected() {
            return true;
        }
        let running = self
            .host
            .get::<RunningState>("running")
            .map_or(0, |r| r.tasks.len());
        let replying = self
            .host
            .get::<ChatState>("chat")
            .is_some_and(|c| c.live.is_some());
        let drafting = self.entry.drafting_aside();
        if running == 0 && !replying && drafting.is_none() {
            return true;
        }
        let mut what = Vec::new();
        if running > 0 {
            what.push(tr!("hostui-still-running", count = running));
        } else if replying {
            what.push(tr!("hostui-reply-still-being-written"));
        }
        let mut body = Vec::new();
        if running > 0 || replying {
            body.push(tr!("hostui-closing-stops-agents-first"));
        }
        if let Some(name) = drafting {
            what.push(tr!("hostui-draft-still-running", name = name));
            body.push(tr!("hostui-closing-stops-draft"));
        }
        let own = self.clone();
        go(async move {
            let title = tr!("hostui-close-anyway", what = crate::tr::joined(what));
            if own
                .confirm(&title, &body.join("\n"), &tr!("hostui-stop-close"))
                .await
            {
                own.close_confirmed.set(true);
                own.window.close();
            }
        });
        false
    }
    fn closing(self: &Rc<Self>) -> glib::Propagation {
        self.pages().chat.save_draft();
        self.save();
        self.save_window();
        // The service stops its agents before it ends, and the program waits for that with its window already gone.
        let hold = self.gtk.hold();
        let own = self.clone();
        self.window.set_visible(false);
        go(async move {
            glib::timeout_future(Duration::from_millis(60)).await;
            own.host.close();
            own.host.closed().await;
            drop(hold);
            own.gtk.quit();
        });
        glib::Propagation::Stop
    }
    pub fn color(&self, name: &str) -> gdk::RGBA {
        #[allow(deprecated)]
        self.window
            .style_context()
            .lookup_color(name)
            .unwrap_or(gdk::RGBA::BLUE)
    }
    pub fn folder_name(map: &str, repo: Option<&str>) -> String {
        let mut folder = repo
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new(map).parent().unwrap_or(Path::new(map)).to_owned());
        if repo.is_none()
            && folder
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("docs"))
        {
            folder.pop();
        }
        file_name(&folder.to_string_lossy())
    }
}

async fn both(a: impl Future<Output = ()>, b: impl Future<Output = ()>) {
    let (mut a, mut b) = (Box::pin(a), Box::pin(b));
    let (mut a_done, mut b_done) = (false, false);
    std::future::poll_fn(|cx| {
        a_done = a_done || a.as_mut().poll(cx).is_ready();
        b_done = b_done || b.as_mut().poll(cx).is_ready();
        if a_done && b_done {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await;
}

/// The line that defines a name, or the first that uses it.
fn line_of(text: &str, name: &str) -> i32 {
    let marks = [
        format!("{name}("),
        format!("def {name}"),
        format!("class {name}"),
        format!("{name} ="),
        format!("{name}="),
    ];
    let mut line = 0;
    for (i, l) in text
        .lines()
        .enumerate()
        .filter(|l| marks.iter().any(|m| l.1.contains(m)))
    {
        line = i as i32 + 1;
        if !l.trim_end().ends_with(';') {
            break;
        }
    }
    line
}

/// "A1-A4,B2,gateway": ids, runs of steps and whole stages.
fn expand(d: &MapData, spec: &str) -> Vec<String> {
    let order: Vec<&String> = d.nodes().map(|n| &n.id).collect();
    let mut out: Vec<String> = Vec::new();
    for token in spec
        .split([',', ' ', '，', '、'])
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        let ends = ["--", "–", "..", "~", "-"]
            .iter()
            .find_map(|s| token.split_once(s))
            .filter(|_| !d.has(token));
        let at = |id: &str| order.iter().position(|o| *o == id);
        if let Some((a, b)) = ends.and_then(|(a, b)| Some((at(a)?, at(b)?))) {
            out.extend(order[a.min(b)..=a.max(b)].iter().map(|s| (*s).clone()));
        } else if d.has(token) {
            out.push(token.into());
        } else if let Some(s) = d.stage(token) {
            out.extend(s.nodes.iter().map(|n| n.id.clone()));
        }
    }
    out
}
