//! The state the background service sends, one record per scope. Its text is already filtered and worded there.

use crate::json::Map;
use crate::records;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;

records! {
    Labelled { tone: String, text: String }
    ProjectState {
        name: String, map: String, repo: String, label: String, revision: String, activity_root: Option<String>,
        owners: Map<Vec<String>>, roles: Map<String>, map_state: Option<ProjectMapState>,
    }
    ExtensionsState { strict: bool, team: bool }
    RepoGroupState { name: String, repos: Vec<RepoItem>, problem: Option<String>, check_hourly: bool }
    RepoItem {
        name: String, short: String, color: String, url: Option<String>, here: bool, repo: Option<String>, map: Option<String>,
        current: bool, dirty: bool, behind: i32, ahead: i32, alone: bool, busy: Option<String>, problem: Option<String>,
        pulled: Option<RepoPulled>, map_only: bool,
    }
    RepoPulled { from: String, to: String }
    AssemblyState {
        state: String, text: Option<String>, problem: Option<String>, files: Vec<String>, sources_changed: Vec<SourceChanged>,
    }
    TakePreviewState {
        key: String, state: String, files: i32, lines: i64, functions: Vec<TakeFunction>, needs: Vec<String>, outside: i32,
        problem: Option<String>,
    }
    TakeFunction { file: String, name: String, line: i32, end_line: i32 }
    SourceChanged { name: String, files: Vec<String> }
    SystemMapState {
        state: String, map: Option<String>, repos: i32, links: i32, maybe: i32, lost: i32, problem: Option<String>,
        map_only: Vec<String>,
    }
    WorkspaceState {
        steps: Map<Vec<WorkspaceTouch>>, outside: Vec<WorkspaceFile>, files: i32, scope: Option<WorkspaceScope>,
        out_of_scope: Option<i32>, problem: Option<String>, pulled: Option<WorkspacePulled>,
    }
    WorkspacePulled { from: String, to: String, files: i32, steps: Map<Vec<WorkspaceTouch>>, outside: i32 }
    WorkspaceTouch { name: String, file: String, line: i32, end_line: i32, in_scope: Option<bool> }
    WorkspaceFile { file: String, in_scope: Option<bool> }
    WorkspaceScope { label: String, files: i32, at: i64 }
    RecentMap { map: String, repo: Option<String>, label: String }
    ProjectMapState {
        steps: i32, empty: bool, problems: i32, pending: Option<String>, draft: Option<DraftInfo>, from_code: bool,
        overview: Option<Map<Vec<String>>>, check_incomplete: bool,
    }
    DraftInfo { unreviewed: Vec<String>, coverage: Option<DraftCoverage> }
    DraftCoverage {
        files: i32, covered: i32, anchored: i32, left: Vec<DraftLeft>, aside: Vec<DraftAside>, left_dirs: i32,
        unreadable: Vec<String>, indexed: Option<i32>, via_calls: i32, without_functions: Vec<String>, unreached: Vec<String>,
    }
    DraftLeft { dir: String, files: i32 }
    DraftAside { why: String, files: i32 }
    CreatingState {
        asked: i64, state: String, problem: Option<String>, seconds: Option<f64>, summary: Option<CreatingSummary>,
        stage: Option<String>, retry: bool, opened: bool, name: Option<String>, started: i64, aside: bool, map: Option<String>,
        repo: Option<String>, source: Option<String>,
    }
    CreatingSummary { stages: i32, steps: i32, files: i32, covered: i32, overview: bool }
    MapUpdateState { items: Vec<MapUpdateItem>, problem: Option<String> }
    MapUpdateItem { key: String, kind: String, title: String, before: Vec<String>, after: Vec<String>, refused: Option<String> }
    RepoState { tone: String, text: String, hint: String, checked_at: Option<i64>, checking: bool }
    TodoWork { writes_map: bool, files: String }
    MapTodo { kind: String, title: String, steps: Vec<String> }
    TodoItem {
        key: String, step: String, title: Option<String>, checked: bool, note: String, roles: Vec<String>, targets: Vec<String>,
        work: Option<TodoWork>, basket: Option<super::map::Basket>, editable: bool, map: Option<MapTodo>,
    }
    RoleSplit { role: String, steps: Vec<String> }
    TodoState { items: Vec<TodoItem>, selected: i32, split: Vec<RoleSplit>, unowned: Vec<String>, preparing: bool }
    RoleSetting {
        provider: String, model: String, effort: String, reviewer: String, review_agent: String, review_model: String,
        review_effort: String,
    }
    ReviewerChoice { provider: String, model: String, effort: String }
    ReviewEntry { step: String, note: String }
    RunLimits { actions: Option<i64>, minutes: Option<i64> }
    UsageView {
        actions: i64, seconds: i64, text: String, calls: Option<i64>, input_tokens: Option<i64>, output_tokens: Option<i64>,
        cached_tokens: Option<i64>, short: Option<String>,
    }
    ReviewRole {
        id: String, name: String, steps: Vec<String>, files: Vec<String>, candidates: Vec<String>, depends_on: Vec<String>,
        tests: Vec<String>, setting: RoleSetting, prompt: String, reviewer: ReviewerChoice, limits: Vec<Labelled>,
        acceptance: Vec<AcceptanceItemView>,
    }
    CheckLine { text: String, detail: Option<String> }
    ReviewState {
        branch: String, base: String, map_revision: String, revision: String, entries: Vec<ReviewEntry>, roles: Vec<ReviewRole>,
        ready: bool, busy: bool, passed: bool, problems: Vec<String>, results: Vec<CheckLine>, limits: Option<RunLimits>,
        models: Map<Vec<String>>, trial: bool, trial_groups: Vec<String>,
    }
    RunningTask {
        id: String, label: String, stage: Option<String>, started_at: i64, current: Option<String>, stopping: bool,
        stoppable: bool,
    }
    RunningState { tasks: Vec<RunningTask>, steps: Vec<String> }
    RequirementRef { goal: String, version: i32 }
    TaskRequirement { goal: String, version: i32, items: Vec<String> }
    RequirementStatus { state: String, text: String, tone: String, total: i32, version: i32, passed: Option<i32> }
    RequirementStep { requirement: String, state: String, text: String, tone: String, goal: String, more: i32 }
    RequirementTask { task: String, version: i32, state: String, tone: String, title: Option<String>, next: Option<String> }
    RequirementView {
        id: String, goal: String, version: i32, acceptance: Vec<String>, steps: Vec<String>, tasks: Vec<RequirementTask>,
        status: Option<RequirementStatus>,
    }
    RequirementsState { items: Vec<RequirementView>, steps: Map<RequirementStep> }
    DecisionTarget { page: String, task: Option<String>, stage: Option<String>, question: Option<String>, proposal: Option<String> }
    DecisionItem {
        key: String, kind: String, title: String, why: String, steps: Vec<String>, tone: String, since: String,
        target: DecisionTarget,
    }
    DecisionsState { items: Vec<DecisionItem> }
    TaskCard {
        id: String, group: String, attempt: Option<i64>, phase: Option<String>, tone: Option<String>, title: Option<String>,
        requirements: Vec<RequirementRef>, can_undo: bool,
    }
    StepTask { task: String, state: String, tone: String }
    TasksState { error: Option<String>, cards: Vec<TaskCard>, steps: Map<Vec<StepTask>>, warnings: Vec<String> }
    Guidance { tone: String, title: String, hint: String }
    DeliveryView { note: String, files: Vec<String>, snapshot: String, has_diff: bool }
    StageReviewView { passed: bool, reviewer: String, attempt: i64, evidence: String, snapshot: String }
    ItemStageVerdict { stage: String, role: String, verdict: String, reason: String }
    AcceptanceRow { key: String, text: String, status: String, stages: Vec<ItemStageVerdict> }
    AcceptanceView { applies: bool, rows: Vec<AcceptanceRow>, proof: Option<AcceptanceProof> }
    AcceptanceProof { revision: String, snapshot: String }
    StepsCompare { pending: bool, planned: Vec<String>, touched: Vec<String>, extra: Vec<String> }
    AcceptanceItemView { key: String, text: String, verdict: Option<String>, reason: Option<String> }
    StageView {
        id: String, role: String, provider: String, model: String, effort: String, reviewer: String,
        review_provider: Option<String>, state: String, tone: String, steps: Vec<String>, files: Vec<String>,
        depends_on: Vec<String>, required_tests: Vec<String>, guidance: Guidance, start_blocked: Option<String>,
        expected: Option<String>, delivery: Option<DeliveryView>, review: Option<StageReviewView>,
        acceptance: Vec<AcceptanceItemView>, usage: Option<UsageView>, limits: Option<RunLimits>, review_model: Option<String>,
        review_effort: Option<String>, project_test_count: Option<i32>,
    }
    OutcomeView { text: String, tone: String, kind: String, commit: Option<String>, reason: Option<String> }
    RedlineRow { title: String, result: String, tone: String, detail: String, test: Option<String>, outside: Vec<String> }
    RedlineView { state: String, error: Option<String>, rows: Vec<RedlineRow>, passed: i32, total: i32, scope: Option<String> }
    LogRow {
        seq: i64, icon: String, title: String, detail: Option<String>, code: bool, files: Vec<String>, more_files: i32,
        outcome: Option<Labelled>, live: bool, time: String, full_time: String, source: LogSource, facts: String, kind: String,
        payload: String, payload_cut: bool, at: Option<String>,
    }
    LogSource { text: String, tone: String, hint: String }
    LogView { rows: Vec<LogRow>, newer: bool, older: bool, page: i32, pages: i32 }
    TestView {
        name: String, status: String, detail: String, exit_code: Option<i32>, report: Option<String>, has_command: bool,
        command_hidden: bool, command: Option<String>, tone: String, built_in: bool,
    }
    ExternalMap { target: String, diff: String, truncated: bool }
    MergeView { target: String, attempt: i64, base: String, snapshot: String, files: Vec<String>, external: Option<ExternalMap> }
    RevertCommit { subject: String, when: String }
    RevertConflict { file: String, commits: Vec<RevertCommit> }
    RevertView {
        ready: bool, target: String, files: Vec<String>, external: bool, conflicts: Vec<RevertConflict>, message: String,
        why: String, form: Option<String>,
    }
    ChangesView { files: Vec<String>, diff: String, truncated: bool }
    TaskState {
        id: String, path: String, base: String, attempt: i64, phase: Option<String>, tone: Option<String>,
        running: Option<RunningTask>, stamp: Option<String>, changes: Option<ChangesView>, legacy: bool,
        plan_base: Option<String>, next: Option<String>, suggested: Option<String>, stages: Vec<StageView>,
        review_blocked: Option<String>, accept_blocked: Option<String>, receipt: bool, merged: bool,
        outcome: Option<OutcomeView>, redlines: Option<RedlineView>, log: Option<LogView>, tests: Map<Vec<TestView>>,
        merge: Option<MergeView>, title: Option<String>, requirements: Vec<TaskRequirement>, acceptance: Option<AcceptanceView>,
        compare: Option<StepsCompare>, usage: Option<UsageView>, revert: Option<RevertView>, can_prepare_revert: bool,
        trial_goal: Option<String>,
    }
    TaskInfoState { title: String, text: String, busy: bool }
    DiffLine { added: bool, text: String }
    PlanWork { title: String, detail: String, role: String, targets: Vec<String>, writes_map: bool, files: Vec<String> }
    PlanView {
        goal: String, journey: Vec<String>, acceptance: Vec<String>, alternatives: Vec<String>, work: Vec<PlanWork>,
    }
    ChatTurn {
        index: i32, mode: String, mode_name: String, user: String, response: String, provider: String, requested: String,
        actual: String, effort: String, failed: bool, proposal: bool, current: bool, version: i32, steps: Vec<String>,
        files: Vec<String>, evidence: Vec<String>, diff: Option<Vec<DiffLine>>, plan: Option<PlanView>, requirement: Option<String>,
        usage: Option<UsageView>,
    }
    LiveTurn {
        user: String, mode: String, provider: String, requested: String, actual: String, response: String, now: String,
        started_at: i64, stopping: bool,
    }
    ContextItem { kind: String, label: String, bytes: i64, secret: bool }
    ContextPreview { items: Vec<ContextItem>, total: i64, limit: i64, access: String, problem: Option<String> }
    ChatState {
        mode: String, history: bool, provider: String, provider_name: String, model: String, effort: String,
        models: Vec<String>, efforts: Vec<String>, catalog: String, catalog_busy: bool, draft: String, steps: Vec<String>,
        files: Vec<String>, feedback_to: Option<i32>, page: i32, pages: i32, turns: Vec<ChatTurn>, live: Option<LiveTurn>,
        context: Option<ContextPreview>,
    }
    NamedStep { id: String, title: String }
    ActivityDiagnostic { text: String, raw: Option<String> }
    ActivityState {
        task: bool, map: String, note: String, busy: bool, read_only: Option<String>, questions: Value, proposals: Value,
        functions: Option<Vec<String>>, diagnostics: Vec<ActivityDiagnostic>, steps: Vec<NamedStep>,
    }
    ProjectRole { id: String, name: String, duty: Option<String>, value: RoleSetting, default: RoleSetting }
    RolesView { roles: Vec<ProjectRole>, saved: Map<RoleSetting> }
    AgentCard {
        scope: String, who: String, role: String, state: String, source: String, time: String, activity: String,
        steps: Vec<String>, reported_model: String, configured_model: String, task: Option<String>,
    }
}

