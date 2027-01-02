//! What the project does, in parts a person knows: which of them an agent may change, what else that touches, and a goal
//! to try on a copy.

mod cards;
mod diagnostics;
mod editors;
mod evidence;
mod plan;
mod trace;

use crate::app::app;
use crate::engine;
use crate::model::guide::{Guide, Scope};
use crate::model::host_types::{ProjectState, ReviewState, TaskCard, TasksState, TodoState};
use crate::model::map::MapData;
use crate::model::same_path;
use crate::ui::keyed::{Item, Keyed, item};
use crate::ui::kit::{self, LabelExt, go};
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

/// How many cards, places or findings are shown before asking for more.
const SOME: usize = 18;
const WIDTH: i32 = 1300;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Show {
    #[default]
    All,
    Pages,
    Api,
    Selected,
    Impact,
}

pub struct GuidePage {
    pub root: gtk::Widget,
    head: Keyed,
    cards: Keyed,
    status: Keyed,
    summary: Keyed,
    both: gtk::Widget,
    scroll: gtk::ScrolledWindow,
    goal: kit::Area,
    goal_label: gtk::Label,
    try_it: gtk::Button,
    undo: gtk::Button,
    explain: gtk::Button,
    note: gtk::Label,
    chosen: RefCell<BTreeSet<usize>>,
    show: Cell<Show>,
    query: RefCell<String>,
    shown: Cell<usize>,
    columns: Cell<usize>,
    /// The file of a part that was just added, kept first until the page is left.
    added: RefCell<Option<String>>,
    /// The guide on screen, by where it lives, and the reading of the map that is being read for.
    seen: Cell<*const Guide>,
    reading: Cell<usize>,
    failed: RefCell<Option<(usize, String)>>,
    diagnose: Cell<bool>,
}

/// The project the background service has open, when it is this very map.
fn bound(d: &MapData) -> Option<ProjectState> {
    let a = app();
    a.project().filter(|p| {
        a.host.connected()
            && same_path(&d.path, &p.map)
            && same_path(d.repo(), &p.repo)
            && d.doc.revision == p.revision
    })
}
/// Still the map and the guide a question was asked about.
fn still(d: &Rc<MapData>, g: &Rc<Guide>) -> bool {
    let a = app();
    a.data().is_some_and(|x| Rc::ptr_eq(&x, d)) && a.guide().is_some_and(|x| Rc::ptr_eq(&x, g))
}
fn undoable() -> Vec<TaskCard> {
    let tasks = app().host.get::<TasksState>("tasks").unwrap_or_default();
    tasks
        .cards
        .into_iter()
        .filter(|t| t.can_undo && t.attempt.is_some())
        .collect()
}
fn review_open() -> bool {
    app().host.get::<ReviewState>("review").is_some()
}
fn preparing() -> bool {
    app()
        .host
        .get::<TodoState>("todos")
        .is_some_and(|t| t.preparing)
}

impl GuidePage {
    pub fn new() -> Self {
        let own = |act: fn(&GuidePage)| move || act(&app().pages().guide);
        let slow =
            |b: &gtk::Button, work: fn() -> std::pin::Pin<Box<dyn Future<Output = bool>>>| {
                b.connect_clicked(move |b| go(kit::working(b.clone(), work())));
            };
        let (try_it, undo, explain) = (gtk::Button::new(), gtk::Button::new(), gtk::Button::new());
        try_it.add_css_class("suggested-action");
        explain.add_css_class("flat");
        explain.set_halign(gtk::Align::Start);
        slow(&try_it, || Box::pin(plan::start_trial()));
        slow(&undo, || Box::pin(plan::undo()));
        slow(&explain, || Box::pin(plan::explain(Vec::new())));
        let goal = kit::Area::new("", " ", 80, 156);
        goal.on_change(move |_| own(GuidePage::show_actions)());
        let (goal_label, note) = (kit::hint(""), kit::hint(""));
        goal_label.set_mnemonic_widget(Some(&goal.view));
        let summary = Keyed::new(12);
        let side = kit::card(
            &col![14; &summary.root, col![4; &goal_label, &goal], wrap![&try_it, &undo], &note, &explain],
        );

        let cards = Keyed::new(12);
        // As wide as the cards, and told when that changes.
        let ruler = gtk::DrawingArea::new();
        ruler.set_content_height(1);
        ruler.connect_resize(|_, width, _| {
            let a = app();
            let own = &a.pages().guide;
            let across = (((width + 30) / 230).clamp(1, 4)) as usize;
            if own.columns.replace(across) != across {
                a.refresh();
            }
        });
        let list = col![0; &ruler, &cards.root];
        list.set_hexpand(true);
        let both = kit::panel_grid(&list, 20);
        let body = kit::beside(&both, &both, &side, 320, WIDTH, 760.0);
        body.set_vexpand(true);
        let scroll = body
            .child()
            .and_downcast::<gtk::ScrolledWindow>()
            .expect("a page scrolls");
        let (head, status) = (Keyed::new(0), Keyed::new(0));
        status.root.set_valign(gtk::Align::Center);
        status.root.set_halign(gtk::Align::Center);
        status.root.set_vexpand(true);
        GuidePage {
            root: col![0; &head.root, &status.root, body.clone().upcast::<gtk::Widget>()].upcast(),
            head,
            cards,
            status,
            summary,
            both: body.upcast(),
            scroll,
            goal,
            goal_label,
            try_it,
            undo,
            explain,
            note,
            chosen: Default::default(),
            show: Default::default(),
            query: Default::default(),
            shown: Cell::new(SOME),
            columns: Cell::new(1),
            added: Default::default(),
            seen: Cell::new(std::ptr::null()),
            reading: Default::default(),
            failed: Default::default(),
            diagnose: Default::default(),
        }
    }

