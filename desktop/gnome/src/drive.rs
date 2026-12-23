//! Goes through the window as a person would, from a list of steps in a file, for the checks before a release. Only a debug
//! build has this. The Mac's window reads the same lists, see `desktop/mac/Sources/Coevon/Shell/Drive.swift`.
//!
//! One step a line. A name is what a control says, `@key` for the words of that key in the language shown. `click NAME`,
//! `fill NAME | WORDS`, `see NAME`, `gone NAME`, `off NAME` (there, but it can't be used), `said WORDS | OTHER WORDS` (a message
//! that has come up, with any of these), `pick NAME` (from a menu of the window), `folder PATH` (what is chosen
//! when the next `pick` opens the system's own window for that; without a path it is cancelled), `wait MS`, `names`, `close`, `close ANSWER` (when it asks first), and `check NAME`,
//! which waits until whoever started the window has looked at the files and answers with a file of that name.

use crate::app::app;
use crate::tr;
use crate::ui::kit::go;
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Duration;

static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
static FOLDER: Mutex<Option<String>> = Mutex::new(None);

struct Named {
    words: String,
    widget: gtk::Widget,
}

pub fn start() {
    let Some(file) = std::env::var_os("ARCHMAP_DRIVE") else {
        return;
    };
    let steps = std::fs::read_to_string(&file).expect("the steps can be read");
    let out = PathBuf::from(std::env::var_os("ARCHMAP_DRIVE_OUT").unwrap_or_else(|| ".".into()));
    go(async move {
        wait(2500).await;
        for line in steps.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (what, rest) = line.split_once(' ').unwrap_or((line, ""));
            if !step(what, rest.trim(), &out).await {
                println!("FAIL {line}");
                names();
                std::process::exit(1);
            }
            println!("ok   {line}");
        }
        println!("done");
    });
}

/// A message leaves the window by itself, so it is written down for whoever looks into a failed step.
pub fn said(text: &str) {
    if std::env::var_os("ARCHMAP_DRIVE").is_some() {
        println!("said {text}");
        SAID.lock().unwrap().push(text.into());
    }
}

async fn wait(ms: u64) {
    glib::timeout_future(Duration::from_millis(ms)).await;
}
fn words(name: &str) -> String {
    match name.strip_prefix('@') {
        Some(key) => tr::say(key, None),
        None => name.to_owned(),
    }
}

async fn step(what: &str, rest: &str, out: &Path) -> bool {
    let (name, more) = rest.split_once(" | ").unwrap_or((rest, ""));
    let name = words(name.trim());
    match what {
        "wait" => wait(rest.parse().expect("milliseconds")).await,
        "names" => names(),
        "click" => {
            for _ in 0..2 {
                let Some(b) = settled(&name).await else {
                    return false;
                };
                if press(&b).await {
                    return true;
                }
                println!("     the button was replaced while it was pressed");
            }
            return false;
        }
        "fill" => {
            let Some(w) = soon(&name, |w| {
                w.is::<gtk::Editable>() || w.is::<gtk::TextView>()
            })
            .await
            else {
                return false;
            };
            w.grab_focus();
            if let Some(e) = w.dynamic_cast_ref::<gtk::Editable>() {
                e.set_text(more);
            } else if let Some(t) = w.downcast_ref::<gtk::TextView>() {
                t.buffer().set_text(more);
            }
            wait(300).await;
        }
        "pick" => {
            for m in menus(app().window.upcast_ref()) {
                m.popup();
                wait(400).await;
                if let Some(b) = find(&name, &|w| button(w).is_some_and(|b| b.is_sensitive()))
                    .and_then(|w| button(&w))
                {
                    b.activate();
                    wait(400).await;
                    let chosen = FOLDER.lock().unwrap().take();
                    return match chosen {
                        Some(path) => folder(&path).await,
                        None => true,
                    };
                }
                m.popdown();
                wait(300).await;
            }
            return false;
        }
        "folder" => {
            *FOLDER.lock().unwrap() = Some(rest.into());
        }
        "see" => return soon(&name, |_| true).await.is_some(),
        "said" => {
            for _ in 0..480 {
                let said = SAID.lock().unwrap().clone();
                if said
                    .iter()
                    .any(|s| rest.split(" | ").any(|w| s.contains(w)))
                {
                    return true;
                }
                wait(250).await;
            }
            return false;
        }
        "off" => {
            return soon(&name, |w| button(w).is_some_and(|b| !b.is_sensitive()))
                .await
                .is_some();
        }
        "gone" => {
            for _ in 0..480 {
                if find(&name, &|_| true).is_none() {
                    return true;
                }
                wait(250).await;
            }
            return false;
        }
        "check" => {
            println!("check {rest}");
            let (good, bad) = (
                out.join(format!("{rest}.ok")),
                out.join(format!("{rest}.bad")),
            );
            for _ in 0..480 {
                if good.exists() {
                    return true;
                }
                if bad.exists() {
                    return false;
                }
                wait(250).await;
            }
            return false;
        }
        "close" => {
            app().window.close();
            if !name.is_empty() {
                // The answer to the question ends the program.
                println!("ok   close {rest}\ndone");
                return Box::pin(step("click", rest, out)).await
                    && Box::pin(step("wait", "30000", out)).await;
            }
        }
        _ => return false,
    }
    true
}

