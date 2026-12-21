//! What the window shows, ready to display. Text passes the credential filter here, so raw
//! commands, prompts and logs never leave this process.
mod requirements;
use crate::{
    Session,
    dispatch::Review,
    guidance,
    host_actions::Running,
    next::{Facts, Next},
    project::{Project, Todo},
    repo_status::State,
    task_info::display,
    task_view::{Card, Detail},
    timeline,
    tone::{Tone, display_path, phase_tone, relative},
};
use archmap_infra::i18n::say;
use archmap_runtime::{
    StageReview, TestResult,
    run_host::{Redline, RedlineKind, StageInput},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};

/// Each scope is sent only when its content changes.
pub fn scopes(s: &Session) -> Vec<(&'static str, Value)> {
    vec![
        ("project", project(s)),
        ("team", team(s)),
        ("repo", repo(s)),
        ("todos", todos(s)),
        ("review", review(s)),
        ("running", running(s)),
        ("tasks", tasks(s)),
        ("requirements", requirements::view(s)),
        ("task", task(s)),
        ("taskInfo", s.task_info.view()),
        ("chat", crate::chat::view(s)),
        ("activity", crate::activity_work::view(s)),
        ("decisions", crate::decisions::view(s)),
        ("drill", crate::drill::view(s)),
        ("creating", s.creating.view.clone()),
        ("mapUpdate", s.updates.view()),
        ("workspace", s.workspace.clone()),
        ("extensions", s.extensions.view()),
        ("systemMap", s.repos.system_view.clone()),
        ("assembly", s.orders.view.clone()),
        ("takePreview", s.previews.view.clone()),
        (
            "repoGroup",
            s.repos.view(
                s.project.as_ref().map(|p| p.repo.as_path()),
                &crate::project::settings_path(),
            ),
        ),
    ]
}

fn project(s: &Session) -> Value {
    let Some(p) = &s.project else {
        return Value::Null;
    };
    let steps = p.doc.nodes().count();
    let mut map = json!({"steps":steps, "empty":steps == 0, "problems":p.problems.as_ref().map_or(0, Vec::len)});
    if p.problems.is_err() {
        map["checkIncomplete"] = true.into();
    }
    // A map with no steps kept in Coevon's folder can be drafted from its code (no model), as a new project's is.
    if steps == 0 && p.map_file == archmap_infra::worktree::EXTERNAL_MAP {
        map["fromCode"] = json!(true);
    }
    // Prefer a dispatched task, then the first map entry in basket order.
    let pending = s
        .tasks
        .as_ref()
        .ok()
        .and_then(|list| list.pending_maps().next())
        .or_else(|| {
            s.prefs
                .todos
                .iter()
                .find_map(|t| t.map.as_ref().map(|m| m.kind))
        });
    if let Some(kind) = pending {
        map["pending"] = json!(kind);
    }
    if p.is_overview() {
        let folders: BTreeMap<_, _> = p
            .doc
            .nodes()
            .map(|node| {
                let paths: Vec<_> = node
                    .extra
                    .get("folders")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                (&node.id, paths)
            })
            .collect();
        map["overview"] = json!(folders);
    }
    // A first map made from the code says so until the person has looked at it.
    if let Some(draft) = p.doc.extra.get("draft") {
        map["draft"] = json!({"unreviewed": draft["unreviewed"], "coverage": draft["coverage"]});
    }
    json!({
        "name": p.doc.project,
        "map": p.path,
        "mapState": map,
        "repo": p.repo,
        "label": display_path(&p.path),
        // The window reloads its own map view whenever this changes.
        "revision": p.revision,
        // Where agents record activity. The window watches this folder.
        "activityRoot": archmap_infra::activity::root(None)
            .ok()
            .map(|root| display_path(&root)),
        "owners": p.owners,
        "roles": p.roles(),
    })
}

fn repo(s: &Session) -> Value {
    let (tone, text, hint) = match &s.repo_status.state {
        State::Known {
            branch,
            head,
            dirty,
        } => {
            let (tone, state) = if *dirty == 0 {
                (Tone::Success, say("view-workspace-clean", &[]).to_owned())
            } else {
                (Tone::Warn, say("view-text", &[("dirty", &dirty)]))
            };
            // People go by the branch. Which commit it is at is Git's business and one command away.
            let hint = if head.is_some() {
                ""
            } else {
                &say("view-nothing-committed-yet", &[])
            };
            match branch {
                Some(branch) => (tone, format!("{state} · {branch}"), hint.to_owned()),
                None => (
                    tone,
                    state,
                    say("view-not-on-branch", &[("hint", &hint)])
                        .trim()
                        .to_owned(),
                ),
            }
        }
        State::Unversioned => (Tone::Neutral, say("view-not-in-git", &[]), String::new()),
        // Never shown as clean: the reason is in the tooltip.
        State::Failed(reason) => (
            Tone::Danger,
            say("view-can-t-check-workspace", &[]),
            display(reason).into_owned(),
        ),
        State::Unchecked => (
            Tone::Neutral,
            say("view-checking-workspace", &[]),
            String::new(),
        ),
    };
    json!({
        "tone": tone,
        "text": text,
        "hint": hint,
        "checkedAt": s.repo_status.checked_at,
        "checking": s.repo_status.checking(),
    })
}

// ---------------------------------------------------------------------------------------------
// To-do list

