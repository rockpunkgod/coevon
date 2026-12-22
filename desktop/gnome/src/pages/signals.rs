//! Coevon's own reading of the code behind the steps: risks, shared state, who calls whom, what a run passed through a
//! function, and how functions stand up at the edges of what they accept. Nothing here asks a model unless the person says so.

use crate::app::app;
use crate::json::Take;
use crate::model::host_types::ChatState;
use crate::model::map::MapData;
use crate::model::signals::{
    self, BoundaryCase, BoundaryRun, ProbeRun, SignalNode, SignalOverlay, kind,
};
use crate::ui::kit::{self, Area, LabelExt, go};
use crate::{args, col, engine, row, tr, wrap};
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

struct Panel {
    map: Rc<MapData>,
    shown: kit::Panel,
    body: gtk::Box,
    input: Area,
    commits: gtk::Entry,
    /// Only the selected steps' boundary tests are shown.
    boundary_only: bool,
    by_selection: Cell<bool>,
    layer: RefCell<Option<Rc<SignalOverlay>>>,
    /// The functions picked to be recorded, by id.
    watched: RefCell<HashMap<i32, bool>>,
    busy: Cell<bool>,
    closed: Cell<bool>,
}

pub fn show(boundaries: bool) {
    open(boundaries, None);
}
/// Opens with what is being looked for already filled in, and looks for it.
pub fn find(words: String) {
    open(false, Some(words));
}
fn open(boundaries: bool, first: Option<String>) {
    let a = app();
    let Some(map) = a.data() else { return };
    let count = a.sel().len();
    let title = if boundaries {
        format!("{} · {count}", tr!("boundary-title"))
    } else {
        tr!("signals-title")
    };
    let shown = kit::Panel::new(&title, 680);
    shown.dialog.set_content_height(720);
    let layer = map.signals.borrow().clone();
    let commits = kit::entry(
        &layer
            .as_ref()
            .and_then(|l| l.report.commits)
            .map_or(String::new(), |c| c.to_string()),
        &tr!("signals-week"),
    );
    commits.set_hexpand(false);
    commits.set_max_length(3);
    commits.set_width_chars(10);
    kit::name(&commits, &tr!("signals-window"));
    let p = Rc::new(Panel {
        map,
        shown,
        body: col![10],
        input: Area::new(
            first.as_deref().unwrap_or(""),
            &tr!("signals-input"),
            60,
            160,
        ),
        commits,
        boundary_only: boundaries,
        by_selection: Cell::new(false),
        layer: RefCell::new(layer.clone()),
        watched: Default::default(),
        busy: Cell::new(false),
        closed: Cell::new(false),
    });
    if !boundaries {
        p.input
            .view
            .update_property(&[gtk::accessible::Property::Label(&tr!("signals-input"))]);
        let act = |focus: bool| {
            let p = Rc::downgrade(&p);
            move || {
                let p = p.upgrade();
                async move {
                    match p {
                        Some(p) => p.find(focus).await,
                        None => false,
                    }
                }
            }
        };
        let find = kit::primary_slow("system-search-symbolic", &tr!("signals-find"), act(false));
        let focus = kit::ghost_slow(
            "find-location-symbolic",
            &format!("{} · {count}", tr!("signals-focus")),
            act(true),
        );
        focus.set_sensitive(count > 0);
        let clear = kit::ghost("edit-clear-all-symbolic", &tr!("signals-clear"), {
            let p = Rc::downgrade(&p);
            move || {
                let Some(p) = p.upgrade().filter(|p| !p.busy.get()) else {
                    return;
                };
                p.map.signals.borrow_mut().take();
                p.shown.close();
                let a = app();
                if p.current() {
                    a.pages().graph.read_activity();
                    a.refresh();
                }
            }
        });
        let head = col![6; &p.input, wrap![find, &p.commits, focus, clear], kit::hint(&tr!("signals-help"))];
        p.shown.body.append(&head);
    }
    p.shown.body.append(&p.body);
    p.shown.dialog.connect_closed({
        // The panel lives as long as its window does.
        let held = RefCell::new(Some(p.clone()));
        move |_| {
            if let Some(p) = held.borrow_mut().take() {
                p.closed.set(true);
            }
        }
    });
    a.present(&p.shown.dialog);
    if boundaries || first.is_some() {
        go(async move {
            p.find(boundaries).await;
        });
    } else if let Some(layer) = layer {
        p.render(&layer);
    }
}

