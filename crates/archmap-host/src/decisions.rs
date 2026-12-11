//! Navigation only. The task coordinator and the map review panel still validate every action.
use crate::{
    Session,
    chat::Mode,
    guidance,
    next::Next,
    project::Project,
    task_info::display,
    task_view::{Detail, Listing},
    tone::Tone,
};
use archmap_infra::i18n::say;
use archmap_infra::{activity::Journal, overlay};
use archmap_runtime::Plan;
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
};

#[derive(Clone, Serialize)]
pub struct Item {
    key: String,
    kind: &'static str,
    pub title: String,
    why: Cow<'static, str>,
    steps: BTreeSet<String>,
    tone: Tone,
    since: String,
    target: Value,
}

pub fn task(detail: &Detail, plan: &Plan, since: &str) -> Option<Item> {
    let facts = detail.facts(plan, false);
    let next = facts.next();
    let limit = detail
        .limit
        .as_ref()
        .filter(|_| next == Next::Rework && facts.stopped);
    let stage = match &next {
        Next::Done | Next::Wait => return None,
        Next::Start(id) | Next::Review(id) => Some(id.as_str()),
        Next::Recover => detail.active.as_deref(),
        Next::Rework if limit.is_some() => limit.map(|(stage, _)| stage.as_str()),
        Next::Rework => detail
            .reviews
            .iter()
            .find(|(_, r)| !r.passed)
            .map(|(id, _)| id.as_str()),
        _ => None,
    };
    let (tone, title, guidance) = guidance::text(&next, stage.unwrap_or(""), None, &facts, &|_| {
        say("decisions-phase", &[])
    });
    let title = match next {
        Next::Review(_) => say("decision-review-phase", &[]),
        Next::Start(_) => say("decision-start-phase", &[]),
        _ => title,
    };
    let mut target = json!({"page":"tasks","task":detail.card.id});
    let (kind, why) = limit.map_or_else(
        || ("task", guidance.to_owned()),
        |(_, hit)| ("limit", hit.reason()),
    );
    let mut key = format!(
        "{kind}:{}:{}:{}",
        detail.card.id,
        detail.attempt,
        next.name()
    );
    if let Some(stage) = stage {
        target["stage"] = stage.into();
        key.push(':');
        key.push_str(stage);
    }
    let steps = plan
        .assignments
        .iter()
        .filter(|(id, _)| stage.is_none_or(|s| s == id.as_str()))
        .flat_map(|(_, a)| a.steps.iter().cloned())
        .collect();
    Some(Item {
        key,
        kind,
        title,
        why: why.into(),
        steps,
        tone,
        since: since.into(),
        target,
    })
}

#[derive(Default)]
pub struct Evidence {
    by_task: BTreeMap<Option<String>, Vec<Item>>,
}

impl Evidence {
    pub fn load_main(&mut self, p: &Project) -> Result<(), String> {
        let rows = Journal::open(&p.path, &p.repo, None)?.events(0)?;
        self.update_view(None, &overlay::project(&p.doc, &rows, None));
        Ok(())
    }

    pub fn replace_overlay(&mut self, overlay: &Value) {
        self.by_task.clear();
        self.update_view(None, overlay);
        for task in overlay["tasks"].as_array().into_iter().flatten() {
            if let Some(id) = task["id"].as_str()
                && !matches!(
                    task["status"].as_str(),
                    Some(
                        "accepted"
                            | "merged"
                            | "merged_with_warning"
                            | "external_map_applied"
                            | "reverted"
                            | "committed_only"
                    )
                )
            {
                self.update_view(Some(id), &task["overlay"]);
            }
        }
    }

