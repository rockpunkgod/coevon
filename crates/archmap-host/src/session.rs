//! Everything the window shows and changes, with no window in it.
use crate::{
    activity_work, chat, checks, dispatch, host_actions, map_watch,
    project::{self, Prefs, Project, Todo, legacy::Basket, settings_path},
    repo_status::RepoStatus,
    source_links, task_info,
    task_view::{self, Detail, Listing},
    wake::Wake,
};
use archmap_infra::i18n::say;
use archmap_runtime::{
    integration::Confirmation,
    run_host::{MapKind, RevertPreparation},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

fn save_error(e: std::io::Error) -> String {
    say("hsession-project-preferences-couldn-t-2", &[("e", &e)])
}

pub struct Session {
    pub wake: Wake,
    pub team: crate::team::Team,
    pub project: Option<Project>,
    pub prefs: Prefs,
    /// This window’s last successfully saved or loaded state.
    saved_prefs: project::SavedPrefs,
    pub watcher: Option<map_watch::Watcher>,
    pub source_pending: Option<source_links::Pending>,
    pub symbols: Arc<source_links::SymbolCache>,
    pub repo_status: RepoStatus,
    pub tasks: Result<Listing, String>,
    pub opened: Option<Detail>,
    pub comparisons: task_view::compare::Comparisons,
    pub review: Option<dispatch::Review>,
    pub checks: checks::Checks,
    pub chat: chat::Panel,
    pub work: host_actions::Pool,
    pub test_states: BTreeMap<String, host_actions::TestReadback>,
    pub merge: Option<(String, Confirmation)>,
    pub revert: Option<(String, Arc<RevertPreparation>)>,
    pub activity: activity_work::Panel,
    pub decision_evidence: crate::decisions::Evidence,
    pub task_info: task_info::Inspector,
    /// The code index, read when someone goes below the map.
    pub facts: crate::code_facts::CodeFacts,
    /// The path the person took below the map, as the window sends it; empty while they are on the map.
    pub drill: Vec<Value>,
    pub drill_cache: crate::drill::Cache,
    /// What is being changed below the map, watched in the background.
    pub drill_changes: crate::drill::Watch,
    /// A first map being made for a repository, in the background.
    pub creating: crate::creating::Creating,
    /// A map update an agent handed in beside the open map.
    pub updates: crate::map_updates::Updates,
    /// Where the changes in the checkout fall on the map, for the window; and what it was worked out from.
    pub workspace: Value,
    pub workspace_key: String,
    /// Optional parts on top of the core, for the whole program.
    pub extensions: crate::extensions::Extensions,
    /// Repositories looked at together, and the Git work on them.
    pub repos: crate::repo_group::RepoGroup,
    /// The assembly order being written for a new project.
    pub orders: crate::assembly::Orders,
    /// What a step would take along, worked out before it is added.
    pub previews: crate::assembly::Previews,
    /// Changes made while putting a new project together, to undo and redo.
    pub assembly_history: crate::assembly::History,
    /// Messages for the user. The main loop delivers and clears them.
    pub notice: String,
    pub error: String,
    /// One-time events such as "copy this" or "go to the task page".
    pub events: Vec<Value>,
    pending_save: Option<Instant>,
    retry_save: bool,
    /// Only an explicit open that reported a merge conflict can offer a
    /// reload. A timer or an unrelated action cannot discard local edits.
    reload_offered: bool,
}

impl Session {
    pub fn new(wake: Wake) -> Self {
        Self {
            wake,
            team: Default::default(),
            project: None,
            prefs: Prefs::default(),
            saved_prefs: project::SavedPrefs::default(),
            watcher: None,
            source_pending: None,
            symbols: Default::default(),
            repo_status: Default::default(),
            tasks: Ok(Default::default()),
            opened: None,
            comparisons: Default::default(),
            review: None,
            checks: Default::default(),
            chat: Default::default(),
            work: Default::default(),
            test_states: Default::default(),
            merge: None,
            revert: None,
            activity: Default::default(),
            decision_evidence: Default::default(),
            task_info: Default::default(),
            facts: Default::default(),
            drill: Vec::new(),
            drill_cache: Default::default(),
            drill_changes: Default::default(),
            creating: Default::default(),
            updates: Default::default(),
            workspace: Value::Null,
            workspace_key: String::new(),
            extensions: crate::extensions::Extensions::load(),
            repos: crate::repo_group::RepoGroup::load(),
            orders: Default::default(),
            previews: Default::default(),
            assembly_history: Default::default(),
            notice: String::new(),
            error: String::new(),
            events: Vec::new(),
            pending_save: None,
            retry_save: false,
            reload_offered: false,
        }
    }

    /// Where the changes in the checkout fall on the map, worked out again when the changes, the code read or the map
    /// changed. Part of the core: whoever makes the changes, with or without the strict workflow.
    fn see_changes(&mut self) {
        if self.project.is_none() {
            self.workspace = Value::Null;
            self.workspace_key.clear();
            return;
        }
        if let Some(p) = &self.project
            && self.repos.map_only(&p.repo)
        {
            self.workspace = json!({"problem": crate::repo_group::map_only()});
            self.workspace_key.clear();
            return;
        }
        if self.project.as_ref().is_some_and(Project::is_overview) {
            self.workspace = json!({"problem": say("overview-no-index", &[])});
            self.workspace_key.clear();
            return;
        }
        let Some(index) = self.facts.index.clone() else {
            // Not read yet, or it cannot be read: the page says which, instead of waiting for ever.
            self.workspace = match self.facts.status() {
                ("failed", Some(e)) => json!({"problem": crate::code_facts::plain(e)}),
                _ => Value::Null,
            };
            self.workspace_key.clear();
            return;
        };
        let Some(p) = &self.project else { return };
        if let Some(problem) = self.drill_changes.problem() {
            self.workspace = json!({"problem": crate::code_facts::plain(problem)});
            self.workspace_key.clear();
            return;
        }
        let latest = self.drill_changes.latest();
        let pulled = self.repos.pulled_into(&p.repo);
        let key = format!(
            "{:?}|{}|{:p}|{:p}|{:?}|{:?}",
            p.repo,
            p.revision,
            std::sync::Arc::as_ptr(&index),
            std::sync::Arc::as_ptr(&latest),
            self.prefs.order_scope.as_ref().map(|s| s.at),
            pulled
        );
        if key == self.workspace_key {
            return;
        }
        self.workspace_key = key;
        // Only the open checkout: a Coevon task's worktree has its own views.
        let ranges: archmap_infra::changes::Ranges = latest
            .iter()
            .filter_map(|(file, list)| {
                let work: Vec<(u64, u64)> = list
                    .iter()
                    .filter(|(_, _, kind)| *kind == "work")
                    .map(|(a, b, _)| (*a, *b))
                    .collect();
                (!work.is_empty()).then(|| (file.clone(), work))
            })
            .collect();
        let root = archmap_infra::map_code::root_of(&p.binding());
        let scope = self.prefs.order_scope.as_ref();
        let inside = |file: &str| scope.map(|s| s.files.iter().any(|f| f == file));
        self.workspace = match archmap_infra::changes::by_step(
            &p.doc,
            &root,
            index.as_ref(),
            &ranges,
        ) {
            Err(e) => json!({"problem": crate::code_facts::plain(&e)}),
            Ok(found) => {
                let steps: serde_json::Map<String, Value> = found
                    .steps
                    .iter()
                    .map(|(id, list)| {
                        let touched: Vec<Value> = list
                            .iter()
                            .map(|t| json!({
                                "name": t.name, "file": t.file, "line": t.line, "endLine": t.end_line,
                                "inScope": inside(&t.file),
                            }))
                            .collect();
                        (id.clone(), Value::Array(touched))
                    })
                    .collect();
                let outside: Vec<Value> = found
                    .outside
                    .iter()
                    .map(|f| json!({"file": f, "inScope": inside(f)}))
                    .collect();
                let files: std::collections::BTreeSet<&String> = ranges.keys().collect();
                let out_of_scope =
                    scope.map(|s| files.iter().filter(|f| !s.files.contains(f)).count());
                // What the last pull brought in, on the steps it touched, until the person has seen it.
                let pulled = pulled.and_then(|(from, to)| {
                    let ranges = archmap_infra::changes::between(&p.repo, &from, &to);
                    let found =
                        archmap_infra::changes::by_step(&p.doc, &root, index.as_ref(), &ranges)
                            .ok()?;
                    let steps: serde_json::Map<String, Value> = found
                        .steps
                        .iter()
                        .map(|(id, list)| {
                            let touched: Vec<Value> = list
                                .iter()
                                .map(|t| json!({"name": t.name, "file": t.file, "line": t.line, "endLine": t.end_line}))
                                .collect();
                            (id.clone(), Value::Array(touched))
                        })
                        .collect();
                    let short = |c: &str| c.chars().take(7).collect::<String>();
                    Some(json!({
                        "from": short(&from), "to": short(&to), "files": ranges.len(),
                        "steps": steps, "outside": found.outside.len(),
                    }))
                });
                json!({
                    "steps": steps, "outside": outside, "files": files.len(),
                    "scope": scope.map(|s| json!({"label": s.label, "files": s.files.len(), "at": s.at})),
                    "outOfScope": out_of_scope, "pulled": pulled,
                })
            }
        };
    }

    /// Saves and opens the first map a repository was given. When the code gave nothing to draw, the map has no steps yet
    /// and says why; the code index the map was made from goes to going below the map, so that is ready at once. A read
    /// that was stopped leaves nothing behind, and so does one that failed in a way that may go better next time (it
    /// timed out, the code changed meanwhile, the reader failed): the project that was open stays open, and the window
    /// offers to read again.
    fn first_map_made(&mut self, done: crate::creating::Finished) {
        let asked = self.creating.asked;
        if done.stopped {
            self.creating.view = json!({"asked": asked, "state": "cancelled"});
            return;
        }
        use crate::creating::{Destination, DraftSource};
        let rebuilt_copy = matches!(&done.destination, Destination::RebuildCopy { .. });
        let elsewhere = match &done.destination {
            Destination::RebuildCopy { source } => {
                done.aside
                    || self
                        .project
                        .as_ref()
                        .is_none_or(|p| p.path != source.map || p.repo != source.repo)
            }
            _ => {
                done.aside
                    && self
                        .project
                        .as_ref()
                        .is_some_and(|p| done.target.canonicalize().as_ref().ok() != Some(&p.path))
            }
        };
        let redraw = match &done.destination {
            Destination::PickedEmpty { key, revision }
            | Destination::RedrawOpen { key, revision, .. } => {
                Some((key.as_path(), revision.as_str()))
            }
            Destination::New | Destination::RebuildCopy { .. } => None,
        };
        let redraw_key = redraw.map(|(key, _)| key);
        let mut view = crate::creating::finished(asked, &done, "failed");
        if rebuilt_copy && elsewhere {
            view["aside"] = true.into();
        }
        let (map, index) = match done.made {
            Ok(result) => result,
            Err(e) => {
                let empty = nothing_to_draw(&e);
                view["problem"] = crate::code_facts::plain(&e).into();
                if !empty || redraw_key.is_some() || rebuilt_copy {
                    view["retry"] = (!empty).into();
                    if empty
                        && matches!(done.destination, Destination::PickedEmpty { .. })
                        && !elsewhere
                    {
                        match self.open_project(&done.target, Some(&done.ws.repo), false) {
                            Ok(()) => view["opened"] = true.into(),
                            Err(error) => view["problem"] = error.into(),
                        }
                    }
                    if !empty {
                        self.creating.retry_redraw = match done.destination {
                            Destination::RebuildCopy { source } => Some((source, true)),
                            Destination::RedrawOpen { repo, .. } => Some((
                                DraftSource {
                                    map: done.target,
                                    repo,
                                },
                                false,
                            )),
                            Destination::PickedEmpty { .. } => Some((
                                DraftSource {
                                    map: done.target,
                                    repo: done.ws.repo,
                                },
                                false,
                            )),
                            Destination::New => None,
                        };
                    }
                    self.creating.view = view;
                    return;
                }
                let (map, notify) = project::maps::empty_draft(&done.ws, &done.name);
                if notify {
                    self.notice = project::maps::import_notice();
                }
                (map, None)
            }
        };
        let has_steps = map["stages"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|stage| stage["nodes"].as_array().is_some_and(|n| !n.is_empty()));
        let summary = crate::creating::summary(&map);
        let saved = if let Some((_, revision)) = redraw {
            project::maps::replace_empty(&done.target, revision, map)
        } else {
            project::maps::save(&done.ws, &done.target, &map, rebuilt_copy)
        };
        if let Err(e) = saved {
            view["problem"] = e.into();
            self.creating.view = view;
            return;
        }
        if elsewhere {
            self.keep_aside(&done.target, &done.ws.repo, index, redraw_key);
        } else {
            if let Err(e) = self.open_project(&done.target, Some(&done.ws.repo), false) {
                view["problem"] = e.into();
                self.creating.view = view;
                return;
            }
            view["opened"] = true.into();
            if redraw_key.is_some() && remove_draft_todo(&mut self.prefs) {
                self.persist();
            }
            if let (Some(index), Some(p)) = (index, &self.project) {
                self.facts.adopt(&p.binding(), index);
            }
        }
        if has_steps {
            view["state"] = "done".into();
            view["seconds"] = ((done.seconds * 10.0).round() / 10.0).into();
            view["summary"] = summary;
        } else {
            view["state"] = "empty".into();
        }
        self.creating.view = view;
    }

    fn keep_aside(
        &mut self,
        target: &Path,
        repo: &Path,
        index: Option<archmap_infra::facts::Index>,
        redraw_key: Option<&Path>,
    ) {
        let p = match Project::open_bound(target, Some(repo)) {
            Ok(p) => p,
            Err(e) => {
                self.notice = e;
                return;
            }
        };
        if let Err(e) = project::recent::remember(&p) {
            self.notice = say("hsession-recent-projects-couldn-t", &[("e", &e)]);
        }
        if let Some(index) = index {
            self.facts.keep(&p.binding(), index);
        }
        if let Some(key) = redraw_key
            && let Err(e) = project::update_settings(&settings_path(), key, |row| {
                if let Some(prefs) = row {
                    remove_draft_todo(prefs);
                }
                Ok(())
            })
        {
            self.notice = e.to_string();
        }
    }

    pub fn open_project(
        &mut self,
        map: &Path,
        repo: Option<&Path>,
        explicit: bool,
    ) -> Result<(), String> {
        let project = Project::open_bound(map, repo)?;
        self.use_project(project, map, explicit)
    }

    pub(crate) fn use_project(
        &mut self,
        project: Project,
        map: &Path,
        explicit: bool,
    ) -> Result<(), String> {
        // Retry even after an earlier explicit save failed. Only a repeat
        // request to reopen the same map can resolve a merge conflict by
        // loading the disk copy. A storage error always blocks the switch.
        let reload = explicit
            && self.reload_offered
            && self.project.as_ref().is_some_and(|p| p.key == project.key);
        if let Err(e) = self.try_flush_prefs() {
            let conflict = e
                .get_ref()
                .is_some_and(|cause| cause.is::<project::PrefsConflict>());
            self.reload_offered = explicit && conflict;
            if !reload || !conflict {
                return Err(save_error(e));
            }
        }
        let prefs = match project::load_project(&settings_path(), &project.key) {
            Ok(row) => match row {
                Some(prefs) => prefs,
                None => project::legacy::load(&project, map).unwrap_or_else(|e| {
                    self.error = say("hsession-older-project-preferences-couldn", &[("e", &e)]);
                    Prefs::default()
                }),
            },
            Err(e) if self.retry_save => return Err(save_error(e)),
            // The file is left alone, so a later save also fails instead of replacing it.
            Err(e) => {
                self.error = say("hsession-project-preferences-couldn-t", &[("e", &e)]);
                Prefs::default()
            }
        };
        self.retry_save = false;
        self.reload_offered = false;
        self.watcher = None;
        self.source_pending = None;
        self.tasks = task_view::list(&project.path, &project.repo);
        self.opened = None;
        self.comparisons = Default::default();
        // An explicit reopen (including the same path) abandons the old
        // preparation and any capability result produced for that window.
        self.checks = Default::default();
        self.review = None;
        self.merge = None;
        self.revert = None;
        self.test_states.clear();
        self.activity = Default::default();
        self.decision_evidence = Default::default();
        if let Err(e) = self.decision_evidence.load_main(&project) {
            self.notice = say("hsession-map-activity-waiting-for", &[("e", &e)]);
        }
        self.task_info = Default::default();
        // A new project starts on its map; what was read belongs to the last one, and so does any map update.
        self.drill.clear();
        self.updates = Default::default();
        if let Err(e) = project::recent::remember(&project) {
            self.notice = say("hsession-recent-projects-couldn-t", &[("e", &e)]);
        }
        if let Err(e) = self.team.open(&project.repo, &settings_path(), &self.wake) {
            self.error = e;
        }
        self.prefs = prefs;
        self.prefs.ensure_model();
        self.saved_prefs = self.prefs.snapshot();
        if self.prefs.follow_targets(&project.doc) {
            self.saved_prefs.map_changed = true;
            self.persist();
        }
        self.project = Some(project);
        self.repo_status.reset();
        chat::refresh_context(self);
        Ok(())
    }

    pub(crate) fn replace_map(&mut self, next: Project) {
        if let Some(old) = &self.project {
            // The save timer may span several map replacements. Follow
            // all of them locally without advancing the saved baseline.
            self.saved_prefs.map_changed = true;
            self.prefs.remember_targets(&old.doc);
            if self.prefs.follow_targets(&next.doc)
                || self.prefs.step_bindings != self.saved_prefs.state.step_bindings
            {
                self.persist();
            }
        }
        self.project = Some(next);
        chat::refresh_context(self);
    }

    pub fn persist(&mut self) {
        self.reload_offered = false;
        self.pending_save = Some(Instant::now() + Duration::from_millis(300));
    }
    fn try_flush_prefs(&mut self) -> std::io::Result<()> {
        if self.pending_save.take().is_none() && !self.retry_save {
            return Ok(());
        }
        // Consume the deadline, never the unsaved edits. A failed save
        // is retried by the next action without waking the timer in a loop.
        self.retry_save = true;
        if let Some(p) = &self.project {
            self.prefs.remember_targets(&p.doc);
            if let Some(todos) = project::save_changes(
                &settings_path(),
                &p.key,
                &self.saved_prefs,
                &self.prefs,
                &p.doc,
            )? {
                self.prefs.adopt_todos(todos, &p.doc);
            }
            self.saved_prefs = self.prefs.snapshot();
        }
        self.retry_save = false;
        self.reload_offered = false;
        Ok(())
    }

    pub(crate) fn save_preferences(&mut self) -> Result<(), String> {
        self.try_flush_prefs().map_err(save_error)
    }

    /// A stale window must never dispatch an old selection after another
    /// window edited or removed it. Unchecked rows and unrelated drafts do
    /// not invalidate what the person saw.
    pub(crate) fn confirm_orders(&mut self, expected: Option<&str>) -> Result<(), String> {
        if let Some(revision) = expected
            && self
                .project
                .as_ref()
                .is_none_or(|p| crate::view::order_revision(p, &self.prefs.todos) != revision)
        {
            return Err(say("hsession-orders-changed", &[]));
        }
        let shown: Vec<_> = self
            .prefs
            .todos
            .iter()
            .filter(|t| t.checked)
            .cloned()
            .collect();
        self.save_preferences()?;
        let p = self
            .project
            .as_ref()
            .ok_or_else(|| say("panels-open-map-first", &[]))?;
        let mut current = project::load_project(&settings_path(), &p.key)
            .map_err(save_error)?
            .unwrap_or_default();
        current.follow_targets(&p.doc);
        current.remember_targets(&p.doc);
        self.prefs.remember_targets(&p.doc);
        let same = current.todos.iter().filter(|t| t.checked).eq(&shown)
            && shown
                .iter()
                .flat_map(Todo::pending_targets)
                .all(|id| current.step_bindings.get(id) == self.prefs.step_bindings.get(id));
        if !same {
            let latest = current.saved_todos(&self.prefs).map_err(save_error)?;
            self.prefs.adopt_todos(latest, &p.doc);
            self.saved_prefs = self.prefs.snapshot();
            self.review = None;
            self.checks = Default::default();
            return Err(say("hsession-orders-changed", &[]));
        }
        p.check_orders(&self.prefs)
    }

    pub(crate) fn confirm_review_selection(&mut self) -> Result<(), String> {
        if self
            .review
            .as_ref()
            .is_some_and(dispatch::Review::uses_orders)
        {
            self.confirm_orders(None)?;
            if self
                .review
                .as_ref()
                .is_some_and(|r| !r.matches_orders(&self.prefs))
            {
                self.review = None;
                self.checks = Default::default();
                return Err(say("hsession-orders-changed", &[]));
            }
        }
        Ok(())
    }

    fn flush_prefs(&mut self) {
        if let Err(e) = self.save_preferences() {
            self.error = e;
        }
    }

    pub(crate) fn roles_saved(&mut self) {
        self.saved_prefs.state.roles.clone_from(&self.prefs.roles);
    }

    pub fn refresh_tasks(&mut self) {
        // An explicit refresh can follow changes made directly in a Unix
        // worktree, before any journal write. Do not restore a pending read
        // from the state the user just asked us to refresh.
        if !cfg!(windows) {
            self.test_states.clear();
            self.work.invalidate_test_readbacks();
        }
        if let Some(p) = &self.project {
            self.tasks = task_view::list(&p.path, &p.repo);
            self.repo_status.refresh();
        }
        if let Some(id) = self.opened.as_ref().map(|d| d.card.id.clone()) {
            self.open_task(&id);
        }
    }

    pub fn open_task(&mut self, id: &str) {
        if self.opened.as_ref().is_none_or(|d| d.card.id != id) {
            self.test_states.clear();
            self.merge = None;
            self.revert = None;
            self.opened = None;
        }
        let card = self.tasks.as_ref().ok().and_then(|tasks| tasks.card(id));
        let Some(card) = card else {
            self.error = say("hsession-task-can-t-be", &[]);
            return;
        };
        match Detail::open(card) {
            Ok(mut detail) => {
                let overview = detail.overview();
                self.comparisons.refresh();
                if let Some(previous) = &mut self.opened {
                    if previous.newer {
                        // Historical pages never change. A refresh must not move the reader.
                        detail.logs = std::mem::take(&mut previous.logs);
                        detail.older = previous.older;
                        detail.newer = true;
                    }
                    // Still the same content, so the diff the user is reading stays open.
                    if detail.attempt != previous.attempt {
                        self.test_states.clear();
                    }
                    detail.keep_changes(previous);
                }
                if !cfg!(windows) {
                    self.test_states
                        .retain(|_, tests| tests.revision == Some(detail.journal_revision()));
                }
                if let Ok(listing) = &mut self.tasks {
                    listing.update_task(&detail, overview);
                }
                self.opened = Some(detail);
            }
            Err(e) => {
                if !cfg!(windows) {
                    self.test_states.clear();
                }
                self.error = e;
            }
        }
    }

    pub fn add_todos(&mut self, steps: &[String]) {
        for id in steps {
            let known = self
                .project
                .as_ref()
                .is_some_and(|p| p.details.contains_key(id));
            if known
                && !self
                    .prefs
                    .todos
                    .iter()
                    .any(|todo| todo.map.is_none() && todo.includes(id))
            {
                self.prefs.begin_selection(id);
                self.prefs.todos.push(Todo {
                    step: id.clone(),
                    checked: true,
                    ..Todo::default()
                });
            }
        }
        self.persist();
    }

    pub fn add_map_todo(&mut self, kind: MapKind) -> Result<(), String> {
        self.try_flush_prefs().map_err(save_error)?;
        let p = self
            .project
            .as_mut()
            .ok_or(say("panels-open-map-first", &[]))?;
        self.tasks = task_view::list(&p.path, &p.repo);
        let tasks = self
            .tasks
            .as_ref()
            .map_err(|_| say("hsession-project-s-tasks-couldn", &[]))?;
        if tasks.pending_maps().any(|pending| pending == kind) {
            return Err(kind.duplicate());
        }
        if kind == MapKind::Fix {
            let bytes =
                std::fs::read(&p.path).map_err(|_| say("hsession-current-map-couldn-t", &[]))?;
            if archmap_infra::map_edit::revision(&p.path, &bytes)? != p.revision {
                return Err(say("hsession-map-has-changed-open", &[]));
            }
            p.refresh_problems();
        }
        let todo = p.map_todo(kind);
        let mut saved_todos = None;
        let result = project::update_settings(&settings_path(), &p.key, |row| {
            let prefs = row.get_or_insert_with(|| self.prefs.clone());
            prefs.follow_targets(&p.doc);
            prefs.remember_targets(&p.doc);
            if prefs
                .todos
                .iter()
                .any(|t| t.map.as_ref().is_some_and(|m| m.kind == kind))
            {
                saved_todos = Some(prefs.saved_todos(&self.prefs)?);
                return Err(std::io::Error::new(
                    std::io::ErrorKind::AlreadyExists,
                    kind.duplicate(),
                ));
            }
            let todo =
                todo.map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
            prefs.todos.push(todo);
            saved_todos = Some(prefs.saved_todos(&self.prefs)?);
            Ok(())
        });
        if let Some(todos) = saved_todos
            && (result.is_ok()
                || result
                    .as_ref()
                    .is_err_and(|e| e.kind() == std::io::ErrorKind::AlreadyExists))
        {
            self.prefs.adopt_todos(todos, &p.doc);
            self.saved_prefs = self.prefs.snapshot();
        }
        result.map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => kind.duplicate(),
            std::io::ErrorKind::InvalidInput => e.to_string(),
            _ => say("hsession-map-do-item-couldn", &[]),
        })
    }

    pub fn add_baskets(&mut self, items: Vec<Basket>) -> Result<(), String> {
        let p = self
            .project
            .as_ref()
            .ok_or(say("panels-open-map-first", &[]))?;
        let mut added = Vec::new();
        for item in items {
            // An approved difference may introduce ids the map does not have yet.
            if item.difference.is_none()
                && (item.ids.is_empty() || item.ids.iter().any(|id| !p.details.contains_key(id)))
            {
                return Err(say("hsession-what-you-selected-no", &[]));
            }
            added.push(Todo {
                order_id: (item.approval.is_none() || item.difference.is_none())
                    .then(Todo::new_order_id),
                step: item
                    .ids
                    .first()
                    .cloned()
                    .unwrap_or_else(|| say("aw-map-change", &[])),
                note: item.note.clone(),
                checked: true,
                legacy_item: Some(item),
                ..Todo::default()
            });
        }
        for id in added.iter().flat_map(Todo::pending_targets) {
            self.prefs.begin_selection(id);
        }
        self.prefs.todos.extend(added);
        self.persist();
        Ok(())
    }

    /// Runs after a second capability check of the exact review the user confirmed.
    pub fn freeze_confirmed(&mut self) {
        if let Err(e) = self.confirm_review_selection() {
            self.error = e;
            return;
        }
        let (Some(p), Some(r)) = (&self.project, &self.review) else {
            return;
        };
        match dispatch::task_root().and_then(|root| r.freeze(p, &self.prefs, &root)) {
            Ok(id) => {
                let trial = r.trial.is_some();
                if !trial {
                    self.prefs.todos.retain(|todo| !r.entries.contains(todo));
                }
                self.review = None;
                self.persist();
                self.flush_prefs();
                self.refresh_tasks();
                self.open_task(&id);
                self.notice = say(
                    "hsession-frozen-waiting-for-you",
                    &[("task_name", &crate::view::task_name(self, &id))],
                );
                let mut navigation = json!({"event":"navigate","page":"tasks"});
                if trial {
                    navigation["trial"] = true.into();
                }
                self.events.push(navigation);
            }
            Err(e) => self.error = e,
        }
    }

    pub fn poll(&mut self) {
        let wake = self.wake.clone();
        chat::tick(self);
        checks::poll(self);
        host_actions::poll(self);
        source_links::poll(self);
        activity_work::poll(self);
        map_watch::poll(self);
        self.task_info.poll();
        if let Some(detail) = &mut self.opened
            && !self.work.active(&detail.card.id)
        {
            detail.poll_redlines(&wake);
            if detail.plan.is_some()
                && let Err(e) = self.comparisons.poll(&detail.card.work, &wake)
            {
                self.notice = e;
            }
        }
        self.repo_status
            .poll(self.project.as_ref().map(|p| p.repo.as_path()), &wake);
        // An open project's code is read and its changes watched from the start: the changes page and the marks on the
        // map need them. A directory overview deliberately skips both until a smaller submap is opened.
        let read = self
            .project
            .as_ref()
            .filter(|p| !p.is_overview() && !self.repos.map_only(&p.repo));
        self.facts
            .poll(read.map(|p| p.binding()), read.is_some(), &wake);
        let places = read.map(|p| crate::drill::places(self, &p.repo));
        self.drill_changes.poll(places, &wake);
        if let Some(done) = self.creating.poll() {
            self.first_map_made(done);
        }
        self.extensions.refresh();
        self.team.poll();
        self.repos.tick(&self.wake);
        self.repos.poll();
        self.orders.poll();
        self.previews.poll();
        self.orders.check_sources(&self.wake);
        self.see_changes();
        // Unrelated checkout activity (e.g. creating the temporary file
        // immediately before a rename) must not reopen a writer's proposal.
        let changed = self
            .watcher
            .as_ref()
            .is_none_or(map_watch::Watcher::proposal_changed);
        self.updates.poll_if_needed(self.project.as_ref(), changed);
        if let Some(p) = &self.project {
            self.updates.settle(p);
        }
        if self.pending_save.is_some_and(|due| Instant::now() >= due) {
            self.flush_prefs();
        }
    }

    pub fn shutdown(&mut self) {
        self.flush_prefs();
        self.chat.stop();
        self.team.shutdown();
        self.work.shutdown(Duration::from_secs(12));
    }

    /// How long the loop may sleep. With nothing running it waits for real input, so an idle
    /// window costs nothing.
    pub fn next_tick(&self, last_poll: Instant) -> Option<Duration> {
        let save = self
            .pending_save
            .map(|due| due.saturating_duration_since(Instant::now()));
        let chat = self
            .chat
            .busy()
            .then(|| Duration::from_secs(1).saturating_sub(last_poll.elapsed()));
        save.into_iter()
            .chain(chat)
            .chain(self.work.next_tick())
            .chain(self.drill_changes.next_tick())
            .chain(self.repos.next_check())
            .chain(self.orders.next_check())
            .min()
    }
}

