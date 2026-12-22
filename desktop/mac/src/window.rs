//! The window's frame: pages in the sidebar, the page's name and commands in the toolbar, what is going on above the page,
//! and the inspector with the selection's details or the conversation.

use crate::app::{App, app};
use crate::model::host_types::*;
use crate::model::state::WindowState;
use crate::ui::keyed::Keyed;
use crate::ui::kit::{self, Entry, LabelExt, Timer, go};
use crate::ui::sheet::{Hints, Order, Popover, menu_of, surface};
use crate::ui::style::mtm;
use crate::ui::view::{Align, Part, View, area, frame};
use crate::ui::widgets::*;
use crate::{col, decisions, row, selection, strip, tr, version};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_foundation::*;
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

// ---------------------------------------------------------------- the window itself

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonWindowKeeper"]
    struct Keeper;

    unsafe impl NSObjectProtocol for Keeper {}
    unsafe impl NSWindowDelegate for Keeper {
        /// The window is the program: closing it asks what leaving asks.
        #[unsafe(method(windowShouldClose:))]
        fn should_close(&self, _: &NSWindow) -> bool {
            NSApplication::sharedApplication(self.mtm()).terminate(None);
            false
        }
        #[unsafe(method(windowDidBecomeKey:))]
        fn came_forward(&self, _: &NSNotification) {
            if crate::app::started() {
                app().came_forward();
            }
        }
        #[unsafe(method(windowDidEndLiveResize:))]
        fn resized(&self, _: &NSNotification) {
            app().save_window();
        }
    }
);
thread_local!(static KEEPER: RefCell<Option<Retained<Keeper>>> = const { RefCell::new(None) });

pub fn make(choices: &WindowState) -> Retained<NSWindow> {
    let style = NSWindowStyleMask::Titled
        | NSWindowStyleMask::Closable
        | NSWindowStyleMask::Miniaturizable
        | NSWindowStyleMask::Resizable
        | NSWindowStyleMask::FullSizeContentView;
    let size = area(
        0.0,
        0.0,
        choices.width.max(760) as f64,
        choices.height.max(500) as f64,
    );
    // SAFETY: the window is kept by the app and never releases itself.
    let w = unsafe {
        let w = NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm()),
            frame(size),
            style,
            NSBackingStoreType::Buffered,
            false,
        );
        w.setReleasedWhenClosed(false);
        w
    };
    w.setMinSize(NSSize::new(760.0, 480.0));
    w.setToolbarStyle(NSWindowToolbarStyle::Unified);
    w.setTabbingMode(NSWindowTabbingMode::Disallowed);
    w.setAutorecalculatesKeyViewLoop(true);
    let k: Retained<Keeper> = unsafe { msg_send![Keeper::alloc(mtm()), init] };
    w.setDelegate(Some(ProtocolObject::from_ref(&*k)));
    KEEPER.with(|own| *own.borrow_mut() = Some(k));
    // Without a kept picture of itself it opens in the middle, and then where it was left.
    w.center();
    if std::env::var_os("ARCHMAP_DESKTOP_STATE").is_none() {
        w.setFrameAutosaveName(&ns("main"));
    }
    if choices.maximized && !w.isZoomed() {
        w.zoom(None);
    }
    w
}

// ---------------------------------------------------------------- the toolbar

const SEARCH: &str = "search";
const BUSINESS: &str = "business";
const BELL: &str = "bell";
const PANE: &str = "pane";
const EDGE: &str = "pane-edge";

struct Tools {
    split: Retained<NSSplitView>,
    items: Vec<(&'static str, Retained<NSToolbarItem>)>,
}
define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonToolbarKeeper"]
    #[ivars = Tools]
    struct Toolkeeper;

