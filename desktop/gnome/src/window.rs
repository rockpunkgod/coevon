//! The window's frame: pages at the side, the page's name and commands above it, what is going on, and the pane with the
//! selection's details or the conversation.

use crate::app::{App, app};
use crate::model::host_types::*;
use crate::ui::keyed::Keyed;
use crate::ui::kit::{self, Entry, LabelExt, go};
use crate::{col, decisions, row, selection, strip, tr, version};
use adw::prelude::*;
use gtk::{Align, gdk, glib};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub struct Chrome {
    pub root: gtk::Widget,
    outer: adw::OverlaySplitView,
    inner: adw::OverlaySplitView,
    project: gtk::Label,
    project_button: gtk::MenuButton,
    nav: gtk::ListBox,
    badges: Vec<(&'static str, gtk::ListBoxRow, gtk::Label)>,
    title: adw::WindowTitle,
    search_bar: gtk::SearchBar,
    pub search: gtk::SearchEntry,
    results: gtk::Popover,
    bell: gtk::MenuButton,
    bell_count: gtk::Label,
    business: gtk::Button,
    pane_button: gtk::ToggleButton,
    nav_button: gtk::ToggleButton,
    strip: strip::Strip,
    notes: Keyed,
    tray: adw::Bin,
    commands: gtk::Box,
    all_edges: gtk::ToggleButton,
    marks: gtk::ToggleButton,
    graph_only: Vec<gtk::Widget>,
    body: gtk::Stack,
    empty: Keyed,
    selection: selection::Bar,
    status: gtk::Box,
    repo: gtk::Button,
    problems: gtk::Button,
    trace: gtk::Label,
    map_version: gtk::Label,
    zoom: gtk::Box,
    zoom_text: gtk::Button,
    tabs: adw::ViewStack,
    filling: Cell<bool>,
    /// The pane over the page (when the window is narrow), and beside a page that is not part of the map.
    over: Cell<bool>,
    on_work: Cell<bool>,
    decisions: RefCell<String>,
}

fn nav_icon(view: &str) -> &'static str {
    match view {
        "guide" => "go-home-symbolic",
        "graph" => "coevon-map-symbolic",
        "flow" => "view-list-symbolic",
        "modules" => "application-x-addon-symbolic",
        "todo" => "checkbox-checked-symbolic",
        "changes" => "document-edit-symbolic",
        "tasks" => "x-office-calendar-symbolic",
        _ => "system-users-symbolic",
    }
}
fn bare_toggle(icon: &str, words: &str, tip: &str) -> gtk::ToggleButton {
    let b = gtk::ToggleButton::new();
    let c = adw::ButtonContent::new();
    c.set_icon_name(icon);
    c.set_label(words);
    b.set_child(Some(&c));
    b.add_css_class("flat");
    kit::tip(&b, tip);
    b
}
fn count_badge() -> gtk::Label {
    let l = gtk::Label::new(None);
    l.add_css_class("count");
    l.set_valign(Align::Center);
    l.set_visible(false);
    l
}
fn set_count(l: &gtk::Label, n: usize) {
    l.set_text(&n.to_string());
    l.set_visible(n > 0);
}

