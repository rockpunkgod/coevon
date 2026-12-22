//! Shows the Markdown agents write.

use super::kit::{self, LabelExt};
use crate::app::app;
use crate::text::markdown::{Block, Spans, Style, blocks};
use crate::{col, row, tr};
use adw::prelude::*;
use gtk::{Align, glib};

fn markup(spans: &Spans) -> String {
    let safe = |t: &str| glib::markup_escape_text(t).to_string();
    spans
        .iter()
        .map(|(text, style)| match style {
            Style::Plain => safe(text),
            Style::Code => format!("<tt>{}</tt>", safe(text)),
            Style::Bold => format!("<b>{}</b>", safe(text)),
            Style::Italic => format!("<i>{}</i>", safe(text)),
            Style::Gone => format!("<s>{}</s>", safe(text)),
            Style::Link(url) => format!(
                "<a href=\"{0}\" title=\"{0}\">{1}</a>",
                safe(url),
                safe(text)
            ),
        })
        .collect()
}
fn text(spans: &Spans) -> gtk::Label {
    let l = kit::text("").selectable();
    l.set_markup(&markup(spans));
    // Where a link leads is shown before it opens, since an agent wrote it.
    l.connect_activate_link(|_, url| {
        let url = url.to_owned();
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
        glib::Propagation::Stop
    });
    l
}

pub fn code(words: &str, language: &str) -> gtk::Box {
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
    let copy = kit::icon_button(
        "edit-copy-symbolic",
        &tr!("markdown-copy-code"),
        move || app().copy_text(&whole, &tr!("markdown-code-copied")),
    );
    kit::inset(&col![4; kit::split(&label, &copy), kit::scroll_code(&kit::code(words, false), 0)])
}

fn table(rows: Vec<Vec<Spans>>) -> gtk::ScrolledWindow {
    let g = gtk::Grid::new();
    g.add_css_class("table");
    let columns = rows.first().map_or(0, Vec::len);
    for (y, cells) in rows.into_iter().enumerate() {
        for (x, cell) in cells.into_iter().take(columns).enumerate() {
            let l = text(&cell);
            l.set_max_width_chars(40);
            l.set_valign(Align::Start);
            if y == 0 {
                l.add_css_class("heading");
            }
            g.attach(&l, x as i32, y as i32, 1, 1);
        }
    }
    kit::scroll_code(&g, 0)
}

pub fn view(source: &str) -> gtk::Box {
    let b = col![8];
    for block in blocks(source) {
        match block {
            Block::Heading(level, t) => {
                let l = text(&t);
                l.add_css_class(if level <= 2 { "title-4" } else { "heading" });
                b.append(&l);
            }
            Block::Text(t) => b.append(&text(&t)),
            Block::Quote(t) => {
                let l = text(&t);
                l.add_css_class("dim-label");
                b.append(&kit::inset(&l));
            }
            Block::Item {
                depth,
                mark,
                text: t,
            } => {
                let mark = kit::hint(&mark);
                mark.remove_css_class("small");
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
