//! The conversation about the project: a question, a plan or a requirement, read-only. What is sent is shown before it goes.

mod turn;

use crate::app::app;
use crate::model::host_types::{
    ChatState, ContextPreview, ProjectState, RequirementView, RequirementsState,
};
use crate::model::map::split_anchor;
use crate::tr::{data, joined, size};
use crate::ui::forms;
use crate::ui::keyed::{Item, Keyed, item};
use crate::ui::kit::{self, LabelExt, Timer, go};
use crate::ui::tags::Tags;
use crate::{col, row, tr, version, wrap};
use adw::prelude::*;
use gtk::{Align, gdk, glib};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

const MODES: [(&str, &str); 3] = [
    ("Ask", "chat-ask"),
    ("Plan", "chat-technical-plan"),
    ("Business", "chat-requirement"),
];
const PROVIDERS: [&str; 3] = ["codex", "claude", "gemini"];

/// The conversation in view: its project, kind, whether every kind is shown, and the page.
type Shown = (Option<String>, String, bool, i32);

pub struct Chat {
    pub root: gtk::Widget,
    modes: Vec<gtk::ToggleButton>,
    history: gtk::ToggleButton,
    fresh: gtk::Button,
    turns: Keyed,
    scroll: gtk::ScrolledWindow,
    empty: Keyed,
    pager: Keyed,
    around: Keyed,
    input: kit::Area,
    file: gtk::Button,
    commands: gtk::Button,
    model: gtk::Button,
    scope: gtk::Button,
    send: gtk::Button,
    stop: gtk::Button,
    draft: Timer,
    /// The model's settings, while they are open.
    settings: RefCell<Option<Rc<Keyed>>>,
    strips: RefCell<HashMap<i32, Rc<Tags>>>,
    live: RefCell<Option<turn::Live>>,
    said: RefCell<HashMap<i32, String>>,
    saved: RefCell<String>,
    project: RefCell<Option<String>>,
    shown: RefCell<Option<Shown>>,
    was_live: Cell<bool>,
    filling: Cell<bool>,
    follow: Cell<bool>,
    jump: Cell<bool>,
    sending: Cell<bool>,
}

fn state() -> Option<ChatState> {
    app().host.get("chat")
}
fn plain(icon: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.add_css_class("flat");
    b
}

