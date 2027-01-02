//! Requests the window may send. Anything that acts on a task names the task and round the user
//! was looking at, so a late click can never land on something else.
use crate::{
    activity_work, agents, chat,
    creating::{Destination, DraftSource},
    dispatch::{Field, RoleSetting},
    host_actions::Operation,
    project::{self, Todo, legacy::Basket},
    roles, source_links,
    task_view::{AcceptanceProof, LogPage},
    view,
};
use archmap_infra::i18n::say;
use archmap_runtime::{
    acceptance::{ItemVerdict, Waiver},
    limits::RunLimits,
    run_host::TestCommand,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Deserialize)]
pub struct Request {
    #[serde(default)]
    pub id: Value,
    #[serde(flatten)]
    pub call: Call,
}

/// A step of a repository in the group, for comparing.
#[derive(Deserialize)]
pub struct CompareItem {
    repo: String,
    step: String,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Seen {
    task: String,
    attempt: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeenRun {
    attempt: u64,
    stage: String,
    started_at: u64,
}

#[derive(Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TaskAction {
    Implement {
        stage: String,
        expected: Option<String>,
    },
    Review {
        stage: String,
        expected: Option<String>,
    },
    Manual {
        stage: String,
        reason: String,
        passed: bool,
        stamp: String,
        #[serde(default)]
        items: Vec<ItemVerdict>,
    },
    Accept {
        #[serde(default)]
        waivers: Vec<Waiver>,
        /// Prepares the merge form right after the receipt is verified, in the same operation, so a
        /// second request does not meet the verification still in progress.
        #[serde(default)]
        prepare: bool,
        /// Required by the Unix window after it renders the current changes.
        /// Kept optional on the wire for existing WinUI clients.
        proof: Option<AcceptanceProof>,
    },
    Retry {
        reason: String,
        #[serde(default)]
        limits: Option<RunLimits>,
    },
    Recover,
    PrepareMerge,
    /// Confirms the exact merge form the user reviewed.
    Merge {
        snapshot: String,
        message: String,
        external: bool,
    },
    PrepareRevert,
    Revert {
        form: String,
        message: String,
    },
    CancelRevert,
    Tests {
        stage: String,
    },
    ConfigureTest {
        stage: String,
        name: String,
        command: TestCommand,
        /// Runs the test as soon as the command is saved, in the same operation, so a second request
        /// does not meet the save still in progress.
        #[serde(default)]
        run: bool,
    },
    RunTest {
        stage: String,
        name: String,
    },
    Handoff {
        stage: String,
        agent: String,
        model: String,
        effort: String,
        reason: String,
    },
    Export,
    Link {
        system: String,
        reference: String,
    },
    ImportLinks {
        raw: String,
    },
}

#[derive(Deserialize)]
#[serde(tag = "method", content = "params")]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Call {
    TeamConfig {},
    TeamValidate {
        config: Value,
    },
    TeamSave {
        config: Value,
    },
    TeamTemplate {
        template: archmap_runtime::team::templates::Template,
    },
    TeamImport {
        text: String,
    },
    TeamExport {},
    TeamRun {
        brief: String,
    },
    TeamRunTodos {
        order: Option<String>,
        revision: Option<String>,
        expected_config: Option<archmap_runtime::team::config::Config>,
    },
    TeamStop {
        run: String,
    },
    TeamPrepareMerge {
        run: String,
    },
    TeamConfirmMerge {
        confirmation: archmap_runtime::team::integration::Confirmation,
    },
    TeamCancelMerge {
        run: String,
    },
    TeamDiscardRun {
        run: String,
    },
    TeamRuns {},
    TeamOpenRun {
        run: String,
    },
    // Project
    /// A window must know whether pending edits reached disk before it closes.
    SavePreferences {},
    OpenProject {
        map: PathBuf,
        repo: Option<PathBuf>,
    },
    CreateMap {
        repo: PathBuf,
        map: Option<PathBuf>,
        #[serde(rename = "mapLanguage")]
        map_language: Option<String>,
        #[serde(default, rename = "reuseOnly")]
        reuse_only: bool,
        #[serde(default)]
        aside: bool,
    },
    /// Drafts an empty map in place or builds a separate draft from the active map's code.
    DraftFromCode {
        retry: Option<u64>,
        #[serde(rename = "copyFrom")]
        copy_from: Option<DraftSource>,
        #[serde(rename = "mapLanguage")]
        map_language: Option<String>,
        #[serde(default)]
        aside: bool,
    },
    /// Takes these items of the map update an agent handed in (with none named, all of them).
    TakeUpdate {
        #[serde(default)]
        keys: Vec<String>,
        #[serde(default)]
        revision: Option<String>,
    },
    /// Leaves these items of the map update out (with none named, the whole update).
    LeaveUpdate {
        #[serde(default)]
        keys: Vec<String>,
        #[serde(default)]
        revision: Option<String>,
    },
    /// The order that asks any agent to improve the open map and hand the update in beside it.
    ImproveOrder {},
    /// Adds the repositories in some folders to the repo group.
    AddRepos {
        folders: Vec<String>,
    },
    /// Takes a repository out of the repo group; its folder stays.
    RemoveRepo {
        name: String,
    },
    /// Clones a repository into a folder with the person's own Git, then adds it.
    CloneRepo {
        url: String,
        folder: String,
        #[serde(default)]
        branch: Option<String>,
    },
    /// Saves the repo group as a file to share (no paths of this computer in it).
    ExportGroup {
        path: String,
    },
    /// Takes in a shared repo group file; what is not on this computer is listed, to be cloned.
    ImportGroup {
        path: String,
    },
    /// Clones a repository the group names but this computer does not have, from its Git address.
    CloneMissing {
        name: String,
        folder: String,
    },
    /// Makes the system map of the repo group in the background.
    SystemMap {},
    /// Makes a new project in a folder (Git if it has none, a map for the plan) and adds it to the repo group.
    NewProject {
        folder: String,
        #[serde(default)]
        name: String,
    },
    /// Adds a step of a group repository to a new project's map, with the commit it came from.
    AddToProject {
        map: String,
        repo: String,
        step: String,
        #[serde(default)]
        stage: Option<String>,
    },
    /// How a planned step is used, and what to add and take out.
    SetPlan {
        map: String,
        step: String,
        how: String,
        #[serde(default)]
        add: String,
        #[serde(default)]
        remove: String,
        /// Functions it would take along that are left out, as `file:name`.
        #[serde(default)]
        drop: Vec<String>,
    },
    /// How far a new project has come, and whether its last change can be undone or redone.
    AssemblyProgress {
        map: String,
    },
    /// Undoes the last change made while putting the new project together (adding a step, saying how it is used).
    AssemblyUndo {
        map: Option<PathBuf>,
    },
    /// Does the last undone change again.
    AssemblyRedo {
        map: Option<PathBuf>,
    },
    /// What a step would take along: of the open project (from the code already read), or of another repository of
    /// the group (read in the background; the answer comes on the takePreview view).
    TakePreview {
        #[serde(default)]
        repo: Option<String>,
        step: String,
    },
    /// Writes the assembly order for a new project, in the background.
    AssemblyOrder {
        map: String,
    },
    /// Searches the module library of the repo group.
    SearchLibrary {
        query: String,
    },
    /// Asks each repository's remote what is new.
    CheckUpdates {},
    /// Two to four steps of the group's repositories side by side.
    CompareSteps {
        items: Vec<CompareItem>,
    },
    /// Shows a repository's map only, without reading its code (for very large ones), or reads it again.
    SetMapOnly {
        name: String,
        on: bool,
    },
    /// Asks the remotes once an hour, in the background, or stops.
    SetHourlyCheck {
        on: bool,
    },
    /// Pulls the named repositories (all of them when none is named), only as fast-forwards of clean checkouts.
    PullRepos {
        #[serde(default)]
        names: Vec<String>,
    },
    /// The person has seen what the last pull brought into the open checkout: its marks go.
    SeenPulled {},
    /// Turns an optional part of Coevon on or off, for the whole program.
    SetExtension {
        name: String,
        on: bool,
    },
    /// Says the background service's words in this language from now on (the window's choice).
    SetLanguage {
        code: String,
    },
    /// An order was copied for an agent: the files it covers, so changes can be told in or out of it.
    OrderScope {
        files: Vec<String>,
        #[serde(default)]
        revision: Option<String>,
        #[serde(default)]
        label: String,
    },
    CreateMapAside {
        asked: u64,
        aside: bool,
    },
    /// Stops making the first map identified by its reply; what it would have made is
    /// thrown away. The `creating` scope says when it has stopped.
    CancelCreateMap {
        asked: u64,
    },
    /// The person has looked at these stages of a first map; with none named, at all of it.
    ReviewDraft {
        #[serde(default)]
        stages: Vec<String>,
    },
    AddFeature {
        map: PathBuf,
        repo: PathBuf,
        revision: String,
        file: String,
        name: String,
    },
    DraftMap {},
    FixMap {},
    Recent {},
    RefreshRepo {},
    /// The path below the map, last place last; an empty path is the map itself.
    Drill {
        path: Vec<Value>,
    },
    OverviewFolder {
        revision: String,
        repo: PathBuf,
        id: String,
        folder: String,
    },
    /// Reading the code failed; try again.
    DrillRetry {},
    OpenSource {
        reference: Value,
        in_repo: bool,
        copy: bool,
    },
    // To-do list
    AddTodos {
        steps: Vec<String>,
    },
    /// Change notes written in the window, and approved map differences.
    AddBaskets {
        items: Vec<Basket>,
        project_key: Option<PathBuf>,
        revision: Option<String>,
    },
    CheckTodo {
        key: String,
        on: bool,
    },
    EditTodo {
        key: String,
        note: String,
    },
    TodoFiles {
        key: String,
        files: String,
    },
    MoveTodo {
        key: String,
        up: bool,
    },
    RemoveTodo {
        key: String,
    },
    CopyTodos {
        revision: Option<String>,
    },
    // Dispatch review
    PrepareReview {
        proposal: Option<usize>,
        revision: Option<String>,
    },
    PrepareTrial(crate::dispatch::Trial),
    CloseReview {},
    SetLimits {
        #[serde(flatten)]
        limits: RunLimits,
        revision: Option<String>,
    },
    SetRole {
        role: String,
        field: Field,
        value: String,
        revision: Option<String>,
    },
    SetScope {
        role: String,
        file: String,
        on: bool,
        revision: Option<String>,
    },
    SetDependency {
        role: String,
        stage: String,
        on: bool,
        revision: Option<String>,
    },
    RequireTest {
        role: String,
        name: String,
        revision: Option<String>,
    },
    CheckReview {},
    /// `revision` names the review the user confirmed, including later edits to it.
    FreezeReview {
        revision: String,
    },
    // Role defaults
    Roles {},
    SaveRoles {
        values: BTreeMap<String, RoleSetting>,
        saved: BTreeMap<String, RoleSetting>,
    },
    // Tasks
    RefreshTasks {},
    OpenTask {
        id: String,
    },
    TaskLog {
        page: LogPage,
    },
    TaskDiff {},
    ExportTaskDiff {
        seen: Seen,
    },
    StageDiff {
        stage: String,
    },
    OpenEditor {},
    TaskInfo {
        stage: Option<String>,
    },
    CloseTaskInfo {},
    RunTask {
        seen: Seen,
        run: TaskAction,
    },
    StopTask {
        task: String,
        // Older desktop clients only name the task; native confirmations name the run.
        seen: Option<SeenRun>,
    },
    CancelMerge {},
    // Conversation
    SetChat {
        mode: Option<chat::Mode>,
        provider: Option<String>,
        model: Option<String>,
        effort: Option<String>,
        history: Option<bool>,
    },
    AskAbout {
        project_key: PathBuf,
        revision: String,
        mode: chat::Mode,
        steps: Vec<String>,
        text: Option<String>,
        file: Option<String>,
    },
    ChatDraft {
        text: String,
        project_key: Option<PathBuf>,
        #[serde(default)]
        flush: bool,
    },
    ChatContext {
        add_step: Option<String>,
        remove_step: Option<String>,
        add_file: Option<String>,
        remove_file: Option<String>,
    },
    ChatPage {
        page: usize,
    },
    SendChat {
        mode: chat::Mode,
        text: String,
        project_key: Option<PathBuf>,
        #[serde(default)]
        allow_secrets: bool,
    },
    StopChat {},
    NewChat {},
    RefreshModels {},
    ChatFeedback {
        index: Option<usize>,
    },
    ImportPlan {
        index: usize,
    },
    ImportWork {
        index: usize,
        item: usize,
    },
    // Questions, map proposals and unmapped functions
    /// Reuse the overlay already read by the window. This only changes a view.
    SetDecisionEvidence {
        revision: String,
        repo: PathBuf,
        overlay: Value,
    },
    OpenActivity {
        task: bool,
    },
    ActOnActivity {
        action: activity_work::Action,
    },
    RecoverApproval {
        event: String,
    },
    CloseActivity {},
    /// Recorded activity of every agent in this workspace, read once.
    Agents {},
}

