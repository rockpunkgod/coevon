//! Changes to files, a page at a time. Each run of code scrolls sideways on its own; the captions stay where they are.

use super::kit::{self, LabelExt};
use crate::text::diff::{PAGE, Row, rows};
use crate::{col, row, tr};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

fn safe(t: &str) -> String {
    glib::markup_escape_text(t).into()
}
fn caption(markup: &str) -> gtk::Label {
    let l = kit::hint("").selectable();
    l.set_markup(markup);
    l
}
/// Lines of code, those added and removed told apart by colour as well as by their first sign.
fn code(lines: &[Row]) -> gtk::Widget {
    let words: Vec<String> = lines
        .iter()
        .map(|l| match l {
            Row::Added(t) => format!(
                "<span foreground=\"{}\">{}</span>",
                if dark() { "#8ff0a4" } else { "#1b7f45" },
                safe(t)
            ),
            Row::Removed(t) => format!(
                "<span foreground=\"{}\">{}</span>",
                if dark() { "#ff938c" } else { "#b01020" },
                safe(t)
            ),
            Row::Plain(t) => safe(t),
            _ => String::new(),
        })
        .collect();
    let l = kit::code("", false);
    l.set_markup(&words.join("\n"));
    kit::scroll_code(&l, 0).upcast()
}
fn dark() -> bool {
    adw::StyleManager::default().is_dark()
}

pub fn view(diff: &str, truncated: bool) -> gtk::Box {
    let rows = Rc::new(rows(diff));
    let pages = rows.len().div_ceil(PAGE).max(1);
    let page = Rc::new(Cell::new(0usize));
    let body = col![2];
    let place = kit::hint("");
    let previous = kit::icon_button(
        "go-previous-symbolic",
        &tr!("diff-previous-page-changes"),
        || {},
    );
    let next = kit::icon_button("go-next-symbolic", &tr!("diff-next-page-changes"), || {});
    let draw: Rc<dyn Fn()> = Rc::new({
        let (rows, page, body, place, previous, next) = (
            rows,
            page.clone(),
            body.clone(),
            place.clone(),
            previous.clone(),
            next.clone(),
        );
        move || {
            let now = page.get();
            previous.set_sensitive(now > 0);
            next.set_sensitive(now + 1 < pages);
            place.set_text(&format!("{} / {pages}", now + 1));
            kit::clear(&body);
            let shown: Vec<Row> = rows.iter().skip(now * PAGE).take(PAGE).cloned().collect();
            let is_code = |r: &Row| matches!(r, Row::Added(_) | Row::Removed(_) | Row::Plain(_));
            for run in shown.chunk_by(|a, b| is_code(a) && is_code(b)) {
                match &run[0] {
                    Row::File { path, note, was } => {
                        let was = was
                            .as_ref()
                            .map(|w| tr!("diff-was", line = w.as_str()))
                            .unwrap_or_default();
                        body.append(&caption(&format!(
                            "<b><tt>{}</tt></b>{}{}",
                            safe(path),
                            safe(note),
                            safe(&was)
                        )));
                    }
                    Row::Caption(words, note) => {
                        let more = if note.is_empty() {
                            String::new()
                        } else {
                            format!(" · <tt>{}</tt>", safe(note))
                        };
                        body.append(&caption(&(safe(words) + &more)));
                    }
                    _ => body.append(&code(run)),
                }
            }
        }
    });
    for (b, by) in [(&previous, -1isize), (&next, 1)] {
        let (page, draw) = (page.clone(), draw.clone());
        b.connect_clicked(move |_| {
            page.set(page.get().saturating_add_signed(by).min(pages - 1));
            draw();
        });
    }
    draw();
    let pager = row![4; previous, place, next];
    pager.set_visible(pages > 1);
    let scrolled = kit::scroll_code(&body, 520);
    scrolled.set_hscrollbar_policy(gtk::PolicyType::Never);
    col![8; pager, scrolled, truncated.then(|| kit::hint(&tr!("diff-only-first-48-kib")))]
}
