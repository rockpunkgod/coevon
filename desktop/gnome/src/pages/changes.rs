//! What changed in the code since the last commit, by step of the map: what an order was for and what went outside it, what
//! was pulled, and where the map no longer agrees with the code.

use super::blocked::{self, Blocked};
use crate::app::app;
use crate::model::host_types::{
    ProjectState, WorkspaceFile, WorkspacePulled, WorkspaceScope, WorkspaceState, WorkspaceTouch,
};
use crate::model::map::MapData;
use crate::tr::joined;
use crate::ui::keyed::{Item, Keyed, item};
use crate::ui::kit::{self, LabelExt};
use crate::{col, row, tr, version};
use adw::prelude::*;
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

pub struct Changes {
    pub root: gtk::Widget,
    head: Keyed,
    rows: Keyed,
    focus: RefCell<Option<String>>,
    /// What the guard refused the connected tools, on the map it was asked for, and what it was last asked about.
    blocked: RefCell<Option<(String, Blocked)>>,
    asked: RefCell<String>,
}

fn on_map(id: &str) -> gtk::Button {
    let id = id.to_owned();
    let b = kit::ghost("coevon-map-symbolic", &tr!("changes-on-map"), move || {
        app().reveal(&id, Some("graph"))
    });
    kit::tip(&b, &tr!("changes-on-map-tip"));
    b
}
fn open_file(file: &str) -> gtk::Button {
    let file = file.to_owned();
    kit::ghost(
        "document-open-symbolic",
        &tr!("changes-open-file"),
        move || app().open_code_at(&file, 1),
    )
}
fn outside_order(in_scope: Option<bool>) -> Option<gtk::Label> {
    (in_scope == Some(false)).then(|| kit::pill("warn", &tr!("changes-outside-order")))
}

fn pulled_card(d: &MapData, p: &WorkspacePulled) -> gtk::Widget {
    let mut said = tr!(
        "changes-pulled-said",
        files = p.files,
        steps = p.steps.len()
    );
    if p.outside > 0 {
        said += &tr!("changes-pulled-outside", count = p.outside);
    }
    let seen = kit::ghost_slow("object-select-symbolic", &tr!("changes-seen"), || async {
        app().host.call("seenPulled", Value::Null).await.is_ok()
    });
    kit::tip(&seen, &tr!("changes-seen-tip"));
    let all =
        col![8; kit::split(&col![2; kit::strong(&tr!("changes-pulled")), kit::hint(&said)], &seen)];
    for n in d.nodes() {
        let Some(touched) = p.steps.get(&n.id) else {
            continue;
        };
        let mut names: Vec<&str> = Vec::new();
        for t in touched {
            if !t.name.is_empty() && !names.contains(&t.name.as_str()) {
                names.push(&t.name);
            }
        }
        let words = col![2; kit::text(&format!("{} {}", n.id, n.title)), (!names.is_empty()).then(|| kit::mono(&joined(&names)).one_line())];
        all.append(&kit::split(&words, &on_map(&n.id)));
    }
    kit::card(&all).upcast()
}
fn scope_card(s: &WorkspaceScope, outside: i32) -> gtk::Widget {
    let state = if outside > 0 {
        kit::pill_tip(
            "warn",
            &tr!("changes-out-of-scope", count = outside),
            &tr!("changes-out-of-scope-tip"),
        )
    } else {
        kit::pill("success", &tr!("changes-in-scope"))
    };
    kit::card(&col![6; kit::strong(&tr!("changes-last-order", label = s.label.as_str())), kit::hint(&tr!("changes-order-scope", files = s.files)), state]).upcast()
}
fn step_card(id: &str, title: &str, list: &[WorkspaceTouch], focused: bool) -> gtk::Widget {
    let all = col![8; kit::split(&kit::strong(&format!("{id} {title}")), &on_map(id))];
    for t in list {
        let named = !t.name.is_empty();
        let at = if named {
            tr!(
                "changes-lines",
                file = t.file.as_str(),
                from = t.line.to_string(),
                to = t.end_line.to_string()
            )
        } else {
            t.file.clone()
        };
        let words = col![2;
            if named { kit::mono(&t.name).one_line() } else { kit::hint(&tr!("changes-no-function")) },
            kit::hint(&at).one_line()];
        let see = if named {
            let (id, t) = (id.to_owned(), t.clone());
            let b = kit::ghost(
                "text-x-generic-symbolic",
                &tr!("changes-see-code"),
                move || {
                    app()
                        .pages()
                        .graph
                        .drill
                        .to_function(&id, &t.file, &t.name, t.line);
                },
            );
            kit::tip(&b, &tr!("changes-see-code-tip"));
            b
        } else {
            open_file(&t.file)
        };
        all.append(&kit::split(
            &words,
            &row![4; outside_order(t.in_scope), see],
        ));
    }
    let card = kit::card(&all);
    if focused {
        let own = card.downgrade();
        kit::later(move || {
            if let Some(c) = own.upgrade() {
                kit::into_view(&c);
            }
        });
    }
    card.upcast()
}
fn outside_card(list: &[WorkspaceFile]) -> gtk::Widget {
    let all =
        col![8; kit::strong(&tr!("changes-off-map")), kit::hint(&tr!("changes-off-map-said"))];
    for f in list {
        all.append(&kit::split(
            &kit::mono(&f.file).one_line(),
            &row![4; outside_order(f.in_scope), open_file(&f.file)],
        ));
    }
    kit::card(&all).upcast()
}
fn follow_card(problems: i32) -> gtk::Widget {
    let copy = kit::secondary_slow("edit-copy-symbolic", &tr!("changes-copy-follow"), || {
        crate::entry::copy_improve_order()
    });
    kit::tip(&copy, &tr!("changes-copy-follow-tip"));
    kit::card(&col![8; kit::strong(&tr!("changes-check-problems", count = problems)), kit::hint(&tr!("changes-check-said")), copy]).upcast()
}

