//! Whether the two sides of every call fit together, as far as the code shows without running it.

use super::{Show as Shown, evidence, trace};
use crate::app::app;
use crate::engine;
use crate::model::guide::{Guide, GuideCheck, GuideSite};
use crate::model::map::MapData;
use crate::tr;
use crate::tr::joined;
use crate::ui::kit::{self, LabelExt, Panel};
use crate::{col, row, wrap};
use adw::prelude::*;
use gtk::Align;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

struct Checks {
    map: Rc<MapData>,
    guide: RefCell<Rc<Guide>>,
    /// Everything there is to say, with what was found unused or only drafted after the rest.
    all: RefCell<Rc<Vec<GuideCheck>>>,
    header: gtk::Box,
    list: gtk::Box,
    search: gtk::SearchEntry,
    unseen: gtk::ToggleButton,
    draft: gtk::ToggleButton,
    filters: gtk::Widget,
    dialog: gtk::glib::WeakRef<adw::Dialog>,
    closed: Cell<bool>,
}

pub fn show() {
    let a = app();
    let (Some(map), Some(guide)) = (a.data(), a.guide()) else {
        return;
    };
    if guide.doc.diagnostics.is_none() {
        return;
    }
    let panel = Panel::new(&tr!("guide-diagnose"), 640);
    panel.dialog.set_content_height(720);
    let pill = || {
        let b = gtk::ToggleButton::new();
        b.add_css_class("pill-tag");
        b
    };
    let (unseen, draft) = (pill(), pill());
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some(&tr!("guide-diag-search")));
    search.update_property(&[gtk::accessible::Property::Label(&tr!("guide-diag-search"))]);
    search.set_hexpand(true);

    let pages = gtk::Stack::new();
    pages.set_vhomogeneous(false);
    let locate = kit::ghost("system-search-symbolic", &tr!("guide-trace-open"), {
        let (pages, map, dialog) = (pages.downgrade(), map.clone(), panel.dialog.downgrade());
        move || {
            let Some(pages) = pages.upgrade() else { return };
            let back = {
                let pages = pages.downgrade();
                move || {
                    if let Some(pages) = pages.upgrade() {
                        pages.set_visible_child_name("checks");
                    }
                }
            };
            if let Some(old) = pages.child_by_name("trace") {
                pages.remove(&old);
            }
            pages.add_named(&trace::view(&map, &dialog, back), Some("trace"));
            pages.set_visible_child_name("trace");
        }
    });
    let own = Rc::new(Checks {
        map,
        guide: RefCell::new(guide),
        all: Default::default(),
        header: col![4],
        list: col![8],
        search,
        filters: wrap![&unseen, &draft, &locate].upcast(),
        unseen,
        draft,
        dialog: panel.dialog.downgrade(),
        closed: Cell::new(false),
    });
    let refresh = kit::ghost_slow("view-refresh-symbolic", &tr!("guide-diag-refresh"), {
        let own = Rc::downgrade(&own);
        move || {
            let own = own.upgrade();
            async move {
                match own {
                    Some(own) => own.again().await,
                    None => false,
                }
            }
        }
    });
    let weak = Rc::downgrade(&own);
    own.search.connect_search_changed(move |_| {
        if let Some(own) = weak.upgrade() {
            own.filter();
        }
    });
    for (b, first) in [(&own.unseen, true), (&own.draft, false)] {
        let weak = Rc::downgrade(&own);
        b.connect_clicked(move |_| {
            if let Some(own) = weak.upgrade() {
                (if first { &own.draft } else { &own.unseen }).set_active(false);
                own.search.set_text("");
                own.filter();
            }
        });
    }
    pages.add_named(
        &col![12; &own.header, row![6; &own.search, refresh], &own.list],
        Some("checks"),
    );
    panel.body.append(&pages);
    own.show();
    // The dialog keeps the checks for as long as it is open.
    let kept = own.clone();
    panel.dialog.connect_closed(move |_| kept.closed.set(true));
    app().present(&panel.dialog);
}