impl Panel {
    fn current(&self) -> bool {
        app().data().is_some_and(|d| Rc::ptr_eq(&d, &self.map))
    }
    fn message(&self, words: &str) {
        kit::clear(&self.body);
        self.body.append(&kit::tone("warn", words).selectable());
    }
    async fn find(self: &Rc<Self>, focus: bool) -> bool {
        if self.busy.get() {
            return false;
        }
        let words = if focus {
            String::new()
        } else {
            self.input.text()
        };
        if words.len() > 256 * 1024 {
            self.message(&tr!("guide-trace-long"));
            return false;
        }
        let mut argv = args!["--repo", self.map.repo(), "signals"];
        let window = self.commits.text();
        if !window.trim().is_empty() {
            let Some(n) = window
                .trim()
                .parse::<i32>()
                .ok()
                .filter(|n| (1..=500).contains(n))
            else {
                self.message(&tr!("signals-window"));
                return false;
            };
            argv.extend(args!["--commits", n.to_string()]);
        }
        if focus {
            argv.extend(app().sel().iter().map(|id| format!("--step={id}")));
        }
        self.busy.set(true);
        self.input.view.set_editable(false);
        kit::clear(&self.body);
        let wait = gtk::Spinner::new();
        wait.set_size_request(28, 28);
        wait.start();
        self.body.append(&wait);
        let answer = engine::run(&self.map.path, &argv, Some(words))
            .await
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()));
        self.busy.set(false);
        self.input.view.set_editable(true);
        if self.closed.get() {
            return false;
        }
        let layer = match answer {
            Ok(v) => signals::report(v),
            Err(e) => {
                self.message(&e);
                return false;
            }
        };
        if !self.current() || layer.report.revision != self.map.doc.revision {
            self.message(&tr!("guide-stale"));
            return false;
        }
        self.input.set_text("");
        self.watched.borrow_mut().clear();
        self.by_selection.set(focus);
        self.keep(layer);
        true
    }
    fn keep(self: &Rc<Self>, layer: SignalOverlay) {
        let layer = Rc::new(layer);
        *self.layer.borrow_mut() = Some(layer.clone());
        self.render(&layer);
    }
    /// Puts what was found on the map and shows it there.
    fn pin(&self, layer: &Rc<SignalOverlay>, outcome: Option<String>) {
        self.shown.close();
        if !self.current() {
            return;
        }
        *self.map.signals.borrow_mut() = Some(layer.clone());
        let a = app();
        a.pages().graph.read_activity();
        a.refresh();
        if let Some(id) = outcome {
            a.select(vec![id.clone()], None);
            a.reveal(&id, Some("graph"));
            a.show_details();
            return;
        }
        let first = layer
            .report
            .nodes
            .iter()
            .flat_map(|n| &n.steps)
            .next()
            .cloned();
        match first {
            Some(id) => {
                if a.sel().len() <= 1 {
                    a.select(vec![id.clone()], None);
                }
                a.reveal(&id, Some("graph"));
            }
            None => a.go_to("graph"),
        }
    }
    fn link(self: &Rc<Self>, file: &str, line: i32, words: &str) -> gtk::Button {
        let l = kit::mono(words);
        let b = gtk::Button::new();
        b.set_child(Some(&l));
        b.add_css_class("flat");
        b.add_css_class("quiet-link");
        b.set_halign(gtk::Align::Start);
        kit::tip(&b, &format!("{file} · {line}"));
        let (own, file) = (Rc::downgrade(self), file.to_owned());
        b.connect_clicked(move |_| {
            let Some(own) = own.upgrade().filter(|p| !p.busy.get()) else {
                return;
            };
            own.shown.close();
            if own.current() {
                app().open_code_at(&file, line);
            }
        });
        b
    }

    // ------------------------------------------------------------ what was found

    fn render(self: &Rc<Self>, layer: &Rc<SignalOverlay>) {
        kit::clear(&self.body);
        let r = &layer.report;
        if self.boundary_only {
            self.body.append(&self.boundary(layer));
            return;
        }
        let h = &r.history;
        let pin = kit::primary(
            "view-pin-symbolic",
            &format!("{} · {}", tr!("signals-pin"), layer.steps.len()),
            {
                let (own, layer) = (Rc::downgrade(self), layer.clone());
                move || {
                    if let Some(own) = own.upgrade().filter(|p| !p.busy.get()) {
                        own.pin(&layer, None);
                    }
                }
            },
        );
        pin.set_sensitive(!layer.steps.is_empty());
        let count = kit::hint(&tr!(
            "signals-count",
            files = r.scanned,
            nodes = r.nodes.len(),
            noise = r.trace.external
        ));
        self.body.append(&wrap![pin, count]);
        self.body.append(&kit::hint(&tr!("signals-legend")));
        self.body.append(&kit::hint(&if h.available {
            tr!("signals-history", count = h.sampled, bulk = h.skipped_bulk)
        } else {
            tr!("signals-nogit")
        }));
        if r.limited || h.limited {
            self.body
                .append(&kit::tone("warn", &tr!("signals-limited")));
        }
        for at in r.trace.locations.iter().filter(|l| l.state != "found") {
            let why = tr!(if at.state == "outOfRange" {
                "guide-trace-range"
            } else {
                "guide-trace-unavailable"
            });
            self.body
                .append(&kit::hint(&format!("{} · {}   {why}", at.file, at.line)));
        }
        if !h.warnings.is_empty() {
            let (own, layer) = (Rc::downgrade(self), layer.clone());
            let e = kit::disclosure(
                &format!("{} · {}", tr!("signals-missing"), h.warnings.len()),
                move || {
                    let Some(own) = own.upgrade() else {
                        return col![0].upcast();
                    };
                    col![2; layer.report.history.warnings.iter().map(|w| {
                    let share = 100 * w.together / w.total.max(1);
                    own.link(&w.missing, 1, &format!("{} → {}   {}/{} ({share}%)", w.changed, w.missing, w.together, w.total))
                }).collect::<Vec<_>>()].upcast()
                },
            );
            e.add_css_class("tone-warn");
            self.body.append(&e);
        }
        if r.nodes.is_empty() {
            self.body.append(&kit::hint(&tr!("signals-empty")));
            return;
        }
        if let Some(b) = &layer.boundary {
            self.body.append(&boundary_summary(b));
        }
        if let Some(run) = &layer.run {
            let said = tr!(if run.success {
                "signals-success"
            } else {
                "signals-failed"
            });
            self.body.append(&kit::tone(
                if run.success { "success" } else { "warn" },
                &format!("{said} · {}", run.samples.len()),
            ));
            if run.limited {
                self.body
                    .append(&kit::tone("warn", &tr!("signals-limited")));
            }
            if !layer.missed.is_empty() {
                let mut names: Vec<String> = layer
                    .missed
                    .iter()
                    .filter_map(|id| layer.node(*id))
                    .map(SignalNode::name)
                    .collect();
                names.sort();
                self.body.append(&kit::tone(
                    "warn",
                    &format!("{} · {}", tr!("signals-missed"), names.join(", ")),
                ));
            }
        }
        let part = |words: String, build: fn(&Rc<Panel>, &Rc<SignalOverlay>) -> gtk::Widget| {
            let (own, layer) = (Rc::downgrade(self), layer.clone());
            kit::disclosure(&words, move || {
                own.upgrade()
                    .map_or_else(|| col![0].upcast(), |own| build(&own, &layer))
            })
        };
        if r.nodes.iter().any(SignalNode::testable) {
            self.body
                .append(&part(tr!("boundary-title"), |p, l| p.boundary(l)));
        }
        if r.nodes.iter().any(SignalNode::watchable) {
            self.body
                .append(&part(tr!("signals-probe"), |p, l| p.probe(l)));
        }
        let shared = states(layer).len();
        if shared > 0 {
            self.body.append(&part(
                format!("{} · {shared}", tr!("signals-state")),
                |p, l| p.shared(l),
            ));
        }
        self.more(layer, 0);
    }
    /// Each name that is read or written, and where.
    fn shared(self: &Rc<Self>, layer: &Rc<SignalOverlay>) -> gtk::Widget {
        col![4; states(layer).into_iter().map(|(key, places)| {
            let (own, layer) = (Rc::downgrade(self), layer.clone());
            let words = format!("{key} · {}", places.len());
            kit::disclosure(&words, move || {
                let Some(own) = own.upgrade() else { return col![0].upcast() };
                let look = kit::ghost_slow("system-search-symbolic", &format!("{} · {key}", tr!("signals-find")), {
                    let (own, key) = (Rc::downgrade(&own), key.clone());
                    move || {
                        let (own, key) = (own.upgrade(), key.clone());
                        async move {
                            let Some(own) = own.filter(|p| !p.busy.get()) else { return false };
                            own.input.set_text(&key);
                            own.find(false).await
                        }
                    }
                });
                look.set_halign(gtk::Align::Start);
                col![2; look, places.iter().map(|&(n, e)| {
                    let (n, e) = (&layer.report.nodes[n], &layer.report.nodes[n].events[e]);
                    own.link(&n.file, e.line, &format!("{} · {}   {} · {}", kind(&e.kind), n.name(), n.file, e.line))
                }).collect::<Vec<_>>()].upcast()
            })
        }).collect::<Vec<_>>()].upcast()
    }
    /// The next twelve functions.
    fn more(self: &Rc<Self>, layer: &Rc<SignalOverlay>, from: usize) {
        let all = &layer.report.nodes;
        let to = (from + 12).min(all.len());
        for n in &all[from..to] {
            self.body.append(&self.node(layer, n));
        }
        if to == all.len() {
            return;
        }
        let next = kit::ghost(
            "pan-down-symbolic",
            &tr!("guide-more", count = all.len() - to),
            || {},
        );
        let (own, layer) = (Rc::downgrade(self), layer.clone());
        next.connect_clicked(move |b| {
            if let Some(own) = own.upgrade() {
                own.body.remove(b);
                own.more(&layer, to);
            }
        });
        self.body.append(&next);
    }
    fn node(self: &Rc<Self>, layer: &Rc<SignalOverlay>, n: &SignalNode) -> gtk::Widget {
        let mut title = n.name();
        if !n.steps.is_empty() {
            title += &format!("  ·  {}", n.steps.join(", "));
        }
        if !n.frames.is_empty() {
            title = format!(
                "#{}  {title}",
                n.frames
                    .iter()
                    .map(i32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        let line = n.hits.first().copied().unwrap_or(n.line);
        let one = col![3; kit::tone(if !n.frames.is_empty() { "danger" } else if n.missing { "warn" } else { "neutral" }, &title),
            self.link(&n.file, line, &format!("{} · {line}", n.file))];
        if layer.checks.contains_key(&n.id) || layer.skipped.contains(&n.id) {
            one.append(&boundary_details(layer, n));
        }
        if n.recent > 0 || n.changed {
            let said = format!(
                "{} · {}{}",
                tr!("signals-recent"),
                n.recent,
                if n.changed { "  Δ" } else { "" }
            );
            one.append(&kit::tone(if n.hot { "success" } else { "neutral" }, &said));
        }
        for v in layer.values.get(&n.id).into_iter().flatten() {
            one.append(&kit::mono(&v.display()).selectable());
        }
        for e in &n.events {
            if e.risk() {
                one.append(&kit::tone("warn", &kind(&e.kind)));
            }
            let name = if e.risk() {
                String::new()
            } else {
                kind(&e.kind)
            };
            one.append(&self.link(&n.file, e.line, &format!("{name} {} · {}", e.key, e.line)));
        }
        for e in layer.report.edges.iter().filter(|e| e.from == n.id) {
            let Some(to) = layer.node(e.to) else { continue };
            let arrow = match e.kind.as_str() {
                "env" => "┄",
                "call" | "frame" => "→",
                _ => "┄→",
            };
            one.append(&self.link(
                &to.file,
                e.target,
                &format!(
                    "{} {arrow} {} · {} {}",
                    e.line,
                    to.name(),
                    kind(&e.kind),
                    e.label
                ),
            ));
        }
        kit::card(&one).upcast()
    }

    // ------------------------------------------------------------ recording a run

    fn probe(self: &Rc<Self>, layer: &Rc<SignalOverlay>) -> gtk::Widget {
        let choices = col![3; kit::strong(&tr!("signals-watch"))];
        for n in layer.report.nodes.iter().filter(|n| n.watchable()) {
            let on = *self
                .watched
                .borrow_mut()
                .entry(n.id)
                .or_insert(layer.values.contains_key(&n.id));
            let c = tick(&format!("{} · {} · {}", n.name(), n.file, n.line), on);
            let (own, id) = (Rc::downgrade(self), n.id);
            c.connect_toggled(move |c| {
                if let Some(own) = own.upgrade() {
                    own.watched.borrow_mut().insert(id, c.is_active());
                }
            });
            choices.append(&c);
        }
        let program = kit::entry("", "/usr/bin/python3");
        let entry = kit::entry("", "tests/reproduce.py");
        let status = kit::tone("warn", "").selectable();
        let picked = |field: &gtk::Entry, label: &str, runtime: bool| {
            let (own, to, said) = (Rc::downgrade(self), field.clone(), status.clone());
            let pick = kit::icon_button(
                "document-open-symbolic",
                &format!("{} · {}", tr!("changes-open-file"), tr!(label)),
                move || {
                    let (own, to, said) = (own.clone(), to.clone(), said.clone());
                    go(async move {
                        let kinds: &[&str] = if runtime {
                            &[]
                        } else {
                            &["py", "js", "mjs", "cjs", "ts", "cts", "mts"]
                        };
                        let Some(file) = app()
                            .pick_file(&tr!("changes-open-file"), kinds, None)
                            .await
                        else {
                            return;
                        };
                        let Some(own) = own.upgrade().filter(|p| !p.busy.get()) else {
                            return;
                        };
                        let inside = Path::new(&file)
                            .strip_prefix(own.map.repo())
                            .ok()
                            .map(|p| p.to_string_lossy().into_owned());
                        match if runtime { Some(file) } else { inside } {
                            Some(path) => {
                                said.set_text("");
                                to.set_text(&path);
                            }
                            None => said.set_text(&tr!("signals-entry")),
                        }
                    });
                },
            );
            pick.set_valign(gtk::Align::End);
            row![4; kit::field(&tr!(label), field), pick]
        };
        let (program_row, entry_row) = (
            picked(&program, "signals-program", true),
            picked(&entry, "signals-entry", false),
        );
        for r in [&program_row, &entry_row] {
            if let Some(f) = r.first_child() {
                f.set_hexpand(true);
            }
        }
        let run = kit::primary_slow("media-playback-start-symbolic", &tr!("signals-run"), {
            let (own, layer, status) = (Rc::downgrade(self), layer.clone(), status.clone());
            move || {
                let (own, layer, status) = (own.upgrade(), layer.clone(), status.clone());
                let (program, entry) = (
                    program.text().trim().to_owned(),
                    entry.text().trim().to_owned(),
                );
                async move {
                    let Some(own) = own.filter(|p| !p.busy.get()) else {
                        return false;
                    };
                    let targets: Vec<&SignalNode> = layer
                        .report
                        .nodes
                        .iter()
                        .filter(|n| own.watched.borrow().get(&n.id) == Some(&true))
                        .collect();
                    if !(1..=16).contains(&targets.len()) || entry.is_empty() || program.is_empty()
                    {
                        status.set_text(&tr!("signals-required"));
                        return false;
                    }
                    let request =
                        json!({ "program": program, "entry": entry, "targets": places(&targets) });
                    match own.execute("signal-probe", &layer, request).await {
                        Err(e) => {
                            status.set_text(&e);
                            false
                        }
                        Ok(v) => {
                            let run = ProbeRun::take(v);
                            if !run.cleaned || !own.current() {
                                status.set_text(&tr!("guide-stale"));
                                return false;
                            }
                            let ids: Vec<i32> = targets.iter().map(|n| n.id).collect();
                            let mut next = (*layer).clone();
                            next.attach(run, &ids);
                            own.keep(next);
                            true
                        }
                    }
                }
            }
        });
        run.set_halign(gtk::Align::Start);
        col![6; choices, program_row, entry_row, kit::tone("warn", &tr!("signals-consent")), run, status].upcast()
    }
    /// Runs the project's code in a copy. The window over it cannot be closed until the copy is gone again.
    async fn execute(
        &self,
        what: &str,
        layer: &SignalOverlay,
        request: Value,
    ) -> Result<Value, String> {
        self.busy.set(true);
        self.shown.dialog.set_can_close(false);
        let argv = args![
            "--repo",
            self.map.repo(),
            what,
            "--confirm",
            "--expected",
            layer.report.revision.as_str()
        ];
        let answer = engine::run(&self.map.path, &argv, Some(request.to_string())).await;
        self.shown.dialog.set_can_close(true);
        self.busy.set(false);
        serde_json::from_str(&answer?).map_err(|e| e.to_string())
    }

    // ------------------------------------------------------------ boundary tests

    fn boundary(self: &Rc<Self>, layer: &Rc<SignalOverlay>) -> gtk::Widget {
        let warn = |words: String| kit::tone("warn", &words);
        if layer.report.head.as_deref().unwrap_or("").is_empty() {
            return warn(tr!("boundary-git")).upcast();
        }
        let a = app();
        let sel: HashSet<String> = a.sel().into_iter().collect();
        let by_selection = self.by_selection.get();
        let options: Vec<&SignalNode> = layer
            .report
            .nodes
            .iter()
            .filter(|n| n.testable() && (!by_selection || n.steps.iter().any(|s| sel.contains(s))))
            .collect();
        if options.is_empty() {
            return warn(tr!("boundary-unsupported")).upcast();
        }
        let all = col![8; kit::hint(&tr!("boundary-help"))];
        if options.iter().any(|n| !n.watchable()) {
            all.append(&kit::hint(&tr!("boundary-native")));
        }
        if by_selection {
            let left: Vec<String> = a
                .sel()
                .into_iter()
                .filter(|id| !options.iter().any(|n| n.steps.contains(id)))
                .take(16)
                .collect();
            if !left.is_empty() {
                all.append(&warn(format!(
                    "{} · {}",
                    tr!("boundary-skipped"),
                    left.join(", ")
                )));
            }
        }
        if layer.report.limited {
            all.append(&warn(tr!("signals-limited")));
        }
        let list = col![4];
        let picks: Rc<Vec<(i32, gtk::CheckButton)>> = Rc::new(
            options
                .iter()
                .map(|n| {
                    let was = if layer.boundary.is_some() {
                        layer.checks.contains_key(&n.id)
                    } else {
                        !n.hits.is_empty()
                    };
                    let c = tick(
                        format!(
                            "{}  {} · {} · {}",
                            n.steps.join(", "),
                            n.name(),
                            n.file,
                            n.line
                        )
                        .trim(),
                        options.len() <= 16 && (by_selection || was),
                    );
                    list.append(&c);
                    (n.id, c)
                })
                .collect(),
        );
        all.append(&list);
        let compare = gtk::CheckButton::new();
        compare.set_child(Some(&kit::hint(&tr!("boundary-compare"))));
        compare.set_active(true);
        let chat = a.host.get::<ChatState>("chat").filter(|c| {
            !c.model.trim().is_empty()
                && matches!(c.provider.as_str(), "codex" | "claude" | "gemini")
        });
        let agent = gtk::CheckButton::new();
        let by = chat.as_ref().map_or(String::new(), |c| {
            format!(" · {} {}", c.provider_name, c.model)
        });
        agent.set_child(Some(&kit::hint(&(tr!("boundary-agent") + &by))));
        agent.set_active(chat.is_some());
        agent.set_sensitive(chat.is_some());
        all.append(&compare);
        all.append(&agent);
        all.append(&kit::hint(&tr!(if chat.is_some() {
            "boundary-provider"
        } else {
            "boundary-local"
        })));
        // Programs the person pointed out, by the name the engine knows them by.
        let tools: Rc<RefCell<HashMap<&'static str, String>>> = Rc::default();
        all.append(&kit::disclosure(&tr!("boundary-runtime"), {
            let tools = tools.clone();
            move || {
                let shown = kit::hint("").selectable();
                let (tools, said) = (tools.clone(), shown.clone());
                let pick = kit::ghost_slow(
                    "document-open-symbolic",
                    &tr!("changes-open-file"),
                    move || {
                        let (tools, said) = (tools.clone(), said.clone());
                        async move {
                            let Some(path) =
                                app().pick_file(&tr!("boundary-runtime"), &[], None).await
                            else {
                                return true;
                            };
                            let file = Path::new(&path)
                                .file_name()
                                .map(|n| n.to_string_lossy().to_lowercase())
                                .unwrap_or_default();
                            let Some(tool) = tool(&file) else {
                                said.set_text(&tr!("boundary-tools"));
                                return false;
                            };
                            tools.borrow_mut().insert(tool, path);
                            let mut all: Vec<String> = tools.borrow().values().cloned().collect();
                            all.sort();
                            said.set_text(&all.join("\n"));
                            true
                        }
                    },
                );
                pick.set_halign(gtk::Align::Start);
                col![4; kit::hint(&tr!("boundary-tools")), pick, shown].upcast()
            }
        }));
        all.append(&warn(tr!("boundary-consent")));
        let status = kit::tone("warn", "").selectable();
        let run = kit::primary_slow("media-playback-start-symbolic", &tr!("boundary-run"), {
            let (own, layer, status) = (Rc::downgrade(self), layer.clone(), status.clone());
            move || {
                let (own, layer, status, picks, tools, chat) = (
                    own.upgrade(),
                    layer.clone(),
                    status.clone(),
                    picks.clone(),
                    tools.clone(),
                    chat.clone(),
                );
                let (list, compare, agent) = (list.clone(), compare.clone(), agent.clone());
                async move {
                    let Some(own) = own.filter(|p| !p.busy.get()) else {
                        return false;
                    };
                    let targets: Vec<&SignalNode> = picks
                        .iter()
                        .filter(|p| p.1.is_active())
                        .filter_map(|p| layer.node(p.0))
                        .collect();
                    if !(1..=16).contains(&targets.len()) {
                        status.set_text(&tr!("boundary-count"));
                        return false;
                    }
                    let model = chat.as_ref().filter(|_| agent.is_active()).map(|c| {
                        json!({ "provider": c.provider, "model": c.model, "effort": Some(&c.effort).filter(|e| !e.is_empty()) })
                    });
                    let request = {
                        let t = tools.borrow();
                        json!({ "head": layer.report.head, "compare": compare.is_active(), "python": t.get("python"), "node": t.get("node"),
                            "clang": t.get("clang"), "rustc": t.get("rustc"), "agent": model, "targets": places(&targets) })
                    };
                    let enable = |on: bool| {
                        list.set_sensitive(on);
                        compare.set_sensitive(on);
                        agent.set_sensitive(on && chat.is_some());
                    };
                    enable(false);
                    status.set_text(&tr!("boundary-running"));
                    let answer = own.execute("signal-boundary", &layer, request).await;
                    enable(true);
                    let run = match answer {
                        Ok(v) => BoundaryRun::take(v),
                        Err(e) => {
                            status.set_text(&e);
                            return false;
                        }
                    };
                    if !run.cleaned
                        || Some(&run.head) != layer.report.head.as_ref()
                        || !own.current()
                    {
                        status.set_text(&tr!("guide-stale"));
                        return false;
                    }
                    let ids: Vec<i32> = targets.iter().map(|n| n.id).collect();
                    let first = targets.iter().flat_map(|n| &n.steps).next().cloned();
                    let mut next = (*layer).clone();
                    next.attach_boundary(run, &ids);
                    match next.boundary_focus.clone().or(first) {
                        // The result belongs beside the step it is about.
                        Some(step) => own.pin(&Rc::new(next), Some(step)),
                        None => own.keep(next),
                    }
                    true
                }
            }
        });
        run.set_halign(gtk::Align::Start);
        all.append(&run);
        all.append(&status);
        all.upcast()
    }
}
fn tool(file: &str) -> Option<&'static str> {
    // `python3.13` and `clang-18` are those programs too.
    let name = file
        .trim_end_matches(".exe")
        .trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-'));
    ["python", "node", "clang", "rustc"]
        .into_iter()
        .find(|t| *t == name)
        .or((name == "clang++").then_some("clang"))
}
fn tick(words: &str, on: bool) -> gtk::CheckButton {
    let c = gtk::CheckButton::new();
    c.set_child(Some(&kit::mono(words)));
    c.set_active(on);
    c
}
fn places(targets: &[&SignalNode]) -> Value {
    targets
        .iter()
        .map(|n| json!({ "file": n.file, "symbol": n.symbol, "line": n.line }))
        .collect()
}
/// Shared names and where each is written and read, as places in the report; the most used come first.
fn states(layer: &SignalOverlay) -> Vec<(String, Vec<(usize, usize)>)> {
    let mut all: Vec<(String, Vec<(usize, usize)>)> = Vec::new();
    for (i, n) in layer.report.nodes.iter().enumerate() {
        for (j, e) in n
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e.kind.as_str(), "read" | "write"))
        {
            match all.iter_mut().find(|s| s.0 == e.key) {
                Some(s) => s.1.push((i, j)),
                None => all.push((e.key.clone(), vec![(i, j)])),
            }
        }
    }
    all.sort_by_key(|s| std::cmp::Reverse(s.1.len()));
    for s in &mut all {
        s.1.sort_by_key(|&(i, j)| layer.report.nodes[i].events[j].kind != "write");
    }
    all
}