impl Changes {
    pub fn new() -> Self {
        let (head, rows) = (Keyed::new(0), Keyed::new(12));
        let body = kit::page_body(&rows.root, 960);
        let root = col![0; &head.root, body];
        Changes {
            root: root.upcast(),
            head,
            rows,
            focus: Default::default(),
            blocked: Default::default(),
            asked: Default::default(),
        }
    }
    /// The page is turned to: the guard may have refused something since.
    pub fn opened(&self) {
        self.asked.borrow_mut().clear();
    }
    /// Asks what the guard refused, once for each state of the map and the code. A limit that can't be read says so where
    /// it is set.
    fn look_for_blocked(&self, d: &Rc<MapData>, about: String) {
        if *self.asked.borrow() == about {
            return;
        }
        *self.asked.borrow_mut() = about;
        let d = d.clone();
        kit::go(async move {
            let found = blocked::read(&d, &[]).await.unwrap_or_default();
            app().pages().changes.set_blocked(&d, found);
        });
    }
    pub fn set_blocked(&self, d: &MapData, found: Option<Blocked>) {
        let found = found.map(|b| (d.path.clone(), b));
        if *self.blocked.borrow() != found {
            *self.blocked.borrow_mut() = found;
            self.refresh();
        }
    }
    pub fn show(&self, step: Option<&str>) {
        *self.focus.borrow_mut() = step.map(str::to_owned);
        self.refresh();
    }
    pub fn refresh(&self) {
        let a = app();
        let Some(d) = a.data() else {
            self.head.clear();
            self.rows.clear();
            return;
        };
        let w = a.host.get::<WorkspaceState>("workspace");
        self.look_for_blocked(&d, version!(d.path, d.doc.revision, w));
        let map = a
            .host
            .get::<ProjectState>("project")
            .and_then(|p| p.map_state);
        let problems = map.as_ref().map_or(0, |m| m.problems);
        let incomplete = map.is_some_and(|m| m.check_incomplete) || d.doc.resolved.check_incomplete;
        let drawn = d.nodes().next().is_some();

        let sub = w
            .as_ref()
            .filter(|w| w.problem.is_none() && w.files > 0)
            .map_or(String::new(), |w| {
                let outside = if w.outside.is_empty() {
                    String::new()
                } else {
                    tr!("changes-sub-outside", count = w.outside.len())
                };
                tr!("changes-sub", files = w.files, steps = w.steps.len()) + &outside
            });
        self.head.show(vec![item("head", version!(sub), move || {
            kit::page_head(960, &kit::hint(&sub), None)
        })]);
        self.head
            .root
            .set_visible(w.as_ref().is_some_and(|w| w.files > 0));

        let refused = self
            .blocked
            .borrow()
            .as_ref()
            .filter(|(map, _)| *map == d.path)
            .map(|(_, b)| b.clone());
        // First: a file let in now is there for the tool's next edit.
        let show = |mut cards: Vec<Item>| {
            if let Some(b) = refused {
                let d = d.clone();
                cards.insert(
                    0,
                    item("blocked", format!("{}{b:?}", version!(d.path)), move || {
                        blocked::card(&d, &b)
                    }),
                );
            }
            self.rows.show(cards);
        };
        let nothing = |icon: &'static str, words: String, more: String| {
            vec![item("none", version!(words, more), move || {
                kit::empty(icon, &words, &more, None, false).upcast()
            })]
        };
        let Some(w) = w else {
            return show(nothing(
                "view-refresh-symbolic",
                tr!("changes-reading"),
                tr!("changes-reading-said"),
            ));
        };
        if let Some(why) = w.problem {
            return show(nothing(
                "dialog-warning-symbolic",
                tr!("changes-unseen"),
                why,
            ));
        }
        if !incomplete && w.files == 0 && w.pulled.is_none() && (problems == 0 || !drawn) {
            return show(nothing(
                "object-select-symbolic",
                tr!("changes-none"),
                tr!("changes-none-said"),
            ));
        }
        let mut cards: Vec<Item> = Vec::new();
        if let Some(p) = w.pulled {
            let d = d.clone();
            cards.push(item("pulled", version!(p, d.path), move || {
                pulled_card(&d, &p)
            }));
        }
        if let Some(s) = w.scope.filter(|_| w.files > 0) {
            let out = w.out_of_scope.unwrap_or(0);
            cards.push(item("scope", version!(s, out), move || scope_card(&s, out)));
        }
        let focus = self.focus.borrow().clone();
        let mut order: Vec<_> = d.nodes().filter(|n| w.steps.contains_key(&n.id)).collect();
        order.sort_by_key(|n| Some(&n.id) != focus.as_ref());
        for n in order {
            let (id, title, list, focused) = (
                n.id.clone(),
                n.title.clone(),
                w.steps[&n.id].clone(),
                Some(&n.id) == focus.as_ref(),
            );
            cards.push(item(
                format!("step:{id}"),
                version!(title, list, focused),
                move || step_card(&id, &title, &list, focused),
            ));
        }
        if !w.outside.is_empty() {
            let list = w.outside;
            cards.push(item("outside", version!(list), move || outside_card(&list)));
        }
        if incomplete {
            cards.push(item("incomplete", version!(0), || {
                kit::card(&kit::hint(&tr!("check-incomplete"))).upcast()
            }));
        } else if problems > 0 && drawn {
            cards.push(item("follow", version!(problems), move || {
                follow_card(problems)
            }));
        }
        show(cards);
    }
}