impl Call {
    pub fn starts_team_work(&self) -> bool {
        matches!(
            self,
            Self::TeamSave { .. }
                | Self::TeamTemplate { .. }
                | Self::TeamImport { .. }
                | Self::TeamRun { .. }
                | Self::TeamRunTodos { .. }
                | Self::TeamPrepareMerge { .. }
                | Self::TeamConfirmMerge { .. }
        )
    }

    /// Calls that start or change work of the strict workflow (an extension): refused while it is off. Reading its
    /// records, stopping a running task and cancelling a merge stay possible, so turning it off never strands a task.
    pub fn starts_strict_work(&self) -> bool {
        matches!(
            self,
            Call::PrepareReview { .. }
                | Call::PrepareTrial(_)
                | Call::SetLimits { .. }
                | Call::SetRole { .. }
                | Call::SetScope { .. }
                | Call::SetDependency { .. }
                | Call::RequireTest { .. }
                | Call::CheckReview { .. }
                | Call::FreezeReview { .. }
                | Call::SaveRoles { .. }
                | Call::RunTask { .. }
                | Call::ImportWork { .. }
                | Call::AskAbout {
                    mode: chat::Mode::Business,
                    ..
                }
                | Call::SendChat {
                    mode: chat::Mode::Business,
                    ..
                }
        )
    }
}

