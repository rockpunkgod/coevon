//! What waits for the person, as rows that lead to where it is decided.

use crate::app::app;
use crate::model::host_types::DecisionItem;
use crate::tr::data;
use crate::ui::kit::{self, LabelExt};
use crate::{col, row, tr};
use adw::prelude::*;

pub fn kind_label(kind: &str) -> String {
    tr!(match kind {
        "task" => "decisions-task",
        "question" => "decisions-agent-question",
        "proposal" => "decisions-map-proposal",
        "requirement" => "decisions-plan",
        "limit" => "decisions-limit-reached",
        _ => "decisions-deal-with",
    })
}
pub fn steps_line(item: &DecisionItem) -> String {
    if item.steps.is_empty() {
        return String::new();
    }
    let d = app().data();
    let names = item.steps.iter().take(4).map(|id| match &d {
        Some(d) if d.has(id) => data(&format!("{id} {}", d.title(id))),
        _ => data(id),
    });
    let more = if item.steps.len() > 4 {
        tr!("decisions-more", count = item.steps.len())
    } else {
        String::new()
    };
    tr!("decisions-involves") + &crate::tr::joined(names) + &more
}
pub fn list(items: &[DecisionItem], opened: impl Fn() + Clone + 'static) -> gtk::Box {
    let b = col![4];
    for i in items {
        let (own, opened) = (i.clone(), opened.clone());
        let steps = steps_line(i);
        let content = col![4;
            row![8; kit::pill(&i.tone, &kind_label(&i.kind)), kit::strong(&i.title).grow()],
            (!i.why.is_empty()).then(|| kit::hint(&i.why)),
            (!steps.is_empty()).then(|| kit::hint(&steps))];
        let button = gtk::Button::new();
        button.set_child(Some(&content));
        button.add_css_class("flat");
        button.add_css_class("row-button");
        button.connect_clicked(move |_| {
            opened();
            app().open_decision(&own);
        });
        b.append(&button);
    }
    b
}
