//! Changes to files, a page at a time. Each run of code scrolls sideways on its own; the captions stay where they are.

use super::kit::{self, LabelExt};
use crate::text::diff::{PAGE, Row, rows};
use crate::ui::style::{Hue, Ink};
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{col, row, tr};
use std::cell::Cell;
use std::rc::Rc;

fn caption(runs: Vec<Run>) -> Label {
    let l = kit::hint("").selectable();
    l.set_runs(runs);
    l
}
fn mono(words: &str, bold: bool) -> Run {
    Run {
        words: words.into(),
        mono: true,
        bold,
        ..Default::default()
    }
}
/// Lines of code, those added and removed told apart by colour as well as by their first sign.
fn code(lines: &[Row]) -> View {
    let last = lines.len().saturating_sub(1);
    let runs = lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let (words, hue) = match l {
                Row::Added(t) => (t.as_str(), Some(Hue::Success)),
                Row::Removed(t) => (t.as_str(), Some(Hue::Danger)),
                Row::Plain(t) => (t.as_str(), None),
                _ => ("", None),
            };
            let end = if i < last { "\n" } else { "" };
            Run {
                words: format!("{words}{end}"),
                mono: true,
                ink: hue.map(|h| Ink(h, 1.0)),
                back: hue.map(|h| Ink(h, 0.08)),
                ..Default::default()
            }
        })
        .collect();
    let l = kit::code("", false);
    l.set_runs(runs);
    kit::scroll_code(&l, 0).upcast()
}

pub fn view(diff: &str, truncated: bool) -> Stack {
    let rows = Rc::new(rows(diff));
    let pages = rows.len().div_ceil(PAGE).max(1);
    let page = Rc::new(Cell::new(0usize));
    let body = col![2];
    let place = kit::hint("");
    let previous = kit::icon_button("chevron.left", &tr!("diff-previous-page-changes"), || {});
    let next = kit::icon_button("chevron.right", &tr!("diff-next-page-changes"), || {});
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
                        body.append(&caption(vec![
                            mono(path, true),
                            Run::plain(note.as_str()),
                            Run::plain(was),
                        ]));
                    }
                    Row::Caption(words, note) => {
                        let mut all = vec![Run::plain(words.as_str())];
                        if !note.is_empty() {
                            all.extend([Run::plain(" · "), mono(note, false)]);
                        }
                        body.append(&caption(all));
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
    let scrolled = Scroller::new(false, true);
    scrolled.set_natural(true);
    scrolled.set_max_content_height(520);
    scrolled.set_child(&body);
    col![8; pager, scrolled, truncated.then(|| kit::hint(&tr!("diff-only-first-48-kib")))]
}