impl Chrome {
    pub fn new() -> Rc<Self> {
        let a = app();
        let pages = a.pages();

        // ---- the side with the pages
        let project = gtk::Label::new(None).one_line();
        project.add_css_class("heading");
        let project_button = gtk::MenuButton::new();
        project_button.set_child(Some(&row![6; &project, kit::icon("pan-down-symbolic")]));
        project_button.add_css_class("flat");
        let menu = gtk::Popover::new();
        menu.add_css_class("menu");
        project_button.set_popover(Some(&menu));
        menu.connect_show(|p| {
            p.set_child(Some(&kit::menu_list(project_menu(), p)));
            go(async { app().read_recent().await });
        });
        let main_menu = gtk::MenuButton::new();
        main_menu.set_icon_name("open-menu-symbolic");
        main_menu.set_primary(true);
        kit::name(&main_menu, &tr!("menu-more"));
        let more = gtk::Popover::new();
        more.add_css_class("menu");
        main_menu.set_popover(Some(&more));
        more.connect_show(|p| p.set_child(Some(&kit::menu_list(more_menu(), p))));
        let side_bar = adw::HeaderBar::new();
        side_bar.set_show_title(false);
        side_bar.pack_start(&project_button);
        side_bar.pack_end(&main_menu);
        let nav = gtk::ListBox::new();
        nav.add_css_class("navigation-sidebar");
        nav.set_selection_mode(gtk::SelectionMode::Single);
        let mut badges = Vec::new();
        for v in crate::app::VIEWS {
            if let Some(h) = match v {
                "graph" => Some("nav-explore"),
                "todo" => Some("nav-work"),
                _ => None,
            } {
                let l = kit::hint(&tr!(h));
                l.add_css_class("heading");
                kit::margins(&l, 10, 4, 2);
                let r = gtk::ListBoxRow::new();
                r.set_child(Some(&l));
                r.set_selectable(false);
                r.set_activatable(false);
                r.set_can_focus(false);
                nav.append(&r);
            }
            let badge = count_badge();
            let r = gtk::ListBoxRow::new();
            r.set_child(Some(&row![12; kit::icon(nav_icon(v)), kit::text(&tr!(format!("nav-{v}"))).one_line().grow(), &badge]));
            r.set_widget_name(v);
            kit::tip(&r, &tr!(format!("nav-{v}-tip")));
            nav.append(&r);
            badges.push((v, r, badge));
        }
        nav.connect_row_activated(|_, r| {
            let a = app();
            a.go_to(r.widget_name().as_str());
            let c = a.chrome();
            if c.outer.is_collapsed() {
                c.outer.set_show_sidebar(false);
            }
        });
        let side = adw::ToolbarView::new();
        side.add_top_bar(&side_bar);
        side.set_content(Some(&kit::scroll(&nav)));

        // ---- above the page
        let title = adw::WindowTitle::new("", "");
        let header = adw::HeaderBar::new();
        header.set_title_widget(Some(&title));
        let nav_button = gtk::ToggleButton::new();
        nav_button.set_icon_name("sidebar-show-symbolic");
        kit::name(&nav_button, &tr!("nav-explore"));
        header.pack_start(&nav_button);
        let search_button = gtk::ToggleButton::new();
        search_button.set_icon_name("system-search-symbolic");
        kit::name(&search_button, &tr!("main-search"));
        header.pack_start(&search_button);
        let pane_button = gtk::ToggleButton::new();
        pane_button.set_icon_name("coevon-pane-symbolic");
        kit::name(&pane_button, &tr!("pane-toggle-tip"));
        header.pack_end(&pane_button);
        let bell_count = count_badge();
        let bell = gtk::MenuButton::new();
        bell.set_child(Some(
            &row![4; kit::icon("preferences-system-notifications-symbolic"), &bell_count],
        ));
        kit::tip(&bell, &tr!("title-decisions-tip"));
        let waiting = gtk::Popover::new();
        waiting.set_width_request(400);
        bell.set_popover(Some(&waiting));
        header.pack_end(&bell);
        let business = kit::ghost("chat-message-new-symbolic", &tr!("title-business"), || {
            app().open_chat(Some("Business"))
        });
        kit::tip(&business, &tr!("title-business-tip"));
        header.pack_end(&business);

        let search = gtk::SearchEntry::new();
        search.set_hexpand(true);
        search.set_search_delay(120);
        let clamp = adw::Clamp::new();
        clamp.set_maximum_size(520);
        clamp.set_child(Some(&search));
        let search_bar = gtk::SearchBar::new();
        search_bar.set_child(Some(&clamp));
        search_bar.connect_entry(&search);
        search_bar
            .bind_property("search-mode-enabled", &search_button, "active")
            .bidirectional()
            .sync_create()
            .build();
        let results = gtk::Popover::new();
        results.set_autohide(false);
        results.set_has_arrow(false);
        results.add_css_class("menu");
        results.set_can_focus(false);
        results.set_parent(&search);

        // ---- the page
        let commands = crate::ui::layout::flow(4, 4);
        kit::margins(&commands, 4, 12, 4);
        let signals = kit::ghost(
            "applications-engineering-symbolic",
            &tr!("signals-title"),
            || crate::pages::signals::show(false),
        );
        kit::tip(&signals, &tr!("signals-input"));
        let all_edges = bare_toggle(
            "network-wired-symbolic",
            &tr!("header-all-edges"),
            &tr!("header-all-edges-tip"),
        );
        let marks = bare_toggle(
            "text-x-generic-symbolic",
            &tr!("header-requirements"),
            &tr!("header-requirements-tip"),
        );
        let module = kit::ghost("list-add-symbolic", &tr!("header-add-module"), || {
            crate::pages::modules::add_dialog()
        });
        kit::tip(&module, &tr!("header-add-module-name"));
        for w in [
            signals.upcast_ref::<gtk::Widget>(),
            all_edges.upcast_ref(),
            marks.upcast_ref(),
            module.upcast_ref(),
        ] {
            commands.append(w);
        }
        let graph_only = vec![all_edges.clone().upcast(), module.upcast()];
        let notes = Keyed::new(8);
        notes.root.set_margin_start(12);
        notes.root.set_margin_end(12);
        let empty = Keyed::new(0);
        empty.root.set_valign(Align::Center);
        empty.root.set_vexpand(true);
        let body = gtk::Stack::new();
        body.set_transition_type(gtk::StackTransitionType::Crossfade);
        body.set_transition_duration(150);
        body.set_vexpand(true);
        body.add_named(&kit::scroll(&empty.root), Some("empty"));
        for v in crate::app::VIEWS {
            body.add_named(&pages.root(v), Some(v));
        }
        let selection = selection::Bar::new();
        let over_page = gtk::Overlay::new();
        over_page.set_child(Some(&body));
        over_page.add_overlay(&selection.root);
        // Only there to be told the page's width.
        let width = gtk::DrawingArea::new();
        width.set_can_target(false);
        width.connect_resize(|_, _, _| kit::later(|| app().chrome().selection.fit()));
        over_page.add_overlay(&width);
        let tray = adw::Bin::new();

        // ---- below it
        let repo = kit::ghost("", "", || app().send("refreshRepo", Value::Null));
        let problems = gtk::Button::new();
        problems.add_css_class("flat");
        problems.add_css_class("warning");
        problems.connect_clicked(crate::entry::show_problems);
        let trace = kit::hint("").one_line();
        let map_version = kit::hint("").one_line();
        let zoom_text = gtk::Button::new();
        zoom_text.add_css_class("flat");
        zoom_text.connect_clicked(|_| app().pages().graph.fit());
        let zoom_out = kit::icon_button("zoom-out-symbolic", &tr!("zoom-out"), || {
            app().pages().graph.zoom_by(0.8)
        });
        let zoom_in = kit::icon_button("zoom-in-symbolic", &tr!("zoom-in"), || {
            app().pages().graph.zoom_by(1.25)
        });
        kit::tip(&zoom_out, &tr!("zoom-out-tip"));
        kit::tip(&zoom_text, &tr!("zoom-fit-tip"));
        kit::tip(&zoom_in, &tr!("zoom-in-tip"));
        let zoom = row![0; &zoom_out, &zoom_text, &zoom_in];
        let status = row![8; &repo, &problems, &trace, kit::space(), &map_version, &zoom];
        status.add_css_class("status");

        let strip = strip::Strip::new();
        let main = adw::ToolbarView::new();
        main.add_top_bar(&header);
        main.add_top_bar(&search_bar);
        main.add_top_bar(&strip.root);
        main.set_content(Some(&col![0; &commands, &notes.root, &over_page, &tray]));
        main.add_bottom_bar(&status);

        // ---- the pane
        let tabs = adw::ViewStack::new();
        tabs.add_titled_with_icon(
            &pages.details.root,
            Some("details"),
            &tr!("details-properties"),
            "view-list-symbolic",
        );
        tabs.add_titled_with_icon(
            &pages.chat.root,
            Some("chat"),
            &tr!("pane-chat"),
            "chat-message-new-symbolic",
        );
        let switch = adw::ViewSwitcher::new();
        switch.set_stack(Some(&tabs));
        switch.set_policy(adw::ViewSwitcherPolicy::Wide);
        let pane_bar = adw::HeaderBar::new();
        pane_bar.set_title_widget(Some(&switch));
        let pane = adw::ToolbarView::new();
        pane.add_top_bar(&pane_bar);
        pane.set_content(Some(&tabs));
        pane.set_hexpand(true);
        let grip = gtk::Box::new(gtk::Orientation::Vertical, 0);
        grip.add_css_class("grip");
        grip.set_cursor_from_name(Some("col-resize"));

        let inner = adw::OverlaySplitView::new();
        inner.set_sidebar_position(gtk::PackType::End);
        inner.set_content(Some(&main));
        inner.set_sidebar(Some(&row![0; &grip, &pane]));
        let outer = adw::OverlaySplitView::new();
        outer.set_sidebar(Some(&side));
        outer.set_content(Some(&inner));
        outer.set_min_sidebar_width(200.0);
        outer.set_max_sidebar_width(230.0);
        outer
            .bind_property("show-sidebar", &nav_button, "active")
            .bidirectional()
            .sync_create()
            .build();

        let bin = adw::BreakpointBin::new();
        bin.set_size_request(420, 420);
        bin.set_child(Some(&outer));
        let narrow = |most: f64, split: &[&adw::OverlaySplitView]| {
            let b = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
                adw::BreakpointConditionLengthType::MaxWidth,
                most,
                adw::LengthUnit::Px,
            ));
            split
                .iter()
                .for_each(|s| b.add_setter(*s, "collapsed", Some(&true.to_value())));
            bin.add_breakpoint(b);
        };
        // The last one that fits wins, so the narrower one says both.
        narrow(1080.0, &[&inner]);
        narrow(760.0, &[&inner, &outer]);

        let c = Rc::new(Chrome {
            root: bin.upcast(),
            outer,
            inner,
            project,
            project_button,
            nav,
            badges,
            title,
            search_bar,
            search,
            results,
            bell,
            bell_count,
            business,
            pane_button,
            nav_button,
            strip,
            notes,
            tray,
            commands,
            all_edges,
            marks,
            graph_only,
            body,
            empty,
            selection,
            status,
            repo,
            problems,
            trace,
            map_version,
            zoom,
            zoom_text,
            tabs,
            filling: Cell::new(false),
            over: Cell::new(false),
            on_work: Cell::new(false),
            decisions: Default::default(),
        });
        c.wire(&grip);
        c
    }

    /// Lets go of the pages, which the next frame takes over.
    pub fn dismantle(&self) {
        self.results.unparent();
        while let Some(p) = self.body.first_child() {
            self.body.remove(&p);
        }
        while let Some(p) = self.tabs.first_child() {
            self.tabs.remove(&p);
        }
    }

    fn wire(self: &Rc<Self>, grip: &gtk::Box) {
        fn with(c: &Rc<Chrome>, act: impl Fn(&Rc<Chrome>) + 'static) -> impl Fn() + 'static {
            let c = Rc::downgrade(c);
            move || {
                if let Some(c) = c.upgrade().filter(|c| !c.filling.get()) {
                    act(&c);
                }
            }
        }
        let act = with(self, |c| c.set_pane(c.pane_button.is_active()));
        self.pane_button.connect_toggled(move |_| act());
        let act = with(self, |c| c.set_pane(c.inner.shows_sidebar()));
        self.inner.connect_show_sidebar_notify(move |_| act());
        let act = with(self, |c| {
            c.over.set(false);
            c.refresh_pane();
        });
        self.inner.connect_collapsed_notify(move |_| act());
        let act = with(self, |c| c.refresh_pane());
        self.tabs.connect_visible_child_name_notify(move |_| act());
        let act = with(self, |c| {
            let a = app();
            a.state.borrow_mut().all_edges = c.all_edges.is_active();
            a.save_later();
            a.refresh();
        });
        self.all_edges.connect_toggled(move |_| act());
        let act = with(self, |c| {
            let a = app();
            a.choices.borrow_mut().requirements = c.marks.is_active();
            a.save_window();
            a.refresh();
        });
        self.marks.connect_toggled(move |_| act());
        self.bell.popover().expect("set above").connect_show({
            let c = Rc::downgrade(self);
            move |_| {
                if let Some(c) = c.upgrade() {
                    c.fill_decisions(true);
                }
            }
        });

        self.search.connect_search_changed(|e| {
            let a = app();
            a.search(&e.text());
            a.chrome().suggest();
        });
        self.search.connect_activate(|_| app().chrome().found(None));
        self.search.connect_stop_search(|_| {
            let a = app();
            a.chrome().search_bar.set_search_mode(false);
            a.pages().focus(a.view.get());
        });
        let c = Rc::downgrade(self);
        let leave = gtk::EventControllerFocus::new();
        leave.connect_leave(move |_| {
            if let Some(c) = c.upgrade() {
                c.results.popdown();
            }
        });
        self.search.add_controller(leave);
        let keys = gtk::EventControllerKey::new();
        let c = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, _| {
            let Some(c) = c.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let first = c.results.child().and_then(|l| l.first_child());
            if key == gdk::Key::Down
                && c.results.is_visible()
                && let Some(f) = first
            {
                f.grab_focus();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        self.search.add_controller(keys);

        // Drags the pane's edge, on whichever side it is.
        let drag = gtk::GestureDrag::new();
        let from = Rc::new(Cell::new(0.0));
        drag.connect_drag_begin({
            let from = from.clone();
            move |_, _, _| from.set(app().state.borrow().pane_width)
        });
        let c = Rc::downgrade(self);
        drag.connect_drag_update(move |g, _, _| {
            let Some(c) = c.upgrade() else { return };
            // Measured against the window, since the grip itself moves along.
            let Some((x, _)) = g.point(None).and_then(|p| {
                c.inner
                    .compute_point(&c.root, &gtk::graphene::Point::new(0.0, 0.0))
                    .map(|_| p)
            }) else {
                return;
            };
            let Some(at) = g
                .widget()
                .and_then(|w| w.compute_point(&c.inner, &gtk::graphene::Point::new(x as f32, 0.0)))
            else {
                return;
            };
            let rtl = c.inner.direction() == gtk::TextDirection::Rtl;
            let width = if rtl {
                at.x() as f64
            } else {
                c.inner.width() as f64 - at.x() as f64
            };
            app().state.borrow_mut().pane_width = width.clamp(340.0, 640.0);
            c.place_pane();
        });
        drag.connect_drag_end(|_, _, _| app().save_later());
        grip.add_controller(drag);
    }

    // ------------------------------------------------------------ search

    pub fn start_search(&self) {
        self.search_bar.set_search_mode(true);
        self.search.grab_focus();
    }
    pub fn clear_search(&self) {
        self.search.set_text("");
        self.results.popdown();
    }
    fn suggest(self: &Rc<Self>) {
        let a = app();
        let ids: Vec<String> = a.found().into_iter().take(10).collect();
        let Some(d) = a.data().filter(|_| {
            !ids.is_empty() && self.search.has_focus() | self.search.focus_child().is_some()
        }) else {
            self.results.popdown();
            return;
        };
        let list = col![0];
        for id in ids {
            let b = kit::ghost("", "", {
                let id = id.clone();
                move || app().chrome().found(Some(&id))
            });
            b.set_child(Some(
                &kit::text(&format!("{id}  {}", d.title(&id))).one_line(),
            ));
            b.set_halign(Align::Fill);
            b.add_css_class("menu-item");
            list.append(&b);
        }
        self.results.set_child(Some(&list));
        self.results.set_width_request(self.search.width());
        self.results.popup();
    }
    fn found(&self, id: Option<&str>) {
        let a = app();
        self.results.popdown();
        if let Some(id) = id.map(str::to_owned).or_else(|| a.found().first().cloned()) {
            a.select(vec![id.clone()], None);
            a.reveal(&id, None);
        }
    }

    // ------------------------------------------------------------ the pane

    pub fn pane_open(&self) -> bool {
        self.inner.shows_sidebar()
    }
    pub fn set_tab(&self, tab: &str) {
        self.tabs.set_visible_child_name(tab);
    }
    pub fn on_chat(&self) -> bool {
        self.tabs.visible_child_name().is_some_and(|n| n == "chat")
    }
    pub fn open_pane(self: &Rc<Self>, tab: &str) {
        self.set_tab(tab);
        self.set_pane(true);
    }
    pub fn toggle_pane(self: &Rc<Self>) {
        self.set_pane(!self.pane_open());
    }
    fn set_pane(self: &Rc<Self>, open: bool) {
        let a = app();
        if self.inner.is_collapsed() {
            self.over.set(open);
        } else if a.on_map() {
            a.state.borrow_mut().details = open;
        } else {
            self.on_work.set(open);
        }
        self.place_pane();
        self.refresh_pane();
        a.save_later();
    }
    fn place_pane(&self) {
        let a = app();
        let was = self.filling.replace(true);
        let width = a.state.borrow().pane_width;
        self.inner.set_min_sidebar_width(width);
        self.inner.set_max_sidebar_width(width);
        let open = a.data().is_some()
            && if self.inner.is_collapsed() {
                self.over.get()
            } else if a.on_map() {
                a.state.borrow().details
            } else {
                self.on_work.get()
            };
        self.inner.set_show_sidebar(open);
        self.pane_button.set_active(open);
        self.pane_button.set_sensitive(a.data().is_some());
        self.filling.set(was);
    }
    pub fn refresh_pane(&self) {
        if !self.pane_open() {
            return;
        }
        let pages = app();
        let pages = pages.pages();
        if self.on_chat() {
            pages.chat.refresh();
        } else {
            pages.details.refresh();
        }
    }

    // ------------------------------------------------------------ everything else

    pub fn refresh(self: &Rc<Self>) {
        let a = app();
        self.filling.set(true);
        let d = a.data();
        let view = a.view.get();
        let (strict, team) = (a.strict(), a.team());

        let name = match (&d, a.map()) {
            (Some(d), _) => Some(d.project.clone()),
            (None, Some(map)) => Some(App::folder_name(&map, a.chosen_repo().as_deref())),
            _ => None,
        }
        .filter(|n| !n.trim().is_empty());
        self.project
            .set_text(&name.clone().unwrap_or_else(|| tr!("title-open-project")));
        a.window.set_title(Some(
            &name
                .as_ref()
                .map_or(tr!("app-name"), |n| format!("{n} — {}", tr!("app-name"))),
        ));
        kit::tip(
            &self.project_button,
            &name.map_or(tr!("title-open-project-tip"), |n| {
                tr!("title-project-tip", name = n)
            }),
        );

        let files = a
            .host
            .get::<WorkspaceState>("workspace")
            .map_or(0, |w| w.files.max(0) as usize);
        let todos = a
            .host
            .get::<TodoState>("todos")
            .map_or(0, |t| t.items.len());
        let waiting = a.host.get::<TasksState>("tasks").map_or(0, |t| {
            t.cards.iter().filter(|c| c.group == "waiting").count()
        });
        for (v, r, badge) in &self.badges {
            r.set_visible(match *v {
                "tasks" => strict,
                "team" => team,
                _ => true,
            });
            r.set_sensitive(d.is_some());
            set_count(
                badge,
                match *v {
                    "todo" => todos,
                    "changes" => files,
                    "tasks" => waiting,
                    _ => 0,
                },
            );
            if *v == view && !r.is_selected() {
                self.nav.select_row(Some(r));
            }
        }
        self.nav_button.set_visible(self.outer.is_collapsed());
        self.business.set_visible(d.is_some() && strict);
        self.search
            .set_placeholder_text(Some(&tr!(if view == "guide" {
                "guide-search"
            } else {
                "title-search"
            })));

        // ---- the page, or why there is none
        let empty = crate::entry::empty_page();
        let shows_page = empty.is_none();
        self.empty.show(empty.into_iter().collect());
        self.body
            .set_visible_child_name(if shows_page { view } else { "empty" });
        let drill = &a.pages().graph.drill;
        let below = drill.inside() && view == "graph";
        let (title, sub) = match &d {
            Some(_) if below => (drill.title(), drill.summary()),
            Some(d) => (
                tr!(format!("nav-{view}")),
                match view {
                    "flow" | "graph" => tr!(
                        "header-stages-steps",
                        stages = d.stages().len(),
                        steps = d.nodes().count()
                    ),
                    "modules" if !d.modules().is_empty() => {
                        tr!(
                            "header-modules",
                            modules = d.modules().len(),
                            links = d
                                .doc
                                .resolved
                                .links
                                .values()
                                .map(|l| l.len())
                                .sum::<usize>()
                        )
                    }
                    _ => String::new(),
                },
            ),
            None => (tr!("app-name"), String::new()),
        };
        self.title.set_title(&title);
        self.title.set_subtitle(&sub);
        kit::tip(
            &self.title,
            &match view {
                "graph" if !below => tr!("header-graph-tip"),
                "flow" => tr!("header-flow-tip"),
                _ => String::new(),
            },
        );
        self.commands
            .set_visible(shows_page && d.is_some() && matches!(view, "graph" | "flow") && !below);
        self.graph_only
            .iter()
            .for_each(|w| w.set_visible(view == "graph"));
        self.all_edges.set_active(a.state.borrow().all_edges);
        self.marks.set_active(a.choices.borrow().requirements);
        self.notes.show(if shows_page || d.is_some() {
            crate::entry::notes(view, below)
        } else {
            Vec::new()
        });
        self.notes
            .root
            .set_visible(self.notes.root.first_child().is_some());
        self.strip.refresh();
        crate::group::show_tray(&self.tray);
        self.selection
            .refresh(shows_page && a.on_map() && !below && d.is_some());
        self.raise_selection();

        // ---- below
        self.status.set_visible(d.is_some());
        if let Some(d) = &d {
            self.zoom
                .set_visible(view == "graph" && !below && shows_page);
            self.show_zoom();
            let p = a.picked.borrow().clone();
            self.trace.set_visible(a.on_map());
            self.trace
                .set_text(&if !p.trace.is_empty() && !p.sel.is_empty() {
                    if p.traced.is_empty() {
                        tr!("main-no", traceName = a.trace_name())
                    } else {
                        tr!(
                            "main-text",
                            traceName = a.trace_name(),
                            count = p.traced.len()
                        )
                    }
                } else {
                    p.matches
                        .map_or(String::new(), |m| tr!("main-text-2", count = m.len()))
                });
            let version = &d.doc.version;
            let day = version.get(..10).filter(|v| {
                v.bytes().enumerate().all(|(i, b)| {
                    if i == 4 || i == 7 {
                        b == b'-'
                    } else {
                        b.is_ascii_digit()
                    }
                })
            });
            self.map_version.set_text(&match day {
                _ if version.is_empty() => String::new(),
                Some(day) => tr!("main-map-updated", version = day),
                None => tr!("main-map-version", version = version.as_str()),
            });
            let incomplete = d.doc.resolved.check_incomplete;
            self.problems
                .set_visible(incomplete || !d.problems().is_empty());
            let words = if incomplete {
                format!("⚠ {}", tr!("check-incomplete"))
            } else {
                tr!("main-match-code", count = d.problems().len())
            };
            self.problems.set_label(&words);
            kit::tip(
                &self.problems,
                &d.problems()
                    .iter()
                    .take(15)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
        }
        let repo: Option<RepoState> = a.host.get("repo").filter(|_| a.map().is_some());
        self.repo.set_visible(repo.is_some());
        if let Some(r) = repo {
            let icon = match r.tone.as_str() {
                "success" => "object-select-symbolic",
                "warn" => "dialog-warning-symbolic",
                "danger" => "dialog-error-symbolic",
                _ => "dialog-information-symbolic",
            };
            let when = r.checked_at.map_or(tr!("hostui-not-checked-yet"), |at| {
                tr!(
                    "hostui-checked",
                    fromUnixTimeMilliseconds = crate::tr::clock(at)
                )
            });
            self.repo.set_child(Some(
                &row![6; kit::icon(icon), kit::tone(&r.tone, &r.text).one_line()],
            ));
            let again = tr!("hostui-click-check-again");
            kit::tip(
                &self.repo,
                &[r.hint.as_str(), &when, &again]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
        }
        self.bell.set_visible(a.project().is_some());
        self.fill_decisions(false);
        self.place_pane();
        self.filling.set(false);
        crate::tips::after_refresh(&a);
    }
    pub fn show_zoom(&self) {
        let words = percent(app().pages().graph.zoom());
        self.zoom_text.set_label(&words);
        kit::tip(
            &self.zoom_text,
            &tr!("main-zoom-fit-window-2", text = words),
        );
    }
    pub fn strip(&self) -> &strip::Strip {
        &self.strip
    }
    pub fn page_title(&self) -> gtk::Widget {
        self.title.clone().upcast()
    }
    /// Whether the keyboard is in the page itself, where the map's own keys work.
    pub fn in_page(&self, at: &gtk::Widget) -> bool {
        at.is_ancestor(&self.body) || at == self.body.upcast_ref::<gtk::Widget>()
    }
    pub fn in_search(&self, at: &gtk::Widget) -> bool {
        at.is_ancestor(&self.search_bar)
    }
    pub fn in_pane(&self, at: &gtk::Widget) -> bool {
        at.is_ancestor(&self.tabs)
    }
    /// Above the map's legend, whose height is known once it has been drawn.
    pub fn raise_selection(&self) {
        let a = app();
        let raised = if a.view.get() == "graph" {
            a.pages().graph.legend_height() as i32 + 6
        } else {
            12
        };
        self.selection.root.set_margin_bottom(raised);
    }
    pub fn selection_bar(&self) -> gtk::Widget {
        self.selection.root.clone().upcast()
    }

    // ------------------------------------------------------------ what waits for the person

    fn fill_decisions(&self, shown: bool) {
        let a = app();
        let items = a
            .host
            .get::<DecisionsState>("decisions")
            .unwrap_or_default()
            .items;
        set_count(&self.bell_count, items.len());
        self.bell
            .update_property(&[gtk::accessible::Property::Label(&tr!(
                "title-decisions-count",
                count = items.len()
            ))]);
        let Some(p) = self.bell.popover().filter(|p| shown || p.is_visible()) else {
            return;
        };
        let key = version!(items, a.data().map(|d| d.serial));
        if self.decisions.replace(key.clone()) == key && p.child().is_some() {
            return;
        }
        let close = p.downgrade();
        let list: gtk::Widget = if items.is_empty() {
            kit::empty(
                "preferences-system-notifications-symbolic",
                &tr!("hostui-nothing-waiting-for-you"),
                &tr!("hostui-when-something-needs-your"),
                None,
                true,
            )
            .upcast()
        } else {
            decisions::list(&items, move || {
                if let Some(p) = close.upgrade() {
                    p.popdown();
                }
            })
            .upcast()
        };
        let s = kit::scroll(&list);
        s.set_propagate_natural_height(true);
        s.set_max_content_height((a.window.height() - 120).max(200));
        p.set_child(Some(&s));
    }
    pub fn show_decisions(&self) {
        if self.bell.is_visible() {
            self.bell.popup();
        }
    }
    pub fn toggle_decisions(&self) {
        if self.bell.popover().is_some_and(|p| p.is_visible()) {
            self.bell.popdown()
        } else {
            self.show_decisions()
        }
    }
}

pub fn percent(zoom: f64) -> String {
    let n = (zoom * 100.0).round();
    match crate::tr::current() {
        "fr" => format!("{n}\u{202F}%"),
        "ru" | "es" => format!("{n}\u{A0}%"),
        _ => format!("{n}%"),
    }
}

// ---------------------------------------------------------------- menus

fn project_menu() -> Vec<Entry> {
    let a = app();
    let mut out = crate::group::menu();
    let here = (a.map().unwrap_or_default(), a.chosen_repo());
    for r in a
        .recent
        .borrow()
        .iter()
        .filter(|r| !(crate::model::same_path(&r.map, &here.0) && r.repo == here.1))
        .take(10)
    {
        let (map, repo) = (r.map.clone(), r.repo.clone());
        let tip = match &r.repo {
            None => r.label.clone(),
            Some(repo) => tr!(
                "main-code-repository",
                label = r.label.as_str(),
                repo = repo.as_str()
            ),
        };
        out.push(Entry::Item {
            on: true,
            icon: "",
            text: App::folder_name(&r.map, r.repo.as_deref()),
            tip,
            act: Rc::new(move || {
                let (map, repo) = (map.clone(), repo.clone());
                go(async move { app().open_map(&map, repo.as_deref(), false).await });
            }),
        });
    }
    if !out.is_empty() {
        out.push(Entry::Line);
    }
    out.extend(open_items());
    out
}
fn open_items() -> Vec<Entry> {
    vec![
        kit::item("folder-open-symbolic", tr!("menu-open-project"), || {
            crate::entry::start(None)
        })
        .with_tip(&tr!("menu-open-project-tip")),
        Entry::Keys("Ctrl+O"),
        kit::item(
            "document-open-symbolic",
            tr!("menu-open-map"),
            open_map_file,
        )
        .with_tip(&tr!("menu-open-map-tip")),
    ]
}
pub fn open_map_file() {
    go(async {
        let a = app();
        if let Some(f) = a.pick_file(&tr!("menu-open-map"), &["json"], None).await {
            a.open_map(&f, None, false).await;
        }
    });
}
fn checked(on: bool) -> &'static str {
    if on { "object-select-symbolic" } else { "" }
}
fn more_menu() -> Vec<Entry> {
    let a = app();
    let mut out = open_items();
    if let Some(map) = a.map() {
        out.push(kit::item(
            "view-refresh-symbolic",
            tr!("menu-reload"),
            || go(async { app().reload(false).await }),
        ));
        out.push(Entry::Keys("F5"));
        let own = map.clone();
        out.push(
            kit::item("folder-symbolic", tr!("menu-choose-repo"), move || {
                let map = own.clone();
                go(async move {
                    let a = app();
                    if let Some(repo) = a.pick_folder(&tr!("menu-choose-repo")).await {
                        a.open_map(&map, Some(&repo), false).await;
                    }
                });
            })
            .with_tip(&tr!("menu-choose-repo-tip")),
        );
        out.push(kit::item(
            "system-file-manager-symbolic",
            tr!("menu-reveal"),
            move || app().show_in_files(&map),
        ));
    }
    out.push(Entry::Line);
    if a.data().is_some() && a.host.connected() {
        out.push(kit::item(
            "system-users-symbolic",
            tr!("menu-roles"),
            crate::pages::roles::show,
        ));
        out.push(kit::item(
            "computer-symbolic",
            tr!("menu-agents"),
            crate::pages::agents::show,
        ));
        out.push(kit::item(
            "dialog-question-symbolic",
            tr!("menu-activity"),
            crate::pages::activity::show,
        ));
    }
    if a.host.connected() {
        let on = |name: &'static str, on: bool| {
            move || app().send("setExtension", json!({ "name": name, "on": !on }))
        };
        out.push(Entry::More {
            text: tr!("menu-extensions"),
            items: vec![
                kit::item(
                    checked(a.strict()),
                    tr!("menu-strict"),
                    on("strict", a.strict()),
                )
                .with_tip(&tr!("menu-strict-tip")),
                kit::item(checked(a.team()), tr!("menu-team"), on("team", a.team()))
                    .with_tip(&tr!("nav-team-tip")),
            ],
        });
    }
    out.push(Entry::Line);
    let c = a.choices.borrow().clone();
    let theme = |v: &'static str, id: &str| {
        kit::item(checked(c.theme == v), tr!(id), move || {
            let a = app();
            a.choices.borrow_mut().theme = v.into();
            a.set_theme();
            a.save_window();
        })
    };
    out.push(Entry::More {
        text: tr!("menu-appearance"),
        items: vec![
            theme("", "menu-theme-system"),
            theme("light", "menu-theme-light"),
            theme("dark", "menu-theme-dark"),
        ],
    });
    let motion = |v: &'static str, id: &str| {
        kit::item(checked(c.motion == v), tr!(id), move || {
            let a = app();
            a.choices.borrow_mut().motion = v.into();
            a.save_window();
            a.refresh();
        })
    };
    out.push(Entry::More {
        text: tr!("menu-motion"),
        items: vec![
            motion("", "menu-motion-system"),
            motion("on", "menu-motion-on"),
            motion("reduced", "menu-motion-reduced"),
        ],
    });
    let chosen = crate::tr::choice();
    let mut languages = vec![kit::item(
        checked(chosen.is_empty()),
        tr!("menu-language-system"),
        || app().set_language(""),
    )];
    for (code, name) in crate::tr::LANGUAGES {
        languages.push(kit::item(checked(chosen == code), name, move || {
            app().set_language(code)
        }));
    }
    out.push(Entry::More {
        text: tr!("menu-language"),
        items: languages,
    });
    out.push(Entry::More {
        text: tr!("menu-map-language"),
        items: std::iter::once(("auto", tr!("menu-map-language-auto")))
            .chain(crate::tr::LANGUAGES.map(|(code, name)| (code, name.to_owned())))
            .map(|(code, name)| {
                kit::item(checked(c.map_language == code), name, move || {
                    let a = app();
                    a.choices.borrow_mut().map_language = code.into();
                    a.save_window();
                    a.refresh();
                })
            })
            .collect(),
    });
    out.push(kit::item(
        "input-keyboard-symbolic",
        tr!("menu-keys"),
        crate::keys::show,
    ));
    out.push(Entry::Keys("F1"));
    out
}