    unsafe impl NSObjectProtocol for Toolkeeper {}
    unsafe impl NSToolbarDelegate for Toolkeeper {
        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item(&self, _: &NSToolbar, id: &NSString, _: bool) -> Option<Retained<NSToolbarItem>> {
            let id_said = id.to_string();
            if id_said == EDGE {
                let i = NSTrackingSeparatorToolbarItem::trackingSeparatorToolbarItemWithIdentifier_splitView_dividerIndex(id, &self.ivars().split, 1);
                Some(Retained::into_super(i))
            } else {
                self.ivars()
                    .items
                    .iter()
                    .find(|i| i.0 == id_said)
                    .map(|i| i.1.clone())
            }
        }
        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn first(&self, _: &NSToolbar) -> Retained<NSArray<NSString>> {
            order()
        }
        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn all(&self, _: &NSToolbar) -> Retained<NSArray<NSString>> {
            order()
        }
    }
);
fn order() -> Retained<NSArray<NSString>> {
    // SAFETY: names AppKit declares.
    let (side, edge, space) = unsafe {
        (
            NSToolbarToggleSidebarItemIdentifier,
            NSToolbarSidebarTrackingSeparatorItemIdentifier,
            NSToolbarFlexibleSpaceItemIdentifier,
        )
    };
    NSArray::from_retained_slice(&[
        side.retain(),
        edge.retain(),
        space.retain(),
        ns(BUSINESS),
        ns(BELL),
        ns(SEARCH),
        ns(EDGE),
        space.retain(),
        ns(PANE),
    ])
}
/// A button for the toolbar, and what it does.
fn tool(
    id: &str,
    icon: &str,
    words: &str,
    tip: &str,
    act: impl Fn() + 'static,
) -> (Retained<NSToolbarItem>, Retained<NSButton>) {
    let act: Rc<dyn Fn()> = Rc::new(act);
    let to: Retained<Order> = unsafe { msg_send![super(Order::alloc(mtm()).set_ivars(act)), init] };
    let b = NSButton::new(mtm());
    b.setBezelStyle(NSBezelStyle::Toolbar);
    b.setImage(symbol(icon, 15.0, 400).as_deref());
    b.setTitle(&ns(""));
    b.setImagePosition(NSCellImagePosition::ImageOnly);
    b.setToolTip(Some(&ns(tip)));
    b.setAccessibilityLabel(Some(&ns(words)));
    let own: &AnyObject = &to;
    // SAFETY: the item's representation of what it is for keeps the target.
    unsafe {
        b.setTarget(Some(own));
        b.setAction(Some(sel!(chosen:)));
    }
    let i = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm()), &ns(id));
    i.setView(Some(&b));
    i.setLabel(&ns(words));
    i.setPaletteLabel(&ns(words));
    i.setToolTip(Some(&ns(tip)));
    TARGETS.with(|t| t.borrow_mut().push(to));
    (i, b)
}
thread_local!(static TARGETS: RefCell<Vec<Retained<Order>>> = const { RefCell::new(Vec::new()) });
fn count_on(b: &NSButton, n: usize) {
    b.setTitle(&ns(&if n > 0 { n.to_string() } else { String::new() }));
    b.setImagePosition(if n > 0 {
        NSCellImagePosition::ImageLeading
    } else {
        NSCellImagePosition::ImageOnly
    });
    b.sizeToFit();
}

// ---------------------------------------------------------------- the parts

/// A part of the window that keeps clear of the toolbar above it.
fn pinned(root: &View) -> Retained<NSViewController> {
    let outer = NSView::new(mtm());
    let v = root.ns();
    v.setTranslatesAutoresizingMaskIntoConstraints(false);
    outer.addSubview(v);
    let safe = outer.safeAreaLayoutGuide();
    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
        v.topAnchor().constraintEqualToAnchor(&safe.topAnchor()),
        v.bottomAnchor()
            .constraintEqualToAnchor(&outer.bottomAnchor()),
        v.leadingAnchor()
            .constraintEqualToAnchor(&outer.leadingAnchor()),
        v.trailingAnchor()
            .constraintEqualToAnchor(&outer.trailingAnchor()),
    ]));
    let c = NSViewController::new(mtm());
    c.setView(&outer);
    c
}

