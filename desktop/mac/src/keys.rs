//! The window's keys, and the list of them.

use crate::app::{App, app};
use crate::ui::kit::{self, Panel, go};
use crate::ui::style::mtm;
use crate::ui::view::{Align, Key, Mods, key};
use crate::ui::widgets::Grid;
use crate::{entry, group, tr};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::*;
use std::cell::RefCell;
use std::ptr::NonNull;
use std::rc::Rc;

pub fn wire(_: &Rc<App>) {
    thread_local!(static LISTENS: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) });
    let heard = RcBlock::new(|e: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: the event is there for as long as this is asked about it.
        if pressed(unsafe { e.as_ref() }) {
            std::ptr::null_mut()
        } else {
            e.as_ptr()
        }
    });
    // SAFETY: called on the main thread, with the event it returns or nothing.
    let own = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &heard)
    };
    LISTENS.with(|l| *l.borrow_mut() = own);
    group::take_drops();
}

/// The digit on the key, whatever the layout or the keys held make of it.
fn digit(e: &NSEvent) -> Option<usize> {
    // The keys of the upper row by their place on the keyboard.
    match e.keyCode() {
        18 | 83 => Some(1),
        19 | 84 => Some(2),
        20 | 85 => Some(3),
        21 | 86 => Some(4),
        23 | 87 => Some(5),
        22 | 88 => Some(6),
        26 | 89 => Some(7),
        28 | 91 => Some(8),
        25 | 92 => Some(9),
        _ => None,
    }
}

fn pressed(e: &NSEvent) -> bool {
    let a = app();
    // A panel over the window has keys of its own, and so has another window.
    if a.dialog_open() || e.window(mtm()).is_none_or(|w| w != a.window) {
        return false;
    }
    let (key, m) = (key(e), Mods::from(e.modifierFlags()));
    let (cmd, shift, alt, ctrl) = (m.command, m.shift, m.option, m.control);
    let chrome = a.chrome();
    let at = a.window.firstResponder();
    let text = at.as_ref().and_then(|r| r.downcast_ref::<NSTextView>());
    // Words that can be picked out also have an editor, which is not for typing.
    let typing = text.is_some_and(NSTextView::isEditable);
    let within = at.as_ref().and_then(|r| r.downcast_ref::<NSView>());
    let open = a.data().is_some();

    if cmd && !alt && !ctrl && !typing && group::tray_shown() && key == Key::Char('z') {
        group::undo_tray(!shift);
        return true;
    }
    if cmd && !shift && !alt && !ctrl && matches!(key, Key::Char('[' | ']')) {
        let drill = &a.pages().graph.drill;
        if key == Key::Char('[') && drill.inside() && a.view.get() == "graph" {
            drill.up();
            return true;
        }
        if group::walk(if key == Key::Char('[') { -1 } else { 1 }) {
            return true;
        }
    }
    if alt && !cmd && !ctrl && !typing {
        if let Some(n) = digit(e).filter(|n| *n <= 6 && open) {
            return match a.view.get() {
                "todo" => a.pages().todo.toggle(n - 1),
                "tasks" => a.pages().tasks.toggle(n - 1),
                _ => a.pages().details.toggle(n - 1),
            };
        }
    }
    if cmd && !ctrl {
        if let Some(n) = digit(e) {
            if alt {
                return group::open_nth(n - 1);
            }
            let views = a.views();
            if let Some(v) = views.get(n - 1).filter(|_| open && !shift) {
                a.go_to(v);
                return true;
            }
        }
    }
    if ctrl && key == Key::Tab {
        cycle(if shift { -1 } else { 1 });
        return true;
    }
    if cmd && !alt && !ctrl {
        match key {
            Key::Char('f') if shift => {
                group::show_library();
                return true;
            }
            Key::Char('f') => {
                chrome.start_search();
                return true;
            }
            Key::Char('n') if open && a.strict() => {
                a.open_chat(Some("Business"));
                return true;
            }
            Key::Char('j') => {
                chrome.toggle_decisions();
                return true;
            }
            Key::Char('i') if open && !typing => {
                chrome.toggle_pane();
                return true;
            }
            Key::Char('o') => {
                entry::start(None);
                return true;
            }
            Key::Char('/' | '?') if shift => {
                show();
                return true;
            }
            Key::Char('r') => {
                go(async { app().reload(false).await });
                return true;
            }
            Key::Return => {
                // Elsewhere it would quietly add whatever is still selected on the map.
                if !a.on_map() || chrome.on_chat() && within.is_some_and(|w| chrome.in_pane(w)) {
                    return false;
                }
                go(async {
                    app().add_to_todo().await;
                });
                return true;
            }
            _ => {}
        }
    }
    if typing {
        if key == Key::Escape && chrome.searching() {
            if a.query.borrow().is_empty() && chrome.search.text().is_empty() {
                // Nothing to clear: the keyboard goes back to the page.
                a.pages().focus(a.view.get());
                return true;
            }
            chrome.clear_search();
            a.search("");
            return true;
        }
        return false;
    }
    if cmd && shift && key == Key::Char('c') {
        a.pages().todo.copy_selected();
        return true;
    }
    if !a.on_map() {
        return false;
    }
    let chosen = a.has_sel();
    let focus = a.picked.borrow().focus.clone();
    // Words of their own that are picked out are copied instead.
    let own_words = text.is_some_and(|t| objc2_app_kit::NSText::selectedRange(&t).length > 0);
    match key {
        Key::Char('c') if cmd && chosen && !own_words => {
            a.copy_brief();
            return true;
        }
        Key::Char('a') if cmd => {
            if let Some(f) = focus.filter(|f| a.data().is_some_and(|d| d.is_step(f))) {
                a.select_stage(&f);
                return true;
            }
            return false;
        }
        Key::Char('d' | 'u') if !cmd && !alt && !ctrl && chosen => {
            a.set_trace(if key == Key::Char('d') { "down" } else { "up" });
            return true;
        }
        Key::Escape => {
            a.clear_all();
            return true;
        }
        _ => {}
    }
    let in_page = within.is_none_or(|w| chrome.in_page(w)) || within.is_none();
    if a.view.get() == "graph" && in_page {
        if ctrl && key == Key::Return {
            if let Some(f) = focus {
                a.pages().graph.menu_in_middle(&f);
                return true;
            }
        }
        // The space bar with the command key is the system's own, so adding to the selection has the option key.
        let adds = cmd || alt && key == Key::Space;
        if !ctrl && (!alt || adds) && a.pages().graph.key(key, shift, adds) {
            return true;
        }
    }
    false
}

