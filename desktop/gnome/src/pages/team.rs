//! Agents working as a team: who is on it, what each may do and whom each hands work to; and what a run did, round by round,
//! up to the person's own yes before anything reaches their branch.

use crate::app::app;
use crate::model::host_types::ProjectState;
use crate::model::team::{
    self as words, Round, client, error, files, get, issue, list, model, name, phase, role, say,
};
use crate::ui::forms;
use crate::ui::keyed::{Item, Keyed, item};
use crate::ui::kit::{self, Area, LabelExt, Timer, go};
use crate::{col, row, version, wrap};
use adw::prelude::*;
use gtk::{cairo, gdk, glib};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

const KINDS: [&str; 4] = ["assign", "handoff", "review", "rework"];
const CARD: i32 = 210;
const STRIDE: i32 = 250;
const EDGE: f64 = 14.0;

#[derive(Default)]
struct Work {
    draft: Option<Value>,
    saved: Option<Value>,
    state: Value,
    issues: Value,
    project: String,
    member: Option<usize>,
    edge: Option<usize>,
    dirty: bool,
}

/// One relation as it was drawn, to find the one clicked on.
struct Route {
    edge: usize,
    points: [(f64, f64); 4],
    kind: String,
}

pub struct Team {
    pub root: gtk::Widget,
    head: Keyed,
    parts: gtk::Stack,
    intro: Keyed,
    tools: Keyed,
    runs: Keyed,
    work: RefCell<Work>,
    on_runs: Cell<bool>,
    busy: Cell<bool>,
    merging: Cell<bool>,
    shown: RefCell<String>,
    problems: gtk::Box,
    canvas: gtk::Fixed,
    drawn: gtk::DrawingArea,
    routes: Rc<RefCell<Vec<Route>>>,
    editor: gtk::Box,
    beside: gtk::Widget,
    errors: RefCell<Vec<(String, gtk::Label)>>,
    check: Timer,
}

fn with<R>(act: impl FnOnce(&Team) -> R) -> R {
    act(&app().pages().team)
}
fn array<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    list(v.get(key))
}
fn some(v: &Value) -> bool {
    v.as_array().is_some_and(|a| !a.is_empty())
}
fn button(key: &str, act: impl Fn() + 'static) -> gtk::Button {
    kit::secondary("", &say(key), act)
}

