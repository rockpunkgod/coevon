//! Every agent known to have worked in this workspace, and how it stands.

use crate::app::app;
use crate::json::Take;
use crate::model::host_types::{AgentCard, task_name};
use crate::tr::joined;
use crate::ui::kit::{self, LabelExt, go};
use crate::ui::view::*;
use crate::ui::widgets::*;
use crate::{col, tr, wrap};
use serde_json::Value;

/// The states as the background service names them.
const STATES: [(&str, &str, &str); 5] = [
    ("运行", "accent", "run-running-2"),
    ("等待", "warn", "run-waiting-2"),
    ("完成", "success", "run-done-2"),
    ("失败", "danger", "run-failed"),
    ("未核验", "neutral", "team-unverified"),
];

pub fn show() {
    let p = kit::Panel::new(&tr!("menu-agents"), 560);
    let rows = col![8];
    p.body.append(&rows);
    p.dialog.set_content_height(560);
    app().present(&p.dialog);
    go(async move {
        load(&rows).await;
    });
}
async fn load(rows: &Stack) -> bool {
    let answer = app().host.call("agents", Value::Null).await;
    kit::clear(rows);
    let cards = match answer {
        Ok(v) => Vec::<AgentCard>::take(v),
        Err(e) => {
            rows.append(&kit::tone(
                "danger",
                &tr!("team-couldn-t-read-activity", message = e),
            ));
            return false;
        }
    };
    let counts: Vec<String> = STATES
        .iter()
        .map(|(s, _, words)| {
            format!(
                "{} {}",
                tr!(*words),
                cards.iter().filter(|c| c.state == *s).count()
            )
        })
        .collect();
    let own = rows.downgrade();
    let again = kit::ghost_slow("arrow.clockwise", &tr!("team-refresh"), move || {
        let own = own.clone();
        async move {
            match own.upgrade() {
                Some(rows) => load(&rows).await,
                None => true,
            }
        }
    });
    rows.append(&kit::split(&kit::hint(&counts.join(" · ")), &again));
    if cards.is_empty() {
        rows.append(&kit::hint(&tr!("team-workspace-has-no-agent")));
    }
    for c in &cards {
        rows.append(&card(c));
    }
    true
}
fn card(c: &AgentCard) -> Stack {
    let (tone, state) = STATES
        .iter()
        .find(|s| s.0 == c.state)
        .map_or(("neutral", c.state.clone()), |s| (s.1, tr!(s.2)));
    let task = c
        .task
        .as_deref()
        .filter(|t| !t.is_empty())
        .map(|t| tr!("team-task", of = task_name(t)))
        .unwrap_or_default();
    let place = [task.as_str(), &c.scope, &c.source, &c.time]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let said = |words: &str, line: String| (!words.is_empty()).then(|| kit::hint(&line));
    kit::card(
        &col![8; wrap![kit::strong(&c.who), kit::pill(tone, &state), (!c.role.is_empty()).then(|| kit::role(&c.role, ""))], kit::hint(&place),
        (!c.activity.is_empty()).then(|| kit::text(&c.activity).selectable()),
        (!c.steps.is_empty()).then(|| kit::hint(&(tr!("team-steps") + &joined(&c.steps)))),
        // A configured or self-reported name is not proof of the model that answered.
        kit::hint(&tr!("team-actual-model-can-t")),
        said(&c.reported_model, tr!("team-model-agent-reports", reportedModel = c.reported_model.as_str())),
        said(&c.configured_model, tr!("team-model-configured", configuredModel = c.configured_model.as_str()))],
    )
}