impl Checks {
    fn show(&self) {
        let g = self.guide.borrow().clone();
        let Some(r) = &g.doc.diagnostics else { return };
        let header = &self.header;
        kit::clear(header);
        if r.errors + r.review > 0 {
            header.append(&kit::tone(
                if r.errors > 0 { "danger" } else { "warn" },
                &tr!("guide-diag-issues", errors = r.errors, review = r.review),
            ));
        }
        if r.passed + r.matched_http > 0 || r.translation_files == 0 {
            header.append(&kit::strong(&tr!(
                "guide-diag-count",
                messages = r.passed,
                web = r.matched_http
            )));
        }
        if r.translation_files > 0 {
            header.append(&kit::strong(&tr!(
                "guide-diag-translationcount",
                files = r.translation_files,
                count = r.translation_messages
            )));
        }
        header.append(&kit::hint(&tr!("guide-diag-note")));
        let unseen = r.receiver_methods - r.observed_methods;
        for (b, label, count) in [
            (&self.unseen, "guide-diag-unobserved", unseen),
            (&self.draft, "guide-diag-draft", r.draft_gap_count),
        ] {
            b.set_visible(count > 0);
            if count <= 0 {
                b.set_active(false);
            }
            b.set_label(&tr!(label, count = count));
        }
        header.append(&self.filters);
        if r.truncated
            || unseen > r.unobserved.len() as i32
            || r.draft_gap_count > r.draft_gaps.len() as i32
            || g.doc.coverage.limited
            || g.doc.groups.iter().any(|x| x.affected_limited)
        {
            header.append(&kit::tone("warn", &tr!("guide-diag-limited")));
        }
        let mut all = r.entries.clone();
        let mut seen = HashSet::new();
        for l in g.doc.links.iter().filter(|l| l.kind == "http") {
            if seen.insert((&l.file, l.line, &l.label)) {
                let site = |file: &String, line: i32| GuideSite {
                    file: file.clone(),
                    line,
                };
                all.push(GuideCheck {
                    code: "matched".into(),
                    subject: l.label.clone(),
                    at: site(&l.file, l.line),
                    handler: Some(site(&l.target_file, l.target_line)),
                    ..Default::default()
                });
            }
        }
        all.extend(r.unobserved.iter().chain(&r.draft_gaps).cloned());
        *self.all.borrow_mut() = Rc::new(all);
        self.filter();
    }
    fn filter(&self) {
        kit::clear(&self.list);
        let g = self.guide.borrow().clone();
        let Some(r) = &g.doc.diagnostics else { return };
        let query = self.search.text().trim().to_owned();
        let all = if self.unseen.is_active() {
            Rc::new(r.unobserved.clone())
        } else if self.draft.is_active() {
            Rc::new(r.draft_gaps.clone())
        } else {
            self.all.borrow().clone()
        };
        let found: Vec<usize> = (0..all.len()).filter(|&n| all[n].matches(&query)).collect();
        if found.is_empty() && (!query.is_empty() || r.translation_files <= 0) {
            self.list
                .append(&kit::hint(&tr!(if self.all.borrow().is_empty() {
                    "guide-diag-none"
                } else {
                    "guide-diag-empty"
                })));
        }
        let over = self.dialog.clone();
        evidence::pages(
            &self.list,
            found,
            10,
            Rc::new(move |n| line(&all, n, &over)),
        );
    }
    /// Reads the code again. What was chosen is let go when the parts are no longer the same.
    async fn again(&self) -> bool {
        let read = engine::guide(&self.map).await;
        let a = app();
        let before = self.guide.borrow().clone();
        if self.closed.get() {
            return false;
        }
        let close = || {
            if let Some(d) = self.dialog.upgrade() {
                d.force_close();
            }
        };
        if !super::still(&self.map, &before) {
            close();
            return false;
        }
        let page = &a.pages().guide;
        let next = match read {
            Ok(next) => next,
            Err(why) => {
                *self.all.borrow_mut() = Default::default();
                kit::clear(&self.list);
                kit::clear(&self.header);
                self.header
                    .append(&kit::tone("warn", &tr!("guide-unavailable")));
                self.header.append(&kit::code(&why, true));
                return false;
            }
        };
        if next.doc.diagnostics.is_none() || next.doc.revision != before.doc.revision {
            page.lock();
            self.map.features.borrow_mut().take();
            *page.failed.borrow_mut() = Some((self.map.serial, tr!("guide-stale")));
            close();
            a.refresh();
            return false;
        }
        let parts = |g: &Guide| {
            g.doc
                .groups
                .iter()
                .map(|x| (x.id.clone(), x.files.clone()))
                .collect::<Vec<_>>()
        };
        let same = parts(&next) == parts(&before);
        if !same && !page.chosen.borrow().is_empty() {
            page.chosen.borrow_mut().clear();
            page.show.set(Shown::All);
        }
        let next = Rc::new(next);
        *self.map.features.borrow_mut() = Some(next.clone());
        page.seen.set(Rc::as_ptr(&next));
        *self.guide.borrow_mut() = next;
        a.refresh();
        self.show();
        if !same {
            self.header
                .append(&kit::tone("warn", &tr!("guide-diag-changed")));
        }
        true
    }
}