pub struct Chrome {
    split: Retained<NSSplitViewController>,
    pane_item: Retained<NSSplitViewItem>,
    _toolbar: (Retained<NSToolbar>, Retained<Toolkeeper>),
    /// What fills the three parts, which the parts themselves do not keep.
    roots: [View; 3],
    project: Button,
    nav: Rows,
    badges: Vec<(&'static str, View, Label)>,
    search_item: Retained<NSSearchToolbarItem>,
    pub search: SearchEntry,
    hints: Hints,
    hinted: RefCell<(Vec<String>, usize)>,
    bell: Retained<NSButton>,
    bell_item: Retained<NSToolbarItem>,
    waiting: Popover,
    business: Retained<NSButton>,
    pane_button: Retained<NSButton>,
    strip: strip::Strip,
    notes: Keyed,
    tray: Bin,
    commands: Flow,
    all_edges: ToggleButton,
    marks: ToggleButton,
    graph_only: Vec<View>,
    body: Pages,
    empty: Keyed,
    selection: selection::Bar,
    status: Stack,
    repo: Button,
    problems: Button,
    trace: Label,
    map_version: Label,
    zoom: Stack,
    zoom_text: Button,
    tabs: Pages,
    switch: Segments,
    toasts: Bin,
    filling: Cell<bool>,
    /// The pane beside a page that is not part of the map.
    on_work: Cell<bool>,
    decisions: RefCell<String>,
}

fn nav_icon(view: &str) -> &'static str {
    match view {
        "guide" => "house",
        "graph" => "point.3.connected.trianglepath.dotted",
        "flow" => "list.bullet.indent",
        "modules" => "puzzlepiece.extension",
        "todo" => "checklist",
        "changes" => "plus.forwardslash.minus",
        "tasks" => "tray.full",
        _ => "person.2",
    }
}
fn bare_toggle(icon: &str, words: &str, tip: &str) -> ToggleButton {
    let b = ToggleButton::new();
    b.say(icon, words);
    kit::tip(&b, tip);
    b
}
fn count_badge() -> Label {
    let l = Label::new("");
    l.add_class("count");
    l.set_valign(Align::Center);
    l.set_visible(false);
    l
}
fn set_count(l: &Label, n: usize) {
    l.set_text(&n.to_string());
    l.set_visible(n > 0);
}