impl Team {
    pub fn new() -> Self {
        let (head, runs) = (Keyed::new(0), Keyed::new(12));
        let (problems, editor) = (col![4], col![8]);
        let canvas = gtk::Fixed::new();
        let drawn = gtk::DrawingArea::new();
        let routes: Rc<RefCell<Vec<Route>>> = Default::default();
        let own = routes.clone();
        drawn.set_draw_func(move |_, cr, _, _| own.borrow().iter().for_each(|r| draw(cr, r)));
        let click = gtk::GestureClick::new();
        let own = routes.clone();
        click.connect_pressed(move |_, _, x, y| {
            let hit = own
                .borrow()
                .iter()
                .map(|r| (r.edge, away(r, x, y)))
                .filter(|h| h.1 < 8.0)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((edge, _)) = hit {
                with(|t| t.pick(None, Some(edge)));
            }
        });
        drawn.add_controller(click);

        let (intro, tools) = (Keyed::new(12), Keyed::new(0));
        let left = col![10; &tools.root, kit::scroll_code(&canvas, 0)];
        left.set_hexpand(true);
        let both = row![16; left];
        let config = col![12; &intro.root, &problems, &both];
        let page = kit::beside(&config, &both, &editor, 310, 1200, 800.0);
        let parts = gtk::Stack::new();
        parts.add_named(&page, Some("config"));
        parts.add_named(&kit::page_body(&runs.root, 960), Some("runs"));
        parts.set_vexpand(true);
        Team {
            root: col![0; &head.root, &parts].upcast(),
            head,
            parts,
            intro,
            tools,
            runs,
            work: Default::default(),
            on_runs: Cell::new(false),
            busy: Cell::new(false),
            merging: Cell::new(false),
            shown: Default::default(),
            problems,
            canvas,
            drawn,
            routes,
            editor,
            beside: both.upcast(),
            errors: Default::default(),
            check: Timer::new(350, || {
                go(async { app().pages().team.validate(false).await })
            }),
        }
    }
    pub fn opened(&self) {
        self.refresh();
    }
    pub fn show_runs(&self) {
        self.on_runs.set(true);
        self.refresh();
    }
    pub fn refresh(&self) {
        let a = app();
        let (runs, raw) = (self.on_runs.get(), a.host.raw("team"));
        {
            let project = a
                .host
                .get::<ProjectState>("project")
                .map_or(String::new(), |p| p.repo);
            let mut w = self.work.borrow_mut();
            if w.project != project {
                *w = Work {
                    project,
                    member: Some(0),
                    ..Default::default()
                };
            }
            w.state = raw;
        }
        if !a.team() {
            return;
        }
        self.head.show(vec![item("head", version!(runs), move || {
            let tabs = forms::tabs(&[say("config"), say("runs")], runs as usize, |i| {
                with(|t| t.on_runs.set(i == 1));
                kit::later(|| with(Team::refresh));
            });
            kit::page_head(if runs { 960 } else { 1200 }, &tabs, None)
        })]);
        self.parts
            .set_visible_child_name(if runs { "runs" } else { "config" });
        if runs {
            return self.show_all_runs();
        }
        let new = {
            let mut w = self.work.borrow_mut();
            let config = w.state.get("config").filter(|c| c.is_object()).cloned();
            let new = !w.dirty && config != w.saved;
            if new {
                w.issues = w.state.get("issues").cloned().unwrap_or_default();
                w.draft = config.clone();
                w.saved = config;
            }
            new
        };
        // Colours and words change with the theme and the language.
        let look = version!(kit_dark());
        if self.shown.replace(look.clone()) != look || new {
            self.render();
        }
    }
    fn render(&self) {
        self.intro.show(vec![item("intro", version!(0), || {
            let templates = wrap![];
            for (key, words) in [
                ("planImplementReview", "template-plan"),
                ("leadTwoWorkers", "template-lead"),
                ("crossReview", "template-cross"),
                ("solo", "template-solo"),
            ] {
                templates.append(&button(words, move || {
                    go(async move {
                        if app()
                            .confirm(&say("replace"), &say("replace-said"), &say("apply"))
                            .await
                        {
                            app()
                                .pages()
                                .team
                                .replace("teamTemplate", json!({ "template": key }))
                                .await;
                        }
                    })
                }));
            }
            col![12; kit::hint(&say("project-storage")), kit::hint(&say("template")), templates,
                wrap![button("import", || go(import())), button("export", || go(export())),
                    button("save", || go(async { app().pages().team.validate(true).await })),
                    button("validate", || go(async { app().pages().team.validate(false).await }))]]
            .upcast()
        })]);
        self.tools.show(vec![item("tools", version!(0), || {
            wrap![
                button("add-member", || with(Team::add_member)),
                button("add-edge", || with(Team::add_edge))
            ]
            .upcast()
        })]);
        self.beside.set_visible(self.work.borrow().draft.is_some());
        self.draw();
        self.edit();
        self.show_issues();
    }
    fn pick(&self, member: Option<usize>, edge: Option<usize>) {
        {
            let mut w = self.work.borrow_mut();
            (w.member, w.edge) = (member, edge);
        }
        self.draw();
        self.edit();
        self.show_issues();
    }
    /// Changes the draft. `again` when what is shown beside it depends on the change.
    fn change(&self, again: bool, act: impl FnOnce(&mut Work)) {
        {
            let mut w = self.work.borrow_mut();
            act(&mut w);
            w.dirty = true;
        }
        if again {
            // After the control that changed has finished with it.
            kit::later(|| {
                with(|t| {
                    t.draw();
                    t.edit();
                    t.show_issues();
                })
            });
        }
        self.check.restart();
    }
    fn set(&self, again: bool, list: &'static str, at: usize, act: impl FnOnce(&mut Value)) {
        self.change(again, |w| {
            if let Some(v) = w
                .draft
                .as_mut()
                .and_then(|d| d.get_mut(list))
                .and_then(|l| l.get_mut(at))
            {
                act(v);
            }
        });
    }

    // ------------------------------------------------------------ the picture of the team