fn line(
    all: &Rc<Vec<GuideCheck>>,
    n: usize,
    over: &gtk::glib::WeakRef<adw::Dialog>,
) -> gtk::Widget {
    let e = &all[n];
    let file = Path::new(&e.at.file);
    let last = |p: Option<&std::ffi::OsStr>| {
        p.map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let own = last(file.file_name());
    let mut name = e.subject.clone();
    if name.is_empty() {
        let folder = last(file.parent().and_then(Path::file_name));
        name = if folder.is_empty() {
            own.clone()
        } else {
            format!("{folder}/{own}")
        };
    }
    if let Some(caller) = &e.caller {
        name += &format!(" · {caller}");
    }
    if e.is_translation() && !e.subject.is_empty() {
        name += &format!(" · {own}");
    }
    if e.is_translation() && e.at.line > 0 {
        name += &format!(" · {}", e.at.line);
    }
    let tone = match e.code.as_str() {
        "matched" => "success",
        "noDesktopCall" | "withoutFunctions" | "unreached" | "notIndexed" => "neutral",
        "unknownMethod"
        | "missingFields"
        | "rejectedFields"
        | "typeMismatch"
        | "invalidTranslation"
        | "duplicateTranslation" => "danger",
        _ => "warn",
    };
    let reason = if e.methods.is_empty() {
        tr!(format!("guide-diag-{}", e.code.to_lowercase()))
    } else {
        let mut methods = e.methods.clone();
        let mut seen = HashSet::new();
        methods.retain(|m| seen.insert(m.clone()));
        tr!("guide-diag-methodmismatch", methods = joined(&methods))
    };
    let words = col![3; kit::strong(&name), kit::tone(tone, &reason)];
    words.set_hexpand(true);
    for t in &e.types {
        let kind = |k: &str| tr!(format!("guide-type-{k}"));
        words.append(&kit::hint(&tr!(
            "guide-diag-types",
            field = t.field.as_str(),
            expected = kind(&t.expected),
            actual = kind(&t.actual)
        )));
    }
    let keys = |of: &[String], words_for: &str, vars: &str| {
        (!of.is_empty()).then(|| {
            kit::hint(&tr!(
                if e.is_translation() { vars } else { words_for },
                keys = joined(of)
            ))
        })
    };
    for l in [
        keys(&e.missing, "guide-diag-missing", "guide-diag-varmissing"),
        keys(&e.extra, "guide-diag-extra", "guide-diag-varextra"),
    ]
    .into_iter()
    .flatten()
    {
        words.append(&l);
    }
    let (rows, over) = (all.clone(), over.clone());
    let fold = kit::disclosure(&name, move || places(&rows[n], &over));
    fold.set_label_widget(Some(&words));
    fold.update_property(&[gtk::accessible::Property::Label(&format!(
        "{name} · {reason}"
    ))]);
    fold.upcast()
}
fn places(e: &GuideCheck, over: &gtk::glib::WeakRef<adw::Dialog>) -> gtk::Widget {
    let b = col![6];
    let place = |key: &str, site: &GuideSite, method: Option<&String>| {
        if site.line <= 0 {
            b.append(&kit::mono(&site.file).selectable());
            return;
        }
        let what = tr!(key) + &method.map_or(String::new(), |m| format!(" · {m}"));
        let open = evidence::place(
            &format!("{} · {}", site.file, site.line),
            &site.file,
            site.line,
            over,
        );
        open.set_halign(Align::Start);
        b.append(&col![2; kit::hint(&what), open]);
    };
    let words = e.is_translation();
    let silent = matches!(e.code.as_str(), "noDesktopCall" | "noSender");
    place(
        if words {
            "guide-diag-translation"
        } else if silent {
            "guide-diag-receiver"
        } else {
            "guide-diag-source"
        },
        &e.at,
        None,
    );
    let receiver = if words {
        "guide-diag-reference"
    } else if e.code == "replyId" {
        "guide-diag-reply"
    } else {
        "guide-diag-receiver"
    };
    for (key, site) in [
        (receiver, &e.receiver),
        ("guide-diag-schema", &e.schema),
        ("guide-diag-handler", &e.handler),
    ] {
        if let Some(site) = site {
            place(key, site, None);
        }
    }
    for (n, site) in e.candidates.iter().enumerate() {
        place("guide-diag-candidate", site, e.methods.get(n));
    }
    b.upcast()
}
