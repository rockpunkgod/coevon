//! One function, while the map is opened down to it.

use super::{header, spaced};
use crate::app::app;
use crate::json::word;
use crate::model::activity::text;
use crate::model::map::MapData;
use crate::ui::kit::{self, LabelExt};
use crate::{col, tr, wrap};
use adw::prelude::*;
use gtk::Align;
use serde_json::Value;

fn int(v: &Value, key: &str) -> i32 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0) as i32
}

pub fn view(d: &MapData, layer: Value) -> gtk::Widget {
    let f = layer.get("function").cloned().unwrap_or_default();
    let (file, line, end) = (
        text(&f, "file").to_owned(),
        int(&f, "line"),
        int(&f, "endLine"),
    );
    let sub = if end > line {
        tr!(
            "details-lines",
            file = file.as_str(),
            line = line,
            end = end
        )
    } else {
        tr!("details-line", file = file.as_str(), line = line)
    };
    let head = header(&tr!("details-functions"), "plain", text(&f, "short"), &sub);

    let steps: Vec<String> = f
        .get("steps")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(word)
        .filter(|s| !s.is_empty())
        .collect();
    let belongs: gtk::Widget = if steps.is_empty() {
        kit::hint(&tr!("details-function-isn-t-in")).upcast()
    } else {
        let all: Vec<gtk::Button> = steps
            .iter()
            .map(|id| {
                let to = id.clone();
                let b = kit::ghost(
                    "go-up-symbolic",
                    &format!("{id} {}", d.title(id)),
                    move || {
                        let a = app();
                        a.select(vec![to.clone()], None);
                        a.reveal(&to, Some("graph"));
                    },
                );
                kit::tip(&b, &tr!("details-back-map-with-selected", id = id.as_str()));
                b
            })
            .collect();
        col![4; kit::hint(&tr!("details-belongs")), wrap![all]].upcast()
    };
    let changed = match text(&f, "changed") {
        "task" => Some(kit::tone("accent", &tr!("details-agent-changing-function"))),
        "work" => Some(kit::tone(
            "success",
            &tr!("details-function-has-changes-not"),
        )),
        _ => None,
    };

    let ask = kit::primary_slow("chat-message-new-symbolic", &tr!("details-ask"), {
        let f = f.clone();
        move || {
            let f = f.clone();
            async move {
                let drill = app().pages().graph.drill.clone();
                drill.ask_about(f).await;
                true
            }
        }
    });
    kit::tip(&ask, &tr!("details-ask-about-function-step"));
    let copy = kit::secondary("edit-copy-symbolic", &tr!("details-copy-change-order"), {
        let layer = layer.clone();
        move || app().pages().graph.drill.copy_brief(&layer)
    });
    kit::tip(&copy, &tr!("details-copy-change-order-for"));
    let todo = kit::secondary("list-add-symbolic", &tr!("details-add-do"), {
        let f = f.clone();
        move || app().pages().graph.drill.add_todo(&f)
    });
    kit::tip(&todo, &tr!("details-add-do-list-under"));
    let open = kit::ghost(
        "document-open-symbolic",
        &tr!("details-open-in-vs-code"),
        move || app().open_code_at(&file, line),
    );

    col![14; head, belongs, changed, wrap![ask, copy, todo, open], evidence(&layer), source(&layer, text(&f, "short"))].upcast()
}

/// The calls that nobody could confirm, and where to look.
fn evidence(layer: &Value) -> Option<gtk::Expander> {
    let checks = layer.get("callEvidence")?.clone();
    let total = int(&checks, "total");
    if total == 0 {
        return None;
    }
    let (title, pending) = (
        tr!("drill-evidence", count = total),
        int(&checks, "unverified"),
    );
    let fold = kit::disclosure(&title, move || {
        let entries = checks
            .get("entries")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let rows: Vec<gtk::Box> = entries.iter().map(entry).collect();
        let more = total - entries.len() as i32;
        col![12; rows, (more > 0).then(|| kit::hint(&tr!("drill-brief-more", more = more)))]
            .upcast()
    });
    if pending > 0 {
        fold.set_label_widget(Some(
            &col![2; kit::strong(&title), kit::hint(&tr!("drill-unverified", count = pending))],
        ));
    }
    kit::name(&fold, &title);
    Some(fold)
}
fn entry(e: &Value) -> gtk::Box {
    let null = Value::Null;
    let (from, to) = (e.get("from").unwrap_or(&null), e.get("to").unwrap_or(&null));
    let reason = match text(e, "reason") {
        "cross_language" => "drill-cross-language",
        "rust_macro" => "drill-rust-macro",
        "rust_method" => "drill-rust-method",
        _ => "drill-rust-module",
    };
    let arrow = if text(e, "via") == "rust_module" {
        " → "
    } else {
        " · "
    };
    let place = |label: &str, path: &str, at: i32| {
        (!path.is_empty() && at > 0).then(|| {
            let path = path.to_owned();
            kit::link(&format!("{} · {path} · {at}", tr!(label)), move || {
                app().open_code_at(&path, at)
            })
        })
    };
    let site = int(e, "line");
    col![3; kit::strong(&format!("{}{arrow}{}", text(from, "name"), text(to, "name"))), kit::hint(&tr!(reason)),
        if site > 0 { place("drill-call-site", text(from, "file"), site) } else { place("drill-definition", text(from, "file"), int(from, "line")) },
        place("drill-definition", text(to, "file"), int(to, "line"))]
}

fn source(layer: &Value, name: &str) -> Option<gtk::Box> {
    let source = layer.get("source").filter(|s| s.is_object())?;
    let first = int(source, "first");
    let lines: Vec<String> = source
        .get("lines")?
        .as_array()?
        .iter()
        .enumerate()
        .map(|(i, l)| format!("{:5}  {}", first + i as i32, word(l)))
        .collect();
    let code = kit::code(&lines.join("\n"), false).selectable();
    code.set_direction(gtk::TextDirection::Ltr);
    code.update_property(&[gtk::accessible::Property::Label(&tr!(
        "details-code",
        str = name
    ))]);
    code.set_halign(Align::Start);
    let cut = source.get("cut").and_then(Value::as_bool) == Some(true);
    let b = col![8; kit::hint(&tr!("details-code-2")), kit::inset(&kit::scroll_code(&code, 0)),
        cut.then(|| kit::hint(&tr!("details-only-first-200-lines")))];
    spaced(&b, 2);
    Some(b)
}