    fn draw(&self) {
        kit::clear_fixed(&self.canvas);
        self.canvas.put(&self.drawn, 0.0, 0.0);
        self.routes.borrow_mut().clear();
        let w = self.work.borrow();
        let Some(draft) = &w.draft else { return };
        let (members, edges) = (array(draft, "members"), array(draft, "edges"));
        let at = |id: &str| members.iter().position(|m| get(m, "id") == id);
        let all: Vec<(usize, usize, usize, String)> = edges
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                Some((i, at(&get(e, "from"))?, at(&get(e, "to"))?, get(e, "kind")))
            })
            .collect();
        let (forward, backward): (Vec<_>, Vec<_>) = all.into_iter().partition(|r| r.1 <= r.2);
        let arc = |lane: usize| 68.0 + lane as f64 * 48.0;
        let top = EDGE + forward.len().checked_sub(1).map_or(0.0, arc);
        let left = |i: usize| EDGE + (i as i32 * STRIDE) as f64;

        let mut heights = Vec::new();
        for (i, m) in members.iter().enumerate() {
            let card = member_card(
                m,
                get(draft, "entry") == get(m, "id"),
                &member_issues(&w.issues, i),
            );
            card.set_size_request(CARD, -1);
            if w.member == Some(i) {
                card.add_css_class("chosen");
            }
            card.connect_clicked(move |_| with(|t| t.pick(Some(i), None)));
            self.canvas.put(&card, left(i), top);
            heights.push(card.measure(gtk::Orientation::Vertical, CARD).1 as f64);
        }
        let bottom = top + heights.iter().copied().fold(0.0, f64::max);
        let width = f64::max(300.0, left(members.len()) - (STRIDE - CARD) as f64 + EDGE);
        let height = bottom + EDGE + backward.len().checked_sub(1).map_or(0.0, arc);

        let mut labels = Vec::new();
        for (rows, above) in [(&forward, true), (&backward, false)] {
            // Ends on one card are spread along its side.
            let port = |edge: usize, end: bool| {
                let card = rows
                    .iter()
                    .find(|r| r.0 == edge)
                    .map_or(0, |r| if end { r.2 } else { r.1 });
                let ends: Vec<(usize, bool)> = rows
                    .iter()
                    .flat_map(|r| [(r.0, false, r.1), (r.0, true, r.2)])
                    .filter(|p| p.2 == card)
                    .map(|p| (p.0, p.1))
                    .collect();
                let place = ends.iter().position(|p| *p == (edge, end)).unwrap_or(0);
                left(card) + CARD as f64 * (place + 1) as f64 / (ends.len() + 1) as f64
            };
            for (lane, (edge, from, to, kind)) in rows.iter().enumerate() {
                let side = |card: usize| if above { top } else { top + heights[card] };
                let (x, y) = (port(*edge, false), port(*edge, true));
                let bend = if above {
                    top - arc(lane)
                } else {
                    bottom + arc(lane)
                };
                let points = [
                    (x, side(*from)),
                    (x, bend),
                    (y, bend),
                    (y, side(*to) + if above { -2.0 } else { 2.0 }),
                ];
                let middle = |f: fn(&(f64, f64)) -> f64| {
                    (f(&points[0]) + 3.0 * f(&points[1]) + 3.0 * f(&points[2]) + f(&points[3]))
                        / 8.0
                };
                labels.push((*edge, kind.clone(), middle(|p| p.0), middle(|p| p.1)));
                self.routes.borrow_mut().push(Route {
                    edge: *edge,
                    points,
                    kind: kind.clone(),
                });
            }
        }
        self.drawn.set_content_width(width as i32);
        self.drawn.set_content_height(height as i32);
        for (edge, kind, x, y) in labels {
            let b = gtk::Button::with_label(&say(&kind));
            b.add_css_class("route");
            if w.edge == Some(edge) {
                b.add_css_class("chosen");
            }
            b.connect_clicked(move |_| with(|t| t.pick(None, Some(edge))));
            self.canvas.put(&b, 0.0, 0.0);
            let (_, bw, ..) = b.measure(gtk::Orientation::Horizontal, -1);
            let (_, bh, ..) = b.measure(gtk::Orientation::Vertical, bw);
            self.canvas.move_(
                &b,
                (x - bw as f64 / 2.0).clamp(0.0, (width - bw as f64).max(0.0)),
                y - bh as f64 / 2.0,
            );
        }
        self.drawn.queue_draw();
    }

    // ------------------------------------------------------------ the chosen member or relation

    fn put(&self, path: String, control: &impl IsA<gtk::Widget>) {
        self.editor.append(control);
        let e = kit::tone("danger", "");
        e.set_visible(false);
        self.editor.append(&e);
        self.errors.borrow_mut().push((path, e));
    }
    fn edit(&self) {
        kit::clear(&self.editor);
        self.errors.borrow_mut().clear();
        let w = self.work.borrow();
        let Some(draft) = &w.draft else { return };
        let (members, edges) = (array(draft, "members"), array(draft, "edges"));
        if let Some((i, m)) = w.member.and_then(|i| Some((i, members.get(i)?))) {
            self.edit_member(i, m, &w.state);
        } else if let Some((i, e)) = w.edge.and_then(|i| Some((i, edges.get(i)?))) {
            self.edit_relation(i, e, members);
        }
    }
    fn edit_member(&self, i: usize, m: &Value, state: &Value) {
        let path = |key: &str| format!("members[{i}].{key}");
        self.editor.append(&kit::title(&say("member")));
        let line = |key: &'static str, words: String, set: fn(&'static str, &mut Value, &str)| {
            let e = kit::entry(&words, "");
            e.connect_changed(move |e| {
                let text = e.text();
                with(|t| t.set(false, "members", i, |m| set(key, m, &text)));
            });
            self.put(path(key), &kit::field(&say(key), &e));
        };
        let area = |key: &'static str, words: String, set: fn(&'static str, &mut Value, &str)| {
            let a = Area::new(&words, "", 54, 160);
            a.on_change(move |text| with(|t| t.set(false, "members", i, |m| set(key, m, &text))));
            self.put(path(key), &kit::area_field(&say(key), &a));
        };
        let pick = |key: &'static str,
                    options: Vec<(String, String)>,
                    set: fn(&'static str, &mut Value, &str)| {
            let b = forms::pick(&say(key), options, &get(m, key), move |v| {
                with(|t| t.set(true, "members", i, |m| set(key, m, &v)))
            });
            self.put(path(key), &b);
        };
        let plain: fn(&'static str, &mut Value, &str) = |key, m, v| m[key] = v.into();
        line("name", name(m), plain);
        area("role", role(m), plain);
        pick(
            "client",
            ["codex", "claude", "antigravity"]
                .map(|c| (c.to_owned(), client(c).to_owned()))
                .into(),
            |_, m, v| {
                m["client"] = v.into();
                if v != "codex" {
                    m["permission"] = "ro".into();
                }
                m["model"] = match v {
                    "claude" => "claude-opus-5-5",
                    "antigravity" => "gemini-4-neon-high",
                    _ => "default",
                }
                .into();
                m["effort"] = "default".into();
            },
        );
        let own = get(m, "client");
        let catalog = if own == "antigravity" { "gemini" } else { &own };
        let mut models: Vec<String> = state
            .pointer(&format!("/models/{catalog}"))
            .map_or(&[][..], |v| list(Some(v)))
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        if !models.contains(&get(m, "model")) {
            models.push(get(m, "model"));
        }
        let shown = |v: &String| {
            if v == "default" {
                say("default")
            } else {
                v.clone()
            }
        };
        pick(
            "model",
            models.iter().map(|v| (v.clone(), shown(v))).collect(),
            |_, m, v| {
                m["model"] = v.into();
                m["effort"] = "default".into();
            },
        );
        let known = state
            .get("modelEfforts")
            .and_then(|e| e.get(catalog))
            .and_then(|e| e.get(get(m, "model")));
        let mut efforts: Vec<String> = list(known)
            .iter()
            .filter_map(Value::as_str)
            .map(|e| if e.is_empty() { "default" } else { e }.to_owned())
            .collect();
        if efforts.is_empty() {
            efforts = ["default", "low", "medium", "high", "xhigh"]
                .map(str::to_owned)
                .into();
        }
        pick(
            "effort",
            efforts
                .iter()
                .map(|e| {
                    (
                        e.clone(),
                        if e == "default" {
                            say("default")
                        } else {
                            kit::effort_name(e)
                        },
                    )
                })
                .collect(),
            plain,
        );
        // Only Codex can be held to its files here, so the others look and do not write.
        let may = if own == "codex" {
            &["ro", "ws"][..]
        } else {
            &["ro"][..]
        };
        pick(
            "permission",
            may.iter().map(|p| ((*p).to_owned(), say(p))).collect(),
            plain,
        );
        if own != "codex" {
            self.editor.append(&kit::hint(&say("read-only-reason")));
        }
        for key in ["allow", "deny"] {
            let lines: Vec<&str> = array(m, key).iter().filter_map(Value::as_str).collect();
            area(key, lines.join("\n"), |key, m, v| {
                m[key] = v
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
                    .into()
            });
        }
        let a = app();
        let scope = button("map-scope", move || {
            let a = app();
            let Some(d) = a.data() else { return };
            let files = d.scope_files(&a.sel());
            with(|t| t.set(true, "members", i, |m| m["allow"] = files.into()));
        });
        scope.set_sensitive(a.data().is_some() && a.has_sel());
        self.editor.append(&scope);
        for key in ["maxSeconds", "maxTokens", "maxActions"] {
            line(
                key,
                m.get(key)
                    .filter(|v| !v.is_null())
                    .map(Value::to_string)
                    .unwrap_or_default(),
                |key, m, v| {
                    m[key] = match v.trim().parse::<u64>() {
                        Ok(n) => n.into(),
                        Err(_) if v.trim().is_empty() && key != "maxSeconds" => Value::Null,
                        Err(_) => 0.into(),
                    };
                },
            );
        }
        let review = gtk::CheckButton::new();
        review.set_child(Some(&kit::text(&say("require-review"))));
        review.set_active(m.get("requireReview") == Some(&Value::Bool(true)));
        review.connect_toggled(move |c| {
            let on = c.is_active();
            with(|t| t.set(false, "members", i, |m| m["requireReview"] = on.into()));
        });
        self.put(path("requireReview"), &review);
        let id = get(m, "id");
        let entry = id.clone();
        self.editor.append(&wrap![
            button("set-entry", move || with(|t| t.change(true, |w| {
                if let Some(d) = &mut w.draft {
                    d["entry"] = entry.clone().into();
                }
            }))),
            button("delete-member", move || with(|t| t.change(true, |w| {
                let Some(d) = &mut w.draft else { return };
                if let Some(e) = d["edges"].as_array_mut() {
                    e.retain(|e| get(e, "from") != id && get(e, "to") != id);
                }
                if let Some(m) = d["members"].as_array_mut().filter(|m| i < m.len()) {
                    m.remove(i);
                    w.member = m.len().checked_sub(1).map(|last| i.min(last));
                }
            })))
        ]);
    }
    fn edit_relation(&self, i: usize, e: &Value, members: &[Value]) {
        self.editor.append(&kit::title(&say("relation")));
        let people: Vec<(String, String)> =
            members.iter().map(|m| (get(m, "id"), name(m))).collect();
        for key in ["from", "to"] {
            let b = forms::pick(&say(key), people.clone(), &get(e, key), move |v| {
                with(|t| t.set(true, "edges", i, |e| e[key] = v.into()))
            });
            self.put(format!("edges[{i}].{key}"), &b);
        }
        let b = forms::pick(
            &say("relation"),
            KINDS.map(|k| (k.to_owned(), say(k))).into(),
            &get(e, "kind"),
            move |v| with(|t| t.set(true, "edges", i, |e| e["kind"] = v.into())),
        );
        self.put(format!("edges[{i}].kind"), &b);
        self.editor.append(&wrap![
            button("reverse", move || with(|t| t.set(true, "edges", i, |e| {
                let from = e["from"].take();
                e["from"] = e["to"].take();
                e["to"] = from;
            }))),
            button("delete-edge", move || with(|t| t.change(true, |w| {
                if let Some(e) = w
                    .draft
                    .as_mut()
                    .and_then(|d| d["edges"].as_array_mut())
                    .filter(|e| i < e.len())
                {
                    e.remove(i);
                }
                w.edge = None;
            })))
        ]);
    }
    fn add_member(&self) {
        let id = glib::uuid_string_random().replace('-', "");
        self.change(true, |w| {
            let Some(members) = w.draft.as_mut().and_then(|d| d["members"].as_array_mut()) else { return };
            members.push(json!({
                "id": id, "name": say("member"), "role": say("member"), "client": "codex", "model": "default", "effort": "default",
                "permission": "ro", "allow": [], "deny": [], "includeDiff": true, "resumeRework": true, "requireReview": false,
                "maxSeconds": 600, "maxActions": null,
            }));
            (w.member, w.edge) = (Some(members.len() - 1), None);
        });
    }
    fn add_edge(&self) {
        let ids: Vec<String> = self.work.borrow().draft.as_ref().map_or(vec![], |d| {
            array(d, "members")
                .iter()
                .take(2)
                .map(|m| get(m, "id"))
                .collect()
        });
        let [from, to] = &ids[..] else { return };
        self.change(true, |w| {
            let Some(edges) = w.draft.as_mut().and_then(|d| d["edges"].as_array_mut()) else {
                return;
            };
            edges.push(json!({ "from": from, "to": to, "kind": "assign" }));
            (w.edge, w.member) = (Some(edges.len() - 1), None);
        });
    }

    // ------------------------------------------------------------ what is wrong with it

    fn show_issues(&self) {
        kit::clear(&self.problems);
        let w = self.work.borrow();
        let failed = get(&w.state, "error");
        if !failed.is_empty() {
            self.problems.append(&kit::tone("danger", &error(&failed)));
        }
        let errors = self.errors.borrow();
        errors.iter().for_each(|e| e.1.set_visible(false));
        for i in list(Some(&w.issues)) {
            let (path, said) = (get(i, "path"), issue(&get(i, "reason")));
            let members = w.draft.as_ref().map_or(&[][..], |d| array(d, "members"));
            let whose = words::issue_member(&path)
                .and_then(|n| members.get(n))
                .map_or_else(|| say("config"), name);
            self.problems
                .append(&kit::tone("danger", &format!("{whose} · {said}")));
            for (p, label) in errors.iter() {
                if path == *p
                    || path.starts_with(&format!("{p}["))
                    || Some(path.as_str()) == p.split('.').next()
                {
                    label.set_text(&said);
                    label.set_visible(true);
                }
            }
        }
    }
    async fn validate(&self, save: bool) {
        self.check.stop();
        let (Some(draft), project) = ({
            let w = self.work.borrow();
            (w.draft.clone(), w.project.clone())
        }) else {
            return;
        };
        if self.busy.get() || !app().team() {
            return;
        }
        let Some(reply) = app().call("teamValidate", json!({ "config": draft })).await else {
            return;
        };
        {
            let mut w = self.work.borrow_mut();
            if w.project != project || w.draft.as_ref() != Some(&draft) {
                return;
            }
            w.issues = reply.get("issues").cloned().unwrap_or_default();
        }
        self.draw();
        self.show_issues();
        if save && !some(&self.work.borrow().issues) {
            self.replace("teamSave", json!({ "config": draft })).await;
        }
    }
    async fn replace(&self, method: &str, params: Value) {
        if self.busy.replace(true) {
            return;
        }
        let project = self.work.borrow().project.clone();
        let a = app();
        match a.call(method, params).await {
            Some(reply) => {
                let config = reply.get("config").filter(|c| c.is_object()).cloned();
                if config.is_some() && self.work.borrow().project == project {
                    {
                        let mut w = self.work.borrow_mut();
                        w.issues = reply.get("issues").cloned().unwrap_or_default();
                        (w.draft, w.saved, w.dirty, w.member, w.edge) =
                            (config.clone(), config, false, Some(0), None);
                    }
                    self.render();
                    if method == "teamSave" {
                        a.message(&say("saved"), false);
                    }
                }
            }
            None => {
                self.work.borrow_mut().issues = a
                    .host
                    .raw("team")
                    .get("issues")
                    .cloned()
                    .unwrap_or_default();
                self.show_issues();
            }
        }
        self.busy.set(false);
    }

    // ------------------------------------------------------------ runs

    fn show_all_runs(&self) {
        let w = self.work.borrow();
        let state = &w.state;
        let mut rows: Vec<Item> = vec![item("title", version!(0), || {
            kit::title(&say("runs")).upcast()
        })];
        let current = state.get("current").filter(|c| c.is_object()).cloned();
        let shown = current.as_ref().map_or(String::new(), |c| get(c, "id"));
        for r in array(state, "runs") {
            let (id, r, on) = (get(r, "id"), r.clone(), get(r, "id") == shown);
            rows.push(item(format!("run:{id}"), version!(r, on), move || {
                run_row(&r, on)
            }));
        }
        let failed = get(state, "error");
        if !failed.is_empty() {
            rows.push(item("error", version!(failed), move || {
                kit::tone("danger", &error(&failed)).upcast()
            }));
        }
        let Some(run) = current else {
            rows.push(item("none", version!(0), || {
                kit::hint(&say("no-runs")).upcast()
            }));
            return self.runs.show(rows);
        };
        let merging = self.merging.get();
        let stand = version!(shown, run.get("phase"), run.get("summary"), merging);
        let own = run.clone();
        rows.push(item("stand", stand, move || stands(&own, merging)));
        let brief = array(state, "runs")
            .iter()
            .find(|r| get(r, "id") == shown)
            .map_or(String::new(), |r| get(r, "brief"));
        let (before, rounds) = words::rounds(&run, &brief);
        for (i, b) in before.into_iter().enumerate() {
            rows.push(item(format!("before{i}"), version!(b), move || {
                kit::tone("warn", &b).upcast()
            }));
        }
        for r in rounds {
            rows.push(item(
                format!("{shown}:{}", r.number),
                version!(r),
                move || round_card(&r),
            ));
        }
        self.runs.show(rows);
    }
}

