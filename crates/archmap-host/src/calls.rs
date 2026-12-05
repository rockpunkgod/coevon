//! Requests the window may send. Anything that acts on a task names the task and round the user
//! was looking at, so a late click can never land on something else.
use crate::{
    activity_work, agents, chat,
    dispatch::{Field, RoleSetting},
    host_actions::Operation,
    project::{self, Todo, legacy::Basket},
    roles, source_links,
    task_view::LogPage,
    view,
};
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
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TaskAction {
    Implement {
        stage: String,
    },
    Review {
        stage: String,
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
    // Project
    OpenProject {
        map: PathBuf,
        repo: Option<PathBuf>,
    },
    CreateMap {
        repo: PathBuf,
        map: Option<PathBuf>,
    },
    /// Takes these items of the map update an agent handed in (with none named, all of them).
    TakeUpdate {
        #[serde(default)]
        keys: Vec<String>,
    },
    /// Leaves these items of the map update out (with none named, the whole update).
    LeaveUpdate {
        #[serde(default)]
        keys: Vec<String>,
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
    AssemblyUndo {},
    /// Does the last undone change again.
    AssemblyRedo {},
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
        label: String,
    },
    /// Stops making a first map; what it would have made is thrown away.
    CancelCreateMap {},
    /// The person has looked at these stages of a first map; with none named, at all of it.
    ReviewDraft {
        #[serde(default)]
        stages: Vec<String>,
    },
    DraftMap {},
    FixMap {},
    Recent {},
    RefreshRepo {},
    /// The path below the map, last place last; an empty path is the map itself.
    Drill {
        path: Vec<Value>,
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
    CopyTodos {},
    // Dispatch review
    PrepareReview {
        proposal: Option<usize>,
    },
    CloseReview {},
    SetLimits(RunLimits),
    SetRole {
        role: String,
        field: Field,
        value: String,
    },
    SetScope {
        role: String,
        file: String,
        on: bool,
    },
    SetDependency {
        role: String,
        stage: String,
        on: bool,
    },
    RequireTest {
        role: String,
        name: String,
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
    ChatDraft {
        text: String,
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
    /// Calls that start or change work of the strict workflow (an extension): refused while it is off. Reading its
    /// records, stopping a running task and cancelling a merge stay possible, so turning it off never strands a task.
    pub fn starts_strict_work(&self) -> bool {
        matches!(
            self,
            Call::PrepareReview { .. }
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
                | Call::SendChat {
                    mode: chat::Mode::Business,
                    ..
                }
        )
    }
}

fn todo<'a>(todos: &'a mut [Todo], key: &str) -> Result<(usize, &'a mut Todo), String> {
    let index = view::todo_keys(todos)
        .iter()
        .position(|known| known == key)
        .ok_or("这条待办已经变化，请核对后再操作。")?;
    Ok((index, &mut todos[index]))
}

impl crate::Session {
    pub fn call(&mut self, call: Call) -> Result<Value, String> {
        if call.starts_strict_work() && !self.extensions.strict {
            return Err(archmap_infra::i18n::tr("host-strict-off", &[]));
        }
        match call {
            Call::SetDecisionEvidence {
                revision,
                repo,
                overlay,
            } => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                if p.revision != revision || p.repo != repo {
                    return Err("地图已切换，请刷新活动。".into());
                }
                if ["questions", "proposals", "tasks"]
                    .iter()
                    .any(|key| !overlay[key].is_array())
                {
                    return Err("地图活动清单不完整，请重新读取。".into());
                }
                self.decision_evidence.replace_overlay(&overlay);
            }
            Call::OpenProject { map, repo } => self.open_project(&map, repo.as_deref())?,
            Call::CreateMap { repo, map } => {
                if self.creating.busy() {
                    return Err("正在给一个仓库建地图，等它建好再建下一个。".into());
                }
                let (repo, name, target) =
                    project::maps::place(&repo, map.as_deref(), &project::settings_path())?;
                let asked = self.creating.start(repo, name, target, &self.wake);
                return Ok(json!({"asked": asked}));
            }
            Call::SetExtension { name, on } => self.extensions.set(&name, on)?,
            Call::SetLanguage { code } => {
                if !archmap_infra::i18n::set(&code) {
                    return Err(archmap_infra::i18n::tr("host-language-unknown", &[]));
                }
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
                    .ok_or("仓库组里没有这个仓库，或者这台电脑上没有它")?;
                self.assembly_history
                    .before(std::path::Path::new(&map), format!("加了 {repo} 的 {step}"));
                let id = crate::assembly::add_step(
                    std::path::Path::new(&map),
                    &repo,
                    &dir,
                    url,
                    &step,
                    stage.as_deref(),
                    &crate::project::settings_path(),
                )?;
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
                self.assembly_history
                    .before(std::path::Path::new(&map), format!("改了 {step} 怎么用"));
                crate::assembly::set_plan(
                    std::path::Path::new(&map),
                    &step,
                    &how,
                    &add,
                    &remove,
                    &drop,
                )?
            }
            Call::AssemblyProgress { map } => {
                let path = std::path::Path::new(&map);
                let mut view = crate::assembly::progress(path)?;
                let (undo, redo) = self.assembly_history.can(path);
                view["canUndo"] = undo.into();
                view["canRedo"] = redo.into();
                return Ok(view);
            }
            Call::AssemblyUndo {} => {
                let label = self.assembly_history.undo()?;
                return Ok(json!({"undone": label}));
            }
            Call::AssemblyRedo {} => {
                let label = self.assembly_history.redo()?;
                return Ok(json!({"redone": label}));
            }
            Call::TakePreview { repo, step } => {
                let key = format!("{}|{step}", repo.as_deref().unwrap_or(""));
                return match repo {
                    Some(name) => {
                        let (dir, _) = self
                            .repos
                            .place_of(&name)
                            .ok_or("仓库组里没有这个仓库，或者它不在这台电脑上。")?;
                        Ok(self.previews.start(
                            key,
                            dir,
                            crate::project::settings_path(),
                            step,
                            &self.wake,
                        ))
                    }
                    None => {
                        let p = self.project.as_ref().ok_or("请先打开地图。")?;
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
                let repo = self.project.as_ref().ok_or("请先打开地图。")?.repo.clone();
                self.repos.seen_pulled(&repo);
            }
            Call::OrderScope { files, label } => {
                self.project.as_ref().ok_or("请先打开地图。")?;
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
            Call::CancelCreateMap {} => {
                self.creating.cancel();
            }
            Call::TakeUpdate { keys } => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                self.updates.take(p, &keys)?;
                crate::map_watch::reload(self)?;
            }
            Call::LeaveUpdate { keys } => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                self.updates.leave(p, &keys);
            }
            Call::ImproveOrder {} => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                return Ok(Value::String(crate::map_updates::order(p)?));
            }
            Call::ReviewDraft { stages } => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                let (path, repo) = (p.path.clone(), p.repo.clone());
                archmap_infra::map_edit::mutate(
                    &path,
                    Some(&repo),
                    None,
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
                            map.remove("draft");
                            if let Some(Value::String(summary)) = map.get_mut("summary")
                                && summary.starts_with("由代码推出的草图")
                            {
                                *summary = summary
                                    .replacen("由代码推出的草图", "由代码推出的地图", 1)
                                    .replace("还没有人审过。", "已经看过。");
                            }
                            if map.get("version").and_then(Value::as_str) == Some("草图") {
                                map.insert("version".into(), "1".into());
                            }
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
                    return Err("这条路径太长了，回到全图重新进入。".into());
                }
                if path != self.drill {
                    self.facts.recheck();
                }
                self.drill = path;
                return Ok(Value::Null);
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
                    .ok_or("这条记录没有可以打开的源码位置。")?;
                source_links::start(self, link, copy);
            }

            Call::AddTodos { steps } => self.add_todos(&steps),
            Call::AddBaskets { items } => self.add_baskets(items)?,
            Call::CheckTodo { key, on } => {
                todo(&mut self.prefs.todos, &key)?.1.checked = on;
                self.persist();
            }
            Call::EditTodo { key, note } => {
                todo(&mut self.prefs.todos, &key)?.1.rewrite(note)?;
                self.persist();
            }
            Call::TodoFiles { key, files } => {
                let (_, item) = todo(&mut self.prefs.todos, &key)?;
                item.work
                    .as_mut()
                    .ok_or("只有业务方案的条目可以补充文件。")?
                    .allowed_files = files;
                self.persist();
            }
            Call::MoveTodo { key, up } => {
                let (index, _) = todo(&mut self.prefs.todos, &key)?;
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
                let (index, _) = todo(&mut self.prefs.todos, &key)?;
                self.prefs.todos.remove(index);
                self.persist();
            }
            Call::CopyTodos {} => {
                let rows: Vec<_> = self
                    .prefs
                    .todos
                    .iter()
                    .filter(|todo| todo.checked)
                    .map(|todo| format!("{}  {}", todo.step, todo.note))
                    .collect();
                return Ok(rows.join("\n").into());
            }

            Call::PrepareReview { proposal } => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                self.review = None;
                self.checks
                    .prepare_source(p, &self.prefs, proposal, self.wake.clone());
            }
            Call::CloseReview {} => {
                self.review = None;
                self.checks = Default::default();
            }
            Call::SetLimits(limits) => {
                let review = self.review.as_mut().ok_or("派工终审单已关闭。")?;
                limits.validate()?;
                review.limits = limits;
            }
            Call::SetRole { role, field, value } => {
                let review = self.review.as_mut().ok_or("派工终审单已关闭。")?;
                let owner = review
                    .assignments
                    .get(&role)
                    .ok_or("找不到这个角色。")?
                    .role
                    .clone();
                let mut choice = review.choices.get(&role).ok_or("找不到角色配置。")?.clone();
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
                self.prefs.roles.insert(owner, choice);
                self.persist();
            }
            Call::SetScope { role, file, on } => {
                let review = self.review.as_mut().ok_or("派工终审单已关闭。")?;
                review.set_scope(&role, file, on)?;
            }
            Call::SetDependency { role, stage, on } => {
                let review = self.review.as_mut().ok_or("派工终审单已关闭。")?;
                if role == stage || !review.assignments.contains_key(&stage) {
                    return Err("依赖的阶段无效。".into());
                }
                let assignment = review
                    .assignments
                    .get_mut(&role)
                    .ok_or("找不到这个角色。")?;
                if on {
                    assignment.depends_on.insert(stage);
                } else {
                    assignment.depends_on.remove(&stage);
                }
            }
            Call::RequireTest { role, name } => {
                let name = name.trim();
                if name.is_empty() {
                    return Err("请填写测试名称。".into());
                }
                let review = self.review.as_mut().ok_or("派工终审单已关闭。")?;
                review.require_test(&role, name)?;
            }
            Call::CheckReview {} => {
                let review = self.review.as_ref().ok_or("派工终审单已关闭。")?;
                self.checks.start(review, false, self.wake.clone())?;
            }
            Call::FreezeReview { revision } => {
                let review = self.review.as_ref().ok_or("派工终审单已关闭。")?;
                if view::review_revision(review) != revision {
                    return Err("终审单在你确认前有变化，请重新核对。".into());
                }
                self.checks.start(review, true, self.wake.clone())?;
            }

            Call::Roles {} => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                return roles::view(p, &self.prefs);
            }
            Call::SaveRoles { values, saved } => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                self.prefs.roles = roles::save(p, &self.prefs, values, saved)?;
                // A prepared review still holds the old choices.
                self.review = None;
                self.notice = "项目角色分工已保存。".into();
            }

            Call::RefreshTasks {} => self.refresh_tasks(),
            Call::OpenTask { id } => self.open_task(&id),
            Call::TaskLog { page } => self.detail()?.log_page(page)?,
            Call::TaskDiff {} => {
                self.comparisons.refresh();
                self.detail()?.diff()?;
            }
            Call::StageDiff { stage } => self.detail()?.stage_diff(&stage)?,
            Call::OpenEditor {} => self.detail()?.card.open_editor()?,
            Call::TaskInfo { stage } => crate::task_info::open(self, stage),
            Call::CloseTaskInfo {} => self.task_info = Default::default(),
            Call::RunTask { seen, run } => self.run_task(&seen, run)?,
            // Stopping is always safe, so it does not depend on which page is open.
            Call::StopTask { task } => self.work.stop(&task)?,
            Call::CancelMerge {} => self.merge = None,

            Call::SetChat {
                mode,
                provider,
                model,
                effort,
                history,
            } => {
                if let Some(mode) = mode {
                    self.chat.mode = mode;
                    self.chat.page = 0;
                }
                if let Some(provider) = provider {
                    if !matches!(provider.as_str(), "codex" | "claude" | "gemini") {
                        return Err("请选择 Codex、Claude 或 Gemini。".into());
                    }
                    self.prefs.chat.select_provider(&provider);
                    chat::refresh_context(self);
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
            Call::ChatDraft { text } => {
                self.prefs.chat.draft = text;
                chat::refresh_context(self);
                self.persist();
            }
            Call::ChatContext {
                add_step,
                remove_step,
                add_file,
                remove_file,
            } => {
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                let context = &mut self.prefs.chat;
                if let Some(id) = add_step {
                    if !p.details.contains_key(&id) {
                        return Err("这个步骤已不在地图里。".into());
                    }
                    if !context.steps.contains(&id) {
                        context.steps.push(id);
                    }
                }
                if let Some(id) = remove_step {
                    context.steps.retain(|known| *known != id);
                }
                if let Some(name) = add_file {
                    let name = name.trim().trim_start_matches('@').to_owned();
                    chat::attachment(&p.repo, &name)?;
                    if !context.files.contains(&name) {
                        context.files.push(name);
                    }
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
                allow_secrets,
            } => chat::send(self, mode, &text, allow_secrets)?,
            Call::StopChat {} => self.chat.stop(),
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
                let p = self.project.as_ref().ok_or("请先打开地图。")?;
                return agents::snapshot(p);
            }
        }
        Ok(Value::Null)
    }

    fn detail(&mut self) -> Result<&mut crate::task_view::Detail, String> {
        self.opened.as_mut().ok_or_else(|| "请先选择任务。".into())
    }

    fn run_task(&mut self, seen: &Seen, run: TaskAction) -> Result<(), String> {
        let detail = self
            .opened
            .as_ref()
            .filter(|d| d.card.id == seen.task && d.attempt == seen.attempt)
            .ok_or("任务或轮次已经变化，请核对后再操作。")?;
        let operation = match run {
            TaskAction::Implement { stage } => Operation::Implement(stage),
            TaskAction::Review { stage } => Operation::Review(stage),
            TaskAction::Manual {
                stage,
                reason,
                passed,
                stamp,
                items,
            } => {
                if reason.trim().is_empty() {
                    return Err("请填写验收理由。".into());
                }
                Operation::Manual(stage, reason, passed, stamp, items)
            }
            TaskAction::Accept { waivers, prepare } => Operation::Accept(waivers, prepare),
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
                    .ok_or("合入内容已经变化，请重新审阅。")?;
                if message.trim().is_empty() {
                    return Err("请填写说明。".into());
                }
                if form.external_map.is_some() && !external {
                    return Err("请先确认外置地图的更新。".into());
                }
                let mut confirmed = form.clone();
                confirmed.message = message;
                confirmed.confirm_external = external;
                Operation::Integrate(confirmed)
            }
            TaskAction::Tests { stage } => Operation::Tests(stage),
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