// Capture the interface language before starting the worker, even for older clients
// that omit mapLanguage. Agent requests have their own English default.
fn desktop_map_language(choice: Option<&str>) -> Result<&'static str, String> {
    match choice {
        None | Some("auto") => Ok(archmap_infra::i18n::current()),
        Some(code) => archmap_infra::first_map::map_language(Some(code)),
    }
}

fn todo<'a>(session: &'a mut crate::Session, key: &str) -> Result<(usize, &'a mut Todo), String> {
    let todos = &mut session.prefs.todos;
    let index = view::todo_keys(todos, session.project.as_ref())
        .iter()
        .position(|known| known == key)
        .ok_or(say("calls-do-item-has-changed", &[]))?;
    Ok((index, &mut todos[index]))
}

// Existing WinUI requests may omit the revision; native editors always pass it.
fn ensure_current_review(
    review: Option<&crate::dispatch::Review>,
    revision: Option<&str>,
) -> Result<(), String> {
    if let Some(revision) = revision
        && review.is_none_or(|review| view::review_revision(review) != revision)
    {
        return Err(say("calls-review-sheet-changed-before", &[]));
    }
    Ok(())
}

impl crate::Session {
    fn check_project(&self, expected: Option<PathBuf>) -> Result<(), String> {
        let p = self
            .project
            .as_ref()
            .ok_or_else(|| say("panels-open-map-first", &[]))?;
        if expected.is_some_and(|key| key != p.key) {
            return Err(say("engine-map-switched", &[]));
        }
        Ok(())
    }

