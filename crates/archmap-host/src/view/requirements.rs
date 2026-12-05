use crate::{
    Session,
    chat::Mode,
    task_info::display,
    task_view::Overview,
    tone::{Tone, phase_tone},
};
use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, HashMap},
};

#[cfg(test)]
mod tests;

// Declaration order is the priority on a shared step, most urgent first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Failed,
    Waiting,
    Working,
    Open,
    Stopped,
    Reverted,
    Done,
}

impl State {
    fn tone(self) -> Tone {
        match self {
            Self::Failed => Tone::Danger,
            Self::Waiting | Self::Stopped => Tone::Warn,
            Self::Working => Tone::Accent,
            Self::Open | Self::Reverted => Tone::Neutral,
            Self::Done => Tone::Success,
        }
    }
}

#[derive(Serialize)]
struct Status {
    state: State,
    text: String,
    tone: Tone,
    #[serde(skip_serializing_if = "Option::is_none")]
    passed: Option<usize>,
    total: usize,
    version: usize,
}

#[derive(Serialize)]
struct Task<'a> {
    task: &'a str,
    version: usize,
    state: &'static str,
    tone: Tone,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<&'a str>,
    #[serde(skip)]
    overview: &'a Overview,
    #[serde(skip)]
    running: bool,
}

#[derive(Default, Serialize)]
struct Requirement<'a> {
    id: &'a str,
    goal: Cow<'a, str>,
    version: usize,
    acceptance: Vec<Cow<'a, str>>,
    steps: BTreeSet<&'a str>,
    tasks: Vec<Task<'a>>,
    #[serde(skip)]
    activity: (Option<DateTime<FixedOffset>>, usize),
}

impl Requirement<'_> {
    fn status(&self) -> Status {
        // Restoring an older chat can leave a later dispatch in the task history.
        let version = if self.tasks.iter().any(|task| task.version == self.version) {
            self.tasks
                .iter()
                .map(|task| task.version)
                .max()
                .unwrap_or(self.version)
        } else {
            self.version
        };
        let tasks: Vec<_> = self
            .tasks
            .iter()
            .filter(|task| task.version == version)
            .collect();
        let total = if tasks.is_empty() {
            self.acceptance.len()
        } else {
            tasks
                .iter()
                .map(|task| task.overview.acceptance.total)
                .sum()
        };
        let counted =
            !tasks.is_empty() && tasks.iter().all(|task| task.overview.acceptance.total > 0);
        let passed = counted.then(|| {
            tasks
                .iter()
                .map(|task| task.overview.acceptance.passed)
                .sum()
        });
        let failed: usize = tasks
            .iter()
            .map(|task| task.overview.acceptance.failed)
            .sum();
        let waiting = tasks
            .iter()
            .filter_map(|task| Some((&task.overview.updated, task.next?)))
            .max_by_key(|(updated, _)| *updated);

        let (state, text) = if tasks.is_empty() {
            (State::Open, format!("第 {version} 版还没派工"))
        } else if failed > 0 {
            (State::Failed, format!("有 {failed} 条没通过"))
        } else if let Some((_, next)) = waiting {
            (State::Waiting, next.to_owned())
        } else if tasks
            .iter()
            .any(|task| task.running && !task.overview.merged && !task.overview.merge_reverted)
        {
            (State::Working, "进行中".to_owned())
        } else if tasks
            .iter()
            .any(|task| task.overview.merged && task.overview.merge_reverted)
        {
            (State::Reverted, format!("第 {version} 版已撤回"))
        } else if tasks
            .iter()
            .all(|task| task.overview.merged && !task.overview.merge_reverted)
            && passed == Some(total)
        {
            (State::Done, format!("第 {version} 版已完成"))
        } else {
            (State::Stopped, format!("第 {version} 版没有做完"))
        };
        Status {
            state,
            text,
            tone: state.tone(),
            passed,
            total,
            version,
        }
    }
}

#[derive(Serialize)]
struct Item<'a> {
    #[serde(flatten)]
    requirement: Requirement<'a>,
    status: Status,
}

fn step_marks<'a>(items: &'a [Item<'_>]) -> BTreeMap<&'a str, Value> {
    let mut steps = BTreeMap::new();
    for item in items {
        for &step in &item.requirement.steps {
            let (best, count) = steps.entry(step).or_insert((item, 0usize));
            *count += 1;
            // Items are already newest first, so an equally urgent mark keeps its place.
            if item.status.state < best.status.state {
                *best = item;
            }
        }
    }
    steps
        .into_iter()
        .map(|(step, (item, count))| {
            let mut mark = json!({"requirement":item.requirement.id, "goal":item.requirement.goal,
            "state":item.status.state, "text":item.status.text, "tone":item.status.tone});
            if count > 1 {
                mark["more"] = json!(count - 1);
            }
            (step, mark)
        })
        .collect()
}

pub(super) fn view(s: &Session) -> Value {
    let mut rows = BTreeMap::new();
    if let Ok(listing) = &s.tasks {
        for card in listing.iter().filter(|c| !c.requirements.is_empty()) {
            let Some(overview) = &card.overview else {
                continue;
            };
            let running = s.work.active(&card.id);
            let next = overview
                .decision
                .as_ref()
                .filter(|_| !running && !overview.merge_reverted)
                .map(|decision| decision.title.as_str());
            let title = super::task_title(s, listing.assigned_steps(&card.id))
                .map(|title| display(&title).into_owned());
            let updated = DateTime::parse_from_rfc3339(&overview.updated).ok();
            for origin in &card.requirements {
                let row = rows
                    .entry(origin.requirement.as_str())
                    .or_insert_with(|| Requirement {
                        id: &origin.requirement,
                        ..Default::default()
                    });
                if row.version < origin.version {
                    row.goal = display(&origin.goal);
                    row.version = origin.version;
                }
                row.activity = row.activity.max((updated, 0));
                row.steps.extend(listing.assigned_steps(&card.id));
                row.tasks.push(Task {
                    task: &card.id,
                    version: origin.version,
                    state: overview.phase,
                    tone: phase_tone(overview.phase),
                    title: title
                        .clone()
                        .unwrap_or_else(|| format!("按第 {} 版派出的任务", origin.version)),
                    next,
                    overview,
                    running,
                });
            }
        }
    }
    let mut latest = HashMap::new();
    for (index, turn, version) in s.prefs.chat.versions() {
        if turn.mode == Mode::Business
            && !turn.failed
            && let Some(plan) = &turn.plan
        {
            latest.insert(turn.requirement.as_str(), (index, turn, version, plan));
        }
    }
    for (id, (index, turn, version, plan)) in latest {
        let row = rows.entry(id).or_insert_with(|| Requirement {
            id,
            ..Default::default()
        });
        row.goal = display(&plan.goal);
        row.version = version;
        row.acceptance = plan.acceptance.iter().map(|a| display(a)).collect();
        row.steps.extend(
            plan.work
                .iter()
                .flat_map(|w| w.targets.iter().map(String::as_str)),
        );
        let completed = turn
            .completed_at
            .as_deref()
            .and_then(|at| DateTime::parse_from_rfc3339(at).ok());
        row.activity = row.activity.max((completed, index));
    }
    let mut items: Vec<_> = rows
        .into_values()
        .map(|requirement| Item {
            status: requirement.status(),
            requirement,
        })
        .collect();
    items.sort_by_key(|item| std::cmp::Reverse(item.requirement.activity));
    let steps = step_marks(&items);
    let mut view = json!({"items":items});
    if !steps.is_empty() {
        view["steps"] = json!(steps);
    }
    view
}
