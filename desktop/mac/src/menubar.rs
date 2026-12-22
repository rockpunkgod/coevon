//! The menu bar: everything the window can do, where a Mac keeps it.

use crate::app::app;
use crate::tr;
use crate::ui::kit::{self, CHECK, Entry, go};
use crate::ui::sheet::{Filler, live_menu};
use crate::ui::style::mtm;
use crate::ui::widgets::ns;
use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadOnly, sel};
use objc2_app_kit::*;
use serde_json::json;
use std::cell::RefCell;

const COMMAND: NSEventModifierFlags = NSEventModifierFlags::Command;

thread_local!(static FILLERS: RefCell<Vec<Retained<Filler>>> = const { RefCell::new(Vec::new()) });

/// A line the system or whatever has the keyboard answers.
fn system(m: &NSMenu, words: &str, act: Sel, key: &str, held: NSEventModifierFlags) {
    // SAFETY: these are actions AppKit's own objects have.
    let i = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm()),
            &ns(words),
            Some(act),
            &ns(key),
        )
    };
    i.setKeyEquivalentModifierMask(held);
    m.addItem(&i);
}
fn titled(id: &str) -> Retained<NSMenu> {
    let m = NSMenu::new(mtm());
    m.setTitle(&ns(&tr!(id)));
    m
}
fn hang(bar: &NSMenu, m: &NSMenu) {
    let i = NSMenuItem::new(mtm());
    i.setTitle(&m.title());
    i.setSubmenu(Some(m));
    bar.addItem(&i);
}
fn live(id: &str, fill: impl Fn() -> Vec<Entry> + 'static) -> Retained<NSMenu> {
    let (m, f) = live_menu(&tr!(id), fill);
    FILLERS.with(|all| all.borrow_mut().push(f));
    m
}
pub fn checked(on: bool) -> &'static str {
    if on { CHECK } else { "" }
}

pub fn build() {
    let program = NSApplication::sharedApplication(mtm());
    FILLERS.with(|all| all.borrow_mut().clear());
    let bar = NSMenu::new(mtm());

    let own = titled("app-name");
    system(
        &own,
        &tr!("mac-menu-about"),
        sel!(orderFrontStandardAboutPanel:),
        "",
        COMMAND,
    );
    own.addItem(&NSMenuItem::separatorItem(mtm()));
    let services = titled("mac-menu-services");
    hang(&own, &services);
    program.setServicesMenu(Some(&services));
    own.addItem(&NSMenuItem::separatorItem(mtm()));
    system(&own, &tr!("mac-menu-hide"), sel!(hide:), "h", COMMAND);
    system(
        &own,
        &tr!("mac-menu-others"),
        sel!(hideOtherApplications:),
        "h",
        COMMAND | NSEventModifierFlags::Option,
    );
    system(
        &own,
        &tr!("mac-menu-all"),
        sel!(unhideAllApplications:),
        "",
        COMMAND,
    );
    own.addItem(&NSMenuItem::separatorItem(mtm()));
    system(&own, &tr!("mac-menu-quit"), sel!(terminate:), "q", COMMAND);
    hang(&bar, &own);

    hang(&bar, &live("mac-menu-file", file));

    let edit = titled("mac-menu-edit");
    let shift = COMMAND | NSEventModifierFlags::Shift;
    system(&edit, &tr!("mac-menu-undo"), sel!(undo:), "z", COMMAND);
    system(&edit, &tr!("mac-menu-redo"), sel!(redo:), "z", shift);
    edit.addItem(&NSMenuItem::separatorItem(mtm()));
    system(&edit, &tr!("mac-menu-cut"), sel!(cut:), "x", COMMAND);
    system(&edit, &tr!("mac-menu-copy"), sel!(copy:), "c", COMMAND);
    system(&edit, &tr!("mac-menu-paste"), sel!(paste:), "v", COMMAND);
    system(&edit, &tr!("mac-menu-delete"), sel!(delete:), "", COMMAND);
    system(
        &edit,
        &tr!("mac-menu-select"),
        sel!(selectAll:),
        "a",
        COMMAND,
    );
    edit.addItem(&NSMenuItem::separatorItem(mtm()));
    crate::ui::sheet::add_to(
        &edit,
        vec![
            kit::item("", tr!("main-search"), || app().chrome().start_search()),
            Entry::Keys("Ctrl+F"),
            kit::item(
                "",
                tr!("main-find-in-repo-group"),
                crate::group::show_library,
            ),
            Entry::Keys("Ctrl+Shift+F"),
        ],
    );
    hang(&bar, &edit);

    hang(&bar, &live("mac-menu-view", view));
    hang(&bar, &live("mac-menu-project", project));

    let window = titled("mac-menu-window");
    system(
        &window,
        &tr!("mac-menu-minimize"),
        sel!(performMiniaturize:),
        "m",
        COMMAND,
    );
    system(
        &window,
        &tr!("mac-menu-zoom"),
        sel!(performZoom:),
        "",
        COMMAND,
    );
    window.addItem(&NSMenuItem::separatorItem(mtm()));
    system(
        &window,
        &tr!("mac-menu-front"),
        sel!(arrangeInFront:),
        "",
        COMMAND,
    );
    hang(&bar, &window);
    program.setWindowsMenu(Some(&window));

    let help = titled("mac-menu-help");
    crate::ui::sheet::add_to(
        &help,
        vec![
            kit::item("", tr!("menu-keys"), crate::keys::show),
            Entry::Keys("F1"),
        ],
    );
    hang(&bar, &help);
    program.setHelpMenu(Some(&help));

    program.setMainMenu(Some(&bar));
}