    fn update_view(&mut self, task: Option<&str>, overlay: &Value) {
        self.update(
            task,
            overlay["questions"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default(),
            overlay["proposals"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default(),
        );
    }

    pub fn update(&mut self, task: Option<&str>, questions: &[Value], proposals: &[Value]) {
        let mut items = BTreeMap::new();
        for row in questions.iter().chain(proposals) {
            let (kind, title, why) = match row["kind"].as_str() {
                Some("question") => (
                    "question",
                    say("decisions-question-waiting-for-your", &[]),
                    say("decisions-agent-asked-question-needs", &[]),
                ),
                Some("proposal") => (
                    "proposal",
                    say("decisions-map-differences-waiting-for", &[]),
                    say("decisions-check-proposal-s-changes", &[]),
                ),
                _ => continue,
            };
            let Some(id) = row["id"].as_str().filter(|id| !id.is_empty()) else {
                continue;
            };
            let key = format!("{kind}:{}:{id}", task.unwrap_or(""));
            let mut target = json!({"page":"activity", kind: id});
            if let Some(task) = task {
                target["task"] = task.into();
            }
            let data = &row["data"];
            let mut steps: BTreeSet<_> = data["steps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            for change in data["items"].as_array().into_iter().flatten() {
                for key in ["id", "from", "to", "destination"] {
                    if let Some(id) = change[key].as_str() {
                        steps.insert(id.to_owned());
                    }
                }
            }
            items.insert(
                key.clone(),
                Item {
                    key,
                    kind,
                    title,
                    why: why.into(),
                    steps,
                    tone: Tone::Warn,
                    since: row["at"].as_str().unwrap_or_default().into(),
                    target,
                },
            );
        }
        let owner = task.map(str::to_owned);
        if items.is_empty() {
            self.by_task.remove(&owner);
        } else {
            self.by_task.insert(owner, items.into_values().collect());
        }
    }
}

fn pending_requirement(s: &Session, tasks: &Listing) -> Option<Item> {
    let chat = &s.prefs.chat;
    let (turn, version, plan) = chat
        .versions()
        .filter(|(_, turn, _)| {
            turn.session == chat.session && turn.mode == Mode::Business && !turn.failed
        })
        .filter_map(|(_, turn, version)| Some((turn, version, turn.plan.as_ref()?)))
        .last()?;
    if tasks
        .iter()
        .flat_map(|card| &card.requirements)
        .any(|origin| origin.requirement == turn.requirement && origin.version == version)
    {
        return None;
    }

    let in_todos = s
        .prefs
        .todos
        .iter()
        .any(|todo| todo.turn.as_ref() == Some(&turn.id));
    let (page, why) = if in_todos {
        (
            "todo",
            say("decisions-version-plan-has-work", &[("version", &version)]),
        )
    } else {
        (
            "chat",
            say("decisions-version-plan-isn-t", &[("version", &version)]),
        )
    };
    Some(Item {
        key: format!("requirement:{}:{version}", turn.requirement),
        kind: "requirement",
        title: display(&plan.goal).into_owned(),
        why: why.into(),
        steps: plan
            .work
            .iter()
            .flat_map(|work| work.targets.iter().cloned())
            .collect(),
        tone: Tone::Accent,
        since: turn.completed_at.clone().unwrap_or_default(),
        target: json!({"page":page}),
    })
}

pub fn view(s: &Session) -> Value {
    let listing = s.tasks.as_ref().ok();
    let requirement = listing.and_then(|tasks| pending_requirement(s, tasks));
    let mut items: Vec<_> = listing
        .into_iter()
        .flat_map(|l| l.iter())
        .filter(|c| !s.work.active(&c.id))
        .filter_map(|c| c.overview.as_ref()?.decision.as_ref())
        .collect();
    items.extend(requirement.as_ref());
    for (owner, entries) in &s.decision_evidence.by_task {
        if owner.as_ref().is_none_or(|id| {
            listing.and_then(|l| l.card(id)).is_some_and(|c| {
                c.overview
                    .as_ref()
                    .is_none_or(|o| o.phase != say("graph-reverted", &[]))
            })
        }) {
            items.extend(entries);
        }
    }
    let rank = |item: &Item| match item.tone {
        Tone::Danger => 0,
        Tone::Warn => 1,
        _ => 2,
    };
    items.sort_by_cached_key(|item| {
        (
            rank(item),
            std::cmp::Reverse(chrono::DateTime::parse_from_rfc3339(&item.since).ok()),
            item.key.as_str(),
        )
    });
    let items: Vec<_> = items
        .into_iter()
        .map(|item| {
            let mut row = json!(item);
            if item.kind == "limit" {
                let title = item.target["task"]
                    .as_str()
                    .and_then(|id| crate::view::title_of(s, id));
                row["title"] = title.unwrap_or_else(|| say("view-task", &[])).into();
            }
            row
        })
        .collect();
    json!({"items":items})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{task_view, wake::Wake};
    use archmap_runtime::{
        Coordinator,
        journal::{Event, Journal as TaskJournal, Source},
    };
    use std::fs;

    #[test]
    fn refreshed_task_changes_once_and_disappears_when_merged() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let id = "run-private-id";
        let folder = root.join(id);
        let work = folder.join("work");
        fs::create_dir_all(&work).unwrap();
        let map = root.join("map.json");
        fs::write(&map, "{}").unwrap();
        let base = "0".repeat(40);
        let card = json!({"main":root,"original_map":map,"repo":work,"map":work.join("map.json"),"base":base,
            "branch":"fixture","target":"work"});
        fs::write(folder.join("v31-worktree.json"), card.to_string()).unwrap();
        let plan = serde_json::from_value(json!({"task":id,"map_revision":"x","base":base,"branch":"fixture",
            "assignments":{"internal-stage":{"role":"internal-role","provider":"codex","model":"fixture","effort":"",
            "steps":["A1"],"files":[],"depends_on":[],"reviewer":"independent","required_tests":[]}}})).unwrap();
        let mut coordinator = Coordinator::new(plan).unwrap();
        let mut journal = TaskJournal::open(&folder.join("v31.sqlite")).unwrap();
        let mut event = Event {
            stage_id: "internal-stage".into(),
            role_id: "internal-role".into(),
            agent: "".into(),
            steps: vec![],
            source: Source::Manual,
            kind: "created".into(),
            payload: Value::Null,
        };
        journal.save(0, &coordinator, &event).unwrap();
        let mut s = Session::new(Wake::channel().2);
        s.tasks = task_view::list_in(&map, root, root);
        let before = view(&s);
        let items = before["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["target"]["stage"], "internal-stage");
        assert_eq!(items[0]["steps"], json!(["A1"]));
        for field in ["title", "why"] {
            let shown = items[0][field].as_str().unwrap();
            assert!(!shown.contains(id) && !shown.contains("internal-"));
        }
        let list = s.tasks.as_mut().unwrap();
        list.refresh_overview(id);
        assert_eq!(view(&s), before);
        coordinator.stop();
        event.kind = "stopped".into();
        journal.save(1, &coordinator, &event).unwrap();
        s.tasks.as_mut().unwrap().refresh_overview(id);
        let changed = view(&s);
        assert_eq!(changed["items"].as_array().unwrap().len(), 1);
        assert_ne!(before["items"][0]["key"], changed["items"][0]["key"]);
        let listing = s.tasks.as_ref().unwrap();
        assert_eq!(listing.assigned_steps(id).collect::<Vec<_>>(), ["A1"]);
        let (step, states) = listing.step_states().next().unwrap();
        assert_eq!(step, "A1");
        assert_eq!(states.collect::<Vec<_>>(), [(id, "已停止")]);

        let config = folder.join("v31-host.json");
        fs::write(&config, r#"{"requirements":0}"#).unwrap();
        s.tasks.as_mut().unwrap().refresh_overview(id);
        assert_eq!(view(&s), changed);
        let (_, states) = s.tasks.as_ref().unwrap().step_states().next().unwrap();
        assert_eq!(states.collect::<Vec<_>>(), [(id, "已停止")]);
        fs::remove_file(config).unwrap();

        event.source = Source::Git;
        event.kind = "merged".into();
        journal.save(2, &coordinator, &event).unwrap();
        s.tasks.as_mut().unwrap().refresh_overview(id);
        assert_eq!(view(&s), json!({"items":[]}));
    }

    #[test]
    fn pending_map_items_are_ranked_deduplicated_and_removed_after_review() {
        let mut s = Session::new(Wake::channel().2);
        let mut doc: archmap_core::MapDocument =
            serde_json::from_value(json!({"stages":[]})).unwrap();
        let question = json!({"id":"q1","at":"2026-01-02T01:00:00+08:00","kind":"question","self_report":true,
            "data":{"question":"run-private-id /model/words","steps":["A1"]}});
        let proposal = json!({"id":"p1","at":"2026-01-01T22:00:00Z","kind":"proposal","self_report":true,
            "data":{"proposal":"model-proposal","steps":["B2"]}});
        let mut rows = vec![question.clone(), question, proposal];
        let project = |s: &mut Session, doc: &archmap_core::MapDocument, rows: &[Value]| {
            s.decision_evidence
                .replace_overlay(&overlay::project(doc, rows, None))
        };
        project(&mut s, &doc, &rows);
        let pending = view(&s);
        let pending = pending["items"].as_array().unwrap();
        assert_eq!(pending.len(), 2);
        assert_eq!(
            pending[0]["target"],
            json!({"page":"activity","proposal":"p1"})
        );
        assert_eq!(
            pending[1]["target"],
            json!({"page":"activity","question":"q1"})
        );
        assert!(!view(&s).to_string().contains("model-"));
        doc.history
            .push(json!({"kind":"decision","question_id":"q1"}));
        rows.push(json!({"kind":"approve","id":"a1","data":{"proposal":"model-proposal"}}));
        project(&mut s, &doc, &rows);
        assert_eq!(view(&s), json!({"items":[]}));
    }
}