    /// Another project is being opened.
    pub fn clear(&self) {
        self.goal.set_text("");
        self.added.borrow_mut().take();
        self.failed.borrow_mut().take();
        self.lock();
    }
    /// The work went to a task, so the next one starts from nothing.
    pub fn finish_trial(&self) {
        self.goal.set_text("");
        self.lock();
        app().refresh();
    }
    fn lock(&self) {
        self.chosen.borrow_mut().clear();
        self.show.set(Show::All);
        self.shown.set(SOME);
    }
    pub fn diagnose_when_ready(&self) {
        self.diagnose.set(true);
        self.opened();
        self.show_diagnostics();
    }
    fn show_diagnostics(&self) {
        if app().guide().is_some() && self.diagnose.replace(false) {
            diagnostics::show();
        }
    }
    /// Reads what the project does, once for each reading of its map.
    pub fn opened(&self) {
        let a = app();
        let Some(d) = a.data() else { return };
        let tried = self
            .failed
            .borrow()
            .as_ref()
            .is_some_and(|f| f.0 == d.serial);
        if d.features.borrow().is_some() || self.reading.get() == d.serial || tried {
            return;
        }
        self.reading.set(d.serial);
        go(async move {
            let read = engine::guide(&d).await.and_then(|g| {
                if g.doc.revision == d.doc.revision {
                    Ok(g)
                } else {
                    Err(tr!("guide-stale"))
                }
            });
            let a = app();
            let own = &a.pages().guide;
            if own.reading.get() == d.serial {
                own.reading.set(0);
            }
            if a.data().is_none_or(|x| x.serial != d.serial) {
                return;
            }
            match read {
                Ok(g) => *d.features.borrow_mut() = Some(Rc::new(g)),
                Err(e) => *own.failed.borrow_mut() = Some((d.serial, e)),
            }
            a.refresh();
            own.show_diagnostics();
        });
    }
    fn again(&self) {
        self.failed.borrow_mut().take();
        self.opened();
        app().refresh();
    }