fn kit_dark() -> bool {
    super::list::dark()
}

fn member_issues(issues: &Value, i: usize) -> String {
    list(Some(issues))
        .iter()
        .filter(|x| words::issue_member(&get(x, "path")) == Some(i))
        .map(|x| issue(&get(x, "reason")))
        .collect::<Vec<_>>()
        .join("\n")
}
fn member_card(m: &Value, entry: bool, problem: &str) -> gtk::Button {
    let few = |l: gtk::Label| {
        l.set_lines(2);
        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
        l.set_max_width_chars(20);
        l
    };
    let (title, duty) = (name(m), role(m));
    let body = col![4; few(kit::strong(&title)).one_line(), (duty != title).then(|| few(kit::hint(&duty))),
        few(kit::hint(&format!("{} · {}", client(&get(m, "client")), model(m)))), kit::hint(&say(&get(m, "permission"))),
        entry.then(|| kit::pill("accent", &say("entry"))), (!problem.is_empty()).then(|| few(kit::tone("danger", problem)))];
    body.set_valign(gtk::Align::Start);
    let b = gtk::Button::new();
    b.set_child(Some(&body));
    b.add_css_class("member");
    b.update_property(&[gtk::accessible::Property::Label(&title)]);
    b
}

fn draw(cr: &cairo::Context, r: &Route) {
    let chosen = with(|t| t.work.try_borrow().is_ok_and(|w| w.edge == Some(r.edge)));
    let a = app();
    let c: gdk::RGBA = if chosen {
        a.color("accent_color")
    } else {
        let mut c = a.color("window_fg_color");
        c.set_alpha(0.55);
        c
    };
    cr.set_source_rgba(
        c.red() as f64,
        c.green() as f64,
        c.blue() as f64,
        c.alpha() as f64,
    );
    cr.set_line_width(if chosen { 3.0 } else { 2.0 });
    cr.set_dash(
        match r.kind.as_str() {
            "assign" => &[],
            "handoff" => &[14.0, 7.0],
            "review" => &[3.0, 6.0],
            _ => &[14.0, 6.0, 3.0, 6.0],
        },
        0.0,
    );
    let [s, a, b, e] = r.points;
    cr.move_to(s.0, s.1);
    cr.curve_to(a.0, a.1, b.0, b.1, e.0, e.1);
    let _ = cr.stroke();
    cr.set_dash(&[], 0.0);
    let tail = if b.1 < e.1 { e.1 - 9.0 } else { e.1 + 9.0 };
    cr.move_to(e.0 - 5.0, tail);
    cr.line_to(e.0, e.1);
    cr.line_to(e.0 + 5.0, tail);
    let _ = cr.stroke();
}
/// How far a place is from a drawn line.
fn away(r: &Route, x: f64, y: f64) -> f64 {
    let [s, a, b, e] = r.points;
    (0..=40)
        .map(|i| {
            let (t, u) = (i as f64 / 40.0, 1.0 - i as f64 / 40.0);
            let at = |f: fn((f64, f64)) -> f64| {
                u * u * u * f(s)
                    + 3.0 * u * u * t * f(a)
                    + 3.0 * u * t * t * f(b)
                    + t * t * t * f(e)
            };
            (at(|p| p.0) - x).hypot(at(|p| p.1) - y)
        })
        .fold(f64::MAX, f64::min)
}