impl Chat {
    pub fn new() -> Self {
        let on = |act: fn(&Chat)| move || act(&app().pages().chat);
        let tabs = row![0];
        tabs.add_css_class("linked");
        let mut first: Option<gtk::ToggleButton> = None;
        let modes: Vec<gtk::ToggleButton> = MODES
            .iter()
            .map(|m| {
                let b = gtk::ToggleButton::new();
                b.set_group(first.as_ref());
                first.get_or_insert_with(|| b.clone());
                b.connect_toggled(move |b| {
                    if b.is_active()
                        && !app().pages().chat.filling.get()
                        && state().is_some_and(|c| c.mode != m.0)
                    {
                        app().send("setChat", json!({ "mode": m.0 }));
                    }
                });
                tabs.append(&b);
                b
            })
            .collect();
        let history = gtk::ToggleButton::new();
        history.set_icon_name("document-open-recent-symbolic");
        history.add_css_class("flat");
        history.connect_toggled(|b| {
            if !app().pages().chat.filling.get() {
                app().send("setChat", json!({ "history": b.is_active() }));
            }
        });
        let fresh = plain("document-edit-symbolic");
        fresh.connect_clicked(|_| go(async { app().pages().chat.start_new().await }));
        let head = kit::split(&tabs, &row![0; &history, &fresh]);
        tabs.set_halign(Align::Start);
        kit::margins(&head, 8, 12, 4);

        let turns = Keyed::new(20);
        kit::margins(&turns.root, 8, 14, 14);
        let scroll = kit::scroll(&turns.root);
        let bar = scroll.vadjustment();
        bar.connect_value_changed(|a| {
            app()
                .pages()
                .chat
                .follow
                .set(a.upper() - a.page_size() - a.value() < 24.0);
        });
        bar.connect_changed(move |_| kit::later(on(Chat::settle)));
        let empty = Keyed::new(0);
        empty.root.set_valign(Align::Center);
        empty.root.set_can_target(false);
        kit::margins(&empty.root, 0, 24, 0);
        let over = gtk::Overlay::new();
        over.set_child(Some(&scroll));
        over.add_overlay(&empty.root);

        let input = kit::Area::new("", " ", 40, 160);
        let draft = Timer::new(500, on(Chat::save_draft));
        input.on_change(|_| {
            let a = app();
            let own = &a.pages().chat;
            if !own.filling.get() {
                own.draft.restart();
            }
            own.show_send();
        });
        let leave = gtk::EventControllerFocus::new();
        leave.connect_leave(move |_| on(Chat::save_draft)());
        input.view.add_controller(leave);
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(|_, key, _, held| {
            let a = app();
            let own = &a.pages().chat;
            let ctrl = held.contains(gdk::ModifierType::CONTROL_MASK);
            if ctrl && matches!(key, gdk::Key::Return | gdk::Key::KP_Enter) {
                go(async { app().pages().chat.submit().await });
                return glib::Propagation::Stop;
            }
            if !ctrl
                && matches!(key, gdk::Key::slash | gdk::Key::KP_Divide)
                && own.input.text().is_empty()
            {
                own.show_commands();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        input.view.add_controller(keys);

        let (file, commands, scope) = (
            plain("mail-attachment-symbolic"),
            plain("utilities-terminal-symbolic"),
            plain("dialog-information-symbolic"),
        );
        file.connect_clicked(move |_| on(Chat::show_files)());
        commands.connect_clicked(move |_| on(Chat::show_commands)());
        scope.connect_clicked(move |_| on(Chat::show_scope)());
        let model = gtk::Button::new();
        model.set_child(Some(&kit::hint("").one_line()));
        model.add_css_class("flat");
        model.set_halign(Align::Start);
        model.set_hexpand(true);
        model.connect_clicked(move |_| on(Chat::show_model)());
        let (send, stop) = (gtk::Button::new(), gtk::Button::new());
        send.connect_clicked(|_| go(async { app().pages().chat.submit().await }));
        stop.connect_clicked(|_| app().send("stopChat", Value::Null));
        let around = Keyed::new(4);
        let composer =
            col![6; &around.root, &input, row![2; &file, &commands, &model, &scope, &stop, &send]];
        composer.add_css_class("composer");
        kit::margins(&composer, 4, 10, 10);
        let pager = Keyed::new(0);
        Chat {
            root: col![0; head, over, &pager.root, composer].upcast(),
            modes,
            history,
            fresh,
            turns,
            scroll,
            empty,
            pager,
            around,
            input,
            file,
            commands,
            model,
            scope,
            send,
            stop,
            draft,
            settings: Default::default(),
            strips: Default::default(),
            live: Default::default(),
            said: Default::default(),
            saved: Default::default(),
            project: Default::default(),
            shown: Default::default(),
            was_live: Default::default(),
            filling: Default::default(),
            follow: Cell::new(true),
            jump: Cell::new(false),
            sending: Cell::new(false),
        }
    }

    pub fn refresh(&self) {
        let a = app();
        self.say_frame();
        let state = state();
        let on = a.host.connected() && state.is_some();
        self.input.view.set_sensitive(on);
        self.history.set_sensitive(on);
        self.model.set_sensitive(on);
        self.modes.iter().for_each(|b| b.set_sensitive(on));
        let Some(c) = state else {
            self.shown.borrow_mut().take();
            self.live.borrow_mut().take();
            self.strips.borrow_mut().clear();
            self.turns.clear();
            self.show_send();
            return;
        };
        self.modes[2].set_visible(a.strict());
        self.filling.set(true);
        for (b, m) in self.modes.iter().zip(MODES) {
            b.set_active(m.0 == c.mode);
        }
        self.history.set_active(c.history);
        let opened = a.host.get::<ProjectState>("project").map(|p| p.map);
        let other = *self.project.borrow() != opened;
        *self.project.borrow_mut() = opened;
        // What is being typed wins over an older draft that comes back.
        if other || (c.draft != *self.saved.borrow() && self.input.text() == *self.saved.borrow()) {
            self.input.set_text(&c.draft);
        }
        if other || self.input.text() == c.draft {
            *self.saved.borrow_mut() = c.draft.clone();
        }
        self.input.set_placeholder(&tr!(match c.mode.as_str() {
            _ if c.feedback_to.is_some() => "chat-say-how-plan-should",
            "Ask" => "chat-ask-about-project-answers",
            "Plan" => "chat-say-how-you-d",
            _ => "chat-in-your-own-words",
        }));
        self.filling.set(false);
        self.say_model(&c);
        self.around.show(around(&c));
        if let Some(settings) = self.settings.borrow().as_ref() {
            settings.show(settings_of(&c));
        }
        self.show_turns(&c);
        self.show_send();
    }
    fn say_frame(&self) {
        for (b, m) in self.modes.iter().zip(MODES) {
            b.set_label(&tr!(m.1));
        }
        kit::name(&self.history, &tr!("chat-show-every-conversation-in"));
        kit::tip(&self.history, &tr!("chat-show-every-conversation-in"));
        for (b, id) in [
            (&self.fresh, "chat-new-conversation"),
            (&self.file, "chat-add-project-file-or"),
            (&self.commands, "chat-open-commands-or-type"),
        ] {
            kit::name(b, &tr!(id));
            kit::tip(b, &tr!(id));
        }
        self.input
            .view
            .update_property(&[gtk::accessible::Property::Label(&tr!("chat-message-draft"))]);
        self.scroll
            .update_property(&[gtk::accessible::Property::Label(&tr!("chat-conversation"))]);
        kit::say(&self.send, "mail-send-symbolic", &tr!("chat-send"));
        kit::tip(&self.send, &tr!("chat-send-read-only-ctrl"));
    }
    fn say_model(&self, c: &ChatState) {
        let effort = if c.effort.is_empty() {
            tr!("chat-default-reasoning-effort")
        } else {
            tr!(
                "model-effort-phrase",
                name = kit::effort_name(&c.effort).to_lowercase()
            )
        };
        let model = if c.model.is_empty() {
            tr!("chat-choose-model-2")
        } else {
            c.model.clone()
        };
        let full = tr!(
            "chat-text",
            providerName = c.provider_name.as_str(),
            c = model,
            effortName = effort
        );
        let words = if c.model.is_empty() {
            tr!(
                "chat-choose-model",
                providerName = data(&c.provider_name),
                effortName = kit::effort_name(&c.effort)
            )
        } else {
            let named = c
                .model
                .to_lowercase()
                .starts_with(&format!("{}-", c.provider_name.to_lowercase()));
            let model = if named {
                c.model.clone()
            } else {
                format!("{} {}", c.provider_name, c.model)
            };
            format!("{} · {}", data(&model), kit::effort_name(&c.effort))
        };
        if let Some(l) = self.model.child().and_downcast::<gtk::Label>() {
            l.set_text(&words);
        }
        kit::name(&self.model, &tr!("chat-model-settings", full = full));
        kit::tip(&self.model, &tr!("chat-choose-read-only-agent"));
        let what = c.context.as_ref().map_or_else(
            || tr!("chat-what-agent-gets-time"),
            |p| {
                tr!(
                    "chat-what-agent-gets-time-2",
                    count = p.items.len(),
                    size = size(p.total)
                )
            },
        );
        kit::name(&self.scope, &what);
        kit::tip(&self.scope, &what);
    }

    /// New words of a reply come in many times a second, and nothing else on screen depends on them.
    pub fn changed(&self) {
        if let Some(l) = self.live.borrow().as_ref() {
            if let Some(now) = state().and_then(|c| c.live) {
                l.show(&now);
            }
        }
    }
    pub fn has_draft(&self) -> bool {
        self.sending.get() || !self.input.text().is_empty()
    }
    pub fn save_draft(&self) {
        self.draft.stop();
        let text = self.input.text();
        if state().is_none()
            || text == *self.saved.borrow()
            || !app().host.connected()
            || self.sending.get()
        {
            return;
        }
        *self.saved.borrow_mut() = text.clone();
        app().send("chatDraft", json!({ "text": text }));
    }
    pub fn selection_changed(&self) {
        if let Some(c) = state() {
            self.around.show(around(&c));
        }
    }
    pub fn focus_input(&self) {
        let view = self.input.view.clone();
        kit::later(move || {
            view.grab_focus();
        });
    }

    fn show_send(&self) {
        let c = state();
        let live = c.as_ref().and_then(|c| c.live.clone());
        let clear = c
            .and_then(|c| c.context)
            .and_then(|c| c.problem)
            .is_none_or(|p| p.is_empty());
        let ready = live.is_none()
            && !self.sending.get()
            && !self.input.text().trim().is_empty()
            && app().host.connected()
            && clear;
        self.send.set_visible(live.is_none());
        self.send.set_sensitive(ready);
        if ready {
            self.send.add_css_class("suggested-action")
        } else {
            self.send.remove_css_class("suggested-action")
        }
        self.stop.set_visible(live.is_some());
        let stopping = live.is_some_and(|l| l.stopping);
        self.stop.set_sensitive(!stopping);
        kit::say(
            &self.stop,
            "media-playback-stop-symbolic",
            &tr!(if stopping {
                "tasks-stopping"
            } else {
                "chat-stop"
            }),
        );
    }
    async fn submit(&self) {
        let Some(c) = state().filter(|c| c.live.is_none()) else {
            return;
        };
        let text = self.input.text();
        if self.sending.get() || text.trim().is_empty() {
            return;
        }
        self.sending.set(true);
        self.follow.set(true);
        self.draft.stop();
        self.show_send();
        if self.deliver(&c.mode, &text).await && self.input.text() == text {
            self.saved.borrow_mut().clear();
            self.filling.set(true);
            self.input.set_text("");
            self.filling.set(false);
        }
        self.sending.set(false);
        self.show_send();
    }
    async fn deliver(&self, mode: &str, text: &str) -> bool {
        let a = app();
        if *self.saved.borrow() != text {
            if !a.ask("chatDraft", json!({ "text": text })).await {
                return false;
            }
            *self.saved.borrow_mut() = text.into();
        }
        let context = state().and_then(|c| c.context).unwrap_or_default();
        if context.problem.is_some_and(|p| !p.is_empty()) {
            return false;
        }
        let mut secrets: Vec<String> = Vec::new();
        for i in context.items.into_iter().filter(|i| i.secret) {
            if !secrets.contains(&i.label) {
                secrets.push(i.label);
            }
        }
        let mut request = json!({ "mode": mode, "text": text });
        if !secrets.is_empty() {
            if !a
                .confirm(
                    &tr!("chat-attachment-looks-like-holds"),
                    &tr!("chat-has-what-looks-like", join = joined(&secrets)),
                    &tr!("chat-send-anyway"),
                )
                .await
            {
                return false;
            }
            request["allowSecrets"] = true.into();
        }
        a.ask("sendChat", request).await
    }
    async fn start_new(&self) {
        let a = app();
        let live = state().is_some_and(|c| c.live.is_some());
        if live
            && !a
                .confirm(
                    &tr!("chat-start-new-conversation"),
                    &tr!("chat-reply-being-written-will"),
                    &tr!("chat-stop-start"),
                )
                .await
        {
            return;
        }
        a.ask("newChat", Value::Null).await;
        self.focus_input();
    }

    // ------------------------------------------------------------ what opens above the input

    fn show_scope(&self) {
        let Some(c) = state() else { return };
        let s = kit::scroll(&scope_of(&c));
        s.set_propagate_natural_height(true);
        s.set_max_content_height(480);
        s.set_size_request(360, -1);
        kit::popover(&self.scope, &s);
    }
    fn show_files(&self) {
        let mut known: Vec<String> = app()
            .data()
            .map(|d| {
                let ids = d
                    .nodes()
                    .map(|n| &n.id)
                    .chain(d.modules().iter().map(|m| &m.id));
                ids.flat_map(|i| d.code_of(i))
                    .map(|c| split_anchor(c).0)
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .collect()
            })
            .unwrap_or_default();
        known.sort();
        let e = kit::entry("", &tr!("chat-path-within-project"));
        e.update_property(&[gtk::accessible::Property::Label(&tr!("chat-project-file"))]);
        let list = col![0];
        let p = kit::popover(
            &self.file,
            &col![8; kit::hint(&tr!("chat-pick-file-map-knows")), &e, &list],
        );
        list.set_size_request(320, -1);
        let add = {
            let p = p.downgrade();
            Rc::new(move |file: String| {
                let p = p.clone();
                go(async move {
                    if !file.trim().is_empty()
                        && app()
                            .ask("chatContext", json!({ "addFile": file.trim() }))
                            .await
                    {
                        if let Some(p) = p.upgrade() {
                            p.popdown();
                        }
                        app().pages().chat.focus_input();
                    }
                });
            })
        };
        let fill = {
            let add = add.clone();
            move |words: &str| {
                let words = words.trim().to_lowercase();
                kit::clear(&list);
                for f in known
                    .iter()
                    .filter(|f| f.to_lowercase().contains(&words))
                    .take(12)
                {
                    let (add, file) = (add.clone(), f.clone());
                    let b = gtk::Button::new();
                    let l = kit::text(f).one_line();
                    l.set_ellipsize(gtk::pango::EllipsizeMode::Start);
                    b.set_child(Some(&l));
                    b.add_css_class("flat");
                    b.add_css_class("menu-item");
                    b.connect_clicked(move |_| add(file.clone()));
                    list.append(&b);
                }
            }
        };
        fill("");
        e.connect_changed(move |e| fill(&e.text()));
        e.connect_activate(move |e| add(e.text().into()));
        e.grab_focus();
    }
    fn show_commands(&self) {
        let to = |mode: &'static str| move || app().send("setChat", json!({ "mode": mode }));
        let mut all = vec![
            kit::item("chat-message-new-symbolic", tr!("chat-ask"), to("Ask")),
            kit::item("view-list-symbolic", tr!("chat-technical-plan"), to("Plan")),
        ];
        if app().strict() {
            all.push(kit::item(
                "text-x-generic-symbolic",
                tr!("chat-requirement"),
                to("Business"),
            ));
        }
        all.push(kit::Entry::Line);
        all.push(kit::item(
            "document-edit-symbolic",
            tr!("chat-new-conversation"),
            || go(async { app().pages().chat.start_new().await }),
        ));
        all.push(kit::item(
            "system-users-symbolic",
            tr!("menu-roles"),
            crate::pages::roles::show,
        ));
        let p = kit::menu(&self.commands, None, all);
        p.connect_closed(|_| app().pages().chat.focus_input());
    }
    fn show_model(&self) {
        let Some(c) = state() else { return };
        let k = Rc::new(Keyed::new(0));
        k.root.set_size_request(320, -1);
        k.show(settings_of(&c));
        let p = kit::popover(&self.model, &k.root);
        *self.settings.borrow_mut() = Some(k);
        p.connect_closed(|_| {
            app().pages().chat.settings.borrow_mut().take();
        });
    }

    // ------------------------------------------------------------ the conversation

    fn show_turns(&self, c: &ChatState) {
        let a = app();
        let wanted = a
            .host
            .get::<RequirementsState>("requirements")
            .unwrap_or_default()
            .items;
        let progress = |t: &crate::model::host_types::ChatTurn| -> Option<RequirementView> {
            let id = t.requirement.as_ref().filter(|_| t.proposal && t.current)?;
            wanted
                .iter()
                .find(|r| &r.id == id && !r.tasks.is_empty())
                .cloned()
        };
        self.strips
            .borrow_mut()
            .retain(|i, _| c.turns.iter().any(|t| t.index == *i));
        let mut rows: Vec<Item> = c
            .turns
            .iter()
            .map(|t| {
                let (t, p, history) = (t.clone(), progress(t), c.history);
                item(
                    format!("turn {}", t.index),
                    version!(t, p, history),
                    move || turn::view(t, p, history),
                )
            })
            .collect();
        if let Some(live) = c.live.clone() {
            rows.push(item("live", version!(live.started_at), move || {
                let (l, view) = turn::Live::new(&live);
                *app().pages().chat.live.borrow_mut() = Some(l);
                view
            }));
        } else {
            self.live.borrow_mut().take();
        }
        let shown: Shown = (
            self.project.borrow().clone(),
            c.mode.clone(),
            c.history,
            c.page,
        );
        let same = self.shown.borrow().as_ref() == Some(&shown);
        *self.shown.borrow_mut() = Some(shown);
        // A reply that ends in view stays in view, now that it is drawn as a whole.
        let ended = same
            && self.was_live.replace(c.live.is_some())
            && c.live.is_none()
            && self.follow.get();
        if !same {
            self.jump.set(true);
        }
        let none = rows.is_empty();
        self.turns.show(rows);
        self.changed();
        if ended {
            glib::timeout_add_local_once(std::time::Duration::from_millis(60), || {
                app().pages().chat.to_end()
            });
        }
        kit::later(|| app().pages().chat.settle());

        let mode = c.mode.clone();
        self.empty.show(if none {
            vec![item("empty", version!(mode), move || {
                let (icon, title, more) = match mode.as_str() {
                    "Ask" => (
                        "chat-message-new-symbolic",
                        "chat-ask-about-project",
                        "chat-answers-look-only-at",
                    ),
                    "Plan" => (
                        "view-list-symbolic",
                        "chat-see-plan-first-then",
                        "chat-pick-steps-add-them",
                    ),
                    _ => (
                        "text-x-generic-symbolic",
                        "chat-start-from-business-goal",
                        "chat-you-ll-see-goal",
                    ),
                };
                kit::empty(icon, &tr!(title), &tr!(more), None, true).upcast()
            })]
        } else {
            Vec::new()
        });
        let (page, pages) = (c.page, c.pages);
        self.pager.show(if pages > 1 { vec![item("pager", version!(page, pages), move || {
            let to = |icon, words: &str, page: i32, on: bool| {
                let b = kit::ghost(icon, &tr!(words), move || app().send("chatPage", json!({ "page": page })));
                b.set_sensitive(on);
                b
            };
            let where_ = kit::hint(&format!("{} / {pages}", pages - page)).one_line();
            let r = row![4; to("go-previous-symbolic", "chat-earlier", page + 1, page < pages - 1), where_, to("go-next-symbolic", "chat-later", page - 1, page > 0)];
            r.set_halign(Align::Center);
            r.upcast()
        })] } else { Vec::new() });
    }
    fn to_end(&self) {
        let a = self.scroll.vadjustment();
        a.set_value(a.upper() - a.page_size());
    }
    /// A conversation opens at the start of its latest reply; one being written is followed while its end is in view.
    fn settle(&self) {
        let a = self.scroll.vadjustment();
        if a.page_size() <= 1.0 || !self.scroll.is_mapped() {
            return;
        }
        if self.jump.get() {
            let Some(last) = self.turns.root.last_child().filter(|w| w.height() > 0) else {
                return;
            };
            self.jump.set(false);
            if let Some(at) =
                last.compute_point(&self.turns.root, &gtk::graphene::Point::new(0.0, 0.0))
            {
                a.set_value((f64::from(at.y())).clamp(0.0, (a.upper() - a.page_size()).max(0.0)));
            }
        } else if self.follow.get() && self.live.borrow().is_some() {
            self.to_end();
        }
    }
}

// ---------------------------------------------------------------- around the input

/// What goes with the message, and what else could.
fn around(c: &ChatState) -> Vec<Item> {
    let a = app();
    let mut out = Vec::new();
    if c.feedback_to.is_some() {
        out.push(item("feedback", version!(), || {
            let cancel = kit::ghost("", &tr!("chat-cancel-feedback"), || {
                app().send("chatFeedback", json!({ "index": null }))
            });
            kit::split(
                &kit::tone("accent", &tr!("chat-revising-current-plan-write")),
                &cancel,
            )
            .upcast()
        }));
    }
    let more: Vec<String> = a
        .sel()
        .into_iter()
        .filter(|i| !c.steps.contains(i))
        .collect();
    let label = a
        .data()
        .filter(|_| !more.is_empty())
        .map(|d| d.label(&more));
    if !c.steps.is_empty() || !c.files.is_empty() || label.is_some() {
        let (steps, files) = (c.steps.clone(), c.files.clone());
        out.push(item("chips", version!(steps, files, more), move || {
            let chip = |icon: &str, words: &str, name: String, act: Box<dyn Fn()>| {
                let b = gtk::Button::new();
                let l = kit::text(words).one_line();
                l.set_max_width_chars(26);
                b.set_child(Some(&row![4; kit::quiet_icon(icon, 12), l]));
                b.add_css_class("pill-tag");
                kit::name(&b, &name);
                kit::tip(&b, &name);
                b.connect_clicked(move |_| act());
                b
            };
            let mut all: Vec<gtk::Button> = Vec::new();
            for s in steps {
                let name = tr!("chat-remove-from-context", step = s.as_str());
                all.push(chip(
                    "window-close-symbolic",
                    &s.clone(),
                    name,
                    Box::new(move || app().send("chatContext", json!({ "removeStep": s }))),
                ));
            }
            for f in files {
                let name = tr!("chat-remove-file", file = f.as_str());
                all.push(chip(
                    "window-close-symbolic",
                    &f.clone(),
                    name,
                    Box::new(move || app().send("chatContext", json!({ "removeFile": f }))),
                ));
            }
            if let Some(label) = label {
                all.push(chip(
                    "list-add-symbolic",
                    &label,
                    tr!("chat-add-selected-steps-context"),
                    Box::new(move || {
                        let more = more.clone();
                        go(async move {
                            for id in more {
                                if !app().ask("chatContext", json!({ "addStep": id })).await {
                                    return;
                                }
                            }
                        });
                    }),
                ));
            }
            wrap![all].upcast()
        }));
    }
    if let Some(p) = c
        .context
        .as_ref()
        .and_then(|x| x.problem.clone())
        .filter(|p| !p.is_empty())
    {
        out.push(item("problem", version!(p), move || {
            kit::tone("danger", &p).selectable().upcast()
        }));
    }
    out
}

fn kind_label(kind: &str) -> String {
    tr!(match kind {
        "step" => "library-kind-step",
        "neighbor" => "chat-neighbors",
        "criteria" => "details-acceptance-criteria",
        "decision" => "chat-past-decisions",
        "file" => "chat-file",
        _ => "chat-other",
    })
}
/// Everything the agent will get with the next message.
fn scope_of(c: &ChatState) -> gtk::Box {
    let provider = if c.provider.is_empty() {
        "codex"
    } else {
        &c.provider
    };
    let access = c.context.as_ref().map_or(
        if provider == "codex" {
            "repo"
        } else {
            "material"
        },
        |p| p.access.as_str(),
    );
    let who = kit::provider(provider);
    let b = col![8; kit::strong(&tr!("chat-what-agent-gets-time")),
        if access == "repo" { kit::tone("warn", &tr!("chat-gets-what-s-listed", who = who)) } else { kit::hint(&tr!("chat-gets-only-what-s", who = who)) }];
    match &c.context {
        None => b.append(&kit::hint(&tr!("chat-once-you-pick-steps"))),
        Some(ContextPreview {
            items,
            total,
            limit,
            problem,
            ..
        }) => {
            for i in items {
                let secret = i
                    .secret
                    .then(|| kit::pill("danger", &tr!("chat-looks-like-secret")));
                b.append(&kit::split(
                    &wrap![
                        secret,
                        kit::hint(&kind_label(&i.kind)).one_line(),
                        kit::text(&i.label)
                    ],
                    &kit::hint(&size(i.bytes)).one_line(),
                ));
            }
            if items.is_empty() {
                b.append(&kit::hint(&tr!("chat-no-steps-or-files")));
            }
            b.append(&kit::hint(&tr!(
                "chat-in-all-limit-over",
                size = size(*total),
                size2 = size(*limit)
            )));
            if let Some(p) = problem.as_ref().filter(|p| !p.is_empty()) {
                b.append(&kit::tone("danger", p).selectable());
            }
        }
    }
    b.append(&kit::hint(&tr!("chat-message-body-draft-last")));
    b
}

fn settings_of(c: &ChatState) -> Vec<Item> {
    let c = c.clone();
    vec![item(
        "settings",
        version!(
            c.provider,
            c.model,
            c.models,
            c.effort,
            c.efforts,
            c.catalog,
            c.catalog_busy
        ),
        move || {
            let providers = PROVIDERS.map(|p| (p.to_owned(), kit::provider(p))).to_vec();
            let provider = forms::pick(&tr!("chat-read-only-agent"), providers, &c.provider, |v| {
                app().send("setChat", json!({ "provider": v }))
            });
            let known = c.model.clone();
            let model = forms::model(&tr!("chat-model"), &c.model, c.models.clone(), move |v| {
                let same = v == known;
                Box::pin(async move {
                    !v.is_empty() && (same || app().ask("setChat", json!({ "model": v })).await)
                })
            });
            let mut efforts: Vec<(String, String)> = c
                .efforts
                .iter()
                .map(|e| {
                    (
                        e.clone(),
                        if e.is_empty() {
                            tr!("tasks-model-default")
                        } else {
                            kit::effort_name(e)
                        },
                    )
                })
                .collect();
            if efforts.iter().all(|e| e.0 != c.effort) {
                efforts.insert(
                    0,
                    (
                        c.effort.clone(),
                        if c.effort.is_empty() {
                            tr!("tasks-model-default")
                        } else {
                            kit::effort_name(&c.effort)
                        },
                    ),
                );
            }
            let effort = forms::pick(&tr!("tasks-reasoning-effort"), efforts, &c.effort, |v| {
                app().send("setChat", json!({ "effort": v }))
            });
            let reload = kit::ghost_slow(
                "view-refresh-symbolic",
                &tr!("chat-refresh-models"),
                || async { app().ask("refreshModels", Value::Null).await },
            );
            reload.set_sensitive(!c.catalog_busy);
            col![12; provider, model, effort, kit::split(&kit::hint(&c.catalog), &reload)].upcast()
        },
    )]
}
