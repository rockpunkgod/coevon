//! Owns host transitions, file leases and native-process dispatch. The task copy
//! stays available whenever a command, containment check or review fails.
mod diff;
mod exchange;
mod external;
pub use diff::StageDiff;
pub use exchange::{BoardLink, TaskExchange};
mod handoff;
mod integrate;
mod map_work;
mod metering;
mod redlines;
mod revert;
mod review;
mod tree;
mod worktask;
use crate::{
    acceptance::{self, AcceptanceItem, Waiver},
    journal::{Event, Journal, Source},
    limits::RunLimits,
    Assignment, Coordinator, Delivery, Plan, Receipt,
};
use archmap_infra::i18n::say;
use archmap_infra::{
    agents::{self, Access, AgentEvent, Mcp, Provider, Turn},
    git, map_edit,
    proposal::approval::{self, Change},
    worktree::Worktree,
};
pub use map_work::{MapKind, MapWork, MAP_CHECK};
pub use redlines::{Redline, RedlineKind, RedlineReadback};
pub use revert::RevertPreparation;
pub use review::{RequiredTest, TestCommand, TestEvidence, TestRun};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Duration,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reviewer {
    pub provider: String,
    pub model: String,
    pub effort: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StageInput {
    pub prompt: String,
    /// The user-approved goal, kept apart from the executor prompt and its reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trial_goal: Option<String>,
    pub reviewer: Reviewer,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acceptance: Vec<AcceptanceItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_work: Option<MapWork>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub map_check: bool,
    #[serde(default, skip_serializing_if = "RunLimits::is_empty")]
    pub limits: RunLimits,
}
impl StageInput {
    pub fn is_map_check(&self, name: &str) -> bool {
        self.map_check && name == MAP_CHECK
    }
}
#[derive(Serialize, Deserialize)]
struct Config {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    requirements: Vec<RequirementOrigin>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    approved: Vec<Change>,
    inputs: BTreeMap<String, StageInput>,
    plan_hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequirementOrigin {
    pub requirement: String,
    pub version: usize,
    pub goal: String,
    pub items: Vec<String>,
}

pub struct TaskHost {
    folder: PathBuf,
    work: Worktree,
    config: Config,
    seen_attempt: Option<u64>,
}
struct Session {
    state: Coordinator,
    seq: u64,
    journal: Journal,
}
impl Session {
    fn event(
        &self,
        stage: &str,
        actor: (&str, &str),
        source: Source,
        kind: &str,
        payload: Value,
    ) -> Event {
        let steps = self
            .state
            .plan()
            .assignments
            .get(stage)
            .map(|a| a.steps.iter().cloned().collect())
            .unwrap_or_default();
        Event {
            stage_id: stage.into(),
            role_id: actor.0.into(),
            agent: actor.1.into(),
            steps,
            source,
            kind: kind.into(),
            payload,
        }
    }
    fn log(
        &mut self,
        stage: &str,
        actor: (&str, &str),
        source: Source,
        kind: &str,
        payload: Value,
    ) -> Result<(), String> {
        let event = self.event(stage, actor, source, kind, payload);
        self.seq = self.journal.save(self.seq, &self.state, &event)?;
        Ok(())
    }
}
fn provider(value: &str) -> Result<Provider, String> {
    match value {
        "codex" => Ok(Provider::Codex),
        "claude" => Ok(Provider::Claude),
        "gemini" => Ok(Provider::Gemini),
        _ => Err(format!("Unsupported provider {value}")),
    }
}
fn plan_hash(p: &Plan) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    Ok(format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(p).map_err(|e| e.to_string())?)
    ))
}

type Sink<'a> = dyn FnMut(AgentEvent) + 'a;
struct Call<'a> {
    provider: Provider,
    model: &'a str,
    effort: &'a str,
    access: Access,
    prompt: &'a str,
}
type Exec<'a> = dyn FnMut(Call<'_>, &AtomicBool, &mut Sink<'_>) -> Result<String, String> + 'a;