    pub fn refresh(&self) {
        let a = app();
        self.goal_label.set_text(&tr!("guide-goal"));
        self.goal
            .view
            .update_property(&[gtk::accessible::Property::Label(&tr!("guide-goal"))]);
        self.goal.set_placeholder(&tr!("guide-placeholder"));
        self.note.set_text(&tr!("guide-preview-note"));
        kit::say(
            &self.try_it,
            "media-playback-start-symbolic",
            &tr!("guide-trial"),
        );
        kit::say(&self.undo, "edit-undo-symbolic", &tr!("guide-undo"));
        kit::say(
            &self.explain,
            "chat-message-new-symbolic",
            &tr!("guide-explain"),
        );
        kit::tip(&self.explain, &tr!("guide-explain-tip"));

        let Some(d) = a.data() else {
            self.both.set_visible(false);
            self.head.clear();
            self.status.clear();
            return;
        };
        let guide = a.guide();
        let now = guide.as_ref().map_or(std::ptr::null(), Rc::as_ptr);
        if self.seen.replace(now) != now {
            self.lock();
        }
        let query = a.query.borrow().clone();
        if self.query.replace(query.clone()) != query {
            self.shown.set(SOME);
            self.scroll.vadjustment().set_value(0.0);
        }
        let Some(g) = guide else {
            self.opened();
            self.both.set_visible(false);
            self.head.clear();
            self.status.root.set_visible(true);
            let failed = self
                .failed
                .borrow()
                .as_ref()
                .filter(|f| f.0 == d.serial)
                .map(|f| f.1.clone());
            self.status
                .show(vec![item("status", version!(failed), move || {
                    reading(failed)
                })]);
            return;
        };
        self.status.root.set_visible(false);
        self.both.set_visible(true);
        let chosen = self.chosen.borrow().clone();
        let scope = g.scope(&chosen);
        let order = self.order(&d, &g, &chosen, &query);
        self.head.show(vec![self.top(
            &g,
            order.len(),
            !chosen.is_empty() || !query.is_empty(),
        )]);
        self.show_cards(&d, &g, &chosen, &scope, order);
        self.summary.show(plan::summary(&g, &chosen, scope));
        self.show_actions();
    }
    fn show_actions(&self) {
        let a = app();
        let (d, g) = (a.data(), a.guide());
        let ready = d.is_some_and(|d| bound(&d).is_some());
        let chosen = self.chosen.borrow();
        self.explain.set_sensitive(
            ready
                && g.as_ref()
                    .is_some_and(|g| g.doc.groups.iter().any(|x| !x.ids.is_empty())),
        );
        let free = g.is_some_and(|g| !chosen.is_empty() && g.scope(&chosen).blocked.is_empty());
        self.try_it
            .set_sensitive(ready && free && !self.goal.text().trim().is_empty() && !preparing());
        let can = ready && !undoable().is_empty();
        self.undo.set_sensitive(can);
        kit::tip(
            &self.undo,
            &tr!(if can {
                "guide-undo-tip"
            } else {
                "guide-nothing"
            }),
        );
    }

    /// How much there is, what can be done with all of it, and which parts are shown.
    fn top(&self, g: &Rc<Guide>, count: usize, busy: bool) -> Item {
        let issues = g.doc.diagnostics.as_ref().map(|r| r.errors + r.review);
        let many = g.doc.groups.len() > SOME;
        let (pages, api) = (
            many && g.doc.groups.iter().any(|x| !x.page().is_empty()),
            many && g.doc.groups.iter().any(|x| x.is_api()),
        );
        let (show, some) = (self.show.get(), !self.chosen.borrow().is_empty());
        item(
            "head",
            version!(issues, many, pages, api, show, some, count, busy),
            move || {
                let l = kit::hint(&tr!("guide-count", count = count));
                l.set_valign(gtk::Align::Center);
                let check = issues.map(|n| {
                    let more = if n > 0 {
                        format!(" · {n}")
                    } else {
                        String::new()
                    };
                    kit::secondary(
                        "emblem-ok-symbolic",
                        &(tr!("guide-diagnose") + &more),
                        diagnostics::show,
                    )
                });
                let find = kit::ghost("system-search-symbolic", &tr!("signals-title"), || {
                    crate::pages::signals::show(false)
                });
                let editors = kit::secondary_slow(
                    "network-wired-symbolic",
                    &tr!("guide-connect"),
                    editors::open,
                );
                let map = kit::ghost("coevon-map-symbolic", &tr!("guide-inspect-map"), || {
                    app().go_to("graph")
                });
                let rebuild = kit::ghost(
                    "view-refresh-symbolic",
                    &tr!("guide-rebuild-map"),
                    crate::entry::rebuild,
                );
                kit::tip(&rebuild, &tr!("guide-rebuild-map-tip"));
                let filters = (many || busy).then(|| {
                    let all = [
                        (true, Show::All, "guide-filter-all"),
                        (pages, Show::Pages, "guide-filter-pages"),
                        (api, Show::Api, "guide-filter-api"),
                        (true, Show::Selected, "guide-filter-selected"),
                        (true, Show::Impact, "guide-filter-impact"),
                    ];
                    let all: Vec<gtk::ToggleButton> = all
                        .into_iter()
                        .filter(|o| o.0)
                        .map(|(_, to, words)| {
                            let b = gtk::ToggleButton::with_label(&tr!(words));
                            b.add_css_class("pill-tag");
                            b.set_active(to == show);
                            b.set_sensitive(some || !matches!(to, Show::Selected | Show::Impact));
                            b.connect_clicked(move |_| app().pages().guide.choose(to));
                            b
                        })
                        .collect();
                    wrap![all]
                });
                kit::page_head(
                    WIDTH,
                    &col![10; kit::hint(&tr!("guide-intro")), wrap![check, find, editors, map, rebuild, l], filters],
                    None,
                )
            },
        )
    }
    fn choose(&self, to: Show) {
        self.show.set(to);
        self.shown.set(SOME);
        self.scroll.vadjustment().set_value(0.0);
        let a = app();
        if !a.query.borrow().is_empty() {
            a.chrome().search.set_text("");
            a.search("");
        }
        a.refresh();
    }
    fn toggle(&self, i: usize, on: bool) {
        let none = {
            let mut c = self.chosen.borrow_mut();
            if on {
                c.insert(i)
            } else {
                c.remove(&i)
            };
            c.is_empty()
        };
        if none && matches!(self.show.get(), Show::Selected | Show::Impact) {
            self.show.set(Show::All);
        }
        app().refresh();
    }

