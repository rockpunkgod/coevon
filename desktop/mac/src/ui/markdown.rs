//! Shows the Markdown agents write.

use super::kit::{self, LabelExt};
use crate::app::app;
use crate::text::markdown::{Block, Spans, Style, blocks};
use crate::ui::style::{Hue, Ink};
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{col, row, tr};

fn runs(spans: &Spans) -> Vec<Run> {
    spans
        .iter()
        .map(|(text, style)| {
            let mut r = Run::plain(text.as_str());
            match style {
                Style::Plain => {}
                Style::Code => (r.mono, r.back) = (true, Some(Ink(Hue::Text, 0.07))),
                Style::Bold => r.bold = true,
                Style::Italic => r.italic = true,
                Style::Gone => r.gone = true,
                Style::Link(url) => r.link = Some(url.clone()),
            }
            r
        })
        .collect()
}
fn text(spans: &Spans) -> Label {
    let l = kit::text("").selectable();
    l.set_runs(runs(spans));
    // Where a link leads is shown before it opens, since an agent wrote it.
    l.on_link(|url| {
        kit::go(async move {
            if app()
                .confirm(
                    &tr!("markdown-open-link-in-browser"),
                    &url,
                    &tr!("tray-open"),
                )
                .await
            {
                app().launch_uri(&url);
            }
        });
    });
    l
}

pub fn code(words: &str, language: &str) -> Stack {
    let label = kit::hint(if (1..=24).contains(&language.len()) {
        language
    } else {
        ""
    });
    if label.text().is_empty() {
        label.set_text(&tr!("details-code-2"));
    }
    label.set_valign(Align::Center);
    let whole = words.to_owned();
    let copy = kit::icon_button("doc.on.doc", &tr!("markdown-copy-code"), move || {
        app().copy_text(&whole, &tr!("markdown-code-copied"))
    });
    kit::inset(&col![4; kit::split(&label, &copy), kit::scroll_code(&kit::code(words, false), 0)])
}

fn table(rows: Vec<Vec<Spans>>) -> Scroller {
    let g = Grid::new();
    g.add_class("table");
    let columns = rows.first().map_or(0, Vec::len);
    for (y, cells) in rows.into_iter().enumerate() {
        for (x, cell) in cells.into_iter().take(columns).enumerate() {
            let l = text(&cell);
            l.set_max_width_chars(40);
            l.set_valign(Align::Start);
            if y == 0 {
                l.add_class("heading");
            }
            g.attach(&l, x as i32, y as i32, 1, 1);
        }
    }
    kit::scroll_code(&g, 0)
}

pub fn view(source: &str) -> Stack {
    let b = col![8];
    for block in blocks(source) {
        match block {
            Block::Heading(level, t) => {
                let l = text(&t);
                l.add_class(if level <= 2 { "title-4" } else { "heading" });
                b.append(&l);
            }
            Block::Text(t) => b.append(&text(&t)),
            Block::Quote(t) => {
                let l = text(&t);
                l.add_class("dim-label");
                b.append(&kit::inset(&l));
            }
            Block::Item {
                depth,
                mark,
                text: t,
            } => {
                let mark = kit::hint(&mark);
                mark.remove_class("small");
                mark.set_valign(Align::Start);
                mark.set_width_request(12);
                let line = row![8; mark, text(&t).grow()];
                line.set_margin_start(depth as i32 * 16);
                b.append(&line);
            }
            Block::Code { language, text } => b.append(&code(&text, &language)),
            Block::Table(rows) => b.append(&table(rows)),
            Block::Rule => b.append(&kit::separator()),
            Block::Note(words) => b.append(&kit::hint(&words)),
        }
    }
    b
}