impl TaskHost {
    pub fn initialize(
        w: Worktree,
        plan: Plan,
        inputs: BTreeMap<String, StageInput>,
    ) -> Result<Self, String> {
        Self::initialize_approved(w, plan, inputs, vec![])
    }
    pub fn initialize_approved(
        w: Worktree,
        plan: Plan,
        inputs: BTreeMap<String, StageInput>,
        approved: Vec<Change>,
    ) -> Result<Self, String> {
        Self::initialize_with_origins(w, plan, inputs, approved, vec![])
    }
    pub fn initialize_with_origins(
        w: Worktree,
        mut plan: Plan,
        mut inputs: BTreeMap<String, StageInput>,
        approved: Vec<Change>,
        requirements: Vec<RequirementOrigin>,
    ) -> Result<Self, String> {
        let folder = w.repo.parent().ok_or("Invalid worktree")?.to_path_buf();
        let _lease = tree::lease(&folder)?;
        if folder.file_name().and_then(|s| s.to_str()) != Some(&plan.task)
            || w.base != plan.base
            || w.target != plan.branch
        {
            return Err("Frozen plan and worktree identity disagree".into());
        }
        tree::check(&w)?;
        let revision = map_edit::revision(
            &w.original_map,
            &fs::read(&w.original_map).map_err(|e| e.to_string())?,
        )?;
        if revision != plan.map_revision {
            return Err("Map changed before confirmation".into());
        }
        if inputs.keys().ne(plan.assignments.keys()) {
            return Err("Incomplete frozen stage inputs".into());
        }
        let mut criteria = BTreeMap::new();
        let map_file = w.map.strip_prefix(&w.repo).map_or_else(
            |_| archmap_infra::worktree::EXTERNAL_MAP.to_owned(),
            |p| p.to_string_lossy().replace('\\', "/"),
        );
        for (id, i) in &mut inputs {
            i.limits.validate()?;
            let a = plan
                .assignments
                .get_mut(id)
                .ok_or(say("mod-frozen-phase-missing", &[]))?;
            i.map_check = a.files.contains(&map_file);
            if i.map_check {
                a.required_tests.insert(MAP_CHECK.into());
            }
            if i.map_work.as_ref().is_some_and(|work| {
                !i.map_check
                    || a.files.len() != 1
                    || work.steps.iter().collect::<BTreeSet<_>>() != a.steps.iter().collect()
                    || (work.kind == MapKind::Draft) != work.steps.is_empty()
            }) {
                return Err(say("mod-scope-drawing-or-fixing", &[]));
            }
            provider(&a.provider)?;
            if i.reviewer.provider != "manual" {
                provider(&i.reviewer.provider)?;
                if i.reviewer.model.trim().is_empty() {
                    return Err("Missing reviewer model".into());
                }
            }
            if i.prompt.trim().is_empty() {
                return Err("Missing frozen goal".into());
            }
            let mut keys = BTreeSet::new();
            for item in &i.acceptance {
                if item.key.is_empty()
                    || item.key.starts_with('0')
                    || !item.key.bytes().all(|b| b.is_ascii_digit())
                    || item.text.trim().is_empty()
                    || !keys.insert(&item.key)
                    || criteria
                        .insert(&item.key, &item.text)
                        .is_some_and(|text| text != &item.text)
                {
                    return Err(say("mod-acceptance-conditions-numbers-or", &[]));
                }
            }
        }
        if !approved.is_empty() {
            let old = fs::read(&w.original_map).map_err(|e| e.to_string())?;
            let doc = serde_json::from_slice(&old).map_err(|e| e.to_string())?;
            approval::confirm(
                &w.original_map,
                &w.main,
                &doc,
                &approved,
                folder
                    .parent()
                    .ok_or(say("mod-task-root-folder-missing", &[]))?,
            )?;
        }
        let hash = plan_hash(&plan)?;
        let state = Coordinator::new(plan)?;
        let mut journal = Journal::open(&folder.join("v31.sqlite"))?;
        if journal.load(&state.plan().task)?.is_some() {
            return Err("Task already initialized".into());
        }
        let config = Config {
            requirements,
            approved,
            inputs,
            plan_hash: hash,
        };
        // The external task directory is private to the host; the lease excludes other initializers.
        let path = folder.join("v31-host.json");
        fs::write(
            &path,
            serde_json::to_vec(&config).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        journal.save(
            0,
            &state,
            &Event {
                stage_id: String::new(),
                role_id: "user".into(),
                agent: "manual".into(),
                steps: vec![],
                source: Source::Manual,
                kind: "confirmed".into(),
                payload: json!({"base":w.base,"target":w.target,"inputs":git::digest_file(&path)?,"worktree":git::digest_file(&folder.join("v31-worktree.json"))?}),
            },
        )?;
        Ok(Self {
            folder,
            work: w,
            config,
            seen_attempt: None,
        })
    }

    pub fn open(folder: &Path) -> Result<Self, String> {
        let folder = dunce::canonicalize(folder).map_err(|e| e.to_string())?;
        let work: Worktree = serde_json::from_slice(
            &fs::read(folder.join("v31-worktree.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        if dunce::canonicalize(&work.repo).map_err(|e| e.to_string())? != folder.join("work") {
            return Err("Task metadata points to another checkout".into());
        }
        let config: Config = serde_json::from_slice(
            &fs::read(folder.join("v31-host.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let (expected, metadata):(String,Option<String>) = rusqlite::Connection::open_with_flags(folder.join("v31.sqlite"),rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .and_then(|db|db.query_row("SELECT json_extract(body,'$.payload.inputs'),json_extract(body,'$.payload.worktree') FROM v31_activity WHERE task=?1 AND seq=1 AND json_extract(body,'$.kind')='confirmed'",[folder.file_name().and_then(|s|s.to_str()).ok_or(rusqlite::Error::InvalidQuery)?],|r|Ok((r.get(0)?,r.get(1)?)))).map_err(|e|e.to_string())?;
        let actual_metadata = git::digest_file(&folder.join("v31-worktree.json"))?;
        if metadata.is_some_and(|expected| expected != actual_metadata) {
            return Err(say("mod-task-worktree-s-record", &[]));
        }
        if expected != git::digest_file(&folder.join("v31-host.json"))? {
            return Err("Frozen inputs changed after confirmation".into());
        }
        let config = handoff::load(&folder, config)?;
        let host = Self {
            folder,
            work,
            config,
            seen_attempt: None,
        };
        host.session()?;
        Ok(host)
    }
    /// Bind a window decision to its displayed round, including the session loaded under the writer lease.
    pub fn at_attempt(mut self, attempt: u64) -> Self {
        self.seen_attempt = Some(attempt);
        self
    }
    fn session(&self) -> Result<Session, String> {
        let journal = Journal::open(&self.folder.join("v31.sqlite"))?;
        self.load_session(journal)
    }
    fn load_session(&self, journal: Journal) -> Result<Session, String> {
        let id = self
            .folder
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("Invalid task ID")?;
        let (seq, state) = journal.load(id)?.ok_or("Task confirmation missing")?;
        if self
            .seen_attempt
            .is_some_and(|attempt| attempt != state.attempt())
        {
            return Err(say("mod-task-s-round-has", &[]));
        }
        if plan_hash(state.plan())? != self.config.plan_hash {
            return Err("Frozen host roster and plan differ".into());
        }
        Ok(Session {
            state,
            seq,
            journal,
        })
    }
    fn require_open(&self) -> Result<(), String> {
        let id = self
            .folder
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or(say("mod-not-valid-task-folder", &[]))?;
        if let Some(event) =
            Journal::open_readonly(&self.folder.join("v31.sqlite"))?.terminal(id)?
        {
            if event.kind == "merge_reverted" {
                return Err(say("mod-task-was-reverted", &[]));
            }
            if event.kind == "external_map_applied" {
                return Err(say("mod-external-map-was-applied", &[]));
            }
            return Err(say(
                "mod-task-merged",
                &[("as_str", &(event.payload["commit"].as_str().unwrap_or("")))],
            ));
        }
        Ok(())
    }
    fn check_original(&self) -> Result<(), String> {
        self.require_open()?;
        tree::check(&self.work)?;
        self.check_map()
    }
    fn check_map(&self) -> Result<(), String> {
        let original = &self.work.original_map;
        let revision =
            map_edit::revision(original, &fs::read(original).map_err(|e| e.to_string())?)?;
        if self.state()?.plan().map_revision != revision {
            return Err(say(
                "mod-original-map-changed-after",
                &[("original", &original.display())],
            ));
        }
        Ok(())
    }
    pub fn frozen_stage(&self, id: &str) -> Result<StageInput, String> {
        let mut input = self
            .config
            .inputs
            .get(id)
            .ok_or_else(|| say("mod-phase-isn-t-in", &[("id", &id)]))?
            .clone();
        let s = self.load_session(Journal::open_readonly(&self.folder.join("v31.sqlite"))?)?;
        input.limits = self.stage_limits(&s, id)?;
        Ok(input)
    }
    fn stage_limits(&self, s: &Session, id: &str) -> Result<RunLimits, String> {
        Ok(s.journal
            .retry_limits(&s.state.plan().task, id, s.state.attempt())?
            .unwrap_or(self.config.inputs[id].limits))
    }

    pub fn state(&self) -> Result<Coordinator, String> {
        Ok(self.session()?.state)
    }
    /// Bind a human map operation to the same task lock and checkout as implementation and acceptance.
    pub fn with_reviewed_map<T>(
        &self,
        expected: &str,
        apply: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let _lease = tree::lease(&self.folder)?;
        self.check_original()?;
        if self.state()?.receipt().is_some() {
            return Err(say("mod-task-has-passed-review", &[]));
        }
        if self.work.snapshot()? != expected {
            return Err(say("mod-task-worktree-changed-since", &[]));
        }
        apply()
    }
    fn native(
        &self,
        call: Call<'_>,
        cancel: &AtomicBool,
        sink: &mut Sink<'_>,
    ) -> Result<String, String> {
        if call.provider.material_review() && call.access == Access::ReadOnly {
            let receipt = agents::review_materials(
                call.provider,
                call.model,
                (!call.effort.is_empty()).then_some(call.effort),
                call.prompt,
                cancel,
                Duration::from_secs(900),
                &mut *sink,
            )?;
            sink(AgentEvent::Activity(
                say(
                    "mod-material-review-session",
                    &[("session_id", &receipt.session_id)],
                )
                .into(),
            ));
            return Ok(receipt.text);
        }
        let cli = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name(if cfg!(windows) {
                "coevon.exe"
            } else {
                "coevon"
            });
        if !cli.is_file() {
            return Err(
                "Native Coevon CLI must be installed next to the desktop application".into(),
            );
        }
        let root = self.folder.join("activity");
        let t = Turn {
            provider: call.provider,
            model: call.model,
            effort: (!call.effort.trim().is_empty()).then_some(call.effort),
            repo: &self.work.repo,
            map: &self.work.map,
            access: call.access,
            mcp: Some(Mcp {
                executable: &cli,
                activity_root: &root,
                host_events: call.access == Access::WorkspaceWrite,
            }),
            timeout: Duration::from_secs(3600),
        };
        agents::run_turn(&t, call.prompt, cancel, sink)
    }
    pub fn implement(&self, stage: &str, cancel: &AtomicBool) -> Result<(), String> {
        agents::require_native_execution()?;
        self.implement_with(stage, cancel, &mut |c, k, s| self.native(c, k, s))
    }
    fn implement_with(
        &self,
        stage: &str,
        cancel: &AtomicBool,
        exec: &mut Exec<'_>,
    ) -> Result<(), String> {
        let _lease = tree::lease(&self.folder)?;
        let mut s = self.session()?;
        if s.state.receipt().is_some() {
            return Err(say("mod-round-has-already-passed", &[]));
        }
        self.check_original()?;
        let a = s
            .state
            .plan()
            .assignments
            .get(stage)
            .ok_or("Unknown stage")?
            .clone();
        let identity = (&*a.role, &*a.provider);
        let start = tree::files(&self.work)?;
        let base_tree = self.work.tree_object()?;
        let mut scope = self.prompt(&s, &a, stage)?;
        let map_work = self.config.inputs[stage].map_work.as_ref();
        let sidecar = self.external_request(&a, map_work, &mut scope)?;
        let stage_provider = provider(&a.provider)?;
        s.state.start(stage)?;
        s.log(
            stage,
            identity,
            Source::Runner,
            "launch_requested",
            json!({}),
        )?;
        let result = (|| {
            let limits = self.stage_limits(&s, stage)?;
            let note = metering::invoke(
                &mut s,
                stage,
                identity,
                Call {
                    provider: stage_provider,
                    model: &a.model,
                    effort: &a.effort,
                    access: Access::WorkspaceWrite,
                    prompt: &scope,
                },
                cancel,
                limits,
                exec,
            )?;
            self.check_original()?;
            if cancel.load(std::sync::atomic::Ordering::Acquire) {
                return Err(say("mod-task-has-stopped-current", &[]));
            }
            let note = match &sidecar {
                Some((revision, _)) => self.apply_external_response(revision, &note, map_work)?,
                None => note,
            };
            let end = tree::files(&self.work)?;
            let files = tree::delta(&start, &end);
            let scope_hash = Some(tree::scope_hash(&a.files, &end)?);
            let content = self.work.snapshot()?;
            let diff = StageDiff::save(
                &self.work,
                &base_tree,
                sidecar.as_ref().map(|(_, f)| f.path()),
            )?;
            if self.work.snapshot()? != content {
                return Err(say("mod-worktree-changed-while-recording", &[]));
            }
            s.log(
                stage,
                identity,
                Source::Git,
                "stage_changes",
                json!({"files":files,"snapshot":content}),
            )?;
            s.state.deliver(
                stage,
                Delivery {
                    diff: Some(diff),
                    scope_hash,
                    content,
                    files,
                    note,
                },
            )?;
            s.log(stage, identity, Source::Runner, "delivered", json!({}))
        })();
        if let Err(reason) = &result {
            s.state.stop();
            s.log(
                stage,
                identity,
                Source::Runner,
                "stopped",
                json!({"reason":reason}),
            )?
        }
        result
    }
    fn prompt(&self, s: &Session, a: &Assignment, id: &str) -> Result<String, String> {
        let mut handoffs = BTreeMap::new();
        for dep in &a.depends_on {
            let d = s.state.deliveries.get(dep).ok_or("Missing dependency")?;
            handoffs.insert(
                dep,
                json!({"snapshot":d.content,"files":d.files,"delivery":d.note}),
            );
        }
        let mut prompt = format!(
            "{}\nFrozen dispatch context: {}",
            self.config.inputs[id].prompt,
            json!({"task_id":s.state.plan().task,"attempt":s.state.attempt(),"stage":id,"role":a.role,"steps":a.steps,"allowed_files":a.files,"handoffs":handoffs})
        );
        let input = &self.config.inputs[id];
        if input.map_work.is_some() {
            prompt.push_str(&format!("\n逐条验收条件\n{}", json!(input.acceptance)));
        }
        // An interrupted round must not lose what the one before it was asked to fix.
        for (round, reason) in s.journal.retry_reasons(&s.state.plan().task)? {
            prompt.push_str(&format!("\n返工说明（第 {round} 轮）：{}", reason.trim()));
        }
        Ok(prompt)
    }

    pub fn recover_orphan(&self) -> Result<(), String> {
        let _lease = tree::lease(&self.folder)?;
        let mut s = self.session()?;
        if s.state.active().is_some() {
            s.state.stop();
            s.log(
                "",
                ("host", "runner"),
                Source::Runner,
                "interrupted",
                json!({"reason":"Previous process no longer owns the task lease"}),
            )?;
        }
        Ok(())
    }

    /// Explicit restart using the same frozen lineup and preserved files. No old
    /// acceptance, test results or review authorizes this new attempt.
    pub fn retry(&self, reason: &str) -> Result<(), String> {
        self.retry_with_limits(reason, None)
    }
    pub fn retry_with_limits(&self, reason: &str, limits: Option<RunLimits>) -> Result<(), String> {
        if reason.trim().is_empty() {
            return Err("A retry requires a handoff reason".into());
        }
        if let Some(limits) = limits {
            limits.validate()?;
        }
        let _lease = tree::lease(&self.folder)?;
        self.check_original()?;
        let mut s = self.session()?;
        if !s.state.stopped && !s.state.reviews.values().any(|r| !r.passed) {
            return Err("Retry only stopped or returned work".into());
        }
        let redo = s
            .state
            .reviews
            .iter()
            .filter(|(_, r)| !r.passed)
            .map(|(k, _)| k.clone())
            .collect();
        let kept = self.valid_deliveries(&s, redo)?;
        s.state.retry(None)?;
        s.state.deliveries = kept;
        let mut events = vec![s.event(
            "",
            ("user", "manual"),
            Source::Manual,
            "retry",
            json!({"reason":reason,"retained_stages":s.state.deliveries.keys().collect::<Vec<_>>()}),
        )];
        if let Some(limits) = limits {
            for stage in s.state.plan().assignments.keys() {
                let mut input = json!({"stage":stage,"attempt":s.state.attempt()});
                if !limits.is_empty() {
                    input["limits"] = json!(limits);
                }
                events.push(s.event(
                    stage,
                    ("user", "manual"),
                    Source::Manual,
                    "stage_limits",
                    input,
                ));
            }
        }
        s.journal.save_events(s.seq, &s.state, &events)?;
        Ok(())
    }
    fn approved_results(&self) -> Result<Vec<Value>, String> {
        if self.config.approved.is_empty() {
            return Ok(vec![]);
        }
        let bytes = fs::read(&self.work.map).map_err(|e| e.to_string())?;
        let doc = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let ws = archmap_infra::Workspace::bind(&self.work.map, &doc, Some(&self.work.repo))?;
        approval::verify(
            &serde_json::from_slice(&bytes).map_err(|e| e.to_string())?,
            &ws.source,
            &self.config.approved,
        )
    }
    pub fn verify_map(&self) -> Result<String, String> {
        let bytes = fs::read(&self.work.map).map_err(|e| e.to_string())?;
        let doc: archmap_core::MapDocument =
            serde_json::from_slice(&bytes).map_err(|e| say("mod-task-map-isn-t", &[("e", &e)]))?;
        let ws = archmap_infra::Workspace::bind(&self.work.map, &doc, Some(&self.work.repo))?;
        for work in self
            .config
            .inputs
            .values()
            .filter_map(|i| i.map_work.as_ref())
            .filter(|w| w.kind == MapKind::Fix)
        {
            let original = fs::read(&self.work.original_map)
                .map_err(|_| say("mod-map-from-before-fix", &[]))?;
            work.check_fix(
                serde_json::from_slice(&original)
                    .map_err(|_| say("mod-original-map-isn-t", &[]))?,
                &serde_json::from_slice(&bytes).map_err(|_| say("mod-candidate-map-isn-t", &[]))?,
            )?;
        }
        let (ok, report) = archmap_infra::check::run(&doc, &ws.repo, &ws.source)?;
        if !ok {
            return Err(report);
        }
        let failures: Vec<_> = self
            .approved_results()?
            .into_iter()
            .filter(|r| r["passed"] != true)
            .collect();
        if !failures.is_empty() {
            return Err(say(
                "mod-not-every-approved-map",
                &[("json", &(json!(failures)))],
            ));
        }
        Ok(report)
    }
    fn final_changes(&self) -> Result<BTreeSet<String>, String> {
        let mut changes = self.work.changed_files()?;
        if !self.work.map.starts_with(&self.work.repo)
            && git::digest_file(&self.work.map)? != git::digest_file(&self.work.original_map)?
        {
            changes.insert("@external-map".into());
        }
        Ok(changes)
    }
    pub fn accept(&self) -> Result<Receipt, String> {
        self.accept_checked(None)
    }
    pub fn accept_checked(&self, expected: Option<&str>) -> Result<Receipt, String> {
        self.accept_with_waivers(expected, &[])
    }
    fn check_acceptance(
        &self,
        state: &Coordinator,
        waivers: &[Waiver],
        snapshot: &str,
    ) -> Result<(), String> {
        let rows = acceptance::rows(&self.config.inputs, state.reviews());
        let stale = rows
            .iter()
            .filter(|row| {
                row.stages.iter().any(|(id, verdict)| {
                    verdict.is_some() && state.reviews()[*id].after != snapshot
                })
            })
            .map(|row| say("mod-item-content-changed-review", &[("key", &row.item.key)]))
            .collect::<Vec<_>>();
        if !stale.is_empty() {
            return Err(stale.join("\n"));
        }
        acceptance::check_waivers(&rows, waivers, state.receipt().is_some())?;
        for (stage, review) in state.reviews() {
            let input = self
                .config
                .inputs
                .get(stage)
                .ok_or(say("mod-frozen-phase-input-missing", &[]))?;
            acceptance::check_items(&input.acceptance, &review.items)?;
        }
        Ok(())
    }
    pub fn accept_with_waivers(
        &self,
        expected: Option<&str>,
        waivers: &[Waiver],
    ) -> Result<Receipt, String> {
        self.accept_bound(expected, None, waivers)
    }

    /// Bind a window's final confirmation to the exact journal review and
    /// worktree snapshot it displayed. Verify both after acquiring the writer
    /// lease, since another host may re-review this same round.
    pub fn accept_reviewed(
        &self,
        revision: u64,
        snapshot: &str,
        waivers: &[Waiver],
    ) -> Result<Receipt, String> {
        self.accept_bound(Some(snapshot), Some(revision), waivers)
    }

    fn accept_bound(
        &self,
        expected: Option<&str>,
        revision: Option<u64>,
        waivers: &[Waiver],
    ) -> Result<Receipt, String> {
        let _lease = tree::lease(&self.folder)?;
        self.check_original()?;
        let mut s = self.session()?;
        if revision.is_some_and(|shown| s.seq != shown) {
            return Err(say("mod-content-differs-from-proof", &[]));
        }
        for review in s.state.reviews.values() {
            review::recheck_artifacts(&self.folder, &self.work.repo, review)?;
        }
        let changes = self.final_changes()?;
        let before = self.work.snapshot()?;
        if expected.is_some_and(|proof| proof != before) {
            return Err(say("mod-content-differs-from-proof", &[]));
        }
        self.check_acceptance(&s.state, waivers, &before)?;
        let graph = self.verify_map()?;
        let proof = crate::integration::AcceptedTree::capture(&self.work)?;
        if before != self.work.snapshot()? {
            return Err(say("mod-worktree-changed-during-review", &[]));
        }
        s.state.accept(&before, &changes)?;
        let receipt = s
            .state
            .receipt
            .as_mut()
            .ok_or(say("mod-review-receipt-missing", &[]))?;
        receipt.accepted_tree = Some(proof);
        let receipt = receipt.clone();
        let mut events = Vec::new();
        if !waivers.is_empty() {
            events.push(s.event(
                "",
                ("user", "manual"),
                Source::Manual,
                "acceptance_waived",
                json!({"snapshot":receipt.snapshot,"waivers":waivers}),
            ));
        }
        events.push(s.event(
            "",
            ("host", "runner"),
            Source::Runner,
            "accepted",
            json!({"snapshot":receipt.snapshot,"map_check":graph}),
        ));
        s.journal.save_events(s.seq, &s.state, &events)?;
        Ok(receipt)
    }
}
#[cfg(test)]
mod tests;
