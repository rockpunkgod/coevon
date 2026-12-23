//! One line above the page for what is going on: the service lost, a map being drafted, tasks running or waiting.

use crate::app::app;
use crate::model::host_types::*;
use crate::tr::data;
use crate::ui::kit::{self, Entry, LabelExt, go};
use crate::{row, tr, version};
use adw::prelude::*;
use gtk::Align;
use serde_json::json;
use std::cell::RefCell;

pub struct Strip {
    pub root: gtk::Box,
    key: RefCell<String>,
    /// The running task the person picked to look at.
    picked: RefCell<Option<String>>,
    /// What the agent is doing. It changes with every action, and the button to stop it beside it must not.
    doing: RefCell<Option<gtk::Label>>,
}

fn doing_now(t: &RunningTask) -> String {
    t.current
        .clone()
        .unwrap_or_else(|| tr!("tasks-no-new-action-yet"))
}

fn clock(started: i64) -> gtk::Label {
    let l = kit::hint(&kit::since(started));
    l.add_css_class("numeric");
    let own = l.downgrade();
    kit::every_second(&l, move || {
        if let Some(l) = own.upgrade() {
            l.set_text(&kit::since(started));
        }
    });
    l
}

impl Strip {
    pub fn new() -> Self {
        let root = row![12];
        root.add_css_class("strip");
        root.set_visible(false);
        Strip {
            root,
            key: Default::default(),
            picked: Default::default(),
            doing: Default::default(),
        }
    }
    fn fill(&self, left: impl IsA<gtk::Widget>, middle: impl IsA<gtk::Widget>, right: gtk::Box) {
        kit::clear(&self.root);
        middle.set_hexpand(true);
        for w in [
            left.upcast_ref::<gtk::Widget>(),
            middle.upcast_ref(),
            right.upcast_ref(),
        ] {
            w.set_valign(Align::Center);
            self.root.append(w);
        }
        self.root.set_visible(true);
    }
    pub fn refresh(&self) {
        let a = app();
        let lost = a.lost.borrow().clone();
        let running = a
            .host
            .get::<RunningState>("running")
            .filter(|_| lost.is_none())
            .map(|r| r.tasks)
            .unwrap_or_default();
        let cards = a
            .host
            .get::<TasksState>("tasks")
            .filter(|_| lost.is_none())
            .map(|t| t.cards)
            .unwrap_or_default();
        let waiting: Vec<TaskCard> = cards.into_iter().filter(|c| c.group == "waiting").collect();
        let draft = a.entry.shown_draft();
        let picked = self.picked.borrow().clone();
        let shown = running
            .iter()
            .find(|t| Some(&t.id) == picked.as_ref())
            .or(running.first());
        if let (Some(t), Some(l)) = (shown, &*self.doing.borrow()) {
            l.set_text(&doing_now(t));
        }
        let steady: Vec<RunningTask> = running
            .iter()
            .cloned()
            .map(|t| RunningTask { current: None, ..t })
            .collect();
        let key = version!(
            lost,
            steady,
            waiting,
            draft,
            picked,
            a.project().map(|p| p.roles)
        );
        if self.key.replace(key.clone()) == key {
            return;
        }
        self.doing.take();
        if let Some(why) = lost {
            let again = kit::secondary("view-refresh-symbolic", &tr!("strip-reconnect"), || {
                go(async { app().connect().await })
            });
            kit::tip(&again, &tr!("strip-reconnect-then-check-tasks"));
            self.fill(
                kit::pill("danger", &tr!("strip-background-service-disconnected")),
                kit::hint(&why).one_line(),
                row![4; again],
            );
            return;
        }
        let draft_pill = draft.as_ref().map(|c| {
            tr!(match c.state.as_str() {
                "failed" => "entry-draft-failed-pill",
                "done" | "empty" => "entry-draft-ready-pill",
                _ => "entry-drafting-pill",
            })
        });
        if let (Some(c), Some(pill)) = (&draft, &draft_pill) {
            if !running.iter().any(|t| Some(&t.id) == picked.as_ref()) {
                let busy = matches!(c.state.as_str(), "reading" | "stopping");
                let name = c.name.clone().unwrap_or_default();
                let buttons = row![4];
                let words = if busy {
                    buttons.append(&clock(c.started));
                    buttons.append(&kit::ghost(
                        "view-fullscreen-symbolic",
                        &tr!("entry-show-progress"),
                        || app().entry.expand(),
                    ));
                    let stop =
                        kit::ghost("media-playback-stop-symbolic", &tr!("chat-stop"), || {
                            app().entry.stop()
                        });
                    stop.set_sensitive(c.state != "stopping");
                    buttons.append(&stop);
                    if c.state == "stopping" {
                        tr!("entry-stopping")
                    } else {
                        let stage = c
                            .stage
                            .as_ref()
                            .map(|s| tr!(format!("entry-stage-{s}")))
                            .unwrap_or_default();
                        tr!("entry-drafting-what", name = name, stage = stage)
                    }
                } else {
                    let words = if c.state == "failed" {
                        if c.retry {
                            buttons.append(&kit::primary(
                                "view-refresh-symbolic",
                                &tr!("entry-read-again"),
                                || app().entry.retry(),
                            ));
                        }
                        c.problem
                            .clone()
                            .unwrap_or_else(|| tr!("entry-map-wasn-t-made"))
                    } else {
                        buttons.append(&kit::primary(
                            "document-open-symbolic",
                            &tr!("entry-open-map"),
                            || go(async { app().entry.open_draft().await }),
                        ));
                        match &c.summary {
                            Some(s) => tr!(
                                "entry-draft-ready-what",
                                name = name,
                                stages = s.stages,
                                steps = s.steps
                            ),
                            None => tr!("entry-draft-empty-what", name = name),
                        }
                    };
                    let asked = c.asked;
                    buttons.append(&kit::icon_button(
                        "window-close-symbolic",
                        &tr!("library-close"),
                        move || app().entry.dismiss(asked),
                    ));
                    words
                };
                let tone = if busy {
                    "accent"
                } else if c.state == "failed" {
                    "danger"
                } else {
                    "success"
                };
                self.fill(
                    self.switcher(tone, pill, &running, &waiting, None),
                    kit::hint(&words).one_line(),
                    buttons,
                );
                return;
            }
        }
        if let Some(t) = running
            .iter()
            .find(|t| Some(&t.id) == picked.as_ref())
            .or(running.first())
        {
            let label = match t.stage.as_ref().filter(|s| !s.is_empty()) {
                Some(s) => format!(
                    "{} · {}",
                    data(&t.label),
                    data(&a.project().map_or(s.clone(), |p| p.role_name(s)))
                ),
                None => data(&t.label),
            };
            let title = kit::strong(&label).one_line();
            title.set_max_width_chars(36);
            let now = kit::hint(&doing_now(t)).one_line().grow();
            self.doing.replace(Some(now.clone()));
            let buttons = row![4];
            if t.stoppable {
                let id = t.id.clone();
                let words = tr!(if t.stopping {
                    "tasks-stopping"
                } else {
                    "strip-stop-keep"
                });
                let stop = kit::ghost("media-playback-stop-symbolic", &words, move || {
                    app().send("stopTask", json!({ "task": id }))
                });
                kit::tip(&stop, &tr!("strip-stop-round-changes-so"));
                stop.set_sensitive(!t.stopping);
                buttons.append(&stop);
            }
            let id = t.id.clone();
            buttons.append(&kit::ghost(
                "go-next-symbolic",
                &tr!("details-view-task"),
                move || app().open_task(&id),
            ));
            let left = self.switcher(
                "accent",
                &tr!("strip-running", count = running.len()),
                &running,
                &waiting,
                draft_pill.as_deref(),
            );
            self.fill(left, row![12; title, now, clock(t.started_at)], buttons);
            return;
        }
        if let Some(c) = waiting.first() {
            let line = format!(
                "{} · {}",
                data(c.title.as_ref().unwrap_or(&c.id)),
                c.phase.as_deref().unwrap_or("")
            );
            let id = c.id.clone();
            let see = kit::ghost("go-next-symbolic", &tr!("details-view-task"), move || {
                app().open_task(&id)
            });
            self.fill(
                self.switcher(
                    "warn",
                    &tr!("strip-waiting-for-you", count = waiting.len()),
                    &[],
                    &waiting,
                    None,
                ),
                kit::hint(&line).one_line(),
                row![4; see],
            );
            return;
        }
        kit::clear(&self.root);
        self.root.set_visible(false);
    }
    /// The state as a pill, which opens a list when there is more than one thing to look at.
    fn switcher(
        &self,
        tone: &str,
        words: &str,
        running: &[RunningTask],
        waiting: &[TaskCard],
        draft: Option<&str>,
    ) -> gtk::Widget {
        let pill = kit::pill(tone, words);
        if running.len() + waiting.len() + usize::from(draft.is_some()) < 2 {
            return pill.upcast();
        }
        let b = gtk::MenuButton::new();
        b.set_child(Some(&row![4; pill, kit::icon("pan-down-symbolic")]));
        b.add_css_class("flat");
        let menu = gtk::Popover::new();
        menu.add_css_class("menu");
        let pick = |id: Option<String>| {
            move || {
                let a = app();
                *a.chrome().strip().picked.borrow_mut() = id.clone();
                a.refresh();
            }
        };
        let mut entries: Vec<Entry> = draft
            .map(|d| kit::item("document-new-symbolic", d, pick(None)))
            .into_iter()
            .collect();
        for t in running {
            let words = format!("{} · {}", data(&task_name(&t.id)), data(&t.label));
            entries.push(kit::item(
                "media-playback-start-symbolic",
                words,
                pick(Some(t.id.clone())),
            ));
        }
        for c in waiting.iter().take(12) {
            let id = c.id.clone();
            let words = format!(
                "{} · {}",
                data(c.title.as_ref().unwrap_or(&c.id)),
                c.phase.as_deref().unwrap_or("")
            );
            entries.push(kit::item("avatar-default-symbolic", words, move || {
                app().open_task(&id)
            }));
        }
        menu.set_child(Some(&kit::menu_list(entries, &menu)));
        b.set_popover(Some(&menu));
        b.update_property(&[gtk::accessible::Property::Label(&tr!(
            "strip-switch-task",
            text = words
        ))]);
        b.upcast()
    }
}
