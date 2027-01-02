//! The interface modules by group, what they are wired to, and the evidence kept on each; and the pins as a table.

use super::list::{self, Row, Rows, badge, hops, preview_badge};
use crate::app::app;
use crate::engine::{self, NewModule};
use crate::graph::module_icon;
use crate::json::word;
use crate::model::activity;
use crate::model::map::{MapData, Module};
use crate::model::same_path;
use crate::tr::{joined, kind_label};
use crate::ui::canvas::icon_name;
use crate::ui::keyed::{Keyed, item};
use crate::ui::kit::{self, LabelExt, Panel, go};
use crate::ui::runs;
use crate::{col, row, tr, version};
use adw::prelude::*;
use gtk::{Align, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub struct Modules {
    pub root: gtk::Widget,
    rows: Rc<Rows>,
    bar: Keyed,
    body: gtk::Stack,
    pins: Keyed,
    none: Keyed,
    evidence: Keyed,
    on_pins: Cell<bool>,
    sort: Cell<(&'static str, bool)>,
}

fn get(v: &crate::json::Map<serde_json::Value>, key: &str) -> String {
    v.get(key).map(word).unwrap_or_default()
}
fn facts(d: &MapData, m: &Module) -> String {
    let mut out = Vec::new();
    if !m.pins.is_empty() {
        out.push(tr!("modules-text-2", count = m.pins.len()));
    }
    if !m.irq.is_empty() {
        out.push(tr!(
            "modules-interrupts",
            join = joined(m.irq.iter().map(|q| format!(
                "{} {}",
                get(q, "name"),
                get(q, "priority")
            )))
        ));
    }
    if !m.dma.is_empty() {
        out.push(tr!(
            "modules-dma",
            join = joined(
                m.dma
                    .iter()
                    .map(|x| get(x, "stream"))
                    .filter(|s| !s.is_empty())
            )
        ));
    }
    if !m.via.is_empty() {
        out.push(tr!(
            "modules-via",
            join = joined(m.via.iter().map(|v| d.title(v)))
        ));
    }
    if !m.config.is_empty() && out.len() < 2 {
        let some: Vec<String> = m
            .config
            .iter()
            .take(3)
            .map(|(k, v)| format!("{k}={}", word(v)))
            .collect();
        out.push(some.join(&tr!("assembly-warning-sep")));
    }
    out.join(" · ")
}
fn used_by(d: &MapData, id: &str) -> String {
    let users = d.users_of(id);
    if users.is_empty() {
        return tr!("layout-used-by-no-step");
    }
    let more = if users.len() > 4 {
        tr!("main-others")
    } else {
        String::new()
    };
    tr!(
        "modules-text-3",
        count = users.len(),
        join = joined(users.iter().take(4).map(|u| &u.0)),
        users = more
    )
}
fn body(d: &MapData, m: &Module, kept: &str) -> gtk::Widget {
    let pic = kit::icon(icon_name(module_icon(m)));
    pic.set_pixel_size(20);
    pic.add_css_class("accent");
    pic.set_valign(Align::Start);
    kit::margins(&pic, 2, 0, 0);
    let kind = kit::hint(&kind_label(&m.kind));
    kind.set_valign(Align::Baseline);
    let some = |s: String| (!s.is_empty()).then_some(s);
    let words = col![4;
    row![8; kit::strong(&m.name).one_line(), kind],
    some(m.what.clone()).map(|w| {
        let l = kit::hint(&w);
        l.set_lines(2);
        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
        l
    }),
    some(facts(d, m)).map(|f| kit::hint(&f).one_line()),
    some(kept.into()).map(|e| {
        let pic = kit::icon("mail-attachment-symbolic");
        pic.set_pixel_size(12);
        pic.add_css_class("accent");
        let b = row![6; pic, kit::tone("accent", &e).one_line()];
        kit::tip(&b, &tr!("modules-evidence-tip"));
        b
    })];
    words.set_hexpand(true);
    let used = kit::hint(&used_by(d, &m.id));
    used.set_max_width_chars(36);
    let side = crate::wrap![
        preview_badge(&m.id).inspect(|b| b.add_css_class("ringed")),
        used,
        hops(&m.id).map(|h| badge("accent", None, &h, ""))
    ];
    side.set_valign(Align::Start);
    let all = kit::split(&row![12; pic, words], &side);
    all.add_css_class("row-body");
    all.upcast()
}
/// PA2 comes before PA10.
fn pin_key(pin: &str) -> String {
    let rest = pin
        .strip_prefix('P')
        .filter(|r| r.starts_with(|c: char| c.is_ascii_uppercase()));
    let Some(rest) = rest else { return pin.into() };
    let digits: String = rest[1..].chars().take_while(char::is_ascii_digit).collect();
    match digits.parse::<u32>() {
        Ok(n) => format!("{}{n:03}", &rest[..1]),
        Err(_) => pin.into(),
    }
}

impl Modules {
    pub fn new() -> Self {
        let rows = Rows::new();
        let (bar, pins, none, evidence) =
            (Keyed::new(0), Keyed::new(0), Keyed::new(0), Keyed::new(0));
        kit::margins(&pins.root, 0, 18, 16);
        none.root.set_valign(Align::Center);
        let body = gtk::Stack::new();
        body.add_named(&rows.root, Some("rows"));
        body.add_named(&kit::scroll(&pins.root), Some("pins"));
        body.add_named(&none.root, Some("none"));
        body.set_vexpand(true);
        let root = col![0; &bar.root, &body, &evidence.root];
        Modules {
            root: root.upcast(),
            rows,
            bar,
            body,
            pins,
            none,
            evidence,
            on_pins: Cell::new(false),
            sort: Cell::new(("pin", false)),
        }
    }
    fn own() -> impl Fn(&dyn Fn(&Modules)) {
        |act| act(&app().pages().modules)
    }
    pub fn refresh(&self) {
        let Some(d) = app().data() else { return };
        let (some, pins) = (
            !d.modules().is_empty(),
            d.modules().iter().any(|m| !m.pins.is_empty()),
        );
        if !pins {
            self.on_pins.set(false);
        }
        let on_pins = self.on_pins.get();
        self.body.set_visible_child_name(if !some {
            "none"
        } else if on_pins {
            "pins"
        } else {
            "rows"
        });
        self.bar.show(vec![item(
            "bar",
            version!(some, pins, on_pins),
            move || bar(some, pins, on_pins),
        )]);
        self.none.show(if some {
            vec![]
        } else {
            vec![item("none", version!(0), || {
                let add = kit::primary("", &tr!("modules-add-module"), add_dialog);
                kit::empty(
                    "application-x-addon-symbolic",
                    &tr!("modules-none-yet"),
                    &tr!("modules-none-said"),
                    Some(add.upcast()),
                    false,
                )
                .upcast()
            })]
        });

        let looking = activity::view();
        let mut groups: Vec<(String, Vec<&Module>)> = Vec::new();
        for m in d.modules() {
            let name = if m.group.is_empty() {
                tr!("chat-other")
            } else {
                m.group.clone()
            };
            match groups.iter_mut().find(|g| g.0 == name) {
                Some(g) => g.1.push(m),
                None => groups.push((name, vec![m])),
            }
        }
        let mut items = Vec::new();
        for (name, list) in &groups {
            for (i, m) in list.iter().enumerate() {
                let kept = activity::evidence(&d, &m.id);
                let kept = kept.first().map_or(String::new(), |(e, _)| {
                    tr!(
                        "modules-run-evidence-latest",
                        count = kept.len(),
                        formatLabel = runs::format_label(activity::text(&e.data, "format")),
                        time = runs::when(&e.at)
                    )
                });
                let head = (i == 0).then(|| {
                    let count = kit::hint(&tr!("details-text-3", count = list.len()));
                    count.set_valign(Align::Baseline);
                    let h = row![8; kit::title(&kind_label(name)), count];
                    kit::margins(&h, 18, 4, 8);
                    h.upcast()
                });
                let version = version!(
                    list::serial(&d),
                    kept,
                    hops(&m.id),
                    looking.preview.as_ref().is_some_and(|p| p.contains(&m.id)),
                    looking.marks.as_ref().and_then(|k| k.get(&m.id))
                );
                let (d2, own) = (d.clone(), (*m).clone());
                items.push(Row {
                    id: m.id.clone(),
                    name: tr!(
                        "modules-text",
                        name = m.name.as_str(),
                        kind = kind_label(&m.kind)
                    ),
                    head,
                    version,
                    build: Box::new(move || body(&d2, &own, &kept)),
                });
            }
        }
        self.rows.show(items);
        self.show_pins(&d);

        let picked: Vec<String> = app().sel().into_iter().filter(|i| d.is_mod(i)).collect();
        let one = picked
            .first()
            .filter(|_| picked.len() == 1 && !on_pins)
            .cloned();
        self.evidence.show(
            one.into_iter()
                .map(|id| {
                    let own = d.clone();
                    item(format!("evidence {id}"), version!(d.path), move || {
                        evidence_panel(&own, &id)
                    })
                })
                .collect(),
        );
    }
    fn show_pins(&self, d: &Rc<MapData>) {
        let (key, down) = self.sort.get();
        let sel = app().sel();
        let mut rows: Vec<[String; 5]> = d
            .modules()
            .iter()
            .flat_map(|m| {
                m.pins.iter().map(|p| {
                    [
                        get(p, "pin"),
                        get(p, "signal"),
                        get(p, "mode"),
                        m.name.clone(),
                        m.id.clone(),
                    ]
                })
            })
            .collect();
        let by = |r: &[String; 5]| match key {
            "signal" => r[1].clone(),
            "mode" => r[2].clone(),
            "module" => r[3].clone(),
            _ => pin_key(&r[0]),
        };
        rows.sort_by(|a, b| {
            let first = by(a).cmp(&by(b));
            if down { first.reverse() } else { first }
                .then_with(|| pin_key(&a[0]).cmp(&pin_key(&b[0])))
        });
        if !self.on_pins.get() {
            return;
        }
        self.pins.show(vec![item(
            "table",
            version!(d.serial, key, down, sel),
            move || {
                let g = gtk::Grid::new();
                g.set_column_spacing(24);
                g.add_css_class("table");
                for (i, (id, word)) in [
                    ("pin", "modules-pin"),
                    ("signal", "modules-signal"),
                    ("mode", "modules-mode"),
                    ("module", "modules-module"),
                ]
                .into_iter()
                .enumerate()
                {
                    let b = kit::link(&tr!(word), move || {
                        Self::own()(&|m| {
                            let (was, down) = m.sort.get();
                            m.sort.set((id, was == id && !down));
                            app().refresh();
                        })
                    });
                    if id == key {
                        let l = gtk::Label::new(Some(&format!(
                            "{} {}",
                            tr!(word),
                            if down { "↓" } else { "↑" }
                        )));
                        b.set_child(Some(&l));
                    }
                    b.add_css_class("heading");
                    g.attach(&b, i as i32, 0, 1, 1);
                }
                for (at, r) in rows.into_iter().enumerate() {
                    let id = r[4].clone();
                    let line = gtk::Button::new();
                    line.add_css_class("flat");
                    line.set_child(Some(&kit::strong(&r[0])));
                    line.update_property(&[gtk::accessible::Property::Label(&format!(
                        "{} {}",
                        r[0], r[1]
                    ))]);
                    if sel.contains(&id) {
                        line.add_css_class("picked");
                    }
                    line.connect_clicked(move |_| app().select(vec![id.clone()], Some(&id)));
                    g.attach(&line, 0, at as i32 + 1, 1, 1);
                    for (i, l) in [
                        kit::text(&r[1]),
                        kit::hint(&r[2]),
                        kit::tone("accent", &r[3]),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let id = r[4].clone();
                        let l = l.one_line();
                        kit::on_click(&l, move |_, _| app().select(vec![id.clone()], Some(&id)));
                        g.attach(&l, i as i32 + 1, at as i32 + 1, 1, 1);
                    }
                }
                g.upcast()
            },
        )]);
    }
    pub fn reveal(&self, id: &str) {
        self.on_pins.set(false);
        self.refresh();
        self.rows.reveal(id);
    }
    pub fn focus(&self) {
        if app().data().is_some_and(|d| !d.modules().is_empty()) && !self.on_pins.get() {
            self.rows.focus();
        } else {
            self.root.child_focus(gtk::DirectionType::TabForward);
        }
    }
}

fn bar(some: bool, pins: bool, on_pins: bool) -> gtk::Widget {
    let tab = |on: bool, word: &str| {
        let b = gtk::ToggleButton::with_label(&tr!(word));
        b.set_active(on == on_pins);
        b
    };
    let (modules, table) = (tab(false, "modules-tab"), tab(true, "modules-pins-tab"));
    table.set_group(Some(&modules));
    table.connect_toggled(|b| {
        let on = b.is_active();
        app().pages().modules.on_pins.set(on);
        app().refresh();
    });
    let tabs = row![0; modules, table];
    tabs.add_css_class("linked");
    tabs.set_visible(pins);
    let attach = kit::ghost(
        "mail-attachment-symbolic",
        &tr!("modules-attach-evidence"),
        attach_dialog,
    );
    kit::tip(&attach, &tr!("modules-attach-evidence-tip"));
    let add = kit::ghost("list-add-symbolic", &tr!("modules-add-module"), add_dialog);
    kit::tip(&add, &tr!("modules-add-module-tip"));
    let b = kit::split(&tabs, &row![4; attach, add]);
    tabs.set_halign(Align::Start);
    b.last_child().inspect(|c| c.set_visible(some && !on_pins));
    b.set_visible(some);
    kit::margins(&b, 6, 18, 4);
    b.upcast()
}

/// The evidence kept on a module, kept up to date while it is on screen.
fn kept(id: &str) -> gtk::Box {
    let list = Rc::new(Keyed::new(0));
    let fill = {
        let (list, id) = (Rc::downgrade(&list), id.to_owned());
        move || {
            let (Some(list), Some(d)) = (list.upgrade(), app().data()) else {
                return;
            };
            let rows = activity::evidence(&d, &id);
            let version = version!(
                rows.iter()
                    .map(|r| (r.1.as_ref().map(|t| t.id.clone()), r.0.id.clone()))
                    .collect::<Vec<_>>()
            );
            list.show(vec![item("rows", version, move || runs::evidence(&rows))]);
        }
    };
    fill();
    let root = list.root.clone();
    let hold = RefCell::new(Some(list));
    root.connect_destroy(move |_| {
        hold.borrow_mut().take();
    });
    kit::every_second(&root, fill);
    root
}
fn evidence_panel(d: &Rc<MapData>, id: &str) -> gtk::Widget {
    let count = activity::evidence(d, id).len();
    let words = tr!(
        "modules-run-evidence",
        title = d.title(id),
        id = id,
        count = count
    );
    let content = col![12; kept(id), runs::attach_evidence(id)];
    let s = kit::scroll_code(&content, 260);
    s.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    let e = gtk::Expander::new(Some(&words));
    e.set_child(Some(&s));
    e.set_expanded(true);
    let (own, id) = (e.downgrade(), id.to_owned());
    kit::every_second(&e, move || {
        if let (Some(e), Some(d)) = (own.upgrade(), app().data()) {
            let count = activity::evidence(&d, &id).len();
            let words = tr!(
                "modules-run-evidence",
                title = d.title(&id),
                id = id.as_str(),
                count = count
            );
            if e.label().is_none_or(|l| l != words) {
                e.set_label(Some(&words));
            }
        }
    });
    let c = kit::card(&e);
    kit::margins(&c, 4, 18, 12);
    c.upcast()
}
fn attach_dialog() {
    let a = app();
    let Some(d) = a.data() else { return };
    let picked: Vec<String> = a.sel().into_iter().filter(|i| d.is_mod(i)).collect();
    let p = Panel::new(&tr!("modules-module-run-evidence"), 480);
    match &picked[..] {
        [id] => {
            p.body.append(&kit::text(&tr!(
                "modules-run-evidence-kept-by",
                title = d.title(id),
                id = id.as_str()
            )));
            p.body.append(&kept(id));
            p.body.append(&runs::attach_evidence(id));
        }
        _ => p
            .body
            .append(&kit::text(&tr!("modules-pick-module-in-list"))),
    }
    a.present(&p.dialog);
}

/// Where a code location points, checked before the engine sees it: relative to the map's root and inside it.
fn code_lines(words: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for raw in words.lines() {
        let line = raw.trim().replace('\\', "/");
        if line.is_empty() {
            continue;
        }
        let file = line
            .rsplit_once(':')
            .filter(|p| !p.1.contains('/'))
            .map_or(line.as_str(), |p| p.0);
        let drive =
            line.as_bytes().get(1) == Some(&b':') && line.as_bytes()[0].is_ascii_alphabetic();
        if drive || line.starts_with(['/', '~']) || file.split('/').any(|p| p == "..") {
            return Err(raw.trim().into());
        }
        if !out.contains(&line) {
            out.push(line);
        }
    }
    Ok(out)
}

pub fn add_dialog() {
    let a = app();
    let Some(d) = a.data() else { return };
    let p = Panel::new(&tr!("modules-add-module"), 520);
    let field = |label: &str, hint: &str| {
        let e = kit::entry("", hint);
        p.body.append(&kit::field(&tr!(label), &e));
        e
    };
    let id = field(
        "modules-id-required",
        &tr!("modules-for-example-uart-debug"),
    );
    let name = field(
        "modules-name-required",
        &tr!("modules-for-example-debug-serial"),
    );
    let kind = field(
        "modules-kind-optional",
        &tr!("modules-for-example-serial-port"),
    );
    let mut groups: Vec<&String> = Vec::new();
    for g in d
        .modules()
        .iter()
        .map(|m| &m.group)
        .filter(|g| !g.is_empty())
    {
        if !groups.contains(&g) && groups.len() < 3 {
            groups.push(g);
        }
    }
    let example = if groups.is_empty() {
        tr!("modules-leave-empty-for-other")
    } else {
        tr!("modules-for-example-leave-empty", join = joined(groups))
    };
    let group = field("modules-group-optional", &example);
    let what = kit::Area::new("", &tr!("modules-what-module-offers-who"), 60, 120);
    p.body
        .append(&kit::area_field(&tr!("modules-what-does-optional"), &what));
    let code = kit::Area::new("", "drivers/uart.c\napi/pay.ts:createOrder", 72, 140);
    code.view.set_monospace(true);
    code.view.set_direction(gtk::TextDirection::Ltr);
    p.body.append(&kit::area_field(
        &tr!("panels-code-locations-optional-one"),
        &code,
    ));
    p.body
        .append(&kit::hint(&if d.root.is_empty() || d.root == "." {
            tr!("modules-paths-relative-map-s")
        } else {
            tr!("modules-paths-relative-map-s-2", root = d.root.as_str())
        }));

    let picked: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(
        a.sel().into_iter().filter(|i| d.is_step(i)).collect(),
    ));
    let heading = kit::hint("");
    let count = {
        let (heading, picked) = (heading.clone(), picked.clone());
        move || {
            let n = picked.borrow().len();
            heading.set_text(&if n > 0 {
                tr!("modules-related-steps-optional-picked", count = n)
            } else {
                tr!("modules-related-steps-optional")
            });
        }
    };
    count();
    p.body.append(&heading);
    let steps = col![2];
    for n in d.nodes() {
        let title = if n.title.is_empty() { &n.id } else { &n.title };
        let stage = d
            .stage_of(&n.id)
            .map(|s| s.name.as_str())
            .filter(|s| !s.is_empty());
        let c = gtk::CheckButton::new();
        c.set_child(Some(&col![0; kit::text(title).one_line(), kit::hint(&stage.map_or(n.id.clone(), |s| format!("{s} · {}", n.id))).one_line()]));
        c.update_property(&[gtk::accessible::Property::Label(title)]);
        c.set_active(picked.borrow().contains(&n.id));
        let (picked, id, count) = (picked.clone(), n.id.clone(), count.clone());
        c.connect_toggled(move |c| {
            picked.borrow_mut().retain(|i| *i != id);
            if c.is_active() {
                picked.borrow_mut().push(id.clone());
            }
            count();
        });
        steps.append(&c);
    }
    if steps.first_child().is_none() {
        p.body.append(&kit::hint(&tr!("modules-map-has-no-steps")));
    } else {
        let s = kit::scroll_code(&steps, 220);
        s.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        s.add_css_class("area");
        p.body.append(&s);
    }
    let error = kit::tone("danger", "");
    error.set_visible(false);
    p.body.append(&error);
    let complain = {
        let error = error.clone();
        move |words: &str, at: Option<&gtk::Widget>| {
            error.set_text(words);
            error.set_visible(true);
            app().announce(words);
            match at {
                Some(w) => {
                    w.grab_focus();
                }
                None => kit::into_view(&error),
            }
        }
    };

    let busy = Rc::new(Cell::new(false));
    p.button(&kit::ghost("", &tr!("group-cancel"), {
        let p = p.clone();
        move || {
            p.dialog.close();
        }
    }));
    let add = kit::primary("", &tr!("modules-add"), || {});
    p.button(&add);
    p.dialog.set_default_widget(Some(&add));
    for e in [&id, &name, &kind, &group] {
        e.set_activates_default(true);
    }
    let own = p.clone();
    add.connect_clicked(move |add| {
        if busy.get() {
            return;
        }
        let Some(now) = app().data().filter(|n| same_path(&n.path, &d.path)) else {
            add.set_sensitive(false);
            return complain(&tr!("modules-map-s-open-has"), None);
        };
        let (own_id, own_name) = (id.text().trim().to_owned(), name.text().trim().to_owned());
        if own_id.is_empty() {
            return complain(&tr!("modules-enter-module-id"), Some(id.upcast_ref()));
        }
        if own_id.contains(char::is_whitespace) {
            return complain(&tr!("modules-module-id-can-t"), Some(id.upcast_ref()));
        }
        if now.has(&own_id) {
            return complain(
                &tr!("modules-map-already-has-module", id = own_id),
                Some(id.upcast_ref()),
            );
        }
        if own_name.is_empty() {
            return complain(&tr!("modules-enter-module-name"), Some(name.upcast_ref()));
        }
        let lines = match code_lines(&code.text()) {
            Ok(l) => l,
            Err(line) => {
                return complain(
                    &tr!("modules-code-locations-must-be", trim = line),
                    Some(code.view.upcast_ref()),
                );
            }
        };
        let module = NewModule {
            id: own_id,
            name: own_name,
            kind: kind.text().trim().into(),
            group: group.text().trim().into(),
            what: what.text().trim().into(),
            code: lines,
            steps: picked.borrow().clone(),
        };
        error.set_visible(false);
        busy.set(true);
        own.body.set_sensitive(false);
        own.dialog.set_can_close(false);
        add.set_sensitive(false);
        add.set_label(&tr!("modules-adding"));
        let (own, busy, add, map, complain) = (
            own.clone(),
            busy.clone(),
            add.clone(),
            d.path.clone(),
            complain.clone(),
        );
        go(async move {
            let done = engine::add_module(&map, &module).await;
            busy.set(false);
            own.body.set_sensitive(true);
            own.dialog.set_can_close(true);
            add.set_sensitive(true);
            add.set_label(&tr!("modules-add"));
            match done {
                Err(e) => complain(&tr!("modules-not-added", message = e), None),
                Ok(()) => {
                    own.close();
                    app().module_added(&map, &module.id).await;
                }
            }
        });
    });
    a.present(&p.dialog);
    glib::idle_add_local_once(move || {
        p.dialog.child_focus(gtk::DirectionType::TabForward);
    });
}