/// Stable while the list is reordered or its notes change. Repeated entries are numbered.
pub fn todo_keys(todos: &[Todo]) -> Vec<String> {
    let mut seen = HashMap::<String, usize>::new();
    todos
        .iter()
        .map(|todo| {
            let identity = if let Some(map) = &todo.map {
                json!(["map", map])
            } else {
                json!([
                    todo.step,
                    todo.proposal,
                    todo.work.as_ref().map(|work| work.index),
                    todo.legacy_item.as_ref().map(|item| (
                        &item.ids,
                        &item.approval,
                        &item.difference
                    )),
                ])
            };
            let mut key = format!("{:x}", Sha256::digest(identity.to_string()));
            key.truncate(16);
            let count = seen.entry(key.clone()).or_default();
            *count += 1;
            format!("{key}-{count}")
        })
        .collect()
}

/// Who would work on an entry. Business items name their role; steps use map ownership.
fn todo_roles<'a>(p: &'a Project, todo: &'a Todo) -> Vec<&'a str> {
    if todo.map.is_some() {
        return vec![p.role_name(&p.map_owner)];
    }
    if let Some(work) = &todo.work {
        return vec![p.role_name(&work.item.role)];
    }
    let mut names = Vec::new();
    for id in todo.targets() {
        for role in p.owners[&id].as_array().into_iter().flatten() {
            if let Some(role) = role.as_str() {
                let name = p.role_name(role);
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    names
}

fn todos(s: &Session) -> Value {
    let Some(p) = &s.project else {
        return Value::Null;
    };
    let list = &s.prefs.todos;
    let mut split = BTreeMap::<&str, Vec<&str>>::new();
    let mut unowned = Vec::new();
    let mut items = Vec::new();
    for (key, todo) in todo_keys(list).into_iter().zip(list) {
        let roles = todo_roles(p, todo);
        if todo.checked {
            if roles.is_empty() {
                unowned.push(todo.step.as_str());
            }
            for role in &roles {
                split.entry(role).or_default().push(&todo.step);
            }
        }
        let mut item = json!({
            "key": key,
            "step": todo.step,
            "title": p.details.get(&todo.step).and_then(|d| d["title"].as_str()),
            "checked": todo.checked,
            "note": todo.note,
            "roles": roles,
            "targets": todo.targets(),
            "basket": todo.legacy_item,
            "editable": todo
                .legacy_item
                .as_ref()
                .is_none_or(|item| item.difference.is_none()),
            "work": todo.work.as_ref().map(|work| json!({
                "writesMap": work.item.map_action.writes(),
                "files": work.allowed_files,
            })),
        });
        if let Some(map) = &todo.map {
            let title = map.title();
            item["map"] = json!({"kind":map.kind, "title":title, "steps":map.steps});
            item["title"] = title.into();
        }
        items.push(item);
    }
    json!({
        "items": items,
        "selected": list.iter().filter(|todo| todo.checked).count(),
        "split": split
            .iter()
            .map(|(role, steps)| json!({"role": role, "steps": steps}))
            .collect::<Vec<_>>(),
        "unowned": unowned,
        "preparing": s.checks.preparing(),
    })
}

// ---------------------------------------------------------------------------------------------
// Dispatch review

fn review_content(r: &Review) -> Value {
    let roles: Vec<_> = r
        .assignments
        .iter()
        .map(|(id, a)| {
            let input = r.stage_input(id, a);
            let mut role = json!({
                "id": id,
                "steps": a.steps,
                "files": a.files,
                "candidates": r.candidate_files.get(id),
                "dependsOn": a.depends_on,
                "tests": a.required_tests,
                "setting": r.choices.get(id),
                "prompt": input.prompt,
                "reviewer": input.reviewer,
            });
            if !input.acceptance.is_empty() {
                role["acceptance"] = json!(input.acceptance);
            }
            role
        })
        .collect();
    let entries: Vec<_> = r
        .entries
        .iter()
        .map(|entry| json!({"step": entry.step, "note": entry.note}))
        .collect();
    let mut content = json!({
        "branch": r.branch,
        "base": r.base,
        "mapRevision": r.revision,
        "entries": entries,
        "roles": roles,
    });
    if let Some(trial) = &r.trial {
        content["trial"] = json!(true);
        content["trialGroups"] = json!(trial.groups);
    }
    if !r.limits.is_empty() {
        content["limits"] = json!(r.limits);
    }
    content
}

/// Covers everything that would be frozen, including prompts. Freezing must quote it.
pub fn review_revision(r: &Review) -> String {
    format!("{:x}", Sha256::digest(review_content(r).to_string()))
}

fn review(s: &Session) -> Value {
    let Some(r) = &s.review else {
        return Value::Null;
    };
    let readiness = r.readiness();
    let report = s.checks.result(r);
    let mut content = review_content(r);
    for role in content["roles"].as_array_mut().into_iter().flatten() {
        let id = role["id"].as_str().unwrap_or_default().to_owned();
        let owner = r.assignments[&id].role.as_str();
        role["name"] = s
            .project
            .as_ref()
            .map_or(owner, |p| p.role_name(owner))
            .into();
        role["prompt"] = display(role["prompt"].as_str().unwrap_or_default())
            .into_owned()
            .into();
        for item in role
            .get_mut("acceptance")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            item["text"] = display(item["text"].as_str().unwrap_or_default())
                .into_owned()
                .into();
        }
        if let Some(choice) = r.choices.get(&id) {
            role["limits"] = crate::checks::limits(choice)
                .into_iter()
                .map(|(tone, text)| json!({"tone": tone, "text": text}))
                .collect();
        }
    }
    let problems: Vec<String> = readiness
        .as_ref()
        .err()
        .into_iter()
        .flat_map(|reason| reason.lines())
        .map(|line| name_tasks(s, line))
        .chain(
            report
                .filter(|report| !report.passed)
                .into_iter()
                .flat_map(|report| report.lines.iter())
                .map(|line| match check_line(s, line) {
                    (text, Some(detail)) => {
                        say("view-text-2", &[("text", &text), ("detail", &detail)])
                    }
                    (text, None) => text,
                }),
        )
        .map(|text| display(&text).into_owned())
        .collect();
    let passed = readiness.is_ok() && report.is_some_and(|report| report.passed);
    content["revision"] = review_revision(r).into();
    content["ready"] = readiness.is_ok().into();
    content["busy"] = s.checks.busy().into();
    content["passed"] = passed.into();
    content["problems"] = json!(problems);
    content["results"] = report
        .filter(|report| report.passed)
        .map(|report| {
            report
                .lines
                .iter()
                .map(|line| {
                    let (text, detail) = check_line(s, line);
                    json!({
                        "text": display(&text),
                        "detail": detail.map(|detail| display(&detail).into_owned()),
                    })
                })
                .collect::<Vec<_>>()
        })
        .into();
    // The models each agent is known to have, so a model is picked rather than typed. Not part of the revision: knowing more
    // models changes nothing that was confirmed.
    if let Some(p) = s.project.as_ref() {
        content["models"] = ["codex", "claude", "gemini"]
            .into_iter()
            .map(|agent| (agent.to_owned(), json!(crate::chat::models(s, p, agent))))
            .collect::<serde_json::Map<_, _>>()
            .into();
    }
    content
}

// ---------------------------------------------------------------------------------------------
// Tasks

/// `startedAt` lets the window run its own clock, so nothing is resent just to tick.
fn running_view(running: &Running<'_>) -> Value {
    json!({
        "id": running.id,
        "label": running.label,
        "stage": running.stage,
        "startedAt": running.started_at,
        "current": running.current,
        "stopping": running.stopping,
        "stoppable": running.stage.is_some(),
    })
}
fn running(s: &Session) -> Value {
    let rows: Vec<_> = s.work.running().iter().map(running_view).collect();
    json!({"tasks": rows, "steps": s.work.steps()})
}

fn tasks(s: &Session) -> Value {
    let listing = match &s.tasks {
        Ok(listing) => listing,
        Err(error) => return json!({"error": display(error)}),
    };
    let group = |card: &Card| match &card.overview {
        _ if s.work.active(&card.id) => 0,
        Some(overview) if matches!(phase_tone(&overview.phase), Tone::Warn | Tone::Danger) => 1,
        Some(_) => 2,
        None => 3,
    };
    let mut cards: Vec<&Card> = listing.iter().collect();
    // Groups in order of urgency, latest activity first inside each one.
    cards.sort_by_cached_key(|&card| {
        let updated = card
            .overview
            .as_ref()
            .map_or("", |overview| overview.updated.as_str());
        (group(card), std::cmp::Reverse(updated), card.id.as_str())
    });
    let cards: Vec<_> = cards
        .into_iter()
        .map(|card| {
            let name = ["running", "waiting", "closed", "legacy"][group(card)];
            json!({
                "id": card.id,
                "title": title_of(s, &card.id),
                "group": name,
                "canUndo": card.overview.as_ref().is_some_and(|o| o.merged && !o.merge_reverted),
                "attempt": card.overview.as_ref().map(|o| o.attempt),
                "phase": card.overview.as_ref().map(|o| o.phase.clone()),
                "tone": card.overview.as_ref().map(|o| phase_tone(&o.phase)),
                "requirements": card.requirements.iter().map(|r| json!({
                    "goal": display(&r.goal), "version": r.version
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let steps: BTreeMap<_, Vec<_>> = listing
        .step_states()
        .map(|(step, tasks)| {
            let tasks = tasks
                .map(|(task, state)| json!({"task": task, "state": state, "tone": phase_tone(state)}))
                .collect();
            (step, tasks)
        })
        .collect();
    let warnings: Vec<_> = listing.warnings.iter().map(|text| display(text)).collect();
    json!({"cards": cards, "steps": steps, "warnings": warnings})
}

fn reason(result: Result<(), String>) -> Option<String> {
    result.err()
}

/// What a task is about, in the words of the map: the titles of its steps. The window shows this instead of the
/// task's id, which only a program can tell apart.
fn task_title<'a>(s: &Session, steps: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let p = s.project.as_ref()?;
    let titles: Vec<&str> = steps
        .into_iter()
        .filter_map(|step| p.details.get(step).and_then(|d| d["title"].as_str()))
        .filter(|title| !title.trim().is_empty())
        .collect();
    match titles.as_slice() {
        [] => None,
        [one] => Some((*one).to_owned()),
        [a, b] => Some(say("view-text-3", &[("a", &a), ("b", &b)])),
        [a, b, ..] => Some(say(
            "view-more",
            &[("a", &a), ("b", &b), ("titles_count", &titles.len())],
        )),
    }
}

pub(crate) fn title_of(s: &Session, id: &str) -> Option<String> {
    let listing = s.tasks.as_ref().ok()?;
    listing
        .card(id)?
        .overview
        .as_ref()
        .and_then(|o| o.map_work.as_ref())
        .map(|map| map.title())
        .or_else(|| task_title(s, listing.assigned_steps(id)))
}

/// How a notice names a task: by its title, or as "这个任务" when the map has no title for it.
pub fn task_name(s: &Session, id: &str) -> String {
    title_of(s, id).map_or(say("view-task", &[]).to_owned(), |title| {
        say("view-text-4", &[("title", &title)])
    })
}

/// The engine names a task by its id, which the window shows nowhere else. A message names it by its title.
/// An id is only replaced as a whole word, and a task without a title keeps its id.
pub fn name_tasks(s: &Session, text: &str) -> String {
    let Ok(listing) = s.tasks.as_ref() else {
        return text.to_owned();
    };
    let titles = listing
        .iter()
        .filter(|card| text.contains(card.id.as_str()))
        .filter_map(|card| Some((card.id.as_str(), title_of(s, &card.id)?)));
    let mut out = text.to_owned();
    for (id, title) in titles {
        out = name_task(&out, id, &title);
    }
    out
}

fn name_task(text: &str, id: &str, title: &str) -> String {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    // Chinese text has no space next to a quoted name.
    let chinese = |c: Option<char>| c.is_some_and(|c| !c.is_ascii());
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(id) {
        let (before, after) = (&rest[..at], &rest[at + id.len()..]);
        out.push_str(before);
        rest = after;
        if before.chars().next_back().is_some_and(part) || after.chars().next().is_some_and(part) {
            out.push_str(id);
            continue;
        }
        let kept = out.trim_end_matches(' ').len();
        if kept + 1 == out.len() && chinese(out[..kept].chars().next_back()) {
            out.truncate(kept);
        }
        out.push_str(&say("view-text-4", &[("title", &title)]));
        if let Some(tail) = after
            .strip_prefix(' ')
            .filter(|tail| chinese(tail.chars().next()))
        {
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

/// A line of the local check starts with the id of a role and may end with technical detail, separated by tabs.
/// People see the role's name and the plain part. The detail is one hover away.
fn check_line(s: &Session, line: &str) -> (String, Option<String>) {
    let mut parts = line.splitn(3, '\t');
    let (first, text, detail) = (parts.next().unwrap_or_default(), parts.next(), parts.next());
    match text {
        None => (first.to_owned(), None),
        Some(text) => {
            let owner = s
                .review
                .as_ref()
                .and_then(|r| r.assignments.get(first))
                .map_or(first, |a| a.role.as_str());
            let name = s.project.as_ref().map_or(owner, |p| p.role_name(owner));
            (format!("{name} {text}"), detail.map(str::to_owned))
        }
    }
}

/// The name people use for a stage: the name of its role. Unknown stages keep their id.
pub fn stage_name(s: &Session, d: &Detail, stage: &str) -> String {
    let role = d
        .plan
        .as_ref()
        .and_then(|plan| plan.assignments.get(stage))
        .map_or(stage, |a| a.role.as_str());
    s.project
        .as_ref()
        .map_or(role, |p| p.role_name(role))
        .to_owned()
}

pub(crate) fn stage_execution_blocked() -> Option<&'static str> {
    if cfg!(windows) {
        None
    } else {
        Some("UNIX_EXECUTION_CONFINEMENT_UNVERIFIED")
    }
}

fn task(s: &Session) -> Value {
    let Some(d) = &s.opened else {
        return Value::Null;
    };
    let running = s.work.get(&d.card.id);
    let mut view = json!({
        "id": d.card.id,
        "path": display_path(&d.card.work.repo),
        "base": d.card.work.base,
        "attempt": d.attempt,
        "phase": d.phase(),
        "tone": d.phase().as_deref().map(phase_tone),
        "running": running.as_ref().map(running_view),
        "stamp": d.stamp,
        "changes": d.changes.as_ref().map(|(files, diff, truncated)| json!({
            "files": files,
            "diff": display(diff),
            "truncated": truncated,
        })),
        "legacy": d.plan.is_none(),
        "requirements": d.card.requirements.iter().map(|r| json!({
            "goal": display(&r.goal), "version": r.version,
            "items": r.items.iter().map(|item| display(item)).collect::<Vec<_>>()
        })).collect::<Vec<_>>(),
        "acceptance": acceptance_view(s, d, running.is_some()),
    });
    let Some(plan) = &d.plan else {
        return view;
    };
    view["compare"] = s.comparisons.view(&d.card.work, plan, running.is_some());
    if let Some(total) = d
        .usage
        .values()
        .map(|stage| stage.usage)
        .reduce(|mut total, stage| {
            total.add(stage);
            total
        })
    {
        view["usage"] = crate::usage::view(&total);
    }
    let facts = d.facts(plan, running.is_some());
    let next = facts.next();
    let order = facts.order();
    let suggested = running
        .as_ref()
        .and_then(|running| running.stage)
        .or(match &next {
            Next::Start(stage) | Next::Review(stage) => Some(stage.as_str()),
            Next::Recover => d.active.as_deref(),
            Next::Rework if d.limit.is_some() => d.limit.as_ref().map(|(id, _)| id.as_str()),
            Next::Rework => d
                .reviews
                .iter()
                .find(|(_, review)| !review.passed)
                .map(|(stage, _)| stage.as_str()),
            _ => None,
        })
        .or(order.first().copied());
    let stages: Vec<_> = order
        .iter()
        .map(|stage| stage_view(s, d, &facts, &next, running.as_ref(), stage))
        .collect();
    let complete = d.reviews.len() == plan.assignments.len()
        && d.reviews.values().all(|review| review.passed)
        && !d.stopped();
    view["title"] = json!(
        d.inputs
            .values()
            .find_map(|i| i.map_work.as_ref())
            .map(|m| m.title())
            .or_else(|| task_title(
                s,
                order
                    .iter()
                    .flat_map(|stage| plan.assignments[*stage].steps.iter().map(String::as_str))
            ))
    );
    if let Some(goal) = d.inputs.values().find_map(|i| i.trial_goal.as_ref()) {
        view["trialGoal"] = json!(display(goal));
    }
    view["planBase"] = json!(plan.base);
    view["next"] = json!(next.name());
    view["executionBlocked"] = json!(stage_execution_blocked());
    view["suggested"] = json!(suggested);
    view["stages"] = json!(stages);
    view["reviewBlocked"] = json!(reason(facts.can_review()));
    view["acceptBlocked"] = json!((!complete).then_some(say("view-can-be-checked-once", &[])));
    view["receipt"] = d.receipt.is_some().into();
    view["merged"] = d.merged.into();
    if d.terminal
        .as_ref()
        .is_some_and(|e| e.kind != "merge_reverted")
    {
        view["canPrepareRevert"] = true.into();
    }
    view["outcome"] = outcome(d);
    view["redlines"] = redlines(s, d, running.is_some());
    view["log"] = log(s, d);
    view["tests"] = s
        .test_states
        .iter()
        .map(|(stage, tests)| {
            let rows = tests.rows.iter().map(test_view).collect::<Vec<_>>();
            (stage.clone(), rows.into())
        })
        .collect::<serde_json::Map<_, _>>()
        .into();
    view["merge"] = s
        .merge
        .as_ref()
        .filter(|(task, _)| *task == d.card.id && d.terminal.is_none())
        .map(|(_, form)| {
            json!({
                "target": form.target,
                "attempt": form.attempt,
                "base": form.base,
                "snapshot": form.snapshot,
                "files": form.files,
                "external": form.external_map.as_ref().map(|external| json!({
                    "target": display_path(&external.target),
                    "diff": display(&external.diff),
                    "truncated": external.truncated,
                })),
            })
        })
        .into();
    if let Some((_, preview)) = s.revert.as_ref().filter(|(task, _)| *task == d.card.id) {
        view["revert"] = json!(preview.as_ref());
    }
    view
}

fn acceptance_evidence_state(
    windows: bool,
    archived: bool,
    running: bool,
    checks: Option<&Result<Vec<Redline>, String>>,
) -> Option<&'static str> {
    if windows {
        return None;
    }
    Some(if archived {
        "archived"
    } else if running {
        "waiting"
    } else {
        match checks {
            Some(Ok(rows)) if !rows.is_empty() => "ready",
            Some(Err(_)) => "error",
            _ => "checking",
        }
    })
}

fn acceptance_projection(
    inputs: &BTreeMap<String, StageInput>,
    reviews: &BTreeMap<String, StageReview>,
    signed: bool,
    checks: Option<&Result<Vec<Redline>, String>>,
    evidence: Option<&str>,
    role: impl Fn(&str) -> String,
) -> Value {
    // Windows has no evidenceState and retains its existing projection. On
    // Unix the cached journal can still contain old passed stage verdicts
    // while a new display check is pending, or cannot be bound to this diff.
    let show_verdicts = matches!(evidence, None | Some("ready" | "archived"));
    let stale = checks
        .and_then(|result| result.as_ref().ok())
        .into_iter()
        .flatten()
        .filter(|r| r.kind == RedlineKind::ReadOnlyReview && r.result == TestResult::Stale)
        .filter_map(|r| r.stage.as_deref())
        .collect::<std::collections::BTreeSet<_>>();
    let rows = archmap_runtime::acceptance::rows(inputs, reviews)
        .into_iter()
        .map(|row| {
            let stages = row
                .stages
                .iter()
                .filter(|_| show_verdicts)
                .filter_map(|(stage, verdict)| {
                    let item = verdict.as_ref()?;
                    Some(json!({"stage": stage, "role": role(stage),
                        "verdict": item.verdict, "reason": display(&item.reason)}))
                })
                .collect::<Vec<_>>();
            json!({"key":row.item.key,"text":display(&row.item.text),
                "status":row.status_for(signed, |stage| show_verdicts && !stale.contains(stage)),
                "stages":stages})
        })
        .collect::<Vec<_>>();
    let mut projection = json!({"applies": !rows.is_empty(), "rows": rows});
    if let Some(state) = evidence {
        projection["evidenceState"] = json!(state);
    }
    projection
}

fn acceptance_view(s: &Session, d: &Detail, running: bool) -> Value {
    let checks = d.redlines.as_ref();
    let evidence = acceptance_evidence_state(cfg!(windows), d.terminal.is_some(), running, checks);
    let mut view = acceptance_projection(
        &d.inputs,
        &d.reviews,
        d.receipt.is_some(),
        checks,
        evidence,
        |stage| stage_name(s, d, stage),
    );
    if !cfg!(windows) {
        view["proof"] = json!(d.acceptance_proof());
    }
    view
}

fn stage_view(
    s: &Session,
    d: &Detail,
    facts: &Facts<'_>,
    next: &Next,
    running: Option<&Running<'_>>,
    stage: &str,
) -> Value {
    let a = &facts.plan.assignments[stage];
    let live = running.filter(|running| running.stage == Some(stage));
    let (state, tone) = match live {
        Some(running) => (running.label.to_string(), Tone::Accent),
        None => {
            let state = d.stage_state(stage);
            let tone = phase_tone(&state);
            (state, tone)
        }
    };
    let (guide_tone, title, hint) =
        guidance::text(next, stage, running, facts, &|id| stage_name(s, d, id));
    let role = s
        .project
        .as_ref()
        .map_or(a.role.as_str(), |p| p.role_name(&a.role));
    let input = d.inputs.get(stage);
    let review = d.reviews.get(stage);
    let acceptance = input
        .into_iter()
        .flat_map(|i| &i.acceptance)
        .map(|item| {
            let verdict = review.and_then(|r| r.items.iter().find(|v| v.key == item.key));
            json!({"key":item.key,"text":display(&item.text),"verdict":verdict.map(|v| v.verdict),
            "reason":verdict.map(|v| display(&v.reason))})
        })
        .collect::<Vec<_>>();
    let mut view = json!({
        "id": stage,
        "role": role,
        "provider": a.provider,
        "model": a.model,
        "effort": a.effort,
        "reviewer": a.reviewer,
        // Null keeps both review methods available.
        "reviewProvider": input.map(|i| &i.reviewer.provider),
        // The division names the model that accepts the work, as it names the one that does it.
        "reviewModel": input.map(|i| &i.reviewer.model),
        "reviewEffort": input.map(|i| &i.reviewer.effort),
        "acceptance": acceptance,
        "state": state,
        "tone": tone,
        "steps": a.steps,
        "files": a.files,
        "dependsOn": a.depends_on,
        "requiredTests": a.required_tests,
        "projectTestCount": a.required_tests.iter().filter(|name| !input.is_some_and(|i| i.is_map_check(name))).count(),
        "guidance": {"tone": guide_tone, "title": title, "hint": hint},
        "startBlocked": reason(facts.can_start(stage)),
        "expected": match next {
            Next::Start(target) if target == stage => Some("start"),
            Next::Review(target) if target == stage => Some("review"),
            _ => None,
        },
        "delivery": d.deliveries.get(stage).map(|delivery| json!({
            "note": display(&delivery.note),
            "files": delivery.files,
            "snapshot": delivery.content,
            "hasDiff": delivery.diff.is_some(),
        })),
        "review": d.reviews.get(stage).map(|review| json!({
            "passed": review.passed,
            "reviewer": review.reviewer,
            "attempt": review.attempt,
            "evidence": display(&review.evidence),
            "snapshot": review.after,
        })),
    });
    if let Some(total) = d.usage.get(stage) {
        view["usage"] = crate::usage::view(&total.usage);
    }
    if let Some(input) = input.filter(|i| !i.limits.is_empty()) {
        view["limits"] = json!(input.limits);
    }
    view
}

fn test_view(test: &archmap_runtime::run_host::RequiredTest) -> Value {
    let command = test
        .command
        .as_ref()
        .and_then(|command| serde_json::to_string(command).ok());
    // A filtered command must never be offered for editing: saving it would replace the real one.
    let hidden = command
        .as_ref()
        .is_some_and(|raw| display(raw).as_ref() != raw.as_str());
    let (status, tone) = match test.status.as_str() {
        "passed" => (say("tasks-passed", &[]), Tone::Success),
        "failed" => (say("tasks-not-passed", &[]), Tone::Danger),
        "running" => (say("run-running", &[]), Tone::Accent),
        "interrupted" => (say("view-interrupted", &[]), Tone::Warn),
        "stale" => (say("test-expired", &[]), Tone::Warn),
        "ready" => (say("view-not-run-yet", &[]), Tone::Neutral),
        "unconfigured" => (say("view-no-command-set-yet", &[]), Tone::Warn),
        other => (other.to_string(), Tone::Neutral),
    };
    let mut row = json!({
        "name": test.name,
        "status": status,
        "tone": tone,
        "detail": display(&test_reason(&test.detail)),
        "exitCode": test.exit_code,
        "report": test.report.as_ref().map(|report| display_path(report)),
        "hasCommand": command.is_some(),
        "commandHidden": hidden,
        "command": command.filter(|_| !hidden),
    });
    if test.builtin {
        row["builtIn"] = true.into();
    }
    row
}

/// The engine states why a test has no result in its own words. These are the ones people run into.
pub fn test_reason(reason: &str) -> std::borrow::Cow<'_, str> {
    match reason {
        "Required test cancelled" => say("view-stopped-as-asked-didn", &[]).into(),
        "Required test timed out" => say("view-over-time-limit-stopped", &[]).into(),
        "Attempt, command or worktree snapshot changed" => {
            say("view-round-command-or-files", &[]).into()
        }
        other => other.into(),
    }
}

fn outcome(d: &Detail) -> Value {
    let Some(event) = d.terminal.as_ref().or(d.unmerged.as_ref()) else {
        return Value::Null;
    };
    let (text, tone) = match event.kind.as_str() {
        "merge_reverted" => (say("graph-reverted", &[]), Tone::Neutral),
        "merged_with_warning" => (say("view-merged-check-found-problem", &[]), Tone::Warn),
        "external_map_applied" => (say("view-external-map-applied-code", &[]), Tone::Success),
        "merge_refused" => (say("view-merge-refused", &[]), Tone::Danger),
        "committed_only" => (say("view-task-committed-not-merged", &[]), Tone::Warn),
        _ => (say("run-merged", &[]), Tone::Success),
    };
    json!({
        "text": text,
        "tone": tone,
        "kind": event.kind,
        "commit": event.payload["commit"],
        "reason": event.payload["reason"].as_str().map(display),
    })
}

fn redlines(s: &Session, d: &Detail, running: bool) -> Value {
    let rows = match &d.redlines {
        _ if running => return json!({"state": "waiting"}),
        None => return json!({"state": "checking"}),
        Some(Err(error)) => return json!({"state": "error", "error": display(error)}),
        Some(Ok(rows)) => rows,
    };
    let due = rows
        .iter()
        .filter(|row| !matches!(row.result, TestResult::NotApplicable));
    let passed = rows
        .iter()
        .filter(|row| matches!(row.result, TestResult::Passed))
        .count();
    let scope = rows
        .iter()
        .find(|row| matches!(row.kind, RedlineKind::Scope))
        .map(|row| match row.result {
            TestResult::Passed => "clean",
            TestResult::Failed => "violated",
            // Only a host check can say that nothing is out of scope.
            _ => "unknown",
        });
    let shown: Vec<_> = rows
        .iter()
        .map(|row| {
            let kind = match row.kind {
                RedlineKind::Workspace => say("view-workspace-integrity", &[]),
                RedlineKind::Scope => say("view-role-scope", &[]),
                RedlineKind::ReadOnlyReview => say("view-read-only-review", &[]),
                RedlineKind::Anchors => say("view-code-locations", &[]),
                RedlineKind::BusinessAcceptance => say("view-business-review", &[]),
                RedlineKind::RequiredTest => say("tasks-required-tests", &[]),
            };
            let (status, result, tone) = match row.result {
                TestResult::Passed => (say("redline-passed", &[]), "passed", Tone::Success),
                TestResult::Failed => (say("redline-failed", &[]), "failed", Tone::Danger),
                TestResult::Stale => (say("redline-expired", &[]), "stale", Tone::Warn),
                TestResult::Unverified => {
                    (say("redline-unverified", &[]), "unverified", Tone::Neutral)
                }
                TestResult::NotApplicable => (
                    say("view-not-applicable", &[]),
                    "notApplicable",
                    Tone::Neutral,
                ),
            };
            let stage = row.stage.as_deref().map(|stage| stage_name(s, d, stage));
            let title = [
                Some(kind.as_str()),
                stage.as_deref(),
                row.test.as_deref(),
                Some(status.as_str()),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");
            json!({
                "title": title,
                "result": result,
                "tone": tone,
                "detail": display(&row.detail),
                "test": row.test.as_deref().filter(|name| row.kind == RedlineKind::RequiredTest &&
                    !row.stage.as_ref().and_then(|id| d.inputs.get(id)).is_some_and(|i| i.is_map_check(name))).map(display),
                "outside": row.outside,
            })
        })
        .collect();
    json!({
        "state": "ready",
        "rows": shown,
        "passed": passed,
        "total": due.count(),
        "scope": scope,
    })
}

fn log(s: &Session, d: &Detail) -> Value {
    let rows: Vec<_> = timeline::entries(&d.logs)
        .iter()
        .map(|entry| {
            let (row, line) = (entry.row, &entry.line);
            let (source, tone, hint) = timeline::source(&row.event.source);
            // Who did it is already said by the source next to it. The sequence number and the ids are in the raw record.
            let mut facts = vec![say("tasks-round-2", &[("attempt", &row.attempt)])];
            if !row.event.stage_id.is_empty() {
                facts.push(stage_name(s, d, &row.event.stage_id));
            }
            if let Some(took) = &entry.took {
                facts.push(say("view-took", &[("took", &took)]));
            }
            let payload = serde_json::to_string_pretty(&row.event.payload).unwrap_or_default();
            let payload = display(&payload);
            let files: Vec<_> = line
                .files
                .iter()
                .map(|file| relative(&display(file), &d.card.work.repo))
                .collect();
            json!({
                "seq": row.seq,
                "icon": line.icon,
                "title": line.title,
                "detail": line.detail,
                "code": line.code,
                "files": files,
                "moreFiles": line.more_files,
                "outcome": line.outcome.as_ref().map(|(text, tone)| json!({"text": text, "tone": tone})),
                "live": line.started,
                "at": row.at,
                "time": timeline::clock(&row.at),
                "fullTime": timeline::full_time(&row.at),
                "source": {"text": source, "tone": tone, "hint": hint},
                "facts": facts.join(" · "),
                "kind": row.event.kind,
                "payload": payload.chars().take(2000).collect::<String>(),
                "payloadCut": payload.chars().nth(2000).is_some(),
            })
        })
        .collect();
    json!({"rows": rows, "newer": d.newer, "older": d.older, "page": d.log_page, "pages": d.log_pages})
}

// Cached model choices, without asking a client to start.
fn team(s: &Session) -> Value {
    let mut view = s.team.view.clone();
    if let Some(p) = s.project.as_ref()
        && s.extensions.team
        && view.is_object()
    {
        let providers = ["codex", "claude", "gemini"];
        let models: serde_json::Map<String, Value> = providers
            .into_iter()
            .map(|agent| (agent.to_owned(), json!(crate::chat::models(s, p, agent))))
            .collect();
        view["modelEfforts"] = providers
            .into_iter()
            .map(|agent| {
                let levels: serde_json::Map<String, Value> = models[agent]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(|model| {
                        (
                            model.to_owned(),
                            json!(crate::chat::model_efforts(s, agent, model)),
                        )
                    })
                    .collect();
                (agent.to_owned(), json!(levels))
            })
            .collect::<serde_json::Map<_, _>>()
            .into();
        view["models"] = models.into();
    }
    view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance_projection_preserves_ready_and_windows_and_labels_archival() {
        let inputs = serde_json::from_value(json!({
            "build": {
                "prompt": "Report only",
                "reviewer": {"provider": "manual", "model": "", "effort": ""},
                "acceptance": [{"key": "1", "text": "Exact result confirmed"}]
            }
        }))
        .unwrap();
        let reviews = BTreeMap::from([(
            "build".into(),
            StageReview {
                stage: "build".into(),
                reviewer: "audit".into(),
                attempt: 1,
                before: "snapshot".into(),
                after: "snapshot".into(),
                tests: BTreeMap::new(),
                evidence: "Synthetic record".into(),
                passed: true,
                items: serde_json::from_value(json!([
                    {"key": "1", "verdict": "passed", "reason": "Checked against the fixture"}
                ]))
                .unwrap(),
            },
        )]);
        let checked = |result| {
            Ok(vec![Redline {
                kind: RedlineKind::ReadOnlyReview,
                stage: Some("build".into()),
                test: None,
                result,
                detail: "Synthetic readback".into(),
                outside: vec![],
            }])
        };
        let ready = checked(TestResult::Passed);
        let stale = checked(TestResult::Stale);
        let error = Err("Readback is older than the diff".into());
        let empty = Ok(vec![]);
        let project = |windows, archived, running, checks| {
            let evidence = acceptance_evidence_state(windows, archived, running, checks);
            acceptance_projection(&inputs, &reviews, false, checks, evidence, |_| {
                "Build".into()
            })
        };
        let rows = json!([{
            "key": "1", "text": "Exact result confirmed", "status": "passed",
            "stages": [{"stage": "build", "role": "Build", "verdict": "passed",
                "reason": "Checked against the fixture"}]
        }]);
        assert_eq!(
            project(true, false, true, Some(&error)),
            json!({"applies": true, "rows": rows})
        );
        assert_eq!(
            project(false, false, false, Some(&ready)),
            json!({"applies": true, "rows": rows, "evidenceState": "ready"})
        );
        assert_eq!(
            project(false, true, false, None),
            json!({"applies": true, "rows": rows, "evidenceState": "archived"})
        );
        assert_eq!(
            project(false, false, false, Some(&stale))["rows"][0]["status"],
            "open"
        );
        for (running, results, state) in [
            (false, None, "checking"),
            (false, Some(&empty), "checking"),
            (false, Some(&error), "error"),
            (true, Some(&ready), "waiting"),
        ] {
            assert_eq!(
                project(false, false, running, results),
                json!({"applies": true, "evidenceState": state, "rows": [{
                    "key": "1", "text": "Exact result confirmed", "status": "open", "stages": []
                }]})
            );
        }
    }

    #[test]
    fn a_message_names_a_task_by_its_title() {
        let named = |text: &str| name_task(text, "run-1", "查询进度");
        assert_eq!(
            named("任务 run-1 还占用步骤 B1。"),
            "任务「查询进度」还占用步骤 B1。"
        );
        assert_eq!(named("run-1: lease is held"), "「查询进度」: lease is held");
        // Another task's id and a longer word are left alone.
        assert_eq!(
            named("run-12 和 my-run-1 没有变"),
            "run-12 和 my-run-1 没有变"
        );
        assert_eq!(named("没有提到任务"), "没有提到任务");
    }

    #[test]
    fn a_stopped_test_is_explained_in_plain_words() {
        assert_eq!(
            test_reason("Required test cancelled"),
            "已按要求停止，没有跑完"
        );
        assert_eq!(test_reason("exit status 3"), "exit status 3");
    }

    #[test]
    fn todo_keys_survive_edits_and_reordering() {
        let todo = |step: &str| Todo {
            step: step.into(),
            ..Todo::default()
        };
        let mut list = vec![todo("A1"), todo("A2"), todo("A1")];
        let before = todo_keys(&list);
        assert_ne!(
            before[0], before[2],
            "repeated entries stay distinguishable"
        );
        list[1].note = "new note".into();
        list[1].checked = true;
        list.swap(0, 1);
        let after = todo_keys(&list);
        assert_eq!(after[0], before[1]);
        assert_eq!(after[1], before[0]);
    }
}