async fn import() {
    let a = app();
    let Some(path) = a.pick_file(&say("import"), &["json"], None).await else {
        return;
    };
    if !a
        .confirm(&say("replace"), &say("replace-said"), &say("import"))
        .await
    {
        return;
    }
    match std::fs::read_to_string(path) {
        Ok(text) => {
            a.pages()
                .team
                .replace("teamImport", json!({ "text": text }))
                .await
        }
        Err(_) => a.message(&say("file-error"), true),
    }
}
async fn export() {
    let a = app();
    if a.pages().team.work.borrow().dirty {
        return a.message(&say("save-before-export"), true);
    }
    let Some(path) = a
        .pick_file(&say("export"), &["json"], Some("team.json"))
        .await
    else {
        return;
    };
    let Some(text) = a.call("teamExport", Value::Null).await else {
        return;
    };
    if std::fs::write(path, text.as_str().unwrap_or("")).is_err() {
        a.message(&say("file-error"), true);
    }
}

fn run_row(r: &Value, on: bool) -> gtk::Widget {
    let id = get(r, "id");
    let when = r
        .get("startedAtMs")
        .and_then(Value::as_i64)
        .map(crate::tr::when)
        .unwrap_or_default();
    let heading = [say(&phase(r.get("phase")).0), when]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let brief = words::safe(&get(r, "brief"));
    let b = gtk::Button::new();
    let few = kit::hint(&brief);
    few.set_lines(3);
    few.set_ellipsize(gtk::pango::EllipsizeMode::End);
    b.set_child(Some(
        &col![3; kit::strong(&heading), (!brief.is_empty()).then_some(few)],
    ));
    b.add_css_class("member");
    if on {
        b.add_css_class("chosen");
        b.update_property(&[gtk::accessible::Property::Description(&say("selected-run"))]);
    }
    b.connect_clicked(move |_| app().send("teamOpenRun", json!({ "run": id })));
    b.upcast()
}
fn stands(run: &Value, merging: bool) -> gtk::Widget {
    let (id, (stage, why)) = (get(run, "id"), phase(run.get("phase")));
    let all =
        col![8; kit::strong(&say(&stage)), (!why.is_empty()).then(|| kit::tone("danger", &why))];
    if matches!(stage.as_str(), "Ready" | "Running") {
        let id = id.clone();
        all.append(&button("stop", move || {
            app().send("teamStop", json!({ "run": id }))
        }));
    }
    if matches!(
        stage.as_str(),
        "Failed" | "Stopped" | "AwaitingConfirmation"
    ) {
        let waits = stage == "AwaitingConfirmation";
        if waits {
            match run.get("summary").filter(|s| s.is_object()) {
                Some(s) => all.append(&summary(s)),
                None => all.append(&kit::tone("warn", &say("team-candidate-moved"))),
            }
        }
        let own = id.clone();
        all.append(&row![8;
            waits.then(|| {
                let b = kit::primary("", &say("merge"), move || go(merge(own.clone())));
                b.set_sensitive(!merging);
                b
            }),
            button("discard", move || go(discard(id.clone())))]);
    }
    all.upcast()
}
fn round_card(r: &Round) -> gtk::Widget {
    let all =
        col![8; kit::strong(&r.title), r.active.then(|| kit::pill("accent", &say("running")))];
    for (label, words) in &r.parts {
        all.append(&col![2; kit::strong(label), kit::hint(words).selectable()]);
    }
    if let Some(files) = &r.rejected {
        all.append(&kit::tone("warn", &format!("{}\n{files}", say("rejected"))));
    }
    if let Some((short, long)) = &r.usage {
        let l = kit::hint(short);
        kit::tip(&l, long);
        all.append(&col![2; kit::strong(&say("usage")), l]);
    }
    for w in &r.warnings {
        all.append(&kit::tone("warn", w));
    }
    kit::card(&all).upcast()
}
fn summary(s: &Value) -> gtk::Widget {
    let changed = files(s.get("files"));
    let set: HashSet<&str> = changed.lines().collect();
    let steps: Vec<String> = app().data().map_or(vec![], |d| {
        d.nodes()
            .filter(|n| {
                d.scope_files(std::slice::from_ref(&n.id))
                    .iter()
                    .any(|f| set.contains(f.as_str()))
            })
            .map(|n| n.title.clone())
            .collect()
    });
    kit::card(&col![8; kit::strong(&say("summary")), kit::hint(&changed), kit::strong(&say("map-steps")), kit::hint(&steps.join("\n")),
        (s.get("original_checkout_changed") == Some(&Value::Bool(true))).then(|| kit::tone("warn", &say("directory-changed")))]).upcast()
}
async fn discard(run: String) {
    if with(|t| t.merging.get()) {
        return;
    }
    if app()
        .confirm(
            &say("discard-confirm"),
            &say("discard-details"),
            &say("discard-accept"),
        )
        .await
    {
        app().ask("teamDiscardRun", json!({ "run": run })).await;
    }
}
/// Nothing reaches the person's branch before they have read what would.
async fn merge(run: String) {
    if with(|t| t.merging.replace(true)) {
        return;
    }
    with(Team::refresh);
    let a = app();
    if let Some(sheet) = a.call("teamPrepareMerge", json!({ "run": run })).await {
        if a.form(
            &say("merge-confirm"),
            &say("merge-said"),
            Some(kit::scroll_code(&summary(&sheet), 360).upcast_ref()),
            &say("merge-accept"),
            false,
        )
        .await
        {
            a.ask("teamConfirmMerge", json!({ "confirmation": sheet }))
                .await;
        } else {
            a.ask("teamCancelMerge", json!({ "run": run })).await;
        }
    }
    with(|t| t.merging.set(false));
    with(Team::refresh);
}