    pub fn call(&mut self, call: Call) -> Result<Value, String> {
        if call.starts_team_work() {
            self.extensions.refresh();
            if !self.extensions.team {
                return Err("TEAM_DISABLED".into());
            }
        }
        if call.starts_strict_work() && !self.extensions.strict {
            return Err(archmap_infra::i18n::tr("host-strict-off", &[]));
        }
        match call {
            Call::TeamConfig {} => return self.team.config(),
            Call::TeamValidate { config } => return Ok(self.team.validate(&config.to_string())),
            Call::TeamSave { config } => return self.team.import(&config.to_string()),
            Call::TeamTemplate { template } => {
                return self.team.import(&json!(template.config()).to_string());
            }
            Call::TeamImport { text } => return self.team.import(&text),
            Call::TeamExport {} => {
                return Ok(String::from_utf8(self.team.project()?.export()?)
                    .map_err(|_| "TEAM_CONFIG_INVALID")?
                    .into());
            }
            Call::TeamRun { brief } => return self.team.start(brief, None, &self.wake),
            Call::TeamRunTodos {
                order,
                revision,
                expected_config,
            } => {
                if !self.prefs.todos.iter().any(|t| t.checked) {
                    return Err("TEAM_BRIEF_EMPTY".into());
                }
                // The native map already renders BasketText. It can supply that exact
                // copy along with its map excerpts; plan items use the host copy path.
                self.confirm_orders(revision.as_deref())?;
                let project = self.project.as_ref().ok_or("TEAM_PROJECT_REQUIRED")?;
                let brief =
                    order.unwrap_or_else(|| crate::team::todo_brief(project, &self.prefs.todos));
                return self.team.start(brief, expected_config.as_ref(), &self.wake);
            }
            Call::TeamStop { run } => {
                self.team.project()?.stop(&run)?;
                self.team.refresh();
            }
            Call::TeamRuns {} => return self.team.runs(),
            Call::TeamOpenRun { run } => return self.team.select(run),
            Call::TeamPrepareMerge { run } => {
                let sheet = self.team.project()?.prepare_merge(&run)?;
                self.team.select(run)?;
                return Ok(json!(sheet));
            }
            Call::TeamConfirmMerge { confirmation } => {
                let tip = self.team.project()?.confirm_merge(&confirmation)?;
                self.team.select(confirmation.run)?;
                return Ok(json!({"tip":tip}));
            }
            Call::TeamCancelMerge { run } => {
                self.team.project()?.cancel_merge(&run)?;
                self.team.select(run)?;
            }
            Call::TeamDiscardRun { run } => {
                self.team.project()?.discard(&run)?;
                self.team.select(run)?;
            }
            Call::SetDecisionEvidence {
                revision,
                repo,
                overlay,
            } => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                if p.revision != revision || p.repo != repo {
                    return Err(say("calls-map-was-switched-refresh", &[]));
                }
                if ["questions", "proposals", "tasks"]
                    .iter()
                    .any(|key| !overlay[key].is_array())
                {
                    return Err(say("calls-map-s-activity-list", &[]));
                }
                self.decision_evidence.replace_overlay(&overlay);
            }
            Call::SavePreferences {} => self.save_preferences()?,
            Call::OpenProject { map, repo } => self.open_project(&map, repo.as_deref(), true)?,
            Call::CreateMap {
                repo,
                map,
                map_language,
                aside,
                reuse_only,
            } => {
                if !repo.is_dir() {
                    return Err(say("pmaps-choose-repository-folder", &[]));
                }
                let ws = archmap_infra::Workspace::for_source(&repo)?;
                let kept = if map.is_none() {
                    project::maps::kept(&ws.source, &project::settings_path())
                        .map(|path| project::Project::open_bound(&path, Some(&ws.repo)))
                        .transpose()?
                } else {
                    None
                };
                let kept = match kept {
                    Some(p) if p.source != ws.source => {
                        return Err(say("lib-workspace-mismatch-source-folder", &[]));
                    }
                    Some(p) if p.doc.nodes().next().is_some() => {
                        let path = p.path.clone();
                        self.use_project(p, &path, false)?;
                        return Ok(crate::creating::reply(&ws, json!({"opened": true})));
                    }
                    other => other,
                };
                if reuse_only || self.creating.busy() {
                    return Err(say("calls-map-being-made-for", &[]));
                }
                let (place, destination) = if let Some(p) = kept {
                    (
                        project::maps::redraw_place(&p)?,
                        Destination::PickedEmpty {
                            key: p.key,
                            revision: p.revision,
                        },
                    )
                } else {
                    (
                        project::maps::place(ws, map.as_deref(), &project::settings_path())?,
                        Destination::New,
                    )
                };
                let lang = desktop_map_language(map_language.as_deref())?;
                return Ok(self
                    .creating
                    .start(place, destination, aside, lang, &self.wake));
            }
            Call::DraftFromCode {
                aside,
                retry,
                copy_from,
                map_language,
            } => {
                if self.creating.busy() {
                    return Err(say("calls-map-being-made-for", &[]));
                }
                let previous;
                let (p, copy) = if let Some(asked) = retry {
                    // Retry the particular failed redraw, even if its custom map is no longer open.
                    let (source, copy) = self
                        .creating
                        .retry_redraw
                        .as_ref()
                        .filter(|_| asked == self.creating.asked)
                        .ok_or_else(|| say("entry-map-wasn-t-made", &[]))?;
                    previous = project::Project::open_bound(&source.map, Some(&source.repo))?;
                    (&previous, *copy)
                } else {
                    let p = self
                        .project
                        .as_ref()
                        .ok_or_else(|| say("panels-open-map-first", &[]))?;
                    if let Some(source) = &copy_from {
                        let same_map = source.map.canonicalize().is_ok_and(|map| map == p.path);
                        let same_repo = source.repo.canonicalize().is_ok_and(|repo| {
                            p.repo.canonicalize().is_ok_and(|current| current == repo)
                        });
                        if !same_map || !same_repo {
                            return Err(say("engine-map-switched", &[]));
                        }
                    }
                    (p, copy_from.is_some())
                };
                let lang = desktop_map_language(map_language.as_deref())?;
                let (place, destination) = if copy {
                    let place = project::maps::rebuild_place(
                        p,
                        &project::settings_path(),
                        self.creating.asked + 1,
                    )?;
                    (
                        place,
                        Destination::RebuildCopy {
                            source: DraftSource {
                                map: p.path.clone(),
                                repo: p.repo.clone(),
                            },
                        },
                    )
                } else {
                    (
                        project::maps::redraw_place(p)?,
                        Destination::RedrawOpen {
                            key: p.key.clone(),
                            revision: p.revision.clone(),
                            repo: p.repo.clone(),
                        },
                    )
                };
                return Ok(self
                    .creating
                    .start(place, destination, aside, lang, &self.wake));
            }
            Call::SetExtension { name, on } => self.extensions.set(&name, on)?,
            Call::SetLanguage { code } => {
                if !archmap_infra::i18n::set(&code) {
                    return Err(archmap_infra::i18n::tr("host-language-unknown", &[]));
                }
                if let Some(project) = &mut self.project {
                    project.refresh_role_names();
                }
                self.team.refresh();
                return Ok(json!({"language": archmap_infra::i18n::current()}));
            }
            Call::AddRepos { folders } => return self.repos.add_folders(&folders),
            Call::RemoveRepo { name } => self.repos.remove(&name)?,
            Call::CloneRepo {
                url,
                folder,
                branch,
            } => {
                let name = self.repos.clone_into(
                    &url,
                    std::path::Path::new(&folder),
                    branch,
                    &self.wake,
                )?;
                return Ok(json!({"name": name}));
            }
            Call::ExportGroup { path } => self.repos.export(std::path::Path::new(&path))?,
            Call::ImportGroup { path } => return self.repos.import(std::path::Path::new(&path)),
            Call::CloneMissing { name, folder } => {
                self.repos
                    .fetch_missing(&name, std::path::Path::new(&folder), &self.wake)?
            }
            Call::SearchLibrary { query } => {
                return Ok(self.repos.search(&query, &crate::project::settings_path()));
            }
            Call::NewProject { folder, name } => {
                let map = crate::assembly::new_project(std::path::Path::new(&folder), &name)?;
                self.repos.add_folders(std::slice::from_ref(&folder))?;
                return Ok(json!({"map": map}));
            }
            Call::AddToProject {
                map,
                repo,
                step,
                stage,
            } => {
                let (dir, url) = self
                    .repos
                    .place_of(&repo)
                    .ok_or(say("calls-repository-isn-t-in", &[]))?;
                let (id, edit) = crate::assembly::add_step(
                    std::path::Path::new(&map),
                    &repo,
                    &dir,
                    url,
                    &step,
                    stage.as_deref(),
                    &crate::project::settings_path(),
                )?;
                self.assembly_history.record(
                    edit,
                    say("calls-added-from", &[("repo", &repo), ("step", &step)]),
                );
                let mut reply = crate::assembly::warnings(std::path::Path::new(&map), &id);
                reply["id"] = id.into();
                return Ok(reply);
            }
            Call::SetPlan {
                map,
                step,
                how,
                add,
                remove,
                drop,
            } => {
                let edit = crate::assembly::set_plan(
                    std::path::Path::new(&map),
                    &step,
                    &how,
                    &add,
                    &remove,
                    &drop,
                )?;
                self.assembly_history
                    .record(edit, say("calls-changed-how-used", &[("step", &step)]));
            }
            Call::AssemblyProgress { map } => {
                let path = std::path::Path::new(&map);
                return crate::assembly::progress(path, &self.assembly_history);
            }
            Call::AssemblyUndo { map } => {
                let label = self.assembly_history.undo(map.as_deref())?;
                return Ok(json!({"undone": label}));
            }
            Call::AssemblyRedo { map } => {
                let label = self.assembly_history.redo(map.as_deref())?;
                return Ok(json!({"redone": label}));
            }
            Call::TakePreview { repo, step } => {
                let key = format!("{}|{step}", repo.as_deref().unwrap_or(""));
                return match repo {
                    Some(name) => {
                        let (dir, _) = self
                            .repos
                            .place_of(&name)
                            .ok_or(say("calls-repository-isn-t-in-2", &[]))?;
                        Ok(self.previews.start(
                            key,
                            dir,
                            crate::project::settings_path(),
                            step,
                            &self.wake,
                        ))
                    }
                    None => {
                        let p = self
                            .project
                            .as_ref()
                            .ok_or(say("panels-open-map-first", &[]))?;
                        let Some(index) = self.facts.index.clone() else {
                            return Ok(json!({"key": key, "state": "reading"}));
                        };
                        let root = archmap_infra::map_code::root_of(&p.binding());
                        let made = crate::assembly::preview_open(&p.doc, &root, &index, &step);
                        Ok(self.previews.ready(key, made))
                    }
                };
            }
            Call::AssemblyOrder { map } => self.orders.start(
                map.into(),
                self.repos.places(),
                crate::project::settings_path(),
                &self.wake,
            ),
            Call::SystemMap {} => self
                .repos
                .build_system(&crate::project::settings_path(), &self.wake)?,
            Call::CheckUpdates {} => self.repos.check_updates(&self.wake),
            Call::SetHourlyCheck { on } => self.repos.set_hourly(on)?,
            Call::SetMapOnly { name, on } => self.repos.set_map_only(&name, on)?,
            Call::CompareSteps { items } => {
                let items: Vec<(String, String)> =
                    items.into_iter().map(|i| (i.repo, i.step)).collect();
                return self.repos.compare(&items, &crate::project::settings_path());
            }
            Call::PullRepos { names } => self.repos.pull(&names, &self.wake),
            Call::SeenPulled {} => {
                let repo = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?
                    .repo
                    .clone();
                self.repos.seen_pulled(&repo);
            }
            Call::OrderScope {
                files,
                label,
                revision,
            } => {
                let project = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                if let Some(revision) = revision {
                    crate::assembly::verify_order(&project.path, &revision)?;
                }
                let at = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                let mut files: Vec<String> =
                    files.into_iter().map(|f| f.replace('\\', "/")).collect();
                files.sort();
                files.dedup();
                self.prefs.order_scope = Some(crate::project::OrderScope { files, label, at });
                self.persist();
                self.workspace_key.clear();
            }
            Call::CreateMapAside { asked, aside } => {
                self.creating.set_aside(asked, aside);
            }
            Call::CancelCreateMap { asked } => {
                self.creating.cancel(asked);
            }
            Call::TakeUpdate { keys, revision } => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                self.updates.take(p, &keys, revision.as_deref())?;
                crate::map_watch::reload(self)?;
            }
            Call::LeaveUpdate { keys, revision } => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                self.updates.leave(p, &keys, revision.as_deref())?;
            }
            Call::ImproveOrder {} => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                return Ok(Value::String(crate::map_updates::order(p)?));
            }
            Call::AddFeature {
                map,
                repo,
                revision,
                file,
                name,
            } => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                if self.review.is_some() || self.checks.preparing() || self.checks.busy() {
                    return Err(say("guide-review-pending", &[]));
                }
                if p.path != map || p.repo != repo || p.revision != revision {
                    return Err(say("guide-stale", &[]));
                }
                archmap_infra::guide::add_feature(
                    &p.doc,
                    &p.binding(),
                    &p.path,
                    &revision,
                    &file,
                    &name,
                )?;
                crate::map_watch::reload(self)?;
            }
            Call::ReviewDraft { stages } => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                let (path, repo) = (p.path.clone(), p.repo.clone());
                archmap_infra::map_edit::mutate(
                    &path,
                    Some(&repo),
                    Some(&p.revision),
                    |doc| {
                        let all = stages.is_empty();
                        if let Some(list) = doc
                            .get_mut("draft")
                            .and_then(|d| d.get_mut("unreviewed"))
                            .and_then(Value::as_array_mut)
                        {
                            list.retain(|v| {
                                !v.as_str().is_some_and(|id| stages.iter().any(|s| s == id))
                            });
                        }
                        let finished = all
                            || doc["draft"]["unreviewed"]
                                .as_array()
                                .is_none_or(Vec::is_empty);
                        // Looked at in full, it is a map like any other: its own words stop calling it a draft.
                        if finished && let Some(map) = doc.as_object_mut() {
                            if archmap_infra::guide::keep_web_groups(&p.doc) {
                                map.entry("guideGrouping").or_insert(json!("web-files"));
                            }
                            map.remove("draft");
                            archmap_infra::first_map::reviewed(map);
                        }
                        Ok(())
                    },
                    |_| Ok(()),
                )?;
                crate::map_watch::reload(self)?;
            }
            Call::DraftMap {} => self.add_map_todo(archmap_runtime::run_host::MapKind::Draft)?,
            Call::FixMap {} => self.add_map_todo(archmap_runtime::run_host::MapKind::Fix)?,
            Call::Recent {} => {
                let rows = project::recent::list().map_err(|e| e.to_string())?;
                return Ok(rows
                    .iter()
                    .map(|entry| {
                        json!({
                            "map": entry.map,
                            "repo": entry.repo,
                            "label": crate::tone::display_path(&entry.map),
                        })
                    })
                    .collect());
            }
            Call::Drill { path } => {
                if path.len() > 64 {
                    return Err(say("calls-path-too-long-go", &[]));
                }
                if path != self.drill {
                    self.facts.recheck();
                }
                self.drill = path;
                return Ok(Value::Null);
            }
            Call::OverviewFolder {
                revision,
                repo,
                id,
                folder,
            } => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                if p.revision != revision || p.repo != repo {
                    return Err(say("calls-map-was-switched-refresh", &[]));
                }
                if self.repos.map_only(&p.repo) {
                    return Err(crate::repo_group::map_only());
                }
                return Ok(json!({"source": p.overview_folder(&id, &folder)?}));
            }
            Call::DrillRetry {} => {
                self.facts.retry();
                return Ok(Value::Null);
            }
            Call::RefreshRepo {} => {
                self.repo_status.refresh();
                self.comparisons.refresh();
                if let Some(p) = &mut self.project {
                    p.refresh_problems();
                }
            }
            Call::OpenSource {
                reference,
                in_repo,
                copy,
            } => {
                let link = source_links::Link::parse(&reference, in_repo)
                    .ok_or(say("calls-record-has-no-source", &[]))?;
                source_links::start(self, link, copy);
            }

            Call::AddTodos { steps } => self.add_todos(&steps),
            Call::AddBaskets {
                items,
                project_key,
                revision,
            } => {
                self.check_project(project_key)?;
                if let Some(expected) = revision
                    && self.project.as_ref().is_none_or(|p| p.revision != expected)
                {
                    return Err(say("guide-stale", &[]));
                }
                self.add_baskets(items)?;
            }
            Call::CheckTodo { key, on } => {
                todo(self, &key)?.1.checked = on;
                self.persist();
            }
            Call::EditTodo { key, note } => {
                let target = if key.starts_with("note-") {
                    let p = self
                        .project
                        .as_ref()
                        .ok_or_else(|| say("panels-open-map-first", &[]))?;
                    let mut rows = self
                        .prefs
                        .todos
                        .iter_mut()
                        .filter(|t| view::note_key(t, p).as_ref() == Some(&key));
                    let Some(row) = rows.next().filter(|_| rows.next().is_none()) else {
                        return Err(say("calls-do-item-has-changed", &[]));
                    };
                    row
                } else {
                    todo(self, &key)?.1
                };
                target.rewrite(note)?;
                self.persist();
            }
            Call::TodoFiles { key, files } => {
                let (_, item) = todo(self, &key)?;
                item.work
                    .as_mut()
                    .ok_or(say("calls-only-items-business-plan", &[]))?
                    .allowed_files = files;
                self.persist();
            }
            Call::MoveTodo { key, up } => {
                let (index, _) = todo(self, &key)?;
                let other = if up {
                    index.checked_sub(1)
                } else {
                    Some(index + 1)
                };
                if let Some(other) = other.filter(|other| *other < self.prefs.todos.len()) {
                    self.prefs.todos.swap(index, other);
                    self.persist();
                }
            }
            Call::RemoveTodo { key } => {
                let (index, _) = todo(self, &key)?;
                self.prefs.todos.remove(index);
                self.persist();
            }
            Call::CopyTodos { revision } => {
                if self.project.is_some() {
                    self.confirm_orders(revision.as_deref())?;
                }
                return Ok(crate::team::copy_todos(&self.prefs.todos).into());
            }

            Call::PrepareReview { proposal, revision } => {
                if proposal.is_none() {
                    self.confirm_orders(revision.as_deref())?;
                }
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                self.review = None;
                self.checks
                    .prepare_source(p, &self.prefs, proposal, None, self.wake.clone());
            }
            Call::PrepareTrial(request) => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                if self.review.is_some() || self.checks.preparing() || self.checks.busy() {
                    return Err(say("guide-review-pending", &[]));
                }
                self.checks
                    .prepare_source(p, &self.prefs, None, Some(request), self.wake.clone());
            }
            Call::CloseReview {} => {
                self.review = None;
                self.checks = Default::default();
            }
            Call::SetLimits { limits, revision } => {
                ensure_current_review(self.review.as_ref(), revision.as_deref())?;
                let review = self
                    .review
                    .as_mut()
                    .ok_or(say("calls-dispatch-review-sheet-has", &[]))?;
                limits.validate()?;
                review.limits = limits;
            }
            Call::SetRole {
                role,
                field,
                value,
                revision,
            } => {
                ensure_current_review(self.review.as_ref(), revision.as_deref())?;
                let review = self
                    .review
                    .as_mut()
                    .ok_or(say("calls-dispatch-review-sheet-has", &[]))?;
                let owner = review
                    .assignments
                    .get(&role)
                    .ok_or(say("calls-role-can-t-be", &[]))?
                    .role
                    .clone();
                let mut choice = review
                    .choices
                    .get(&role)
                    .ok_or(say("calls-role-s-settings-can", &[]))?
                    .clone();
                choice.set(field, value);
                for (stage, a) in review
                    .assignments
                    .iter_mut()
                    .filter(|(_, a)| a.role == owner)
                {
                    a.provider.clone_from(&choice.provider);
                    a.model.clone_from(&choice.model);
                    a.effort.clone_from(&choice.effort);
                    a.reviewer.clone_from(&choice.reviewer);
                    review.choices.insert(stage.clone(), choice.clone());
                }
                if review.trial.is_none() {
                    self.prefs.roles.insert(owner, choice);
                    self.persist();
                }
            }
            Call::SetScope {
                role,
                file,
                on,
                revision,
            } => {
                ensure_current_review(self.review.as_ref(), revision.as_deref())?;
                let review = self
                    .review
                    .as_mut()
                    .ok_or(say("calls-dispatch-review-sheet-has", &[]))?;
                review.set_scope(&role, file, on)?;
            }
            Call::SetDependency {
                role,
                stage,
                on,
                revision,
            } => {
                ensure_current_review(self.review.as_ref(), revision.as_deref())?;
                let review = self
                    .review
                    .as_mut()
                    .ok_or(say("calls-dispatch-review-sheet-has", &[]))?;
                if role == stage || !review.assignments.contains_key(&stage) {
                    return Err(say("calls-phase-depends-on-isn", &[]));
                }
                let assignment = review
                    .assignments
                    .get_mut(&role)
                    .ok_or(say("calls-role-can-t-be", &[]))?;
                if on {
                    assignment.depends_on.insert(stage);
                } else {
                    assignment.depends_on.remove(&stage);
                }
            }
            Call::RequireTest {
                role,
                name,
                revision,
            } => {
                ensure_current_review(self.review.as_ref(), revision.as_deref())?;
                let name = name.trim();
                if name.is_empty() {
                    return Err(say("calls-enter-test-name", &[]));
                }
                let review = self
                    .review
                    .as_mut()
                    .ok_or(say("calls-dispatch-review-sheet-has", &[]))?;
                review.require_test(&role, name)?;
            }
            Call::CheckReview {} => {
                self.confirm_review_selection()?;
                let review = self
                    .review
                    .as_ref()
                    .ok_or(say("calls-dispatch-review-sheet-has", &[]))?;
                self.checks.start(review, false, self.wake.clone())?;
            }
            Call::FreezeReview { revision } => {
                self.confirm_review_selection()?;
                let review = self
                    .review
                    .as_ref()
                    .ok_or(say("calls-dispatch-review-sheet-has", &[]))?;
                if view::review_revision(review) != revision {
                    return Err(say("calls-review-sheet-changed-before", &[]));
                }
                self.checks.start(review, true, self.wake.clone())?;
            }

            Call::Roles {} => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                return roles::view(p, &self.prefs);
            }
            Call::SaveRoles { values, saved } => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                self.prefs.roles = roles::save(p, &self.prefs, values, saved)?;
                self.roles_saved();
                // A prepared review still holds the old choices.
                self.review = None;
                self.notice = say("calls-project-s-roles-are", &[]);
            }

            Call::RefreshTasks {} => self.refresh_tasks(),
            Call::OpenTask { id } => self.open_task(&id),
            Call::TaskLog { page } => self.detail()?.log_page(page)?,
            Call::TaskDiff {} => {
                self.comparisons.refresh();
                self.detail()?.diff()?;
            }
            Call::ExportTaskDiff { seen } => {
                let d = self.detail()?;
                if d.card.id != seen.task || d.attempt != seen.attempt {
                    return Err(say("calls-task-or-round-has", &[]));
                }
                return Ok(json!({"file":d.export_diff()?}));
            }
            Call::StageDiff { stage } => self.detail()?.stage_diff(&stage)?,
            Call::OpenEditor {} => self.detail()?.card.open_editor()?,
            Call::TaskInfo { stage } => crate::task_info::open(self, stage),
            Call::CloseTaskInfo {} => self.task_info = Default::default(),
            Call::RunTask { seen, run } => self.run_task(&seen, run)?,
            // Stopping is always safe, so it does not depend on which page is open.
            Call::StopTask { task, seen } => {
                if let Some(seen) = seen {
                    let current_round = self.opened.as_ref().is_some_and(|detail| {
                        detail.card.id == task && detail.attempt == seen.attempt
                    });
                    let current_run = self.work.get(&task).is_some_and(|run| {
                        run.stage == Some(seen.stage.as_str()) && run.started_at == seen.started_at
                    });
                    if !(current_round && current_run) {
                        return Err(say("calls-task-or-round-has", &[]));
                    }
                }
                self.work.stop(&task)?;
            }
            Call::CancelMerge {} => self.merge = None,

            Call::SetChat {
                mode,
                provider,
                model,
                effort,
                history,
            } => {
                if let Some(provider) = provider {
                    if !matches!(provider.as_str(), "codex" | "claude" | "gemini") {
                        return Err(say("calls-choose-codex-claude-or", &[]));
                    }
                    self.prefs.chat.select_provider(&provider);
                    chat::refresh_context(self);
                }
                if let Some(mode) = mode {
                    self.chat.mode = mode;
                    self.chat.page = 0;
                }
                if let Some(model) = model {
                    self.prefs.chat.model = model;
                }
                if let Some(effort) = effort {
                    self.prefs.chat.effort = effort;
                }
                if let Some(history) = history {
                    self.chat.history = history;
                    self.chat.page = 0;
                }
                self.persist();
            }
            Call::AskAbout {
                project_key,
                revision,
                mode,
                steps,
                text,
                file,
            } => {
                self.check_project(Some(project_key))?;
                if self.project.as_ref().is_none_or(|p| p.revision != revision) {
                    return Err(say("guide-stale", &[]));
                }
                chat::ask_about(self, mode, steps, text, file)?;
            }
            Call::ChatDraft {
                text,
                project_key,
                flush,
            } => {
                self.check_project(project_key)?;
                if self.prefs.chat.draft != text {
                    self.prefs.chat.draft = text;
                    self.persist();
                }
                chat::refresh_context(self);
                // Native debounced writes need a durable acknowledgement. Older
                // callers still use the timer or an explicit savePreferences.
                if flush {
                    self.save_preferences()?;
                }
            }
            Call::ChatContext {
                add_step,
                remove_step,
                add_file,
                remove_file,
            } => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                if let Some(id) = &add_step
                    && !p.details.contains_key(id)
                {
                    return Err(say("calls-step-no-longer-on", &[]));
                }
                let add_file = add_file.map(|name| name.trim().trim_start_matches('@').to_owned());
                if let Some(name) = &add_file {
                    chat::attachment(&p.repo, name)?;
                }
                if let Some(id) = add_step
                    && !self.prefs.chat.steps.contains(&id)
                {
                    self.prefs.begin_selection(&id);
                    self.prefs.chat.steps.push(id);
                }
                let context = &mut self.prefs.chat;
                if let Some(id) = remove_step {
                    context.steps.retain(|known| *known != id);
                }
                if let Some(name) = add_file
                    && !context.files.contains(&name)
                {
                    context.files.push(name);
                }
                if let Some(name) = remove_file {
                    context.files.retain(|known| *known != name);
                }
                chat::refresh_context(self);
                self.persist();
            }
            Call::ChatPage { page } => self.chat.page = page,
            Call::SendChat {
                mode,
                text,
                project_key,
                allow_secrets,
            } => {
                self.check_project(project_key)?;
                chat::send(self, mode, &text, allow_secrets)?;
            }
            Call::StopChat {} => chat::stop_current(self),
            Call::NewChat {} => chat::new_conversation(self),
            Call::RefreshModels {} => {
                let provider = self.prefs.chat.provider.clone();
                self.chat.refresh_models(&provider, &self.wake.clone());
            }
            Call::ChatFeedback { index } => chat::feedback(self, index)?,
            Call::ImportPlan { index } => chat::import_plan(self, index)?,
            Call::ImportWork { index, item } => chat::import_work(self, index, item)?,

            Call::OpenActivity { task } => activity_work::open(self, task)?,
            Call::ActOnActivity { action } => activity_work::act(self, action)?,
            Call::RecoverApproval { event } => activity_work::recover(self, &event)?,
            Call::CloseActivity {} => activity_work::close(self),
            Call::Agents {} => {
                let p = self
                    .project
                    .as_ref()
                    .ok_or(say("panels-open-map-first", &[]))?;
                return agents::snapshot(p);
            }
        }
        Ok(Value::Null)
    }

    fn detail(&mut self) -> Result<&mut crate::task_view::Detail, String> {
        self.opened
            .as_mut()
            .ok_or_else(|| say("calls-choose-task-first", &[]))
    }

    fn check_native_stage(
        &self,
        detail: &crate::task_view::Detail,
        stage: &str,
        expected: Option<&str>,
        review: bool,
    ) -> Result<(), String> {
        if let Some(expected) = expected {
            let next = detail
                .plan
                .as_ref()
                .map(|plan| detail.facts(plan, self.work.active(&detail.card.id)).next());
            let action = if review {
                crate::next::Next::Review(stage.into())
            } else {
                crate::next::Next::Start(stage.into())
            };
            if expected != action.name()
                || next.as_ref() != Some(&action)
                || (review
                    && detail
                        .inputs
                        .get(stage)
                        .is_none_or(|input| input.reviewer.provider == "manual"))
            {
                return Err(say("calls-task-or-round-has", &[]));
            }
        }
        if let Some(reason) = view::stage_execution_blocked() {
            return Err(reason.into());
        }
        Ok(())
    }

    fn run_task(&mut self, seen: &Seen, run: TaskAction) -> Result<(), String> {
        let detail = self
            .opened
            .as_ref()
            .filter(|d| d.card.id == seen.task && d.attempt == seen.attempt)
            .ok_or(say("calls-task-or-round-has", &[]))?;
        let operation = match run {
            TaskAction::Implement { stage, expected } => {
                self.check_native_stage(detail, &stage, expected.as_deref(), false)?;
                Operation::Implement(stage)
            }
            TaskAction::Review { stage, expected } => {
                self.check_native_stage(detail, &stage, expected.as_deref(), true)?;
                Operation::Review(stage)
            }
            TaskAction::Manual {
                stage,
                reason,
                passed,
                stamp,
                items,
            } => {
                if reason.trim().is_empty() {
                    return Err(say("calls-enter-review-reason", &[]));
                }
                if detail.stamp.as_deref() != Some(stamp.as_str()) {
                    return Err(say("calls-task-or-round-has", &[]));
                }
                Operation::Manual(stage, reason, passed, stamp, items)
            }
            TaskAction::Accept {
                waivers,
                prepare,
                proof,
            } => {
                let proof = if let Some(proof) = proof {
                    if detail.acceptance_proof().as_ref() != Some(&proof) {
                        return Err(say("mod-content-differs-from-proof", &[]));
                    }
                    Some((detail.journal_revision(), proof.snapshot))
                } else if cfg!(windows) {
                    None
                } else {
                    return Err("Load current changes before confirming acceptance.".into());
                };
                Operation::Accept(waivers, prepare, proof)
            }
            TaskAction::Retry { reason, limits } => {
                if let Some(limits) = limits {
                    limits.validate()?;
                }
                Operation::Retry(reason, limits)
            }
            TaskAction::Recover => Operation::Recover,
            TaskAction::PrepareMerge => Operation::PrepareIntegration,
            TaskAction::PrepareRevert => {
                Operation::PrepareRevert(view::task_name(self, &seen.task))
            }
            TaskAction::Revert { form, message } => Operation::Revert(
                self.revert
                    .as_ref()
                    .filter(|(id, _)| *id == seen.task)
                    .map(|(_, p)| p.clone()),
                form,
                message,
            ),
            TaskAction::CancelRevert => {
                self.work.cancel_revert(&seen.task)?;
                self.revert = None;
                return Ok(());
            }
            TaskAction::Merge {
                snapshot,
                message,
                external,
            } => {
                let (_, form) = self
                    .merge
                    .as_ref()
                    .filter(|(task, form)| *task == seen.task && form.snapshot == snapshot)
                    .ok_or(say("calls-what-will-be-merged", &[]))?;
                if message.trim().is_empty() {
                    return Err(say("calls-enter-message", &[]));
                }
                if form.external_map.is_some() && !external {
                    return Err(say("calls-confirm-external-map-s", &[]));
                }
                let mut confirmed = form.clone();
                confirmed.message = message;
                confirmed.confirm_external = external;
                Operation::Integrate(confirmed)
            }
            TaskAction::Tests { stage } => {
                if !detail
                    .plan
                    .as_ref()
                    .is_some_and(|p| p.assignments.contains_key(&stage))
                {
                    return Err(say("calls-role-can-t-be", &[]));
                }
                Operation::Tests(stage)
            }
            TaskAction::ConfigureTest {
                stage,
                name,
                command,
                run: false,
            } => Operation::Configure(stage, name, command),
            TaskAction::ConfigureTest {
                stage,
                name,
                command,
                run: true,
            } => Operation::ConfigureRun(stage, name, command),
            TaskAction::RunTest { stage, name } => Operation::RunTest(stage, name),
            TaskAction::Handoff {
                stage,
                agent,
                model,
                effort,
                reason,
            } => Operation::Handoff(stage, agent, model, effort, reason),
            TaskAction::Export => Operation::ExportTask,
            TaskAction::Link { system, reference } => Operation::LinkBoard(system, reference),
            TaskAction::ImportLinks { raw } => Operation::ImportLinks(raw),
        };
        let card = detail.card.clone();
        self.work
            .start(&card, seen.attempt, operation, &self.wake)?;
        self.merge = None;
        self.revert = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::TaskAction;

    #[test]
    fn a_saved_test_command_can_ask_to_run_in_the_same_operation() {
        let parse = |run: &str| {
            serde_json::from_str::<TaskAction>(&format!(
                r#"{{"action":"configureTest","stage":"backend","name":"unit","command":{{"program":"C:/py/python.exe","args":["-q"],"timeout_seconds":60}}{run}}}"#
            ))
            .unwrap()
        };
        assert!(matches!(
            parse(r#","run":true"#),
            TaskAction::ConfigureTest { run: true, .. }
        ));
        // A window that only saves sends no flag, and nothing runs.
        assert!(matches!(
            parse(""),
            TaskAction::ConfigureTest { run: false, .. }
        ));
    }

    #[test]
    fn accepting_can_ask_for_the_merge_form_in_the_same_operation() {
        let parse = |json: &str| serde_json::from_str::<TaskAction>(json).unwrap();
        assert!(matches!(
            parse(r#"{"action":"accept","prepare":true}"#),
            TaskAction::Accept { prepare: true, .. }
        ));
        assert!(matches!(
            parse(r#"{"action":"accept","waivers":[]}"#),
            TaskAction::Accept { prepare: false, .. }
        ));
    }
}