fn remove_draft_todo(prefs: &mut Prefs) -> bool {
    let before = prefs.todos.len();
    prefs
        .todos
        .retain(|t| !t.map.as_ref().is_some_and(|m| m.kind == MapKind::Draft));
    before != prefs.todos.len()
}

/// Whether a first map failed because the code gives nothing to draw (no function that can become a step, or no code
/// reader installed), which reading again won't change, rather than for a reason that may pass.
fn nothing_to_draw(error: &str) -> bool {
    archmap_infra::first_map::is_nothing_to_draw(error)
        || error.split(':').next() == Some("ENGINE_UNAVAILABLE")
}

#[cfg(test)]
#[test]
fn two_reloads_before_one_save_keep_the_intermediate_target() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("map.json");
    let settings = tmp.path().join("settings.json");
    let revision = |id: &str, sites: &[&str]| {
        let raw = json!({"project":"orders","stages":[{"id":"A","nodes":[
            {"id":id, "title":"pay", "code":sites}
        ]}]});
        std::fs::write(&path, raw.to_string()).unwrap();
        Project::open(&path).unwrap()
    };
    let mut s = Session::new(Wake::channel().2);
    let original = revision("A1", &["old.py"]);
    s.prefs.ensure_model();
    s.prefs.todos.push(Todo {
        step: "A1".into(),
        note: "keep this".into(),
        ..Todo::default()
    });
    s.prefs.chat.steps.push("A1".into());
    s.prefs.remember_targets(&original.doc);
    project::save_settings(&settings, &original.key, &s.prefs).unwrap();
    s.project = Some(original);
    s.saved_prefs = s.prefs.snapshot();
    // The second revision retires the only location the disk copy knew.
    s.replace_map(revision("A1", &["old.py", "new.py"]));
    s.replace_map(revision("A2", &["new.py"]));
    assert!(s.pending_save.is_some());
    assert_eq!(s.prefs.todos[0].step, "A2");
    assert_eq!(s.prefs.chat.steps, ["A2"]);
    let p = s.project.as_ref().unwrap();
    project::save_changes(&settings, &p.key, &s.saved_prefs, &s.prefs, &p.doc).unwrap();
    let mut reopened = project::load_project(&settings, &p.key).unwrap().unwrap();
    reopened.follow_targets(&p.doc);
    assert_eq!(reopened.todos, s.prefs.todos);
    assert_eq!(reopened.chat.steps, s.prefs.chat.steps);
    assert_eq!(reopened.step_bindings, s.prefs.step_bindings);
}

#[cfg(test)]
mod first_map_tests {
    use super::nothing_to_draw;

    #[test]
    fn only_missing_functions_or_a_missing_reader_leave_nothing_to_draw() {
        for lang in ["zh-CN", "en"] {
            assert!(nothing_to_draw(&archmap_infra::first_map::nothing_to_draw(
                lang
            )));
        }
        assert!(nothing_to_draw(
            "ENGINE_UNAVAILABLE: expected CBM Windows amd64 0.9.0"
        ));
        for e in [
            "TIMEOUT",
            "SOURCE_CHANGED: a file changed",
            "ENGINE_ERROR: cannot start reader",
        ] {
            assert!(!nothing_to_draw(e), "{e}");
        }
    }
}