fn menus(w: &gtk::Widget) -> Vec<gtk::MenuButton> {
    let mut all: Vec<gtk::MenuButton> = w.downcast_ref().cloned().into_iter().collect();
    let mut child = w.first_child().filter(|_| w.is_mapped());
    while let Some(c) = child {
        all.extend(menus(&c));
        child = c.next_sibling();
    }
    all
}
/// Answers the window in which GTK lets a person choose a folder.
#[allow(deprecated)]
async fn folder(path: &str) -> bool {
    let shown = || {
        gtk::Window::list_toplevels()
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::FileChooserDialog>().ok())
            .find(|d| d.is_visible())
    };
    for _ in 0..120 {
        if let Some(d) = shown() {
            wait(600).await;
            if path.is_empty() {
                d.response(gtk::ResponseType::Cancel);
            } else {
                if d.set_file(&gtk::gio::File::for_path(path)).is_err() {
                    return false;
                }
                // It reads the folder around it before that can be chosen.
                for _ in 0..40 {
                    wait(250).await;
                    if d.file()
                        .and_then(|f| f.path())
                        .is_some_and(|p| p == Path::new(path))
                    {
                        break;
                    }
                }
                d.response(gtk::ResponseType::Accept);
            }
            wait(400).await;
            return shown().is_none();
        }
        wait(250).await;
    }
    println!("     no window for choosing a folder came up");
    for w in gtk::Window::list_toplevels() {
        println!("     {}", w.type_().name());
    }
    false
}

/// The control that a click on these words would use.
fn button(w: &gtk::Widget) -> Option<gtk::Widget> {
    let mut at = Some(w.clone());
    while let Some(w) = at {
        if w.is::<gtk::Button>() || w.is::<gtk::CheckButton>() || w.is::<gtk::Expander>() {
            return Some(w);
        }
        at = w.parent();
    }
    None
}
/// The button that these words are on, once it has stood there for a moment: a person does not click on a page that is still
/// being built.
async fn settled(name: &str) -> Option<gtk::Widget> {
    let mut last = None;
    for _ in 0..240 {
        let now = soon(name, |w| button(w).is_some_and(|b| b.is_sensitive())).await?;
        let now = button(&now);
        if now.is_some() && now == last {
            return now;
        }
        last = now;
        wait(300).await;
    }
    None
}
/// Whether the click arrived: GTK shows a button pressed for a moment before it does anything.
async fn press(b: &gtk::Widget) -> bool {
    let arrived = Rc::new(Cell::new(!b.is::<gtk::Button>()));
    let heard = b.downcast_ref::<gtk::Button>().map(|b| {
        let own = arrived.clone();
        b.connect_clicked(move |_| own.set(true))
    });
    b.activate();
    wait(400).await;
    if let Some(h) = heard {
        b.disconnect(h);
    }
    arrived.get()
}
async fn soon(name: &str, fits: impl Fn(&gtk::Widget) -> bool) -> Option<gtk::Widget> {
    // An agent's run, a test or the check of the sandbox can come first.
    for _ in 0..480 {
        if let Some(w) = find(name, &fits) {
            return Some(w);
        }
        wait(250).await;
    }
    None
}
/// What says exactly that comes first, then what says the least besides it: a card in a list can show the same words as the
/// button that they are on.
fn find(name: &str, fits: &impl Fn(&gtk::Widget) -> bool) -> Option<gtk::Widget> {
    everything()
        .into_iter()
        .filter(|n| n.words.contains(name) && fits(&n.widget))
        .min_by_key(|n| {
            let mut inside = Vec::new();
            if let Some(b) = button(&n.widget) {
                gather(&b, &mut inside);
            }
            let besides: usize = inside.iter().map(|n| n.words.len()).sum();
            (n.words != name, besides, n.words.len())
        })
        .map(|n| n.widget)
}
fn everything() -> Vec<Named> {
    let mut all = Vec::new();
    gather(app().window.upcast_ref(), &mut all);
    all
}
fn gather(w: &gtk::Widget, all: &mut Vec<Named>) {
    if !w.is_mapped() {
        return;
    }
    let mut add = |words: &str, widget: &gtk::Widget| {
        if !words.is_empty() {
            all.push(Named {
                words: words.into(),
                widget: widget.clone(),
            });
        }
    };
    add(&w.tooltip_text().unwrap_or_default(), w);
    if let Some(l) = w.downcast_ref::<gtk::Label>() {
        add(&l.text(), w);
        // The label of a field is the field's name.
        if let Some(field) = l.mnemonic_widget().filter(|f| f.is_mapped()) {
            add(&l.text(), &field);
        }
    } else if let Some(e) = w.downcast_ref::<gtk::Entry>() {
        add(&e.placeholder_text().unwrap_or_default(), w);
        add(&e.text(), w);
    } else if let Some(e) = w.downcast_ref::<gtk::SearchEntry>() {
        add(&e.placeholder_text().unwrap_or_default(), w);
        add(&e.text(), w);
    } else if let Some(t) = w.downcast_ref::<gtk::TextView>() {
        let b = t.buffer();
        add(&b.text(&b.start_iter(), &b.end_iter(), false), w);
    }
    let mut child = w.first_child();
    while let Some(c) = child {
        gather(&c, all);
        child = c.next_sibling();
    }
}
fn names() {
    for n in everything() {
        let usable = if button(&n.widget).is_some_and(|b| b.is_sensitive()) {
            "*"
        } else {
            " "
        };
        let words: String = n.words.replace('\n', " / ").chars().take(110).collect();
        println!("     {usable} {} {words}", n.widget.type_().name());
    }
}
