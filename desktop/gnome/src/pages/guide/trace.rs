//! Finds the places a pasted error names. The text goes to the engine on this computer and nowhere else.

use super::evidence;
use crate::app::app;
use crate::engine;
use crate::json::Take;
use crate::model::map::MapData;
use crate::tr::joined;
use crate::ui::kit;
use crate::{args, col, records, tr, wrap};
use adw::prelude::*;
use gtk::glib::WeakRef;
use gtk::{Align, pango};
use std::rc::Rc;

/// What the engine reads at once.
const MOST: usize = 256 * 1024;

records! {
    TraceLocation { file: String, line: i32, state: String, steps: Vec<String>, more_steps: bool }
    TraceResult { revision: String, locations: Vec<TraceLocation>, truncated: bool, external: i32 }
}

pub fn view(
    d: &Rc<MapData>,
    over: &WeakRef<adw::Dialog>,
    back: impl Fn() + 'static,
) -> gtk::Widget {
    let input = kit::Area::new("", &tr!("guide-trace-paste"), 102, 220);
    input
        .view
        .update_property(&[gtk::accessible::Property::Label(&tr!("guide-trace-paste"))]);
    let results = col![8];
    let find = kit::primary_slow("system-search-symbolic", &tr!("guide-trace-find"), {
        let (d, over, input, results) =
            (d.clone(), over.clone(), input.clone(), results.downgrade());
        move || {
            let (d, over, input, results) =
                (d.clone(), over.clone(), input.clone(), results.clone());
            async move {
                let words = input.text();
                input.view.set_editable(false);
                let read = look(&d, words).await;
                input.view.set_editable(true);
                let Some(results) = results.upgrade().filter(|_| over.upgrade().is_some()) else {
                    return false;
                };
                match read {
                    Ok(found) => {
                        input.set_text("");
                        kit::clear(&results);
                        fill(&results, &d, found, &over);
                        true
                    }
                    Err(why) => {
                        kit::clear(&results);
                        results.append(&why);
                        false
                    }
                }
            }
        }
    });
    find.set_sensitive(false);
    let (weak, shown) = (find.downgrade(), results.downgrade());
    input.on_change(move |words| {
        if let Some(find) = weak.upgrade() {
            find.set_sensitive(!words.trim().is_empty());
        }
        if let Some(shown) = shown.upgrade() {
            kit::clear(&shown);
        }
    });
    col![10; kit::strong(&tr!("guide-trace-open")), kit::hint(&tr!("guide-trace-local")), &input,
        wrap![find, kit::ghost("go-previous-symbolic", &tr!("guide-trace-back"), back)], results]
    .upcast()
}
async fn look(d: &Rc<MapData>, words: String) -> Result<TraceResult, gtk::Label> {
    if words.len() > MOST {
        return Err(kit::tone("warn", &tr!("guide-trace-long")));
    }
    let raw = engine::run(
        &d.path,
        &args!["--repo", d.repo(), "locate-error"],
        Some(words),
    )
    .await;
    let read = raw
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .map(TraceResult::take)
        .ok_or_else(|| kit::tone("warn", &tr!("guide-unavailable")))?;
    if read.revision != d.doc.revision || app().data().is_none_or(|x| !Rc::ptr_eq(&x, d)) {
        return Err(kit::tone("warn", &tr!("guide-stale")));
    }
    if read.locations.is_empty() {
        return Err(kit::hint(&tr!("guide-trace-empty")));
    }
    Ok(read)
}
fn fill(b: &gtk::Box, d: &Rc<MapData>, found: TraceResult, over: &WeakRef<adw::Dialog>) {
    b.append(&kit::hint(&tr!("guide-trace-note")));
    let frames = found
        .locations
        .iter()
        .map(|x| format!("File \"{}\", line {}", x.file, x.line))
        .collect::<Vec<_>>()
        .join("\n");
    let words = format!(
        "{} · {} {}",
        tr!("signals-title"),
        tr!("signals-noise"),
        found.external
    );
    let to = kit::ghost("go-next-symbolic", &words, move || {
        crate::pages::signals::find(frames.clone())
    });
    to.set_halign(Align::Start);
    b.append(&to);
    if found.truncated {
        b.append(&kit::tone("warn", &tr!("guide-trace-limited")));
    }
    for at in &found.locations {
        let path = format!("{} · {}", at.file, at.line);
        if at.state != "found" {
            let why = tr!(if at.state == "outOfRange" {
                "guide-trace-range"
            } else {
                "guide-trace-unavailable"
            });
            b.append(&col![2; kit::strong(&path), kit::tone("warn", &why)]);
            continue;
        }
        let open = evidence::place(&path, &at.file, at.line, over);
        open.set_halign(Align::Start);
        let related = (!at.steps.is_empty()).then(|| {
            let names = at.steps.iter().map(|id| {
                let title = d.title(id);
                if title == *id {
                    title
                } else {
                    format!("{title} ({id})")
                }
            });
            let words = format!(
                "{} · {}{}",
                tr!("guide-trace-steps"),
                joined(names),
                if at.more_steps { "…" } else { "" }
            );
            let l = kit::hint(&words);
            l.set_lines(2);
            l.set_ellipsize(pango::EllipsizeMode::End);
            kit::tip(&l, &words);
            l
        });
        b.append(&col![2; open, related]);
    }
}