/// Hands an order to the team, after the person has seen who would work on it and what it costs.
pub async fn send(order: &str) {
    let a = app();
    let repo = super::todo::repo();
    let read = || async {
        app()
            .call("teamConfig", Value::Null)
            .await
            .map(|r| r.get("config").cloned().unwrap_or_default())
    };
    let Some(config) = read().await else { return };
    if config.is_null() {
        return a.message(&say("team-config-invalid"), true);
    }
    let all = col![12; kit::strong(&say("send-members"))];
    for m in array(&config, "members") {
        all.append(&kit::hint(&format!(
            "{} · {} · {}",
            name(m),
            client(&get(m, "client")),
            model(m)
        )));
    }
    let brief: Vec<String> = order
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(6)
        .map(|l| {
            let short: String = l.chars().take(180).collect();
            words::safe(&if short.len() < l.len() {
                short + "…"
            } else {
                short
            })
        })
        .collect();
    all.append(&kit::strong(&say("send-brief")));
    all.append(&kit::hint(&brief.join("\n")));
    all.append(&kit::hint(&say("send-branch")));
    all.append(&kit::tone("warn", &say("send-cost")));
    if !a
        .form(
            &say("send-title"),
            "",
            Some(kit::scroll_code(&all, 420).upcast_ref()),
            &say("send-confirm"),
            false,
        )
        .await
    {
        return;
    }
    let Some(latest) = read().await else { return };
    if repo != super::todo::repo() || latest != config {
        return a.message(&say("send-changed"), true);
    }
    if a.ask(
        "teamRunTodos",
        json!({ "order": order, "expectedConfig": config }),
    )
    .await
    {
        a.go_to("team");
        a.pages().team.show_runs();
    }
}
