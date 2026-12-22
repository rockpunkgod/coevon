//! What is selected: what it is, what waits for the person, its code, its work and its criteria, and the change order
//! written from it.

mod composer;
mod edit;
mod function;
mod parts;

use crate::app::app;
use crate::graph::layout::short_name;
use crate::json::word;
use crate::model::activity::{self, StepRun};
use crate::model::host_types::TakePreviewState;
use crate::model::map::MapData;
use crate::tr::{data, joined};
use crate::ui::forms;
use crate::ui::keyed::{Item, Keyed, item};
use crate::ui::kit::{self, LabelExt, go};
use crate::ui::sections::Sections;
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use gtk::Align;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// What was typed for one item and not written into the map yet, or said about it.
#[derive(Default)]
struct Kept {
    criteria: HashMap<String, Vec<String>>,
    tests: HashMap<String, String>,
    /// By item and form: the words, and whether they are a problem.
    said: HashMap<(String, &'static str), (String, bool)>,
    /// By item: the title and the words of what was sent for it.
    notices: HashMap<(String, &'static str), String>,
}

pub struct Details {
    pub root: gtk::Widget,
    list: Keyed,
    sections: Rc<Sections>,
    composer: composer::Composer,
    /// The parts that change while the person may be typing in them.
    asks: RefCell<Option<Rc<Keyed>>>,
    results: RefCell<Option<Rc<Keyed>>>,
    evidence: RefCell<Option<Rc<Keyed>>>,
    takes: RefCell<HashMap<String, TakePreviewState>>,
    kept: RefCell<Kept>,
    shown: RefCell<String>,
}

/// An item of one map.
fn place(d: &MapData, id: &str) -> String {
    format!("{}|{id}", d.path)
}
fn show(id: &str) {
    let a = app();
    a.select(vec![id.into()], None);
    a.reveal(id, None);
}
fn spaced(w: &impl IsA<gtk::Widget>, top: i32) {
    w.set_margin_top(top);
}

/// The top of the pane: what the item is called, beside its short name.
fn header(chip: &str, class: &str, name: &str, sub: &str) -> gtk::Widget {
    let mark = gtk::Label::new(Some(chip));
    mark.add_css_class("item-chip");
    mark.add_css_class(class);
    mark.add_css_class(if chip.chars().count() > 4 {
        "caption-heading"
    } else {
        "heading"
    });
    mark.set_valign(Align::Start);
    let words = col![2; kit::title(name).selectable(), kit::hint(sub)];
    words.set_hexpand(true);
    words.set_valign(Align::Center);
    row![12; mark, words].upcast()
}

impl Details {
    pub fn new() -> Self {
        let list = Keyed::new(0);
        kit::margins(&list.root, 12, 16, 24);
        Details {
            root: kit::scroll(&list.root).upcast(),
            list,
            sections: Sections::new(&[]),
            composer: Default::default(),
            asks: Default::default(),
            results: Default::default(),
            evidence: Default::default(),
            takes: Default::default(),
            kept: Default::default(),
            shown: Default::default(),
        }
    }
    pub fn refresh(&self) {
        let a = app();
        let Some(d) = a.data() else {
            self.list.show(Vec::new());
            return;
        };
        if let Some(layer) = a
            .pages()
            .graph
            .drill
            .layer()
            .filter(|l| l.get("kind").map(word).as_deref() == Some("function"))
        {
            self.sections.clear();
            let key = version!(d.serial, layer.to_string());
            self.list.show(vec![item("function", key, move || {
                function::view(&d, layer)
            })]);
            return;
        }
        let sel = a.sel();
        let mut items = match sel.as_slice() {
            [] => {
                self.sections.clear();
                self.list
                    .show(vec![item("nothing", version!(d.serial), move || {
                        nothing(&d)
                    })]);
                return;
            }
            [one] => self.single(&d, one),
            _ => {
                self.sections.clear();
                self.multiple(&d, &sel)
            }
        };
        items.push(item("composer", version!(), || {
            app().pages().details.composer.view()
        }));
        self.list.show(items);
        self.composer.refresh();
    }

    /// Something the person sent for these items has arrived.
    pub fn tell(&self, title: &'static str, ids: &[String], words: &str) {
        let Some(d) = app().data() else { return };
        for id in ids {
            self.kept
                .borrow_mut()
                .notices
                .insert((place(&d, id), title), words.into());
        }
        app().refresh();
    }
    pub fn sync_composer(&self) {
        self.composer.sync();
    }
    pub fn open_tag(&self, id: &str) {
        let (sections, id) = (self.sections.clone(), id.to_owned());
        // The selection it belongs to is drawn first.
        gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(60), move || {
            sections.open(&id)
        });
    }
    pub fn toggle(&self, index: usize) -> bool {
        app().chrome().pane_open()
            && self.sections.root.parent().is_some()
            && self.sections.toggle(index)
    }
    pub fn focus_first(&self) {
        self.list.root.child_focus(gtk::DirectionType::TabForward);
    }

    fn single(&self, d: &Rc<MapData>, id: &str) -> Vec<Item> {
        let a = app();
        let key = place(d, id);
        if self.shown.replace(key.clone()) != key {
            self.kept.borrow_mut().said.retain(|_, said| said.1);
        }
        let mut out = Vec::new();
        let run = activity::steps(d).remove(id);
        let project = a.project();
        let state = project.and_then(|p| p.map_state);
        let signals = d.signals.borrow().clone();
        let owners: Vec<String> = d
            .team()
            .owners
            .get(id)
            .into_iter()
            .flatten()
            .map(|r| d.display_role(r))
            .collect();
        out.push(item(
            "head",
            version!(d.serial, id, owners, signals.as_ref().map(Rc::as_ptr)),
            {
                let (d, id) = (d.clone(), id.to_owned());
                move || parts::head(&d, &id, owners, signals.as_deref())
            },
        ));

        let overview = state
            .as_ref()
            .and_then(|s| s.overview.as_ref())
            .map(|o| o.get(id).is_some_and(|f| !f.is_empty()));
        let here = a.pages().graph.drill.is_at(id);
        if overview.is_some() || !here {
            let (id, step) = (id.to_owned(), d.is_step(id));
            out.push(item("enter", version!(id, overview), move || {
                enter(id, step, overview)
            }));
        }
        let draft = state
            .and_then(|s| s.draft)
            .map(|d| d.unreviewed)
            .unwrap_or_default();
        out.extend(
            d.stage_of(id)
                .filter(|s| draft.contains(&s.id))
                .map(|s| unreviewed(&s.id, &s.name)),
        );

        for title in ["details-answer-sent", "details-proposal-handled"] {
            let words = self
                .kept
                .borrow()
                .notices
                .get(&(key.clone(), title))
                .cloned();
            out.extend(words.map(|words| {
                let key = key.clone();
                item(title, version!(key, words), move || {
                    notice(key, title, &words)
                })
            }));
        }

        self.sections
            .show(&key, self.tags(d, id, run.as_ref()), None, false);
        self.fill();
        let root = self.sections.root.clone();
        out.push(item("sections", "", move || {
            spaced(&root, 16);
            root.upcast()
        }));
        if d.is_step(id) {
            let (d, id) = (d.clone(), id.to_owned());
            out.push(item("beside", version!(d.serial, id), move || {
                neighbours(&d, &id)
            }));
        }
        out
    }

    fn multiple(&self, d: &Rc<MapData>, sel: &[String]) -> Vec<Item> {
        let a = app();
        let mut out = vec![item("head", version!(d.serial, sel), {
            let (d, sel) = (d.clone(), sel.to_vec());
            move || many(&d, &sel)
        })];
        let draft = a
            .project()
            .and_then(|p| p.map_state)
            .and_then(|s| s.draft)
            .map(|d| d.unreviewed)
            .unwrap_or_default();
        let mut stages: Vec<&crate::model::map::Stage> = Vec::new();
        for s in sel
            .iter()
            .filter_map(|i| d.stage_of(i))
            .filter(|s| draft.contains(&s.id))
        {
            if stages.iter().all(|x| x.id != s.id) {
                stages.push(s);
            }
        }
        out.extend(stages.into_iter().map(|s| unreviewed(&s.id, &s.name)));
        let groups: Vec<String> = d
            .code_groups(sel)
            .iter()
            .map(|(file, names)| {
                if names.is_empty() {
                    file.clone()
                } else {
                    format!("{file}:{}", joined(names))
                }
            })
            .collect();
        if !groups.is_empty() {
            out.push(item("code", version!(d.serial, groups), {
                let d = d.clone();
                move || {
                    let b = col![4; kit::hint(&tr!("details-code-count", count = groups.len())), parts::code_list(&d, &groups)];
                    spaced(&b, 12);
                    b.upcast()
                }
            }));
        }
        let (d, sel) = (d.clone(), sel.to_vec());
        out.push(item("reach", parts::reach_version(&d, &sel), move || {
            let c = kit::card(&parts::reach(&d, &sel));
            spaced(&c, 16);
            c.upcast()
        }));
        out
    }

    /// Fills the open parts whose rows come and go while others are being typed in.
    fn fill(&self) {
        let a = app();
        let sel = a.sel();
        let (Some(d), [id]) = (a.data(), sel.as_slice()) else {
            return;
        };
        let on = |place: &RefCell<Option<Rc<Keyed>>>| {
            place.borrow().clone().filter(|k| k.root.parent().is_some())
        };
        let run: StepRun = activity::steps(&d).remove(id).unwrap_or_default();
        if let Some(k) = on(&self.asks) {
            k.show(parts::asks(&d, id, &run));
        }
        if let Some(k) = on(&self.results) {
            k.show(edit::results(&d, id, &run));
        }
        if let Some(k) = on(&self.evidence) {
            let rows = activity::evidence(&d, id);
            let ids: Vec<_> = rows
                .iter()
                .map(|(e, t)| (e.id.clone(), t.as_ref().map(|t| t.id.clone())))
                .collect();
            k.show(vec![item("rows", version!(ids), move || {
                crate::ui::runs::evidence(&rows)
            })]);
        }
    }
    /// A new part of that kind, filled once it has its place.
    fn live(&self, place: &RefCell<Option<Rc<Keyed>>>, gap: i32) -> gtk::Box {
        let k = Rc::new(Keyed::new(gap));
        let root = k.root.clone();
        *place.borrow_mut() = Some(k);
        kit::later(|| app().pages().details.fill());
        root
    }

    fn note(&self, place: &str, form: &'static str, words: &str, problem: bool) {
        let key = (place.to_owned(), form);
        let mut kept = self.kept.borrow_mut();
        if words.is_empty() {
            kept.said.remove(&key);
        } else {
            kept.said.insert(key, (words.into(), problem));
        }
    }
    fn noted(&self, place: &str, form: &'static str) -> Option<(String, bool)> {
        self.kept
            .borrow()
            .said
            .get(&(place.to_owned(), form))
            .cloned()
    }
}

fn nothing(d: &MapData) -> gtk::Widget {
    let lanes: Vec<gtk::Widget> = d
        .lanes
        .iter()
        .map(|l| {
            let note = if l.note.is_empty() {
                String::new()
            } else {
                tr!("details-text", note = l.note.as_str())
            };
            let dot = gtk::Label::new(Some("●"));
            dot.add_css_class(&format!("lane-{}", d.slot(&l.id) % 6));
            dot.set_valign(Align::Start);
            row![6; dot, kit::hint(&(d.lane_name(l) + &note)).grow()].upcast()
        })
        .collect();
    let summary = (!d.doc.summary.is_empty()).then(|| kit::hint(&d.doc.summary));
    col![12; kit::title(&tr!("details-properties")), kit::hint(&tr!("details-click-step-or-interface")),
        kit::explain(&tr!("details-how-do-i-select"), &tr!("details-shift-click-select-run")),
        kit::card(&col![6; kit::strong(&d.project), summary, lanes])].upcast()
}

fn enter(id: String, step: bool, overview: Option<bool>) -> gtk::Widget {
    if overview == Some(false) {
        let l = kit::hint(&tr!("overview-folder-only"));
        spaced(&l, 12);
        return l.upcast();
    }
    let (icon, words, tip) = match (overview.is_some(), step) {
        (true, _) => (
            "folder-symbolic",
            "entry-open-map",
            "overview-choose-folder",
        ),
        (_, true) => (
            "go-down-symbolic",
            "details-enter-step",
            "details-see-functions-in-step",
        ),
        _ => (
            "go-down-symbolic",
            "details-enter-interface",
            "details-see-functions-use-or",
        ),
    };
    let b = kit::secondary(icon, &tr!(words), move || {
        let a = app();
        if a.view.get() != "graph"
            && a.project()
                .and_then(|p| p.map_state)
                .is_none_or(|m| m.overview.is_none())
        {
            a.go_to("graph");
        }
        a.pages().graph.drill.enter(&id);
    });
    kit::tip(&b, &tr!(tip));
    b.set_halign(Align::Start);
    spaced(&b, 12);
    b.upcast()
}

/// A stage of a draft that nobody has looked at yet.
fn unreviewed(id: &str, name: &str) -> Item {
    let (id, name) = (id.to_owned(), name.to_owned());
    item(format!("draft {id}"), version!(name), move || {
        let stage = id.clone();
        let looked = kit::ghost(
            "object-select-symbolic",
            &tr!("details-stage-reviewed", id = id.as_str()),
            move || {
                let stage = stage.clone();
                go(async move { crate::entry::review_draft(&[stage]).await });
            },
        );
        looked.set_halign(Align::Start);
        kit::tip(&looked, &tr!("details-you-ve-looked-at"));
        let b =
            col![4; kit::hint(&tr!("details-draft-worked-out-from", id = id, name = name)), looked];
        spaced(&b, 12);
        b.upcast()
    })
}

fn notice(place: String, title: &'static str, words: &str) -> gtk::Widget {
    let close = kit::icon_button("window-close-symbolic", &tr!("tags-close"), move || {
        app()
            .pages()
            .details
            .kept
            .borrow_mut()
            .notices
            .remove(&(place.clone(), title));
        app().refresh();
    });
    close.set_valign(Align::Start);
    let said = forms::banner("success", &tr!(title), words, None);
    if let Some(b) = said.downcast_ref::<gtk::Box>() {
        b.append(&close);
    }
    spaced(&said, 12);
    said
}

/// The step before and the one after, on the line it moves along.
fn neighbours(d: &MapData, id: &str) -> gtk::Widget {
    let (before, after) = d.around(&[id.to_owned()]);
    let side = |s: Option<&crate::model::map::Step>, label: &str, none: &str| {
        let name = s.map_or(tr!("neighbour-none"), |s| {
            format!("{} {}", data(&s.id), data(&s.title))
        });
        let label = tr!(label);
        let b = gtk::Button::new();
        b.set_child(Some(
            &col![2; kit::hint(&label), kit::text(&name).one_line()],
        ));
        b.add_css_class("row-button");
        b.set_hexpand(true);
        b.set_sensitive(s.is_some());
        kit::name(
            &b,
            &s.map_or_else(|| tr!(none), |s| format!("{label} {} {}", s.id, s.title)),
        );
        if let Some(id) = s.map(|s| s.id.clone()) {
            b.connect_clicked(move |_| show(&id));
        }
        b
    };
    let both = row![8; side(before, "details-previous-step", "neighbour-no-previous"), side(after, "details-next-step", "neighbour-no-next")];
    both.set_homogeneous(true);
    spaced(&both, 16);
    both.upcast()
}

fn many(d: &Rc<MapData>, sel: &[String]) -> gtk::Widget {
    let mut places: Vec<String> = Vec::new();
    for i in sel {
        let p = d
            .stage_of(i)
            .map_or_else(|| tr!("nav-modules"), |s| format!("{} {}", s.id, s.name));
        if !places.contains(&p) {
            places.push(p);
        }
    }
    let run = if d.contiguous(sel) {
        tr!("details-one-continuous-run")
    } else {
        String::new()
    };
    let head = header(
        &sel.len().to_string(),
        "chosen",
        &d.label(sel),
        &(tr!("details-count-4", count = sel.len(), join = joined(&places)) + &run),
    );
    let links: Vec<gtk::Button> = sel
        .iter()
        .take(30)
        .map(|i| {
            let id = i.clone();
            kit::link(&format!("{i}  {}", d.title(i)), move || show(&id))
        })
        .collect();
    let more =
        (sel.len() > 30).then(|| kit::hint(&tr!("details-anchors", anchors = sel.len() - 30)));
    let list = col![2; links, more];
    spaced(&list, 16);
    col![0; head, list].upcast()
}

/// Small buttons that each lead to another item.
fn chips(rows: impl IntoIterator<Item = (String, String, Option<String>)>) -> gtk::Box {
    let all: Vec<gtk::Button> = rows
        .into_iter()
        .map(|(id, words, tip)| {
            let b = gtk::Button::new();
            b.set_child(Some(&kit::text(&words).one_line()));
            b.add_css_class("pill-tag");
            if let Some(tip) = tip {
                kit::tip(&b, &tip);
            }
            b.connect_clicked(move |_| show(&id));
            b
        })
        .collect();
    wrap![all]
}
