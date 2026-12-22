//! Questions the person answers before something happens to a task.

use super::{TaskState, now, run, with};
use crate::app::app;
use crate::model::host_types::AcceptanceRow;
use crate::ui::forms::Limits;
use crate::ui::kit::{self, Area, Question};
use crate::{col, tr};
use adw::prelude::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;

/// Signs off. An item every phase called not relevant needs the person's own reason first.
pub fn accept(shown: TaskState) -> impl Future<Output = bool> + 'static {
    async move {
        // The button may have been drawn before the latest verdicts arrived.
        let mut t = now().filter(|n| n.id == shown.id).unwrap_or(shown);
        // The engine signs off exactly the content that was read here, so it is read first when only one phase's changes are.
        if proof(&t).is_none() {
            if !app().ask("taskDiff", Value::Null).await {
                return false;
            }
            t = now().filter(|n| n.id == t.id).unwrap_or(t);
        }
        let proof = proof(&t);
        let open: Vec<AcceptanceRow> = t
            .acceptance
            .iter()
            .flat_map(|a| &a.rows)
            .filter(|r| r.status == "needs_reason")
            .cloned()
            .collect();
        if open.is_empty() {
            return run(
                &t,
                json!({ "action": "accept", "prepare": true, "proof": proof }),
            )
            .await;
        }
        let fields = col![12; kit::hint(&tr!("tasks-every-phase-judged-not"))];
        let boxes: Rc<Vec<(String, Area)>> = Rc::new(
            open.iter()
                .map(|r| {
                    let a = Area::new("", &tr!("tasks-why-item-can-be"), 56, 160);
                    fields.append(&kit::area_field(
                        &tr!("tasks-item-2", key = r.key.as_str(), text = r.text.as_str()),
                        &a,
                    ));
                    (r.key.clone(), a)
                })
                .collect(),
        );
        let q = Question::new(&tr!("tasks-these-items-weren-t"), "", &fields).answer(
            "yes",
            &tr!("tasks-write-reason-sign-off"),
            true,
        );
        q.enable("yes", false);
        for (_, a) in boxes.iter() {
            let (own, q) = (Rc::downgrade(&boxes), q.clone());
            a.on_change(move |_| {
                q.enable(
                    "yes",
                    own.upgrade()
                        .is_some_and(|b| b.iter().all(|b| !b.1.text().trim().is_empty())),
                )
            });
        }
        if q.ask().await != "yes" {
            return false;
        }
        let waivers: Vec<_> = boxes
            .iter()
            .map(|(key, a)| json!({ "key": key, "reason": a.text().trim() }))
            .collect();
        run(
            &t,
            json!({ "action": "accept", "prepare": true, "waivers": waivers, "proof": proof }),
        )
        .await
    }
}
/// Which content the changes and checks on show were read from.
fn proof(t: &TaskState) -> Option<Value> {
    t.acceptance
        .as_ref()?
        .proof
        .as_ref()
        .map(|p| json!({ "revision": p.revision, "snapshot": p.snapshot }))
}
fn stage(t: &TaskState) -> Option<super::StageView> {
    with(|p| p.stage(t).cloned())
}
pub async fn retry(t: TaskState) {
    let key = format!("{}|retry", super::subject(&t));
    let reason = Area::new(
        &with(|p| p.reasons.borrow().get(&key).cloned()).unwrap_or_default(),
        &tr!("tasks-say-what-needs-change"),
        96,
        240,
    );
    // The boxes start at the limits this round had, so the person sees them before changing them.
    let before = stage(&t)
        .and_then(|s| s.limits)
        .map_or((None, None), |l| (l.actions, l.minutes));
    let limits = Limits::new(before);
    let q = Question::new(&tr!("tasks-send-back-start-new-2"), &tr!("tasks-worktree-its-changes-are"),
        &col![12; kit::area_field(&tr!("tasks-why-start-new-round"), &reason), kit::hint(&tr!("tasks-limits-for-new-round")), &limits.root])
        .answer("yes", &tr!("tasks-new-round"), true);
    q.enable("yes", !reason.text().trim().is_empty());
    let own = q.clone();
    reason.on_change(move |words| {
        own.enable("yes", !words.trim().is_empty());
        with(|p| p.reasons.borrow_mut().insert(key.clone(), words));
    });
    if q.ask().await != "yes" {
        return;
    }
    let after = limits.read();
    let mut what = json!({ "action": "retry", "reason": reason.text().trim() });
    // Unchanged limits are left out, so the round keeps what it had. Changed ones replace both.
    if after != before {
        what["limits"] = Limits::body(after);
    }
    run(&t, what).await;
}
pub async fn handoff(t: TaskState) {
    let Some(s) = stage(&t) else { return };
    let agent = Rc::new(RefCell::new(s.provider.clone()));
    let effort = Rc::new(RefCell::new(s.effort.clone()));
    let model = kit::entry(&s.model, "");
    let reason = Area::new("", "", 80, 200);
    let agents = ["codex", "claude", "gemini"]
        .map(|a| (a.to_owned(), kit::provider(a)))
        .to_vec();
    let efforts = ["", "low", "medium", "high", "xhigh"]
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
        .to_vec();
    let choose = |label: &str,
                  options: Vec<(String, String)>,
                  held: &Rc<RefCell<String>>,
                  act: Box<dyn Fn(&str)>| {
        let now = held.borrow().clone();
        let own = held.clone();
        let d = kit::choice(&options, &now, move |v| {
            act(&v);
            *own.borrow_mut() = v;
        });
        kit::field(&tr!(label), &d)
    };
    let (own, first) = (model.clone(), s.clone());
    // A new agent needs a model name of its own. Keeping the old one would send it to the wrong client.
    let agent_field = choose(
        "tasks-agent-hand-over",
        agents,
        &agent,
        Box::new(move |v| {
            if v != first.provider && own.text() == first.model {
                own.set_text("");
            }
        }),
    );
    let effort_field = choose("tasks-reasoning-effort", efforts, &effort, Box::new(|_| {}));
    let q = Question::new(&tr!("tasks-hand-over-phase-2", role = s.role.as_str()), &tr!("tasks-pass-phase-another-agent"),
        &col![12; agent_field, kit::field(&tr!("tasks-model-hand-over"), &model), effort_field, kit::area_field(&tr!("tasks-why-hand-over"), &reason)])
        .answer("yes", &tr!("tasks-confirm-hand-over"), true);
    let check = {
        let (q, model, reason) = (q.clone(), model.clone(), reason.clone());
        move || {
            q.enable(
                "yes",
                !model.text().trim().is_empty() && !reason.text().trim().is_empty(),
            )
        }
    };
    check();
    model.connect_changed({
        let check = check.clone();
        move |_| check()
    });
    reason.on_change(move |_| check());
    if q.ask().await == "yes" {
        let what = json!({ "action": "handoff", "stage": s.id, "agent": *agent.borrow(), "model": model.text().trim(), "effort": *effort.borrow(), "reason": reason.text().trim() });
        run(&t, what).await;
    }
}
pub async fn board(t: TaskState) {
    let (system, reference, raw) = (
        kit::entry("", ""),
        kit::entry("", ""),
        Area::new("", "", 80, 200),
    );
    let q = Question::new(&tr!("tasks-external-tracker-reference-2"), &tr!("tasks-reference-kept-only-on"),
        &col![12; kit::field(&tr!("tasks-tracker-name"), &system), kit::field(&tr!("tasks-task-number-or-link"), &reference),
            kit::area_field(&tr!("tasks-or-paste-reference-json"), &raw)])
        .answer("import", &tr!("tasks-import-json"), false).answer("save", &tr!("tasks-save-reference"), true);
    let check = {
        let (q, system, reference, raw) =
            (q.clone(), system.clone(), reference.clone(), raw.clone());
        move || {
            q.enable(
                "save",
                !system.text().trim().is_empty() && !reference.text().trim().is_empty(),
            );
            q.enable("import", !raw.text().trim().is_empty());
        }
    };
    check();
    for e in [&system, &reference] {
        let check = check.clone();
        e.connect_changed(move |_| check());
    }
    raw.on_change(move |_| check());
    match q.ask().await.as_str() {
        "save" => run(&t, json!({ "action": "link", "system": system.text().trim(), "reference": reference.text().trim() })).await,
        "import" => run(&t, json!({ "action": "importLinks", "raw": raw.text() })).await,
        _ => false,
    };
}