pub fn open_items() -> Vec<Entry> {
    vec![
        kit::item("folder", tr!("menu-open-project"), || {
            crate::entry::start(None)
        })
        .with_tip(&tr!("menu-open-project-tip")),
        Entry::Keys("Ctrl+O"),
        kit::item(
            "arrow.up.forward.square",
            tr!("menu-open-map"),
            crate::window::open_map_file,
        )
        .with_tip(&tr!("menu-open-map-tip")),
    ]
}
fn file() -> Vec<Entry> {
    let a = app();
    let mut out = open_items();
    let recent = crate::window::recent();
    if !recent.is_empty() {
        out.push(Entry::Line);
        out.extend(recent);
    }
    out.push(Entry::Line);
    if let Some(map) = a.map() {
        out.push(kit::item("arrow.clockwise", tr!("menu-reload"), || {
            go(async { app().reload(false).await })
        }));
        out.push(Entry::Keys("F5"));
        let own = map.clone();
        out.push(
            kit::item(
                "folder.badge.gearshape",
                tr!("menu-choose-repo"),
                move || {
                    let map = own.clone();
                    go(async move {
                        let a = app();
                        if let Some(repo) = a.pick_folder(&tr!("menu-choose-repo")).await {
                            a.open_map(&map, Some(&repo), false).await;
                        }
                    });
                },
            )
            .with_tip(&tr!("menu-choose-repo-tip")),
        );
        out.push(kit::item(
            "magnifyingglass",
            tr!("menu-reveal"),
            move || app().show_in_files(&map),
        ));
        out.push(Entry::Line);
    }
    out.push(kit::item("", tr!("mac-menu-close"), || {
        app().window.performClose(None)
    }));
    out.push(Entry::Keys("Ctrl+W"));
    out
}
fn view() -> Vec<Entry> {
    const DIGITS: [&str; 7] = [
        "Ctrl+1", "Ctrl+2", "Ctrl+3", "Ctrl+4", "Ctrl+5", "Ctrl+6", "Ctrl+7",
    ];
    let a = app();
    let open = a.data().is_some();
    let on = |v: &str| checked(a.view.get() == v);
    let mut out =
        vec![kit::item(on("guide"), tr!("nav-guide"), || app().go_to("guide")).when(open)];
    for (v, keys) in a.views().into_iter().zip(DIGITS) {
        out.push(kit::item(on(v), tr!(format!("nav-{v}")), move || app().go_to(v)).when(open));
        out.push(Entry::Keys(keys));
    }
    out.push(Entry::Line);
    out.push(kit::item(
        "sidebar.leading",
        tr!("mac-menu-sidebar"),
        || app().chrome().toggle_side(),
    ));
    out.push(Entry::Keys("Ctrl+Alt+S"));
    out.push(
        kit::item("sidebar.trailing", tr!("main-show-or-hide-right"), || {
            app().chrome().toggle_pane()
        })
        .when(open),
    );
    out.push(Entry::Keys("Ctrl+I"));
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
    out
}
fn project() -> Vec<Entry> {
    let a = app();
    let (on, open) = (a.host.connected(), a.data().is_some());
    let mut out = crate::group::menu();
    if !out.is_empty() {
        out.push(Entry::Line);
    }
    if a.strict() {
        out.push(
            kit::item("bubble.left", tr!("title-business"), || {
                app().open_chat(Some("Business"))
            })
            .when(open),
        );
        out.push(Entry::Keys("Ctrl+N"));
    }
    out.push(
        kit::item("bell", tr!("mac-menu-decisions"), || {
            app().chrome().show_decisions()
        })
        .when(a.project().is_some()),
    );
    out.push(Entry::Keys("Ctrl+J"));
    out.push(Entry::Line);
    out.push(kit::item("person.2", tr!("menu-roles"), crate::pages::roles::show).when(on && open));
    out.push(
        kit::item(
            "desktopcomputer",
            tr!("menu-agents"),
            crate::pages::agents::show,
        )
        .when(on && open),
    );
    out.push(
        kit::item(
            "questionmark.circle",
            tr!("menu-activity"),
            crate::pages::activity::show,
        )
        .when(on && open),
    );
    out.push(Entry::Line);
    let set = |name: &'static str, on: bool| {
        move || app().send("setExtension", json!({ "name": name, "on": !on }))
    };
    out.push(Entry::More {
        text: tr!("menu-extensions"),
        items: vec![
            kit::item(
                checked(a.strict()),
                tr!("menu-strict"),
                set("strict", a.strict()),
            )
            .with_tip(&tr!("menu-strict-tip"))
            .when(on),
            kit::item(checked(a.team()), tr!("menu-team"), set("team", a.team()))
                .with_tip(&tr!("nav-team-tip"))
                .when(on),
        ],
    });
    out
}
