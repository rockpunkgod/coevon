//! Where a part of the project is in the code, and adding one that the map does not have yet.

use super::{SOME, bound, plan, preparing, review_open, still};
use crate::app::app;
use crate::col;
use crate::model::guide::Guide;
use crate::model::map::MapData;
use crate::tr;
use crate::ui::kit::{self, LabelExt, Panel, go};
use adw::prelude::*;
use gtk::Align;
use serde_json::json;
use std::path::Path;
use std::rc::Rc;

struct Place {
    label: String,
    file: String,
    line: i32,
    target: String,
    target_line: i32,
}

pub fn show(d: &Rc<MapData>, g: &Rc<Guide>, i: usize) {
    let x = &g.doc.groups[i];
    let plain = |label: String, file: &str, line: i32| Place {
        label,
        file: file.into(),
        line,
        target: String::new(),
        target_line: 0,
    };
    let mut all: Vec<Place> = x
        .read_only_file
        .iter()
        .map(|f| plain(tr!("guide-not-mapped"), f, 0))
        .collect();
    all.extend(x.routes.iter().map(|r| plain(r.label(), &r.file, r.line)));
    for e in g.doc.links.iter().filter(|e| e.from == i || e.to == i) {
        let (from, to) = (g.name(e.from), g.name(e.to));
        let more = if e.label.is_empty() || e.label == from || e.label == to {
            String::new()
        } else {
            format!(" · {}", e.label)
        };
        all.push(Place {
            label: format!("{from} → {to}{more}"),
            file: e.file.clone(),
            line: e.line,
            target: e.target_file.clone(),
            target_line: e.target_line,
        });
    }
    all.extend(x.files.iter().map(|f| plain(String::new(), f, 0)));

    let panel = Rc::new(Panel::new(&g.name(i), 560));
    let list = col![10];
    let many = all.len() > SOME;
    let all = Rc::new(all);
    let fill = {
        let (list, close) = (list.clone(), panel.dialog.downgrade());
        Rc::new(move |query: &str| {
            let q = query.trim().to_lowercase();
            let hit = |s: &str| s.to_lowercase().contains(&q);
            let found: Vec<usize> = (0..all.len())
                .filter(|&n| {
                    q.is_empty() || hit(&all[n].label) || hit(&all[n].file) || hit(&all[n].target)
                })
                .collect();
            kit::clear(&list);
            if found.is_empty() {
                list.append(&kit::hint(&tr!(if q.is_empty() {
                    "guide-no-links"
                } else {
                    "guide-empty"
                })));
            }
            let (all, close) = (all.clone(), close.clone());
            pages(
                &list,
                found,
                SOME,
                Rc::new(move |n| {
                    let p = &all[n];
                    let at = |file: &str, line: i32| {
                        (!file.is_empty()).then(|| {
                            place(
                                &format!(
                                    "{file}{}",
                                    if line > 0 {
                                        format!(" · {line}")
                                    } else {
                                        String::new()
                                    }
                                ),
                                file,
                                line,
                                &close,
                            )
                        })
                    };
                    col![2; (!p.label.is_empty()).then(|| kit::strong(&p.label)), at(&p.file, p.line), at(&p.target, p.target_line)].upcast()
                }),
            );
        })
    };
    if many {
        let search = gtk::SearchEntry::new();
        search.set_placeholder_text(Some(&tr!("guide-search")));
        search.update_property(&[gtk::accessible::Property::Label(&tr!("guide-search"))]);
        let fill = fill.clone();
        search.connect_search_changed(move |s| fill(&s.text()));
        panel.body.append(&search);
    }
    fill("");
    panel.body.append(&list);
    if !x.ids.is_empty() {
        let (d, g, p) = (d.clone(), g.clone(), panel.dialog.downgrade());
        panel.button(&kit::secondary(
            "chat-message-new-symbolic",
            &tr!("guide-explain"),
            move || {
                if let Some(p) = p.upgrade() {
                    p.force_close();
                }
                if still(&d, &g) {
                    go(async move {
                        plan::explain(vec![i]).await;
                    });
                }
            },
        ));
    }
    if x.read_only_file.is_some() && !x.evidence_only {
        let (d, g, p) = (d.clone(), g.clone(), panel.dialog.downgrade());
        panel.button(&kit::primary(
            "list-add-symbolic",
            &tr!("guide-pin"),
            move || {
                if let Some(p) = p.upgrade() {
                    p.force_close();
                }
                let (d, g) = (d.clone(), g.clone());
                go(async move { add_feature(&d, &g, i).await });
            },
        ));
    }
    app().present(&panel.dialog);
}
/// A file that opens at its line; only its name when no line is known.
pub fn place(
    words: &str,
    file: &str,
    line: i32,
    over: &gtk::glib::WeakRef<adw::Dialog>,
) -> gtk::Widget {
    if line <= 0 {
        return kit::mono(words).selectable().upcast();
    }
    let (file, over) = (file.to_owned(), over.clone());
    kit::link(words, move || {
        if let Some(d) = over.upgrade() {
            d.force_close();
        }
        app().open_code_at(&file, line);
    })
    .upcast()
}
/// Shows some rows, and the next when asked.
pub fn pages(
    list: &gtk::Box,
    rows: Vec<usize>,
    some: usize,
    build: Rc<dyn Fn(usize) -> gtk::Widget>,
) {
    for &n in rows.iter().take(some) {
        list.append(&build(n));
    }
    let rest: Vec<usize> = rows.into_iter().skip(some).collect();
    if rest.is_empty() {
        return;
    }
    let more = kit::ghost(
        "pan-down-symbolic",
        &tr!("guide-more", count = rest.len()),
        || {},
    );
    more.set_halign(Align::Start);
    let to = list.downgrade();
    more.connect_clicked(move |b| {
        if let Some(list) = to.upgrade() {
            list.remove(b);
            pages(&list, rest.clone(), some, build.clone());
        }
    });
    list.append(&more);
}