impl Chrome {
    pub fn new() -> Rc<Self> {
        let a = app();
        let pages = a.pages();
        TARGETS.with(|t| t.borrow_mut().clear());

        // ---- the side with the pages
        let project = kit::ghost("", "", || {});
        project.set_halign(Align::Fill);
        kit::margins(&project, 2, 8, 6);
        project.connect_clicked(|b| {
            kit::menu(b, None, project_menu());
            go(async { app().read_recent().await });
        });
        let nav = Rows::new(1);
        let mut badges = Vec::new();
        for v in crate::app::VIEWS {
            if let Some(h) = match v {
                "graph" => Some("nav-explore"),
                "todo" => Some("nav-work"),
                _ => None,
            } {
                let l = kit::hint(&tr!(h));
                l.add_class("heading");
                kit::margins(&l, 14, 8, 4);
                nav.add(&l);
            }
            let badge = count_badge();
            let i = kit::icon(nav_icon(v));
            i.add_class("accent");
            i.set_size_request(20, -1);
            let content = row![7; i, kit::text(&tr!(format!("nav-{v}"))).one_line().grow(), &badge];
            kit::margins(&content, 5, 8, 5);
            let r = nav.line(&content);
            r.set_name(&tr!(format!("nav-{v}")));
            r.mark(v);
            kit::tip(&r, &tr!(format!("nav-{v}-tip")));
            badges.push((v, r, badge));
        }
        nav.on_open(|r| {
            let page = app()
                .chrome()
                .badges
                .iter()
                .find(|b| b.1 == *r)
                .map(|b| b.0);
            if let Some(p) = page {
                app().go_to(p);
            }
        });
        kit::margins(&nav, 0, 10, 10);
        let side = surface(&col![0; &project, kit::scroll(&nav)]);

        // ---- above the page
        let commands = Flow::new(4, 4);
        kit::margins(&commands, 6, 12, 2);
        let signals = kit::ghost("stethoscope", &tr!("signals-title"), || {
            crate::pages::signals::show(false)
        });
        kit::tip(&signals, &tr!("signals-input"));
        let all_edges = bare_toggle(
            "point.3.filled.connected.trianglepath.dotted",
            &tr!("header-all-edges"),
            &tr!("header-all-edges-tip"),
        );
        let marks = bare_toggle(
            "doc.text",
            &tr!("header-requirements"),
            &tr!("header-requirements-tip"),
        );
        let module = kit::ghost("plus", &tr!("header-add-module"), || {
            crate::pages::modules::add_dialog()
        });
        kit::tip(&module, &tr!("header-add-module-name"));
        for w in [
            signals.view(),
            all_edges.view(),
            marks.view(),
            module.view(),
        ] {
            commands.append(w);
        }
        let graph_only = vec![all_edges.view().clone(), module.upcast()];
        let notes = Keyed::new(8);
        kit::margins(&notes.root, 6, 12, 2);

        // ---- the page
        let empty = Keyed::new(0);
        empty.root.set_valign(Align::Center);
        empty.root.set_vexpand(true);
        let body = Pages::new();
        body.set_vexpand(true);
        body.add_named(&kit::scroll(&empty.root), Some("empty"));
        for v in crate::app::VIEWS {
            body.add_named(&pages.root(v), Some(v));
        }
        let selection = selection::Bar::new();
        let over_page = Overlay::new();
        over_page.set_child(&body);
        over_page.add_overlay(&selection.root);
        over_page.on_size(|_, _| kit::later(|| app().chrome().selection.fit()));
        let toasts = Bin::new();
        toasts.set_halign(Align::Center);
        toasts.set_valign(Align::Start);
        toasts.set_margin_top(10);
        toasts.set_visible(false);
        over_page.add_overlay(&toasts);
        over_page.set_vexpand(true);
        let tray = Bin::new();

        // ---- below it
        let repo = kit::ghost("", "", || app().send("refreshRepo", Value::Null));
        let problems = kit::ghost("", "", || {});
        problems.add_class("warning");
        problems.connect_clicked(crate::entry::show_problems);
        let trace = kit::hint("").one_line();
        let map_version = kit::hint("").one_line();
        let zoom_text = kit::ghost("", "", || app().pages().graph.fit());
        let zoom_out = kit::icon_button("minus.magnifyingglass", &tr!("zoom-out"), || {
            app().pages().graph.zoom_by(0.8)
        });
        let zoom_in = kit::icon_button("plus.magnifyingglass", &tr!("zoom-in"), || {
            app().pages().graph.zoom_by(1.25)
        });
        kit::tip(&zoom_out, &tr!("zoom-out-tip"));
        kit::tip(&zoom_text, &tr!("zoom-fit-tip"));
        kit::tip(&zoom_in, &tr!("zoom-in-tip"));
        let zoom = row![0; &zoom_out, &zoom_text, &zoom_in];
        let status = row![8; &repo, &problems, &trace, kit::space(), &map_version, &zoom];
        status.add_class("status");
        for w in [
            repo.view(),
            problems.view(),
            trace.view(),
            map_version.view(),
            zoom.view(),
        ] {
            w.set_valign(Align::Center);
        }

        let strip = strip::Strip::new();
        let main = surface(
            &col![0; &strip.root, &commands, &notes.root, &over_page, &tray, kit::separator(), &status],
        );

        // ---- the pane
        let tabs = Pages::new();
        tabs.set_vexpand(true);
        tabs.add_named(&pages.details.root, Some("details"));
        tabs.add_named(&pages.chat.root, Some("chat"));
        let switch = Segments::new(&[&tr!("details-properties"), &tr!("pane-chat")]);
        switch.select(0);
        switch.set_halign(Align::Center);
        kit::margins(&switch, 8, 12, 8);
        let pane = surface(&col![0; &switch, kit::separator(), &tabs]);

        let split = NSSplitViewController::new(mtm());
        let side_item = NSSplitViewItem::sidebarWithViewController(&pinned(&side));
        side_item.setMinimumThickness(190.0);
        side_item.setMaximumThickness(280.0);
        let main_item = NSSplitViewItem::splitViewItemWithViewController(&pinned(&main));
        main_item.setMinimumThickness(420.0);
        let pane_item = NSSplitViewItem::splitViewItemWithViewController(&pinned(&pane));
        pane_item.setMinimumThickness(340.0);
        pane_item.setMaximumThickness(640.0);
        pane_item.setCanCollapse(true);
        pane_item.setHoldingPriority(261.0);
        for i in [&side_item, &main_item, &pane_item] {
            split.addSplitViewItem(i);
        }
        pane_item.setCollapsed(true);
        let way = if right_to_left() {
            NSUserInterfaceLayoutDirection::RightToLeft
        } else {
            NSUserInterfaceLayoutDirection::LeftToRight
        };
        split.splitView().setUserInterfaceLayoutDirection(way);

        // ---- the toolbar
        let search = SearchEntry::new();
        search.call(&tr!("main-search"));
        let search_item = NSSearchToolbarItem::initWithItemIdentifier(
            NSSearchToolbarItem::alloc(mtm()),
            &ns(SEARCH),
        );
        if let Ok(f) = search.control().downcast::<NSSearchField>() {
            search_item.setSearchField(&f);
        }
        search_item.setPreferredWidthForSearchField(220.0);
        search_item.setLabel(&ns(&tr!("main-search")));
        let (business_item, business) = tool(
            BUSINESS,
            "square.and.pencil",
            &tr!("title-business"),
            &tr!("title-business-tip"),
            || app().open_chat(Some("Business")),
        );
        let (bell_item, bell) = tool(
            BELL,
            "bell",
            &tr!("mac-menu-decisions"),
            &tr!("title-decisions-tip"),
            || app().chrome().toggle_decisions(),
        );
        let (pane_tool, pane_button) = tool(
            PANE,
            "sidebar.trailing",
            &tr!("main-show-or-hide-right"),
            &tr!("pane-toggle-tip"),
            || app().chrome().toggle_pane(),
        );
        let tools = Tools {
            split: split.splitView(),
            items: vec![
                (SEARCH, search_item.clone().into_super()),
                (BUSINESS, business_item),
                (BELL, bell_item.clone()),
                (PANE, pane_tool),
            ],
        };
        let keeper: Retained<Toolkeeper> =
            unsafe { msg_send![super(Toolkeeper::alloc(mtm()).set_ivars(tools)), init] };
        // Another name each time, since AppKit shares what it knows of a toolbar by its name.
        thread_local!(static MADE: Cell<i32> = const { Cell::new(0) });
        let made = MADE.with(|m| m.replace(m.get() + 1));
        let toolbar =
            NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm()), &ns(&format!("main{made}")));
        toolbar.setDelegate(Some(ProtocolObject::from_ref(&*keeper)));
        toolbar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
        toolbar.setAllowsUserCustomization(false);

        // The window takes the size of what it is given, so its own is put back.
        let size = a.window.frame();
        a.window.setContentViewController(Some(&split));
        a.window.setToolbar(Some(&toolbar));
        a.window.setFrame_display(size, true);

        let waiting = Popover::new();
        waiting.set_width_request(400);
        let c = Rc::new(Chrome {
            split,
            pane_item,
            _toolbar: (toolbar, keeper),
            roots: [side, main, pane],
            project,
            nav,
            badges,
            search_item,
            search,
            hints: Hints::new(),
            hinted: Default::default(),
            bell,
            bell_item,
            waiting,
            business,
            pane_button,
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
            switch,
            toasts,
            filling: Cell::new(false),
            on_work: Cell::new(false),
            decisions: Default::default(),
        });
        c.wire();
        c
    }

    /// Lets go of the pages, which the next frame takes over.
    pub fn dismantle(&self) {
        self.hints.hide();
        self.waiting.popdown();
        for v in crate::app::VIEWS {
            if let Some(p) = self.body.child_by_name(v) {
                self.body.take(&p);
            }
        }
        for t in ["details", "chat"] {
            if let Some(p) = self.tabs.child_by_name(t) {
                self.tabs.take(&p);
            }
        }
    }

    fn wire(self: &Rc<Self>) {
        fn with(c: &Rc<Chrome>, act: impl Fn(&Rc<Chrome>) + 'static) -> impl Fn() + 'static {
            let c = Rc::downgrade(c);
            move || {
                if let Some(c) = c.upgrade().filter(|c| !c.filling.get()) {
                    act(&c);
                }
            }
        }
        let c = Rc::downgrade(self);
        self.switch.on_pick(move |i| {
            if let Some(c) = c.upgrade() {
                c.set_tab(if i == 0 { "details" } else { "chat" });
                c.refresh_pane();
            }
        });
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

        let act = with(self, |c| {
            app().search(&c.search.text());
            c.suggest();
        });
        self.search.connect_search_changed(move |_| act());
        let c = Rc::downgrade(self);
        self.search.on_order(move |what| {
            c.upgrade().is_some_and(|c| {
                let shown = c.hints.is_shown();
                if what == sel!(insertNewline:) {
                    c.found(None);
                } else if what == sel!(moveDown:) && shown {
                    c.hint_at(1);
                } else if what == sel!(moveUp:) && shown {
                    c.hint_at(-1);
                } else {
                    return false;
                }
                true
            })
        });
        let c = Rc::downgrade(self);
        self.search.on_leave(move || {
            let c = c.clone();
            // A click on a line of the list comes first.
            kit::after(150, move || {
                if let Some(c) = c.upgrade() {
                    c.hints.hide();
                }
            });
        });
        // The edge between the page and the pane was dragged.
        let c = Rc::downgrade(self);
        self.roots[2].on_size(move |w, _| {
            let Some(c) = c.upgrade() else { return };
            if !c.filling.get() && c.pane_open() && w >= 340.0 {
                app().state.borrow_mut().pane_width = w.min(640.0);
                app().save_later();
            }
        });
    }

    /// Files dropped anywhere on the window.
    pub fn on_drop(&self, act: impl Fn(Vec<String>) -> bool + 'static) {
        let act: Rc<dyn Fn(Vec<String>) -> bool> = Rc::new(act);
        for r in &self.roots {
            let act = act.clone();
            r.on_drop_files(move |files| act(files));
        }
    }

    // ------------------------------------------------------------ search

    pub fn start_search(&self) {
        self.search_item.beginSearchInteraction();
    }
    pub fn clear_search(&self) {
        self.search.set_text("");
        self.hints.hide();
    }
    /// The keyboard is in the field, whose text a shared editor holds.
    pub fn searching(&self) -> bool {
        self.search.control().currentEditor().is_some()
    }
    fn suggest(self: &Rc<Self>) {
        let ids: Vec<String> = app().found().into_iter().take(10).collect();
        if ids.is_empty() || !self.searching() {
            self.hints.hide();
            return;
        }
        *self.hinted.borrow_mut() = (ids, 0);
        self.show_hints();
    }
    fn hint_at(&self, by: isize) {
        {
            let mut h = self.hinted.borrow_mut();
            h.1 = (h.1 as isize + by).clamp(0, h.0.len() as isize - 1) as usize;
        }
        self.show_hints();
    }
    fn show_hints(&self) {
        let Some(d) = app().data() else { return };
        let (ids, at) = self.hinted.borrow().clone();
        let lines = ids
            .into_iter()
            .enumerate()
            .map(|(i, id)| {
                let l = kit::text(&format!("{id}  {}", d.title(&id))).one_line();
                kit::margins(&l, 4, 8, 4);
                let b = Bin::new();
                b.set_child(Some(&l));
                b.add_class("line");
                b.set_class("now", i == at);
                b.on_click(move |_, _| app().chrome().found(Some(&id)));
                b.upcast()
            })
            .collect();
        self.hints.show(&self.search.control(), lines, 320.0);
    }
    fn found(&self, id: Option<&str>) {
        let a = app();
        let picked = self.hinted.borrow().clone();
        let shown = self.hints.is_shown();
        self.hints.hide();
        let id = id
            .map(str::to_owned)
            .or_else(|| picked.0.get(picked.1).cloned().filter(|_| shown))
            .or_else(|| a.found().first().cloned());
        if let Some(id) = id {
            a.select(vec![id.clone()], None);
            a.reveal(&id, None);
        }
    }

    // ------------------------------------------------------------ the pane

    pub fn pane_open(&self) -> bool {
        !self.pane_item.isCollapsed()
    }
    pub fn set_tab(&self, tab: &str) {
        self.tabs.set_visible_child_name(tab);
        self.switch.select(usize::from(tab == "chat"));
    }
    pub fn on_chat(&self) -> bool {
        self.tabs.visible_child_name() == "chat"
    }
    pub fn open_pane(self: &Rc<Self>, tab: &str) {
        self.set_tab(tab);
        self.set_pane(true);
    }
    pub fn toggle_pane(self: &Rc<Self>) {
        self.set_pane(!self.pane_open());
    }
    pub fn toggle_side(&self) {
        // SAFETY: nobody asks who sent it.
        unsafe { self.split.toggleSidebar(None) };
    }
    fn set_pane(self: &Rc<Self>, open: bool) {
        let a = app();
        if a.on_map() {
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
        let open = a.data().is_some()
            && if a.on_map() {
                a.state.borrow().details
            } else {
                self.on_work.get()
            };
        self.pane_button.setEnabled(a.data().is_some());
        if self.pane_open() == open {
            return;
        }
        let was = self.filling.replace(true);
        self.pane_item.setCollapsed(!open);
        if open {
            let split = self.split.splitView();
            split.layoutSubtreeIfNeeded();
            let (all, width) = (split.bounds().size.width, a.state.borrow().pane_width);
            split
                .setPosition_ofDividerAtIndex(if right_to_left() { width } else { all - width }, 1);
        }
        self.filling.set(was);
    }
    pub fn refresh_pane(&self) {
        if !self.pane_open() {
            return;
        }
        let a = app();
        if self.on_chat() {
            a.pages().chat.refresh();
        } else {
            a.pages().details.refresh();
        }
    }

    // ------------------------------------------------------------ a result that needs no answer

    pub fn toast(self: &Rc<Self>, words: &str, problem: bool) {
        let l = kit::text(words).selectable();
        l.set_max_width_chars(70);
        let i = kit::icon(if problem {
            "exclamationmark.triangle.fill"
        } else {
            "checkmark.circle.fill"
        });
        i.add_class(if problem { "warning" } else { "success" });
        i.set_valign(Align::Center);
        l.set_valign(Align::Center);
        let close = kit::icon_button("xmark", &tr!("library-close"), || {
            app().chrome().end_toast()
        });
        let b = row![10; i, l.grow(), close];
        b.add_class("floating");
        self.toasts.set_child(Some(&b));
        self.toasts.set_visible(true);
        app().announce(words);
        TOAST.with(|t| {
            let t = &mut *t.borrow_mut();
            *t = Some(Timer::new(if problem { 9000 } else { 3000 }, || {
                app().chrome().end_toast()
            }));
            if let Some(t) = t {
                t.restart();
            }
        });
    }
    fn end_toast(&self) {
        self.toasts.set_visible(false);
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
        self.project.say(
            "chevron.up.chevron.down",
            &name.clone().unwrap_or_else(|| tr!("title-open-project")),
        );
        kit::tip(
            &self.project,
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
            if *v == view && self.nav.selected_row().as_ref() != Some(r) {
                self.nav.select_row(Some(r));
            }
        }
        self.business.setHidden(!(d.is_some() && strict));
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
        a.window.setTitle(&ns(&title));
        a.window.setSubtitle(&ns(&sub));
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
                tr!("check-incomplete")
            } else {
                tr!("main-match-code", count = d.problems().len())
            };
            self.problems.say(
                "exclamationmark.triangle",
                words.trim_start_matches(['⚠', ' ']),
            );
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
                "success" => "checkmark.circle",
                "warn" => "exclamationmark.triangle",
                "danger" => "xmark.octagon",
                _ => "info.circle",
            };
            let when = r.checked_at.map_or(tr!("hostui-not-checked-yet"), |at| {
                tr!(
                    "hostui-checked",
                    fromUnixTimeMilliseconds = crate::tr::clock(at)
                )
            });
            self.repo.say(icon, &r.text);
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
        self.bell.setHidden(a.project().is_none());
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
    pub fn page_title(&self) -> View {
        self.commands.view().clone()
    }
    /// Whether the keyboard is in the page itself, where the map's own keys work.
    pub fn in_page(&self, at: &NSView) -> bool {
        at.isDescendantOf(self.body.ns())
    }
    pub fn in_pane(&self, at: &NSView) -> bool {
        at.isDescendantOf(self.tabs.ns())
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
    pub fn selection_bar(&self) -> View {
        self.selection.root.view().clone()
    }

    // ------------------------------------------------------------ what waits for the person

    fn fill_decisions(&self, shown: bool) {
        let a = app();
        let items = a
            .host
            .get::<DecisionsState>("decisions")
            .unwrap_or_default()
            .items;
        count_on(&self.bell, items.len());
        crate::notify::badge(items.len());
        let said = tr!("title-decisions-count", count = items.len());
        self.bell.setAccessibilityLabel(Some(&ns(&said)));
        self.bell_item.setLabel(&ns(&said));
        let p = &self.waiting;
        if !shown && !p.is_visible() {
            return;
        }
        let key = version!(items, a.data().map(|d| d.serial));
        if self.decisions.replace(key.clone()) == key && p.child().is_some() {
            return;
        }
        let close = p.downgrade();
        let list = if items.is_empty() {
            kit::empty(
                "bell",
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
        p.set_max_height((a.window.frame().size.height - 120.0).max(200.0));
        p.set_child(&list);
    }
    pub fn show_decisions(&self) {
        if !self.bell.isHidden() && self.bell.window().is_some() {
            self.fill_decisions(true);
            self.waiting.popup_at(&self.bell);
        }
    }
    pub fn toggle_decisions(&self) {
        if self.waiting.is_visible() {
            self.waiting.popdown()
        } else {
            self.show_decisions()
        }
    }
}
thread_local!(static TOAST: RefCell<Option<Timer>> = const { RefCell::new(None) });

pub fn percent(zoom: f64) -> String {
    let n = (zoom * 100.0).round();
    match crate::tr::current() {
        "fr" => format!("{n}\u{202F}%"),
        "ru" | "es" => format!("{n}\u{A0}%"),
        _ => format!("{n}%"),
    }
}

// ---------------------------------------------------------------- menus

pub fn recent() -> Vec<Entry> {
    let a = app();
    let here = (a.map().unwrap_or_default(), a.chosen_repo());
    let rows = a.recent.borrow().clone();
    rows.iter()
        .filter(|r| !(crate::model::same_path(&r.map, &here.0) && r.repo == here.1))
        .take(10)
        .map(|r| {
            let (map, repo) = (r.map.clone(), r.repo.clone());
            let tip = match &r.repo {
                None => r.label.clone(),
                Some(repo) => tr!(
                    "main-code-repository",
                    label = r.label.as_str(),
                    repo = repo.as_str()
                ),
            };
            kit::item("", App::folder_name(&r.map, r.repo.as_deref()), move || {
                let (map, repo) = (map.clone(), repo.clone());
                go(async move { app().open_map(&map, repo.as_deref(), false).await });
            })
            .with_tip(&tip)
        })
        .collect()
}
fn project_menu() -> Vec<Entry> {
    let mut out = crate::group::menu();
    out.extend(recent());
    if !out.is_empty() {
        out.push(Entry::Line);
    }
    out.extend(crate::menubar::open_items());
    out
}
pub fn open_map_file() {
    go(async {
        let a = app();
        if let Some(f) = a.pick_file(&tr!("menu-open-map"), &["json"], None).await {
            a.open_map(&f, None, false).await;
        }
    });
}
/// The menu of the program's picture in the Dock: projects opened lately.
pub fn dock_menu() -> Retained<NSMenu> {
    menu_of(recent())
}