impl UsageView {
    pub fn line(&self) -> &str {
        self.short
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(&self.text)
    }
}
impl ProjectState {
    pub fn role_name(&self, id: &str) -> String {
        self.roles.get(id).cloned().unwrap_or_else(|| id.into())
    }
}
impl RoleSetting {
    /// As the service keeps it: some names there are written with an underscore.
    pub fn json(&self) -> Value {
        serde_json::json!({ "provider": self.provider, "model": self.model, "effort": self.effort, "reviewer": self.reviewer,
            "review_agent": self.review_agent, "review_model": self.review_model, "review_effort": self.review_effort })
    }
}

thread_local!(static TITLES: RefCell<HashMap<String, String>> = RefCell::default());

pub fn name_tasks(state: Option<&TasksState>) {
    let titles = state.map(|s| {
        s.cards
            .iter()
            .filter_map(|c| Some((c.id.clone(), c.title.clone().filter(|t| !t.is_empty())?)))
            .collect()
    });
    TITLES.with(|t| *t.borrow_mut() = titles.unwrap_or_default());
}
/// A task by what it is about; its id when it has no title.
pub fn task_name(id: &str) -> String {
    TITLES
        .with(|t| t.borrow().get(id).cloned())
        .unwrap_or_else(|| id.into())
}