pub fn boundary_summary(run: &BoundaryRun) -> gtk::Widget {
    let whole = run.passed as usize == run.cases.len() && run.skipped.is_empty();
    let l = kit::tone(
        if run.failed > 0 {
            "danger"
        } else if whole {
            "success"
        } else {
            "warn"
        },
        &run.summary(),
    );
    let guard = (run.guard_failed > 0)
        .then(|| kit::hint(&tr!("boundary-guard-count", count = run.guard_failed)));
    col![4; l, kit::hint(&format!("{} · {}", run.source(), tr!("boundary-cleaned"))), guard]
        .upcast()
}
fn case(c: &BoundaryCase) -> gtk::Box {
    let category = if c.category == "agent" {
        "extra"
    } else {
        &c.category
    };
    let issue = c
        .issue
        .as_deref()
        .filter(|i| !i.is_empty() && *i != category)
        .map_or(String::new(), |i| {
            format!(" · {}", tr!(format!("boundary-{i}")))
        });
    let head = format!(
        "{} · {}{issue}",
        tr!(format!("boundary-{}", c.status)),
        tr!(format!("boundary-{category}"))
    );
    col![3; kit::tone(c.tone(), &head), kit::mono(&c.details()).selectable(), kit::hint(&c.basis_text())]
}
/// How one function stood up: the first case that needs a look, and the rest behind it.
pub fn boundary_details(layer: &SignalOverlay, n: &SignalNode) -> gtk::Widget {
    if layer.skipped.contains(&n.id) {
        return kit::tone("warn", &tr!("boundary-unsupported")).upcast();
    }
    let rows = layer.checks.get(&n.id).cloned().unwrap_or_default();
    let first = rows.iter().position(BoundaryCase::failed).or_else(|| {
        rows.iter()
            .position(|c| matches!(c.status.as_str(), "blocked" | "review"))
    });
    let rest: Vec<BoundaryCase> = rows
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != first)
        .map(|(_, c)| c.clone())
        .collect();
    let more = (!rest.is_empty()).then(|| {
        kit::disclosure(
            &format!("{} · {}", tr!("boundary-cases"), rest.len()),
            move || col![10; rest.iter().map(case).collect::<Vec<_>>()].upcast(),
        )
    });
    col![6; first.map(|i| case(&rows[i])), more].upcast()
}
