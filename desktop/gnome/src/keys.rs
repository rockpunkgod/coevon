//! The window's keys, and the list of them.

use crate::app::{App, app};
use crate::ui::kit::{self, Panel, go};
use crate::{entry, group, tr};
use adw::prelude::*;
use gtk::{gdk, glib};
use std::rc::Rc;

pub fn wire(a: &Rc<App>) {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(|_, key, code, state| {
        if pressed(key, code, state) {
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    a.window.add_controller(keys);
    group::take_drops(&a.window);
}

/// The digit on the key, also where the layout needs Shift for it or Shift makes it a sign.
fn digit(key: gdk::Key, code: u32) -> Option<usize> {
    let plain = key
        .to_unicode()
        .and_then(|c| c.to_digit(10))
        .map(|n| n as usize);
    plain
        .or_else(|| {
            let keys = gdk::Display::default()?.map_keycode(code)?;
            keys.iter()
                .find_map(|(_, k)| k.to_unicode()?.to_digit(10))
                .map(|n| n as usize)
        })
        .filter(|n| *n > 0)
}

fn pressed(key: gdk::Key, code: u32, state: gdk::ModifierType) -> bool {
    use gdk::Key;
    let a = app();
    // A panel over the window has keys of its own.
    if a.dialog_open() {
        return false;
    }
    let has = |m| state.contains(m);
    let (ctrl, shift, alt) = (
        has(gdk::ModifierType::CONTROL_MASK),
        has(gdk::ModifierType::SHIFT_MASK),
        has(gdk::ModifierType::ALT_MASK),
    );
    let key = key.to_lower();
    let chrome = a.chrome();
    let at = gtk::prelude::GtkWindowExt::focus(&a.window);
    let typing = at
        .as_ref()
        .is_some_and(|w| w.is::<gtk::Text>() || w.is::<gtk::TextView>() || w.is::<gtk::Entry>());
    let open = a.data().is_some();

    if ctrl && !shift && !alt && !typing && group::tray_shown() && matches!(key, Key::z | Key::y) {
        group::undo_tray(key == Key::z);
        return true;
    }
    if alt && !ctrl && !typing && matches!(key, Key::Left | Key::Right) {
        let drill = &a.pages().graph.drill;
        if key == Key::Left && drill.inside() && a.view.get() == "graph" {
            drill.up();
            return true;
        }
        if group::walk(if key == Key::Left { -1 } else { 1 }) {
            return true;
        }
    }
    if alt && !ctrl {
        if let Some(n) = digit(key, code).filter(|n| *n <= 6 && open) {
            return match a.view.get() {
                "todo" => a.pages().todo.toggle(n - 1),
                "tasks" => a.pages().tasks.toggle(n - 1),
                _ => a.pages().details.toggle(n - 1),
            };
        }
    }
    if ctrl && !alt {
        if let Some(n) = digit(key, code) {
            if shift {
                return group::open_nth(n - 1);
            }
            let views = a.views();
            if let Some(v) = views.get(n - 1).filter(|_| open) {
                a.go_to(v);
            }
            return n <= 7;
        }
    }
    match key {
        Key::f if ctrl && shift => {
            group::show_library();
            return true;
        }
        Key::f if ctrl => {
            chrome.start_search();
            return true;
        }
        Key::n if ctrl && open && a.strict() => {
            a.open_chat(Some("Business"));
            return true;
        }
        Key::j if ctrl => {
            chrome.toggle_decisions();
            return true;
        }
        Key::i if ctrl && open && !typing => {
            chrome.toggle_pane();
            return true;
        }
        Key::o if ctrl => {
            entry::start(None);
            return true;
        }
        Key::F1 => {
            show();
            return true;
        }
        Key::F5 => {
            go(async { app().reload(false).await });
            return true;
        }
        Key::F6 => {
            cycle(if shift { -1 } else { 1 });
            return true;
        }
        Key::Return | Key::KP_Enter if ctrl => {
            // Elsewhere it would quietly add whatever is still selected on the map.
            if !a.on_map() || chrome.on_chat() && at.as_ref().is_some_and(|w| chrome.in_pane(w)) {
                return false;
            }
            go(async {
                app().add_to_todo().await;
            });
            return true;
        }
        _ => {}
    }
    if typing {
        if key == Key::Escape && at.as_ref().is_some_and(|w| chrome.in_search(w)) {
            if a.query.borrow().is_empty() && chrome.search.text().is_empty() {
                return false;
            }
            chrome.clear_search();
            a.search("");
            return true;
        }
        return false;
    }
    if ctrl && shift && key == Key::c {
        a.pages().todo.copy_selected();
        return true;
    }
    if !a.on_map() {
        return false;
    }
    let chosen = a.has_sel();
    let focus = a.picked.borrow().focus.clone();
    // A widget with words of its own selected copies those.
    let own_words = at
        .as_ref()
        .and_then(|w| w.downcast_ref::<gtk::Label>())
        .is_some_and(|l| l.selection_bounds().is_some());
    match key {
        Key::c if ctrl && chosen && !own_words => {
            a.copy_brief();
            return true;
        }
        Key::a if ctrl => {
            if let Some(f) = focus.filter(|f| a.data().is_some_and(|d| d.is_step(f))) {
                a.select_stage(&f);
                return true;
            }
            return false;
        }
        Key::d | Key::u if !ctrl && !alt && chosen => {
            a.set_trace(if key == Key::d { "down" } else { "up" });
            return true;
        }
        Key::Escape => {
            // What is open over the page closes first.
            if at
                .as_ref()
                .and_then(|w| w.ancestor(gtk::Popover::static_type()))
                .is_some()
            {
                return false;
            }
            a.clear_all();
            return true;
        }
        _ => {}
    }
    if a.view.get() == "graph" && !alt && at.as_ref().is_none_or(|w| chrome.in_page(w)) {
        if a.pages().graph.key(key, shift, ctrl) {
            return true;
        }
        if key == Key::Menu || shift && key == Key::F10 {
            if let Some(f) = focus {
                a.pages().graph.menu_in_middle(&f);
                return true;
            }
        }
    }
    false
}

/// Search, the page and the pane, one after the other.
fn cycle(step: isize) {
    let a = app();
    let chrome = a.chrome();
    let at = gtk::prelude::GtkWindowExt::focus(&a.window);
    let now = at.and_then(|w| {
        [chrome.in_search(&w), chrome.in_page(&w), chrome.in_pane(&w)]
            .iter()
            .position(|x| *x)
    });
    let zones = if chrome.pane_open() { 3 } else { 2 };
    let next =
        (now.map_or(if step > 0 { 0 } else { zones - 1 }, |n| n as isize + step)).rem_euclid(zones);
    match next {
        0 => chrome.start_search(),
        1 => a.pages().focus(a.view.get()),
        _ if chrome.on_chat() => a.pages().chat.focus_input(),
        _ => a.pages().details.focus_first(),
    }
}

/// Every key, or the gesture that does the same, and what it does.
pub fn show() {
    let rows: [(String, &str); 27] = [
        ("Ctrl+F".into(), "main-search"),
        ("Esc".into(), "main-clear-search-trace-selection"),
        ("Ctrl+1 … 7".into(), "main-map-flow-interfaces-do"),
        ("Ctrl+Shift+1 … 9".into(), "main-repo-group-s-repositories"),
        ("Ctrl+Shift+F".into(), "main-find-in-repo-group"),
        ("Alt+←/→".into(), "main-back-previous-or-next"),
        ("↑↓←→".into(), "main-move-between-steps"),
        ("Alt+1 … 6".into(), "main-open-or-close-current"),
        ("Ctrl+N".into(), "title-business"),
        ("Ctrl+J".into(), "title-decisions-tip"),
        (tr!("main-shift-arrow-keys-shift"), "main-select-run-flow"),
        (
            tr!("main-ctrl-click-ctrl-space"),
            "main-add-selection-one-at",
        ),
        ("Ctrl+A".into(), "main-select-whole-stage"),
        ("D / U".into(), "main-trace-downstream-upstream"),
        ("Ctrl+C".into(), "details-copy-change-order"),
        ("Ctrl+Enter".into(), "main-add-do-list-in"),
        ("Ctrl+Shift+C".into(), "main-copy-ticked-do-items"),
        ("Ctrl+I".into(), "main-show-or-hide-right"),
        ("Ctrl+O".into(), "main-open-another-map"),
        ("F5".into(), "main-read-map-again"),
        ("F6".into(), "main-move-between-search-content"),
        ("F1".into(), "menu-keys"),
        (tr!("main-shift-f10-menu-key"), "main-context-menu"),
        (tr!("main-map-drag-wheel"), "main-pan-shift-wheel-sideways"),
        (tr!("main-map-ctrl-wheel-0"), "main-zoom-fit-window"),
        (tr!("main-map-double-click-empty"), "main-fit-window"),
        ("Ctrl+Z / Ctrl+Y".into(), "tray-undo-tip"),
    ];
    let p = Panel::new(&tr!("menu-keys"), 560);
    let g = gtk::Grid::new();
    g.set_column_spacing(18);
    g.set_row_spacing(8);
    for (i, (keys, does)) in rows.iter().enumerate() {
        let k = kit::strong(keys);
        k.set_valign(gtk::Align::Start);
        g.attach(&k, 0, i as i32, 1, 1);
        g.attach(&kit::text(&tr!(*does)), 1, i as i32, 1, 1);
    }
    p.body.append(&g);
    app().present(&p.dialog);
}