    /// The parts to show, in the order they lead to one another.
    fn order(&self, d: &MapData, g: &Guide, chosen: &BTreeSet<usize>, query: &str) -> Vec<usize> {
        let groups = &g.doc.groups;
        let q = query.to_lowercase();
        let hit = |s: &str| s.to_lowercase().contains(&q);
        let subset: Vec<usize> = match self.show.get() {
            Show::All => (0..groups.len()).collect(),
            Show::Pages => (0..groups.len())
                .filter(|&i| !groups[i].page().is_empty())
                .collect(),
            Show::Api => (0..groups.len()).filter(|&i| groups[i].is_api()).collect(),
            Show::Selected => chosen.iter().copied().collect(),
            Show::Impact => chosen.iter().copied().chain(g.affected(chosen)).collect(),
        };
        let visible: HashSet<usize> = subset
            .into_iter()
            .filter(|&i| {
                let x = &groups[i];
                q.is_empty()
                    || hit(&x.name)
                    || hit(&g.name(i))
                    || x.routes.iter().any(|r| hit(&r.label()))
                    || x.read_only_file.as_deref().is_some_and(hit)
                    || x.files.iter().any(|f| hit(f))
                    || x.ids.iter().any(|id| hit(id) || hit(&d.title(id)))
            })
            .collect();
        let mut order = g.diagram(&visible);
        if let Some(at) = self
            .added
            .borrow()
            .as_ref()
            .and_then(|f| order.iter().position(|&i| groups[i].files.contains(f)))
        {
            let first = order.remove(at);
            order.insert(0, first);
        }
        order
    }
    fn show_cards(
        &self,
        d: &Rc<MapData>,
        g: &Rc<Guide>,
        chosen: &BTreeSet<usize>,
        scope: &Scope,
        order: Vec<usize>,
    ) {
        let across = self.columns.get();
        let context: Option<Rc<HashSet<usize>>> =
            (self.show.get() == Show::Impact).then(|| Rc::new(order.iter().copied().collect()));
        let shown = self.shown.get().next_multiple_of(across);
        let mut out: Vec<Item> = order
            .iter()
            .take(shown)
            .copied()
            .collect::<Vec<_>>()
            .chunks(across)
            .enumerate()
            .map(|(n, ids)| {
                let state: Vec<(usize, bool, bool)> = ids
                    .iter()
                    .map(|i| (*i, chosen.contains(i), scope.blocked.contains(i)))
                    .collect();
                let (d, g, context) = (d.clone(), g.clone(), context.clone());
                let seen = version!(
                    Rc::as_ptr(&g),
                    state,
                    across,
                    context.as_ref().map(|c| c.len())
                );
                item(format!("row {n}"), seen, move || {
                    cards::line(&d, &g, &state, across, context.as_deref())
                })
            })
            .collect();
        let more = order.len().saturating_sub(shown);
        if order.is_empty() {
            out.push(item("none", version!(), || {
                kit::hint(&tr!("guide-empty")).upcast()
            }));
        } else if more > 0 {
            out.push(item("more", version!(more), move || {
                let b = kit::ghost(
                    "pan-down-symbolic",
                    &tr!("guide-more", count = more),
                    || {
                        let a = app();
                        let shown = &a.pages().guide.shown;
                        shown.set(shown.get() + SOME);
                        a.refresh();
                    },
                );
                b.set_halign(gtk::Align::Start);
                b.upcast()
            }));
        }
        self.cards.show(out);
    }
}

fn reading(failed: Option<String>) -> gtk::Widget {
    match failed {
        None => {
            let s = gtk::Spinner::new();
            s.start();
            row![10; s, kit::hint(&tr!("guide-reading"))].upcast()
        }
        Some(why) => {
            let more = kit::disclosure(&tr!("guide-details"), move || {
                kit::mono(&why).selectable().upcast()
            });
            let again = kit::secondary("view-refresh-symbolic", &tr!("guide-retry"), || {
                app().pages().guide.again()
            });
            again.set_halign(gtk::Align::Start);
            col![10; kit::hint(&tr!("guide-unavailable")), more, again].upcast()
        }
    }
}
