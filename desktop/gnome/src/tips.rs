//! Hints for the first time: what the map is for, what to do once something is picked, and where a task says whose turn it is.
//! Each is said once.

use crate::app::App;
use crate::ui::kit::{self, LabelExt, Timer};
use crate::{col, tr};
use adw::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    static OPEN: RefCell<Option<(&'static str, gtk::Popover)>> = const { RefCell::new(None) };
    static SOON: Timer = Timer::new(700, || look(&crate::app::app()));
}

pub fn after_refresh(a: &Rc<App>) {
    if std::env::var("ARCHMAP_TIPS").is_ok_and(|v| v == "0") || due(a).is_none() {
        return;
    }
    // The map finds its place first, so a hint never points at something still moving.
    SOON.with(Timer::restart);
}
fn due(a: &App) -> Option<&'static str> {
    let d = a.data()?;
    let seen = |key: &str| a.choices.borrow().tips.iter().any(|t| t == key);
    let key = if a.on_map() && a.has_sel() && !seen("selection") && !a.pages().graph.drill.inside()
    {
        "selection"
    } else if a.view.get() == "graph" && d.nodes().next().is_some() && !seen("map") {
        "map"
    } else if a.view.get() == "tasks" && !seen("task") && heading(a).is_some() {
        "task"
    } else {
        return None;
    };
    (!a.dialog_open()).then_some(key)
}
/// What to do now, in the task that is open.
fn heading(a: &App) -> Option<gtk::Widget> {
    a.pages()
        .tasks
        .now
        .borrow()
        .upgrade()
        .filter(|h| h.is_mapped())
}
fn look(a: &Rc<App>) {
    let Some(key) = due(a) else { return };
    let open = OPEN.with(|o| o.borrow().clone());
    if let Some((shown, p)) = open.filter(|o| o.1.is_visible()) {
        if shown != key {
            p.popdown();
            SOON.with(Timer::restart);
        }
        return;
    }
    let (target, title, text) = match key {
        "map" => (
            a.chrome().page_title(),
            "tips-click-step-try",
            "tips-right-pane-says-what",
        ),
        "task" => {
            let Some(h) = heading(a) else { return };
            (h, "tasks-what-do-now", "tasks-who-s-next-which")
        }
        _ => (
            a.chrome().selection_bar(),
            "tips-once-selected",
            "tips-you-can-ask-what",
        ),
    };
    if !target.is_mapped() || target.width() == 0 {
        return;
    }
    let p = gtk::Popover::new();
    let close = kit::ghost("", &tr!("library-close"), {
        let p = p.downgrade();
        move || {
            if let Some(p) = p.upgrade() {
                p.popdown();
            }
        }
    });
    close.set_halign(gtk::Align::End);
    let body = kit::text(&tr!(text)).grow();
    body.set_max_width_chars(40);
    p.set_child(Some(&col![6; kit::strong(&tr!(title)), body, close]));
    // It stays while the person tries what it says.
    p.set_autohide(false);
    p.set_can_focus(false);
    p.set_parent(&target);
    p.connect_closed(|p| {
        let p = p.clone();
        kit::later(move || {
            OPEN.with(|o| {
                o.borrow_mut().take_if(|o| o.1 == p);
            });
            if p.parent().is_some() {
                p.unparent();
            }
        });
    });
    // What it points at can be made again or go away while it is open.
    target.connect_unmap({
        let p = p.downgrade();
        move |_| {
            if let Some(p) = p.upgrade().filter(|p| p.parent().is_some()) {
                p.popdown();
                p.unparent();
            }
        }
    });
    p.popup();
    OPEN.with(|o| *o.borrow_mut() = Some((key, p)));
    a.choices.borrow_mut().tips.push(key.into());
    a.save_window();
}
/// The hint points at a page that is going away, or at a selection that is gone.
pub fn close() {
    if let Some((_, p)) = OPEN.with(|o| o.borrow().clone()) {
        p.popdown();
    }
}
