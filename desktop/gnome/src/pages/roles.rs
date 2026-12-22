//! Who does each part's work and who reviews it, for everything dispatched from now on.

use crate::app::app;
use crate::json::Take;
use crate::model::host_types::{ProjectRole, RoleSetting, RolesView};
use crate::ui::kit::{self, go};
use crate::{col, tr, wrap};
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;

const AGENTS: [&str; 3] = ["codex", "claude", "gemini"];
const REVIEWERS: [&str; 4] = ["manual", "codex", "claude", "gemini"];
const EFFORTS: [&str; 5] = ["", "low", "medium", "high", "xhigh"];

type Values = Rc<Vec<(ProjectRole, RefCell<RoleSetting>)>>;

pub fn show() {
    go(async {
        let a = app();
        let Some(view) = a.call("roles", Value::Null).await.map(RolesView::take) else {
            return;
        };
        let roles: Values = Rc::new(
            view.roles
                .iter()
                .map(|r| (r.clone(), RefCell::new(r.value.clone())))
                .collect(),
        );
        let p = kit::Panel::new(&tr!("menu-roles"), 620);
        let problem = kit::tone("danger", "");
        problem.set_visible(false);
        p.body.append(&problem);
        p.body
            .append(&kit::hint(&tr!("team-new-dispatches-use-these")));
        for i in 0..roles.len() {
            let card = kit::card(&col![0]);
            build(&card, &roles, i);
            p.body.append(&card);
        }
        let saved: Rc<serde_json::Map<String, Value>> = Rc::new(
            view.saved
                .iter()
                .map(|(id, s)| (id.clone(), s.json()))
                .collect(),
        );
        let own = p.clone();
        p.button(&kit::secondary("", &tr!("group-cancel"), {
            let p = p.clone();
            move || p.close()
        }));
        p.button(&kit::primary_slow("", &tr!("assembly-save"), move || {
            let values: serde_json::Map<String, Value> = roles
                .iter()
                .map(|(r, v)| (r.id.clone(), v.borrow().json()))
                .collect();
            let (what, p, problem) = (
                json!({ "values": values, "saved": *saved }),
                own.clone(),
                problem.clone(),
            );
            async move {
                match app().host.call("saveRoles", what).await {
                    Ok(_) => {
                        p.close();
                        true
                    }
                    Err(e) => {
                        problem.set_text(&e);
                        problem.set_visible(true);
                        kit::into_view(&problem);
                        false
                    }
                }
            }
        }));
        a.present(&p.dialog);
    });
}
fn build(card: &gtk::Box, all: &Values, i: usize) {
    kit::clear(card);
    let (role, value) = &all[i];
    let v = value.borrow().clone();
    // Changes this role, and draws it again when other fields follow from it.
    let set = |change: fn(&mut RoleSetting, String), again: bool| {
        let (card, all) = (card.downgrade(), all.clone());
        move |words: String| {
            change(&mut all[i].1.borrow_mut(), words);
            if let Some(card) = card.upgrade().filter(|_| again) {
                let all = all.clone();
                kit::later(move || build(&card, &all, i));
            }
        }
    };
    let choice =
        |label: &str, now: &str, options: Vec<(String, String)>, act: Box<dyn Fn(String)>| {
            let mut options = options;
            if options.iter().all(|o| o.0 != now) {
                options.push((now.into(), now.into()));
            }
            let d = kit::choice(&options, now, act);
            let f = kit::field(&tr!(label), &d);
            d.update_property(&[gtk::accessible::Property::Label(&format!(
                "{} {}",
                role.name,
                tr!(label)
            ))]);
            f
        };
    let text = |label: &str, now: &str, act: Box<dyn Fn(String)>| {
        let e = kit::entry(now, "");
        e.set_width_chars(18);
        let f = kit::field(&tr!(label), &e);
        e.update_property(&[gtk::accessible::Property::Label(&format!(
            "{} {}",
            role.name,
            tr!(label)
        ))]);
        e.connect_changed(move |e| act(e.text().trim().into()));
        f
    };
    let named = |ids: &[&str]| {
        ids.iter()
            .map(|id| {
                (
                    (*id).to_owned(),
                    if *id == "manual" {
                        tr!("review-method-manual")
                    } else {
                        kit::provider(id)
                    },
                )
            })
            .collect::<Vec<_>>()
    };
    let efforts = || {
        EFFORTS
            .map(|e| {
                (
                    e.to_owned(),
                    if e.is_empty() {
                        tr!("tasks-model-default")
                    } else {
                        kit::effort_name(e)
                    },
                )
            })
            .to_vec()
    };
    let mut who: Vec<(String, String)> = all
        .iter()
        .map(|r| (r.0.id.clone(), r.0.name.clone()))
        .collect();
    who.push(("human".into(), tr!("review-you")));

    let reset = kit::ghost("edit-undo-symbolic", &tr!("team-restore-default"), {
        let (card, all) = (card.downgrade(), all.clone());
        move || {
            *all[i].1.borrow_mut() = all[i].0.default.clone();
            if let Some(card) = card.upgrade() {
                let all = all.clone();
                kit::later(move || build(&card, &all, i));
            }
        }
    });
    kit::tip(&reset, &tr!("team-go-back-map-s"));
    reset.update_property(&[gtk::accessible::Property::Label(&tr!(
        "team-restore-default-2",
        name = role.name.as_str()
    ))]);
    let head = col![4; kit::strong(&role.name), role.duty.as_deref().filter(|d| !d.is_empty()).map(|d| {
        let l = kit::hint(d);
        l.set_max_width_chars(48);
        l
    })];
    let by_agent = v.review_agent != "manual";
    let fields = wrap![
        // A model name belongs to one client, so changing the client clears it.
        choice(
            "review-implementing-agent",
            &v.provider,
            named(&AGENTS),
            Box::new(set(
                |v, x| {
                    v.provider = x;
                    v.model.clear();
                    v.effort.clear();
                },
                true
            ))
        ),
        text(
            "chat-model",
            &v.model,
            Box::new(set(|v, x| v.model = x, false))
        ),
        choice(
            "tasks-reasoning-effort",
            &v.effort,
            efforts(),
            Box::new(set(|v, x| v.effort = x, false))
        ),
        choice(
            "review-how-s-reviewed",
            &v.review_agent,
            named(&REVIEWERS),
            Box::new(set(
                |v, x| {
                    v.review_agent = x;
                    v.review_model.clear();
                    v.review_effort.clear();
                },
                true
            ))
        ),
        choice(
            "review-who-reviews",
            &v.reviewer,
            who,
            Box::new(set(|v, x| v.reviewer = x, false))
        ),
        by_agent.then(|| text(
            "review-review-model",
            &v.review_model,
            Box::new(set(|v, x| v.review_model = x, false))
        )),
        by_agent.then(|| choice(
            "review-review-effort",
            &v.review_effort,
            efforts(),
            Box::new(set(|v, x| v.review_effort = x, false))
        ))
    ];
    card.append(&col![12; kit::split(&head, &reset), fields]);
}