pub async fn add_feature(d: &Rc<MapData>, g: &Rc<Guide>, i: usize) {
    let a = app();
    let x = &g.doc.groups[i];
    let Some(file) = x
        .read_only_file
        .clone()
        .filter(|_| still(d, g) && !x.evidence_only)
    else {
        return;
    };
    if bound(d).is_none() {
        a.message(&tr!("guide-stale"), false);
        return;
    }
    if review_open() || preparing() {
        a.message(&tr!("guide-review-pending"), false);
        return;
    }
    let name = kit::entry(&x.title(), "");
    name.set_max_length(160);
    let inside = Path::new(&d.path).strip_prefix(d.repo()).is_ok();
    let path = d.path.clone();
    let short = Path::new(&d.path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let fields = col![12; kit::mono(&file).selectable(), kit::field(&tr!("modules-name-required"), &name), kit::hint(&tr!("guide-pin-info")),
        kit::disclosure(&short, move || kit::mono(&path).selectable().upcast()), inside.then(|| kit::tone("warn", &tr!("guide-pin-inside")))];
    let ask = Rc::new(kit::Question::new(&tr!("guide-pin"), "", &fields).answer(
        "yes",
        &tr!("guide-pin"),
        true,
    ));
    ask.enable("yes", !name.text().trim().is_empty());
    let own = Rc::downgrade(&ask);
    name.connect_changed(move |n| {
        if let Some(ask) = own.upgrade() {
            ask.enable("yes", !n.text().trim().is_empty());
        }
    });
    if ask.ask().await != "yes" || !still(d, g) {
        return;
    }
    let Some(p) = bound(d) else { return };
    let page = &a.pages().guide;
    *page.added.borrow_mut() = Some(file.clone());
    let asked = json!({ "map": p.map, "repo": p.repo, "revision": p.revision, "file": file, "name": name.text().trim() });
    let done = a.ask("addFeature", asked).await;
    if page.added.borrow().as_ref() != Some(&file) {
        return;
    }
    if done {
        page.chosen.borrow_mut().clear();
        a.refresh();
        a.message(&tr!("guide-pin-added"), false);
    } else {
        page.added.borrow_mut().take();
    }
}