/// Search, the page and the pane, one after the other.
fn cycle(step: isize) {
    let a = app();
    let chrome = a.chrome();
    let at = a.window.firstResponder();
    let within = at.as_ref().and_then(|r| r.downcast_ref::<NSView>());
    let now = if chrome.searching() {
        Some(0)
    } else {
        within.and_then(|w| {
            [chrome.in_page(w), chrome.in_pane(w)]
                .iter()
                .position(|x| *x)
                .map(|i| i + 1)
        })
    };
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
    // The same keys as on the other systems, said and placed as on a Mac.
    let adds = tr!("main-ctrl-click-ctrl-space");
    let adds = match adds.rsplit_once('⌘') {
        Some((click, space)) => format!("{click}⌥{space}"),
        None => adds,
    };
    let rows: [(String, &str); 27] = [
        ("⌘F".into(), "main-search"),
        ("Esc".into(), "main-clear-search-trace-selection"),
        ("⌘1 … 7".into(), "main-map-flow-interfaces-do"),
        ("⌥⌘1 … 9".into(), "main-repo-group-s-repositories"),
        ("⇧⌘F".into(), "main-find-in-repo-group"),
        ("⌘[ / ⌘]".into(), "main-back-previous-or-next"),
        ("↑↓←→".into(), "main-move-between-steps"),
        ("⌥1 … 6".into(), "main-open-or-close-current"),
        ("⌘N".into(), "title-business"),
        ("⌘J".into(), "title-decisions-tip"),
        (tr!("main-shift-arrow-keys-shift"), "main-select-run-flow"),
        (adds, "main-add-selection-one-at"),
        ("⌘A".into(), "main-select-whole-stage"),
        ("D / U".into(), "main-trace-downstream-upstream"),
        ("⌘C".into(), "details-copy-change-order"),
        ("⌘↩".into(), "main-add-do-list-in"),
        ("⇧⌘C".into(), "main-copy-ticked-do-items"),
        ("⌘I".into(), "main-show-or-hide-right"),
        ("⌘O".into(), "main-open-another-map"),
        ("⌘R".into(), "main-read-map-again"),
        ("⌃⇥".into(), "main-move-between-search-content"),
        ("⇧⌘/".into(), "menu-keys"),
        ("⌃↩".into(), "main-context-menu"),
        (tr!("main-map-drag-wheel"), "main-pan-shift-wheel-sideways"),
        (tr!("main-map-ctrl-wheel-0"), "main-zoom-fit-window"),
        (tr!("main-map-double-click-empty"), "main-fit-window"),
        ("⌘Z / ⇧⌘Z".into(), "tray-undo-tip"),
    ];
    let p = Panel::new(&tr!("menu-keys"), 560);
    let g = Grid::new();
    g.set_column_spacing(18);
    g.set_row_spacing(8);
    for (i, (keys, does)) in rows.iter().enumerate() {
        let k = kit::strong(keys);
        k.set_valign(Align::Start);
        g.attach(&k, 0, i as i32, 1, 1);
        g.attach(&kit::text(&tr!(*does)), 1, i as i32, 1, 1);
    }
    p.body.append(&g);
    app().present(&p.dialog);
}
