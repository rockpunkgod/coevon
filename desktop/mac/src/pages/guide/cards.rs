//! One part of the project as a card: what it is, what it leads to, and whether an agent may change it.

use super::{evidence, go};
use crate::app::app;
use crate::model::guide::{Guide, GuideGroup};
use crate::model::map::MapData;
use crate::tr;
use crate::tr::joined;
use crate::ui::kit;
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{col, wrap};
use std::collections::HashSet;
use std::rc::Rc;

/// Nine parts a column: eight for the card and one for the arrow before the next.
pub fn line(
    d: &Rc<MapData>,
    g: &Rc<Guide>,
    state: &[(usize, bool, bool)],
    across: usize,
    context: Option<&HashSet<usize>>,
) -> View {
    let grid = Grid::new();
    grid.set_column_homogeneous(true);
    // The cards push their buttons down to the end of the line, not of the page.
    grid.set_vexpand(false);
    for (n, &(i, on, blocked)) in state.iter().enumerate() {
        let at = n as i32 * 9;
        // A column with nothing in it would not keep its width.
        if n > 0 && !g.next(state[n - 1].0).contains(&i) {
            grid.attach(&kit::space(), at - 1, 0, 1, 1);
        } else if n > 0 {
            let arrow = kit::quiet_icon("chevron.right", 16);
            arrow.set_valign(Align::Center);
            kit::tip(
                &arrow,
                &format!("{} → {}", g.name(state[n - 1].0), g.name(i)),
            );
            grid.attach(&arrow, at - 1, 0, 1, 1);
        }
        grid.attach(
            &card(d, g, i, on, blocked, state.get(n + 1).map(|s| s.0), context),
            at,
            0,
            8,
            1,
        );
    }
    // The last line is as wide as the others.
    for n in state.len()..across {
        for at in 0..9 {
            grid.attach(&kit::space(), n as i32 * 9 - 1 + at, 0, 1, 1);
        }
    }
    grid.upcast()
}

fn symbol(g: &GuideGroup) -> &'static str {
    match g.topic.as_str() {
        "order" => "list.bullet",
        "cart" | "checkout" => "shippingbox",
        "payment" => "creditcard",
        "refund" => "arrow.uturn.backward",
        "email" => "envelope",
        "profile" | "login" => "person.crop.circle",
        "settings" => "gearshape",
        "search" => "magnifyingglass",
        _ if !g.page().is_empty() => "globe",
        "database" => "cylinder.split.1x2",
        _ => "puzzlepiece.extension",
    }
}
fn two_lines(l: Label) -> Label {
    l.set_lines(2);
    l.set_cut(true);
    l
}

fn card(
    d: &Rc<MapData>,
    g: &Rc<Guide>,
    i: usize,
    on: bool,
    blocked: bool,
    neighbour: Option<usize>,
    context: Option<&HashSet<usize>>,
) -> View {
    let x = &g.doc.groups[i];
    let read_only = x.files.is_empty();
    let (word, tone, does) = match (read_only, blocked, on) {
        (true, ..) => ("guide-readonly", "", "guide-readonly"),
        (_, true, true) => ("guide-pending", "warn", "guide-unpick"),
        (_, _, true) => ("guide-green", "success", "guide-lock"),
        _ => ("guide-red", "danger", "guide-unlock"),
    };
    let name = g.name(i);
    let allow = ToggleButton::new();
    allow.set_child(Some(&kit::pill(tone, &tr!(word))));
    allow.add_class("flat");
    allow.add_class("bare");
    allow.set_active(on);
    allow.set_sensitive(!read_only);
    kit::name(&allow, &format!("{name} · {}", tr!(word)));
    kit::tip(&allow, &tr!(does));
    allow.connect_clicked(move |b| app().pages().guide.toggle(i, b.is_active()));

    let icon = kit::quiet_icon(symbol(x), 20);
    icon.set_halign(Align::Start);
    let title = two_lines(kit::strong(&name));
    kit::tip(
        &title,
        &if name == x.name {
            name.clone()
        } else {
            format!("{name}\n{}", x.name)
        },
    );
    let purpose = if x.automatic() {
        None
    } else {
        x.ids
            .iter()
            .map(|id| d.title(id))
            .find(|s| !s.is_empty() && *s != x.name && *s != x.title())
    };
    let label = purpose.unwrap_or_else(|| g.description(i, context));
    let about = (!label.is_empty() && label != name).then(|| {
        let l = two_lines(kit::hint(&label));
        kit::tip(&l, &label);
        l
    });
    let low = label.to_lowercase();
    let mut more: Vec<String> = Vec::new();
    for n in g
        .next(i)
        .into_iter()
        .filter(|n| Some(*n) != neighbour && context.is_none_or(|c| c.contains(n)))
    {
        let n = g.name(n);
        if !low.contains(&n.to_lowercase()) && !more.contains(&n) && more.len() < 2 {
            more.push(n);
        }
    }
    let leads = (!more.is_empty()).then(|| {
        let words = format!("→ {}", joined(&more));
        let l = two_lines(kit::hint(&words));
        kit::tip(&l, &words);
        l
    });

    let mapped = x.read_only_file.is_none();
    let show = {
        let (d, g) = (d.clone(), g.clone());
        move || evidence::show(&d, &g, i)
    };
    let inspect = kit::ghost("magnifyingglass", &tr!("guide-details"), {
        let (show, drill) = (show.clone(), x.drill().to_owned());
        move || {
            if mapped {
                let a = app();
                a.go_to("graph");
                a.pages().graph.drill.enter(&drill);
            } else {
                show();
            }
        }
    });
    let second = if mapped {
        kit::icon_button("arrow.up.forward.square", &tr!("guide-evidence"), show)
    } else {
        let (d, g) = (d.clone(), g.clone());
        kit::icon_button("plus", &tr!("guide-pin"), move || {
            let (d, g) = (d.clone(), g.clone());
            go(async move { evidence::add_feature(&d, &g, i).await });
        })
    };
    second.set_visible(!x.evidence_only);
    let foot = wrap![inspect, second];
    foot.set_valign(Align::End);
    foot.set_vexpand(true);
    let c = kit::card(&col![8; kit::split(&icon, &allow), title, about, leads, foot]);
    c.add_class("part");
    if on {
        c.add_class(if blocked { "part-held" } else { "part-free" });
    }
    c.upcast()
}
