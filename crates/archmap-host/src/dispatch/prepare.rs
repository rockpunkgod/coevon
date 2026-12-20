//! Building a review: from the checked to-do entries (or an approved plan's), which files go to which role, which tests
//! and acceptance items come with them, and whether another task already holds any of it. Reads the checkout and the
//! map once; refuses when what it was built from has changed.
use super::{
    Review,
    roles::{setting, team},
    scope::{explicit_file, scope_file},
    task_root,
};
use crate::project::{Prefs, Project, Todo};
use archmap_infra::i18n::say;
use archmap_infra::{
    git,
    proposal::approval::{self, Change},
};
use archmap_runtime::{
    Assignment,
    acceptance::AcceptanceItem,
    run_host::{MAP_CHECK, RequirementOrigin},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

/// Names the task that already holds the scope, so the user knows which one to finish first.
pub(super) fn conflict_text(conflict: &Value) -> String {
    let names = |key: &str| {
        let names: Vec<_> = conflict[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        names.join(&say("list-sep", &[]))
    };
    let mut held = Vec::new();
    for (label, names) in [
        (say("dispatch-prepare-steps", &[]), names("steps")),
        (say("dispatch-prepare-files", &[]), names("files")),
    ] {
        if !names.is_empty() {
            held.push(format!("{label} {names}"));
        }
    }
    let another = say("dispatch-prepare-another-task", &[]);
    let task = conflict["task"].as_str().unwrap_or(&another);
    say(
        "dispatch-prepare-task-still-holds-finish",
        &[
            ("task", &task),
            ("join", &held.join(&say("dispatch-prepare-and", &[]))),
        ],
    )
}

fn numbered<'a>(texts: impl Iterator<Item = &'a str>, next: &mut usize) -> Vec<AcceptanceItem> {
    texts
        .map(|text| {
            let key = next.to_string();
            *next += 1;
            AcceptanceItem {
                key,
                text: text.to_owned(),
            }
        })
        .collect()
}

impl Review {
    pub fn prepare(p: &Project, prefs: &Prefs) -> Result<Self, String> {
        Self::prepare_in(p, prefs, &task_root()?)
    }
    pub(super) fn prepare_in(p: &Project, prefs: &Prefs, storage: &Path) -> Result<Self, String> {
        Self::prepare_source(p, prefs, storage, None)
    }
    pub fn prepare_proposal(p: &Project, prefs: &Prefs, proposal: usize) -> Result<Self, String> {
        Self::prepare_source(p, prefs, &task_root()?, Some(proposal))
    }
    pub(super) fn prepare_source(
        p: &Project,
        prefs: &Prefs,
        storage: &Path,
        proposal: Option<usize>,
    ) -> Result<Self, String> {
        Self::prepare_filtered(p, prefs, storage, proposal, None)
    }
    pub(super) fn prepare_filtered(
        p: &Project,
        prefs: &Prefs,
        storage: &Path,
        proposal: Option<usize>,
        allowed: Option<&BTreeSet<String>>,
    ) -> Result<Self, String> {
        let binding = p.binding();
        let repo = binding.repo.clone();
        let base = git::text(&repo, &["rev-parse", "--verify", "HEAD"])?;
        let branch = git::text(&repo, &["symbolic-ref", "--short", "HEAD"])?;
        let raw = fs::read(&p.path).map_err(|e| e.to_string())?;
        let revision = archmap_infra::map_edit::revision(&p.path, &raw)?;
        if revision != p.revision {
            return Err(say("dispatch-prepare-map-has-changed-open", &[]));
        }
        let dirty = !git::run(
            &repo,
            &["status", "--porcelain=v1", "--untracked-files=all", "-z"],
        )?
        .is_empty();
        let team = team(&p.doc)?;
        let entries = match proposal {
            Some(index) => prefs.chat.dispatch_entries(index, &prefs.todos)?,
            None => prefs.todos.iter().filter(|t| t.checked).cloned().collect(),
        };
        if entries.is_empty() {
            return Err(say("dispatch-prepare-choose-at-least-one", &[]));
        }
        let ownership = archmap_core::team::Ownership::from_map(&p.doc)?;
        let mut choices = BTreeMap::new();
        let mut assignments = BTreeMap::new();
        let mut approved = Vec::new();
        let mut entry_roles = Vec::new();
        let mut origins = BTreeMap::new();
        let mut requirements = BTreeMap::new();
        let mut proposals = BTreeMap::new();
        let mut acceptance = Vec::new();
        let mut next_key = 1;
        let mut map_material = None;
        let mut explicit_map_tests = BTreeSet::new();
        for todo in &entries {
            let source = todo.proposal.and_then(|i| prefs.chat.turns.get(i));
            if let Some(turn) = &todo.turn
                && source.map(|t| &t.id) != Some(turn)
            {
                return Err(say("dispatch-prepare-plan-s-record-has", &[]));
            }
            let difference = todo
                .legacy_item
                .as_ref()
                .and_then(|b| b.difference.as_ref());
            if let Some(item) = difference {
                let basket = todo.legacy_item.as_ref().ok_or(say(
                    "dispatch-prepare-original-approval-record-missing",
                    &[],
                ))?;
                approved.push(Change {
                    approval: basket
                        .approval
                        .clone()
                        .ok_or(say("dispatch-prepare-difference-has-no-approval", &[]))?,
                    item: item.clone(),
                    steps: basket.ids.clone(),
                });
            }
            let proposal_origin = if let Some(index) = todo.proposal {
                let proposal = source.ok_or(say("dispatch-prepare-plan-s-history-doesn", &[]))?;
                if proposal.failed
                    || prefs.chat.latest_plan(proposal.session, proposal.mode) != Some(index)
                {
                    return Err(say(
                        "dispatch-prepare-refers-older-plan-review",
                        &[("step", &todo.step)],
                    ));
                }
                use sha2::{Digest, Sha256};
                let origin = origins.entry(index).or_insert_with(|| json!({
                    "exchange": index + 1, "session": proposal.session, "mode": proposal.mode,
                    "requested_model": proposal.model, "reported_model": proposal.actual,
                    "provider": proposal.provider, "effort": proposal.effort,
                    "response_sha256": format!("{:x}", Sha256::digest(proposal.response.as_bytes()))
                }));
                Some((index, proposal, origin))
            } else {
                None
            };
            let targets = todo.targets();
            let mut by_role: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            let mut tests = BTreeSet::new();
            let real_repo = fs::canonicalize(&repo).map_err(|e| e.to_string())?;
            if let Some(work) = &todo.map {
                if map_material.is_some() {
                    return Err(say("dispatch-prepare-drawing-map-fixing-map", &[]));
                }
                if crate::task_view::list_in(&p.path, &repo, storage)?
                    .pending_maps()
                    .any(|k| k == work.kind)
                {
                    return Err(work.kind.duplicate());
                }
                by_role
                    .entry(p.map_owner.clone())
                    .or_default()
                    .insert(p.map_file.clone());
                map_material = Some(crate::project::maps::material(p, work, &raw)?);
                let items = numbered(
                    crate::project::maps::criteria(work.kind).iter().copied(),
                    &mut next_key,
                );
                acceptance.push((None, items));
            }
            if let Some(item) = difference {
                by_role
                    .entry(p.map_owner.clone())
                    .or_default()
                    .insert(p.map_file.clone());
                let prefix = binding
                    .source
                    .strip_prefix(&binding.repo)
                    .map_err(|_| say("dispatch-prepare-source-root-outside-worktree", &[]))?;
                for anchor in item["code"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    let (file, _) = archmap_core::anchor_text::split_anchor(anchor);
                    let path = explicit_file(&repo, &prefix.join(file).to_string_lossy())?;
                    by_role
                        .entry(ownership.owner(&path).to_owned())
                        .or_default()
                        .insert(path);
                }
            }
            if let Some(w) = &todo.work {
                let (index, revision, origin) = proposal_origin
                    .ok_or(say("dispatch-prepare-reviewed-business-plan-missing", &[]))?;
                let typed = match proposals.entry(index) {
                    std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        let typed = archmap_core::business::BusinessProposal::parse(
                            &revision.response,
                            &p.doc,
                            &real_repo,
                            &p.path,
                        )?;
                        let items =
                            numbered(typed.acceptance.iter().map(String::as_str), &mut next_key);
                        acceptance.push((Some(index), items));
                        entry.insert(typed)
                    }
                };
                if revision.mode != crate::chat::Mode::Business
                    || typed.work.get(w.index) != Some(&w.item)
                {
                    return Err(say("dispatch-prepare-roles-goal-or-map", &[]));
                }
                let requirement = requirements.entry(index).or_insert_with(|| {
                    let version = prefs.chat.version(index);
                    origin["requirement"] = json!(revision.requirement);
                    origin["version"] = json!(version);
                    origin["turn"] = json!(revision.id);
                    origin["goal"] = json!(typed.goal);
                    RequirementOrigin {
                        requirement: revision.requirement.clone(),
                        version,
                        goal: typed.goal.clone(),
                        items: Vec::new(),
                    }
                });
                requirement.items.push(w.item.title.clone());
                let files = by_role.entry(w.item.role.clone()).or_default();
                for file in w
                    .allowed_files
                    .lines()
                    .map(str::trim)
                    .filter(|f| !f.is_empty())
                {
                    let name = explicit_file(&repo, file)?;
                    if !w.item.map_action.writes()
                        && fs::canonicalize(repo.join(&name)).ok().as_ref() == Some(&p.path)
                    {
                        return Err(say("dispatch-prepare-work-item-isn-t", &[]));
                    }
                    files.insert(name);
                }
                if w.item.map_action.writes() {
                    files.insert(p.map_file.clone());
                }
            }
            for id in &targets {
                if todo.map.is_some() {
                    continue;
                }
                if difference.is_some_and(|item| {
                    item["id"] == *id
                        && matches!(item["op"].as_str(), Some("add_step" | "add_module"))
                }) {
                    continue;
                }
                let detail = p
                    .details
                    .get(id)
                    .ok_or_else(|| say("dispatch-prepare-can-t-be-found", &[("id", &id)]))?;
                tests.extend(
                    detail["tests"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_owned),
                );
                if difference.is_some()
                    || todo
                        .work
                        .as_ref()
                        .is_some_and(|w| w.item.map_action.writes())
                {
                    continue;
                }
                for anchor in detail["code"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    let name = anchor.split_once(':').map_or(anchor, |(f, _)| f);
                    let rel = scope_file(&binding.source, &repo, name)?;
                    if allowed.is_some_and(|set| !set.contains(&rel)) {
                        continue;
                    }
                    if todo.work.is_some()
                        && fs::canonicalize(repo.join(&rel)).ok().as_ref() == Some(&p.path)
                    {
                        continue;
                    }
                    let role = todo
                        .work
                        .as_ref()
                        .map_or_else(|| ownership.owner(&rel), |w| &w.item.role);
                    by_role.entry(role.to_owned()).or_default().insert(rel);
                }
            }
            if by_role.is_empty() {
                return Err(say(
                    "dispatch-prepare-has-no-code-scope",
                    &[("step", &todo.step)],
                ));
            }
            let mut stages = BTreeSet::new();
            for (role, files) in by_role {
                let choice = setting(prefs, &team, &role);
                // A map writer keeps its one-file scope even when its role also owns a code entry.
                let mut stage = role.clone();
                if entries.len() > 1 && todo.map.is_some() {
                    stage.push_str("-map");
                    while team.contains_key(&stage) {
                        stage.push_str("-map");
                    }
                }
                stages.insert(stage.clone());
                choices.insert(stage.clone(), choice.clone());
                if tests.contains(MAP_CHECK) {
                    explicit_map_tests.insert(stage.clone());
                }
                let a = assignments.entry(stage).or_insert_with(|| Assignment {
                    role,
                    provider: choice.provider,
                    model: choice.model,
                    effort: choice.effort,
                    reviewer: choice.reviewer,
                    steps: BTreeSet::new(),
                    files: BTreeSet::new(),
                    depends_on: BTreeSet::new(),
                    required_tests: BTreeSet::new(),
                });
                a.steps.extend(targets.iter().cloned());
                a.files.extend(files);
                a.required_tests.extend(tests.iter().cloned());
                if a.files.contains(&p.map_file) {
                    a.required_tests.insert(MAP_CHECK.into());
                }
            }
            entry_roles.push(stages);
        }
        let ids = entries
            .iter()
            .flat_map(Todo::targets)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let actual_files: BTreeSet<_> = assignments
            .values()
            .flat_map(|a| a.files.iter().cloned())
            .collect();
        if actual_files.contains(&p.map_file) && p.map_file != archmap_infra::worktree::EXTERNAL_MAP
        {
            scope_file(&repo, &repo, &p.map_file)?;
        }
        approval::confirm(&p.path, &repo, &p.doc, &approved, storage)?;
        let items = approved.iter().map(|c| c.item.clone()).collect::<Vec<_>>();
        let checks = archmap_infra::preview::check_dispatch_scope(
            &p.path,
            &binding,
            &ids,
            &items,
            storage,
            &actual_files,
        )?;
        let mut blockers = vec![];
        if !checks.warnings.is_empty() {
            blockers.push(say(
                "dispatch-prepare-couldn-t-be-confirmed",
                &[(
                    "join",
                    &checks.warnings.join(&say("assembly-warning-sep", &[])),
                )],
            ));
        }
        if map_material.is_some() && !checks.conflicts.is_empty() {
            blockers.push(say("dispatch-prepare-chosen-steps-or-files", &[]));
        } else {
            blockers.extend(checks.conflicts.iter().map(conflict_text));
        }
        Ok(Self {
            trial: None,
            map_file: p.map_file.clone(),
            map_material,
            explicit_map_tests,
            names: assignments
                .iter()
                .map(|(stage, a)| (stage.clone(), p.role_name(&a.role).to_owned()))
                .collect(),
            limits: Default::default(),
            origins,
            requirements,
            acceptance,
            proposal,
            blockers,
            repo,
            map: p.path.clone(),
            branch,
            base,
            revision,
            entries,
            approved,
            entry_roles,
            candidate_files: assignments
                .iter()
                .map(|(k, a)| (k.clone(), a.files.clone()))
                .collect(),
            assignments,
            choices,
            dirty,
        })
    }
}
