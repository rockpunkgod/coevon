mod commands;
mod proposals;
use crate::{
    Session,
    project::{self, Prefs},
    wake::Wake,
};
use archmap_infra::agents::{self, Access, AgentEvent, Provider, RunMeter, RunUsage, Turn};
use archmap_infra::context::{self, Manifest, Material};
use archmap_infra::i18n::say;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Default, Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Ask,
    Plan,
    Business,
}
impl Mode {
    fn title(self) -> String {
        match self {
            Self::Ask => say("chat-ask", &[]),
            Self::Plan => say("chat-technical-plan", &[]),
            Self::Business => say("chat-requirement", &[]),
        }
    }
}
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Conversation {
    pub draft: String,
    pub session: u64,
    pub feedback_to: Option<usize>,
    #[serde(default, deserialize_with = "read_turns")]
    pub turns: Vec<Exchange>,
    pub model: String,
    pub provider: String,
    pub effort: String,
    pub steps: Vec<String>,
    pub files: Vec<String>,
    pub saved_models: std::collections::BTreeMap<String, (String, String)>,
}
impl Conversation {
    pub fn select_provider(&mut self, name: &str) {
        if !self.provider.is_empty() && !self.model.is_empty() {
            self.saved_models.insert(
                self.provider.clone(),
                (self.model.clone(), self.effort.clone()),
            );
        }
        self.provider = name.into();
        let (model, effort) = self
            .saved_models
            .get(name)
            .cloned()
            .unwrap_or_else(|| (crate::dispatch::default_model(name).into(), "xhigh".into()));
        self.model = model;
        self.effort = effort;
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Exchange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<RunUsage>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub requirement: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub provider: String,
    pub session: u64,
    #[serde(default)]
    pub steps: Vec<String>,
    pub mode: Mode,
    pub user: String,
    pub model: String,
    #[serde(default)]
    pub effort: String,
    #[serde(default)]
    pub files: Vec<String>,
    pub actual: String,
    pub response: String,
    pub failed: bool,
    #[serde(default)]
    pub evidence: Vec<String>,
    #[serde(default)]
    pub plan: Option<archmap_core::business::BusinessProposal>,
}

fn read_turns<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<Vec<Exchange>, D::Error> {
    let mut turns = Vec::<Exchange>::deserialize(reader)?;
    let mut latest = std::collections::HashMap::new();
    for (index, turn) in turns.iter_mut().enumerate() {
        if turn.id.is_empty() {
            // The legacy key uses decimal indices/session numbers and the stored mode name.
            let mut hash = Sha256::new();
            hash.update(format!(
                "archmap-turn{index}{}{:?}",
                turn.session, turn.mode
            ));
            hash.update(&turn.user);
            hash.update(&turn.response);
            turn.id = format!("{:x}", hash.finalize())[..32].to_owned();
        }
        if turn.mode == Mode::Business {
            if turn.requirement.is_empty() {
                turn.requirement = latest.get(&turn.session).unwrap_or(&turn.id).clone();
            }
            if !turn.failed {
                latest.insert(turn.session, turn.requirement.clone());
            }
        }
    }
    Ok(turns)
}

impl Exchange {
    fn assign_identity(&mut self, chat: &Conversation) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let mut hash = Sha256::new();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        hash.update(now.as_nanos().to_le_bytes());
        hash.update(std::process::id().to_le_bytes());
        hash.update(NEXT.fetch_add(1, Ordering::Relaxed).to_le_bytes());
        hash.update(format!("{}{:?}", self.session, self.mode));
        hash.update(&self.user);
        self.id = format!("{:x}", hash.finalize())[..32].to_owned();
        if self.mode == Mode::Business {
            self.requirement = chat
                .latest_plan(self.session, self.mode)
                .map_or(&self.id, |i| &chat.turns[i].requirement)
                .clone();
        }
    }
}
enum Change {
    Token(String),
    Model(String),
    /// A completed action, kept as evidence.
    Activity(String),
    /// An action still running, shown live only.
    Now(String),
    Done(Result<String, String>, RunUsage),
}
struct Active {
    rx: mpsc::Receiver<Change>,
    cancel: Arc<AtomicBool>,
    project: PathBuf,
    key: PathBuf,
    repo: PathBuf,
    record: Exchange,
    now: String,
    started_at: u64,
}
impl Drop for Active {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
struct CatalogRequest {
    provider: String,
    cancel: Arc<AtomicBool>,
    rx: mpsc::Receiver<Result<Vec<agents::ModelInfo>, String>>,
}
impl Drop for CatalogRequest {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
#[derive(Default)]
pub struct Panel {
    context: Manifest,
    catalogs: std::collections::BTreeMap<String, Vec<agents::ModelInfo>>,
    catalog_status: String,
    catalog_request: Option<CatalogRequest>,
    pub mode: Mode,
    active: Option<Active>,
    pub history: bool,
    pub page: usize,
}

impl Panel {
    pub fn refresh_models(&mut self, name: &str, wake: &Wake) {
        let provider = match name {
            "codex" => Provider::Codex,
            "claude" => Provider::Claude,
            "gemini" => Provider::Gemini,
            _ => return,
        };
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let wake = wake.clone();
        self.catalog_status = say("hchat-looking-up-client-s", &[]);
        self.catalog_request = Some(CatalogRequest {
            provider: name.into(),
            cancel,
            rx,
        });
        std::thread::spawn(move || {
            let _ = tx.send(agents::models(provider, &stop));
            wake.now();
        });
    }
    fn poll_catalog(&mut self) {
        let Some(job) = &self.catalog_request else {
            return;
        };
        let result = match job.rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err(say("hchat-model-list-connection-closed", &[])),
        };
        match result {
            Ok(entries) => {
                self.catalog_status = catalog_status(&job.provider, &entries);
                self.catalogs.insert(job.provider.clone(), entries);
            }
            Err(e) => {
                self.catalog_status = say(
                    "hchat-model-list",
                    &[("provider", &job.provider), ("e", &e)],
                )
            }
        }
        self.catalog_request = None;
    }
}
pub fn tick(s: &mut Session) {
    s.chat.poll_catalog();
    let Some(a) = s.chat.active.as_mut() else {
        return;
    };
    let mut done = None;
    loop {
        match a.rx.try_recv() {
            Ok(Change::Token(d)) => a.record.response.push_str(&d),
            Ok(Change::Model(m)) => a.record.actual = m,
            Ok(Change::Activity(m)) => {
                a.now = m.clone();
                if a.record.evidence.len() < 256 {
                    a.record.evidence.push(m);
                }
            }
            Ok(Change::Now(m)) => a.now = m,
            Ok(Change::Done(result, usage)) => {
                a.record.usage = Some(usage);
                done = Some(result);
                break;
            }
            Err(mpsc::TryRecvError::Empty) => break,
            Err(mpsc::TryRecvError::Disconnected) => {
                done = Some(Err(say("hchat-model-connection-closed", &[]).to_string()));
                break;
            }
        }
    }
    let Some(result) = done else {
        return;
    };
    let mut a = s.chat.active.take().unwrap();
    match result {
        Ok(txt) => a.record.response = txt,
        Err(e) => {
            a.record.failed = true;
            a.record.response.push_str(&format!("\n{e}"));
        }
    }
    if !a.record.failed && a.record.mode == Mode::Business {
        let decoded = project::Project::open_bound(&a.project, Some(&a.repo)).and_then(|p| {
            let w = p.binding();
            archmap_core::business::BusinessProposal::parse(
                &a.record.response,
                &p.doc,
                &std::fs::canonicalize(w.repo).map_err(|e| e.to_string())?,
                &p.path,
            )
        });
        match decoded {
            Ok(plan) => {
                a.record.plan = Some(plan);
                a.record.completed_at =
                    Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
            }
            Err(e) => {
                a.record.failed = true;
                a.record
                    .response
                    .push_str(&say("hchat-plan-can-t-go", &[("e", &e)]));
            }
        }
    }
    let rec = a.record.clone();
    if s.project.as_ref().is_some_and(|p| p.key == a.key) {
        s.prefs.chat.turns.push(rec);
        s.persist();
    } else {
        let path = project::settings_path();
        let write = project::load_settings(&path).and_then(|all| {
            let mut prefs = all.get(&a.key).cloned().unwrap_or_else(Prefs::default);
            prefs.chat.turns.push(rec);
            project::save_settings(&path, &a.key, &prefs)
        });
        if let Err(e) = write {
            s.error = e.to_string();
        }
    }
}
impl Conversation {
    pub fn versions(&self) -> impl Iterator<Item = (usize, &Exchange, usize)> {
        self.turns.iter().enumerate().scan(
            std::collections::HashMap::new(),
            |counts, (index, turn)| {
                let version = counts.entry((turn.session, turn.mode)).or_default();
                *version += usize::from(!turn.failed);
                Some((index, turn, *version))
            },
        )
    }
    pub fn version(&self, index: usize) -> usize {
        self.versions().nth(index).expect("existing turn").2
    }
    pub fn latest_plan(&self, session: u64, mode: Mode) -> Option<usize> {
        self.turns
            .iter()
            .rposition(|t| t.session == session && t.mode == mode && !t.failed && mode != Mode::Ask)
    }
}
pub fn attachment(repo: &std::path::Path, name: &str) -> Result<String, String> {
    let relative = std::path::Path::new(name);
    if relative
        .components()
        .any(|c| !matches!(c, std::path::Component::Normal(_)))
        || relative
            .components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".git"))
    {
        return Err(say("hchat-file-must-be-inside", &[]));
    }
    let path =
        std::fs::canonicalize(repo.join(relative)).map_err(|_| say("hchat-file-can-t-be", &[]))?;
    let root = std::fs::canonicalize(repo).map_err(|_| say("hchat-project-folder-can-t", &[]))?;
    if !path.starts_with(root) || !path.is_file() {
        return Err(say("hchat-file-isn-t-in", &[]));
    }
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|_| say("hchat-no-permission-read", &[]))?;
    let size = file
        .metadata()
        .map_err(|_| say("hchat-attachment-s-size-can", &[]))?
        .len();
    if size > context::LIMIT as u64 {
        return Err(say("hchat-attachment-bytes-over-64", &[("size", &size)]));
    }
    let mut body = String::new();
    file.take(context::LIMIT as u64 + 1)
        .read_to_string(&mut body)
        .map_err(|_| say("hchat-attachment-must-be-utf", &[]))?;
    if body.len() > context::LIMIT || body.contains('\0') {
        return Err(say("hchat-attachment-must-be-utf", &[]));
    }
    Ok(body)
}
fn selected_files(state: &Conversation, prompt: &str) -> Vec<String> {
    let mut files = state.files.clone();
    for name in commands::mentions(prompt) {
        if !files.contains(&name) {
            files.push(name);
        }
    }
    files
}

fn material(p: &project::Project, state: &Conversation, files: &[String]) -> Material {
    context::build(&p.doc, &p.details, &state.steps, files, |name| {
        attachment(&p.repo, name)
    })
}

pub fn refresh_context(s: &mut Session) {
    if let Some(p) = &s.project {
        let state = &s.prefs.chat;
        s.chat.context = material(p, state, &selected_files(state, &state.draft)).manifest;
    }
}

fn start(
    s: &mut Session,
    prompt: &str,
    allow_secrets: bool,
    run: impl FnOnce(&Turn<'_>, &str, &AtomicBool, &mut dyn FnMut(AgentEvent)) -> Result<String, String>
    + Send
    + 'static,
) -> Result<(), String> {
    if s.chat.active.is_some() {
        return Err(say("hchat-conversation-already-running", &[]));
    }
    let p = s.project.as_ref().ok_or(say("hchat-open-map", &[]))?;
    let state = &s.prefs.chat;
    let prompt = prompt.to_owned();
    if prompt.is_empty() || state.model.trim().is_empty() {
        return Err(say("hchat-enter-question-actual-model", &[]));
    }
    let binding = p.binding();
    let mut message = format!(
        "模式 {}。只读分析，不执行改动。项目 {}。\n",
        s.chat.mode.title(),
        p.doc.project
    );
    let selected = selected_files(state, &prompt);
    let material = material(p, state, &selected);
    match material.for_send(allow_secrets) {
        Ok(body) => message.push_str(body),
        Err(reason) => {
            if selected == selected_files(state, &state.draft) {
                s.chat.context = material.manifest;
            }
            return Err(reason);
        }
    }
    if s.chat.mode == Mode::Business {
        message.push_str(&archmap_core::business::BusinessProposal::instructions(
            &p.doc,
            &std::fs::canonicalize(&binding.repo).map_err(|e| e.to_string())?,
            &p.path,
        )?);
        message.push('\n');
    }
    let feedback = state.feedback_to.and_then(|index| {
        (state.latest_plan(state.session, s.chat.mode) == Some(index)).then(|| &state.turns[index])
    });
    for prior in state
        .turns
        .iter()
        .filter(|t| t.session == state.session && !t.failed)
        .filter(|t| !feedback.is_some_and(|base| std::ptr::eq(base, *t)))
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        message.push_str(&format!(
            "\n用户：{}\n答复：{}\n",
            prior.user, prior.response
        ));
    }
    if let Some(base) = feedback {
        message.push_str(&format!(
            "\n请按以下反馈修订并返回完整新版。上一版需求：{}\n上一版原文：{}\n反馈：",
            base.user, base.response
        ));
    }
    message.push_str(&prompt);
    let provider = match state.provider.as_str() {
        "" | "codex" => Provider::Codex,
        "gemini" => Provider::Gemini,
        "claude" => Provider::Claude,
        _ => return Err(say("hchat-unknown-agent", &[])),
    };
    let path = p.path.clone();
    let model = state.model.clone();
    let effort = state.effort.clone();
    let mut record = Exchange {
        usage: None,
        id: String::new(),
        requirement: String::new(),
        completed_at: None,
        provider: state.provider.clone(),
        session: state.session,
        steps: state.steps.clone(),
        mode: s.chat.mode,
        user: prompt,
        model: model.clone(),
        effort: effort.clone(),
        files: selected,
        actual: String::new(),
        response: String::new(),
        failed: false,
        evidence: material.evidence,
        plan: None,
    };
    record.assign_identity(state);
    let (tx, rx) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    let c = s.wake.clone();
    let worker_map = path.clone();
    std::thread::spawn(move || {
        let mut meter = RunMeter::default();
        let work = || -> Result<String, String> {
            let turn = Turn {
                provider,
                model: &model,
                effort: (!effort.is_empty()).then_some(effort.as_str()),
                repo: &binding.repo,
                map: &worker_map,
                access: Access::ReadOnly,
                mcp: None,
                timeout: Duration::from_secs(900),
            };
            let mut sink = |event| {
                meter.observe(&event);
                match event {
                    AgentEvent::Delta(t) => {
                        let _ = tx.send(Change::Token(t));
                    }
                    AgentEvent::Model(m) => {
                        let _ = tx.send(Change::Model(m));
                    }
                    AgentEvent::Activity(action) => {
                        let text = crate::timeline::action(&action);
                        let _ = tx.send(if action.started {
                            Change::Now(text)
                        } else {
                            Change::Activity(text)
                        });
                    }
                    AgentEvent::SelfReport(_)
                    | AgentEvent::Usage { .. }
                    | AgentEvent::Elapsed(_) => return,
                }
                c.now();
            };
            run(&turn, &message, &stop, &mut sink)
        };
        let result = work();
        let _ = tx.send(Change::Done(result, meter.finish()));
        c.now();
    });
    s.chat.active = Some(Active {
        key: p.key.clone(),
        repo: p.repo.clone(),
        rx,
        cancel,
        project: path,
        record,
        now: String::new(),
        started_at: crate::timeline::epoch_millis(),
    });
    s.prefs.chat.draft.clear();
    s.prefs.chat.feedback_to = None;
    refresh_context(s);
    s.persist();
    Ok(())
}
impl Panel {
    pub fn busy(&self) -> bool {
        self.active.is_some()
    }
    pub fn stop(&self) {
        if let Some(active) = &self.active {
            active.cancel.store(true, Ordering::Release);
        }
    }
}

pub fn send(s: &mut Session, mode: Mode, text: &str, allow_secrets: bool) -> Result<(), String> {
    s.chat.mode = mode;
    s.chat.page = 0;
    start(
        s,
        text.trim(),
        allow_secrets,
        |turn, message, stop, sink| {
            #[cfg(windows)]
            if turn.provider.material_review() {
                agents::review_materials(
                    turn.provider,
                    turn.model,
                    turn.effort,
                    message,
                    stop,
                    turn.timeout,
                    sink,
                )
                .map(|r| r.text)
            } else {
                agents::run_turn(turn, message, stop, sink)
            }
            #[cfg(not(windows))]
            {
                let _ = (turn, message, stop, sink);
                Err(say("hchat-read-only-access-hasn", &[]).into())
            }
        },
    )
}

pub fn new_conversation(s: &mut Session) {
    s.chat.stop();
    let c = &mut s.prefs.chat;
    c.session = c.session.saturating_add(1);
    c.steps.clear();
    c.files.clear();
    c.feedback_to = None;
    s.chat.page = 0;
    refresh_context(s);
    s.persist();
}

pub fn feedback(s: &mut Session, index: Option<usize>) -> Result<(), String> {
    let c = &mut s.prefs.chat;
    if let Some(index) = index {
        let turn = c
            .turns
            .get(index)
            .ok_or(say("hchat-version-plan-doesn-t", &[]))?;
        if c.latest_plan(c.session, turn.mode) != Some(index) {
            return Err(say("hchat-there-s-newer-version", &[]));
        }
        s.chat.mode = turn.mode;
    }
    c.feedback_to = index;
    s.persist();
    Ok(())
}

pub fn import_work(s: &mut Session, index: usize, item: usize) -> Result<(), String> {
    let c = &s.prefs.chat;
    let exchange = c
        .turns
        .get(index)
        .ok_or(say("hchat-version-plan-doesn-t", &[]))?;
    if c.latest_plan(exchange.session, exchange.mode) != Some(index) {
        return Err(say("hchat-there-s-newer-version-2", &[]));
    }
    let plan = exchange
        .plan
        .as_ref()
        .ok_or(say("hchat-version-has-no-business", &[]))?;
    let work = plan
        .work
        .get(item)
        .ok_or(say("hchat-plan-has-no-such", &[]))?;
    let known = s.prefs.todos.iter_mut().find(|todo| {
        todo.proposal == Some(index) && todo.work.as_ref().is_some_and(|known| known.index == item)
    });
    if let Some(todo) = known {
        if todo.turn.as_ref().is_some_and(|id| id != &exchange.id)
            || todo.work.as_ref().is_none_or(|known| &known.item != work)
        {
            return Err(say("hchat-plan-s-record-has", &[]));
        }
        if todo.turn.is_none() {
            todo.turn = Some(exchange.id.clone());
            s.notice = say("hchat-linked-existing-do-item", &[("title", &work.title)]);
            s.persist();
            return Ok(());
        }
        s.notice = say("hchat-already-in-do-list", &[("title", &work.title)]);
        return Ok(());
    }
    let todo = project::Todo {
        step: work.title.clone(),
        note: plan.work_note(&exchange.user, item).unwrap_or_default(),
        checked: true,
        proposal: Some(index),
        turn: Some(exchange.id.clone()),
        work: Some(project::BusinessItem {
            index: item,
            item: work.clone(),
            allowed_files: String::new(),
        }),
        ..project::Todo::default()
    };
    s.notice = say("hchat-added-do-list", &[("step", &todo.step)]);
    s.prefs.todos.push(todo);
    s.persist();
    Ok(())
}

pub fn import_plan(s: &mut Session, index: usize) -> Result<(), String> {
    let c = &s.prefs.chat;
    let turn = c
        .turns
        .get(index)
        .ok_or(say("hchat-version-plan-doesn-t", &[]))?;
    // A business proposal is not a plan. Saying a newer version exists would send the person looking for one.
    match turn.mode {
        Mode::Plan => {}
        Mode::Business => return Err(say("hchat-for-business-plan-add", &[])),
        _ => return Err(say("hchat-round-was-question-there", &[])),
    }
    if c.latest_plan(turn.session, turn.mode) != Some(index) {
        return Err(say("hchat-there-s-newer-version-2", &[]));
    }
    if turn.steps.is_empty() {
        return Err(say("hchat-plan-isn-t-tied", &[]));
    }
    let (steps, note) = (turn.steps.clone(), turn.response.clone());
    let mut kept = vec![];
    for id in steps {
        let todos = &mut s.prefs.todos;
        match todos
            .iter_mut()
            .find(|todo| todo.work.is_none() && todo.map.is_none() && todo.includes(&id))
        {
            // A hand-written entry belongs to the user. Only earlier plan text is replaced.
            Some(old) if old.proposal.is_none() => kept.push(id),
            Some(old) => {
                old.proposal = Some(index);
                old.turn = Some(turn.id.clone());
                old.note = note.clone();
                old.checked = true;
            }
            None => todos.push(project::Todo {
                step: id,
                note: note.clone(),
                checked: true,
                proposal: Some(index),
                turn: Some(turn.id.clone()),
                ..project::Todo::default()
            }),
        }
    }
    s.notice = if kept.is_empty() {
        say("hchat-plan-in-do-list", &[])
    } else {
        say(
            "hchat-plan-in-do-list-2",
            &[("join", &kept.join(&say("list-sep", &[])))],
        )
    };
    s.persist();
    Ok(())
}

// ---------------------------------------------------------------------------------------------

const EXCHANGES_PER_PAGE: usize = 12;

fn provider_name(provider: &str) -> &'static str {
    match provider {
        "claude" => "Claude",
        "gemini" => "Gemini",
        _ => "Codex",
    }
}

pub fn view(s: &Session) -> Value {
    let Some(p) = &s.project else {
        return Value::Null;
    };
    let c = &s.prefs.chat;
    let shown =
        |turn: &Exchange| s.chat.history || (turn.session == c.session && turn.mode == s.chat.mode);
    let matching: Vec<_> = c.versions().filter(|(_, turn, _)| shown(turn)).collect();
    let pages = matching.len().div_ceil(EXCHANGES_PER_PAGE).max(1);
    let page = s.chat.page.min(pages - 1);
    let mut turns: Vec<_> = matching
        .into_iter()
        .rev()
        .skip(page * EXCHANGES_PER_PAGE)
        .take(EXCHANGES_PER_PAGE)
        .map(|(index, turn, version)| turn_view(c, p, index, turn, version))
        .collect();
    turns.reverse();
    let provider = match c.provider.as_str() {
        "" => "codex",
        other => other,
    };
    let live = s.chat.active.as_ref().filter(|active| active.key == p.key);
    json!({
        "mode": s.chat.mode,
        "history": s.chat.history,
        "provider": provider,
        "providerName": provider_name(provider),
        "model": c.model,
        "effort": c.effort,
        "models": models(s, p, provider),
        "efforts": efforts(s, provider),
        "catalog": crate::task_info::display(&catalog_text(
            &s.chat.catalog_status,
            provider,
            &c.model,
            s.chat.catalogs.get(provider).map(Vec::as_slice),
        )),
        "catalogBusy": s.chat.catalog_request.is_some(),
        "draft": c.draft,
        "context": {
            "items": s.chat.context.items, "total": s.chat.context.total, "limit": context::LIMIT,
            "access": if matches!(provider, "claude" | "gemini") { "material" } else { "repo" },
            "problem": s.chat.context.problem,
        },
        "steps": c.steps,
        "files": c.files,
        "feedbackTo": c.feedback_to.filter(|index| {
            c.latest_plan(c.session, s.chat.mode) == Some(*index)
        }),
        "page": page,
        "pages": pages,
        "turns": turns,
        "live": live.map(|active| json!({
            "user": active.record.user,
            "mode": active.record.mode,
            "provider": provider_name(&active.record.provider),
            "requested": active.record.model,
            "actual": active.record.actual,
            "response": crate::task_info::display(&active.record.response),
            "now": active.now,
            "startedAt": active.started_at,
            "stopping": active.cancel.load(Ordering::Acquire),
        })),
    })
}

/// Known models for a provider: the live catalog, saved choices and the map's own team.
pub(crate) fn models(s: &Session, p: &project::Project, provider: &str) -> Vec<String> {
    let c = &s.prefs.chat;
    let live = s.chat.catalogs.get(provider);
    if let Some(live) = live.filter(|_| provider == "claude") {
        return exact_claude(live);
    }
    let mut known =
        std::collections::BTreeSet::from([crate::dispatch::default_model(provider).to_owned()]);
    known.extend(
        s.prefs
            .roles
            .values()
            .filter(|role| role.provider == provider)
            .map(|role| role.model.clone()),
    );
    known.extend(c.saved_models.get(provider).map(|(model, _)| model.clone()));
    let team = p.doc.extra.get("team").and_then(|v| v["roles"].as_array());
    known.extend(
        team.into_iter()
            .flatten()
            .filter(|role| role["agent"] == provider)
            .filter_map(|role| role["model"].as_str())
            .map(str::to_owned),
    );
    if let Some(live) = live {
        known.extend(live.iter().map(|model| model.id.clone()));
    }
    known.retain(|model| !model.is_empty());
    known.into_iter().collect()
}

/// Claude refuses anything but an exact ID on its current list, so the picker offers nothing else once the list is known.
fn exact_claude(live: &[agents::ModelInfo]) -> Vec<String> {
    live.iter()
        .filter(|model| agents::claude_model_is_exact(&model.id))
        .map(|model| model.id.clone())
        .collect()
}

/// Adds the one thing a person has to act on: the model they have chosen is not on the list any more. Nothing is changed for them.
fn catalog_text(
    status: &str,
    provider: &str,
    model: &str,
    live: Option<&[agents::ModelInfo]>,
) -> String {
    match live {
        Some(live)
            if provider == "claude"
                && !model.is_empty()
                && !exact_claude(live).iter().any(|id| id == model) =>
        {
            say(
                "hchat-chosen-can-t-be",
                &[("status", &status), ("model", &model)],
            )
        }
        _ => status.into(),
    }
}

fn catalog_status(provider: &str, live: &[agents::ModelInfo]) -> String {
    if provider == "claude" {
        let usable = exact_claude(live);
        let other: Vec<_> = live
            .iter()
            .map(|model| model.id.as_str())
            .filter(|id| !agents::claude_model_is_exact(id))
            .collect();
        let mut text = say(
            "hchat-claude-s-official-list",
            &[("usable_count", &usable.len())],
        );
        if !other.is_empty() {
            text.push_str(&say(
                "hchat-these-can-t-confirm",
                &[("join", &other.join(&say("list-sep", &[])))],
            ));
        }
        text
    } else {
        say(
            "hchat-returned",
            &[("provider", &provider), ("live_count", &live.len())],
        )
    }
}

/// The chosen model's own levels when its catalog is known. An empty entry is its default.
fn efforts(s: &Session, provider: &str) -> Vec<String> {
    model_efforts(s, provider, &s.prefs.chat.model)
}

pub(crate) fn model_efforts(s: &Session, provider: &str, model: &str) -> Vec<String> {
    s.chat
        .catalogs
        .get(provider)
        .and_then(|models| models.iter().find(|m| m.id == model))
        .map(|model| {
            std::iter::once(String::new())
                .chain(model.efforts.iter().cloned())
                .collect()
        })
        .unwrap_or_else(|| {
            ["", "low", "medium", "high", "xhigh"]
                .map(str::to_owned)
                .into()
        })
}

fn turn_view(
    c: &Conversation,
    p: &project::Project,
    index: usize,
    t: &Exchange,
    version: usize,
) -> Value {
    let proposal = t.mode != Mode::Ask && !t.failed;
    let same =
        |other: &&Exchange| other.session == t.session && other.mode == t.mode && !other.failed;
    let current =
        proposal && t.session == c.session && c.latest_plan(t.session, t.mode) == Some(index);
    let previous = proposal
        .then(|| c.turns[..index].iter().rfind(same))
        .flatten();
    let mut view = json!({
        "index": index,
        "mode": t.mode,
        "modeName": t.mode.title(),
        "user": t.user,
        "response": crate::task_info::display(&t.response),
        "provider": provider_name(&t.provider),
        "requested": t.model,
        "actual": t.actual,
        "effort": t.effort,
        "failed": t.failed,
        "proposal": proposal,
        "current": current,
        "version": version,
        "requirement": t.requirement,
        "steps": t.steps,
        "files": t.files,
        "evidence": t
            .evidence
            .iter()
            .map(|line| attachment_evidence_label(line))
            .collect::<Vec<_>>(),
        "diff": previous.map(|previous| proposals::diff(previous, t)),
        "plan": t.plan.as_ref().map(|plan| plan_view(plan, p)),
    });
    if let Some(usage) = &t.usage {
        view["usage"] = crate::usage::view(usage);
    }
    view
}

fn attachment_evidence_label(line: &str) -> std::borrow::Cow<'_, str> {
    if let Some(rest) = line.strip_prefix("宿主已读取 · ") {
        let entry = rest
            .rsplit_once(" · SHA-256 ")
            .map_or(rest, |(entry, _)| entry);
        if let Some((name, bytes)) = entry.rsplit_once(" · ") {
            let filename = name.rsplit(['/', '\\']).next().unwrap_or(name);
            return say(
                "hchat-read",
                &[
                    ("display", &crate::task_info::display(filename)),
                    ("bytes", &bytes),
                ],
            )
            .into();
        }
        return say(
            "hchat-read-2",
            &[("display", &crate::task_info::display(entry))],
        )
        .into();
    }
    crate::task_info::display(line)
}

fn plan_view(plan: &archmap_core::business::BusinessProposal, p: &project::Project) -> Value {
    let work: Vec<_> = plan
        .work
        .iter()
        .map(|work| {
            let files: std::collections::BTreeSet<_> = work
                .targets
                .iter()
                .filter_map(|id| p.details.get(id))
                .flat_map(|node| node["code"].as_array().into_iter().flatten())
                .filter_map(|anchor| anchor.as_str())
                .map(|anchor| archmap_core::anchor_text::split_anchor(anchor).0.to_owned())
                .collect();
            json!({
                "title": work.title,
                "detail": work.detail,
                "role": p.role_name(&work.role),
                "targets": work.targets,
                "writesMap": work.map_action.writes(),
                "files": files,
            })
        })
        .collect();
    json!({
        "goal": plan.goal,
        "journey": plan.journey,
        "acceptance": plan.acceptance,
        "alternatives": plan.alternatives,
        "work": work,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exchange(mode: Mode, session: u64, failed: bool) -> Exchange {
        serde_json::from_value(json!({
            "mode": mode, "session": session, "failed": failed,
            "user": "需求", "response": "答复", "model": "fixture", "actual": "fixture"
        }))
        .unwrap()
    }

    #[test]
    fn failed_chat_keeps_usage_on_disk_and_in_the_turn_view() {
        let tmp = tempfile::tempdir().unwrap();
        let map = tmp.path().join("map.json");
        std::fs::write(&map, r#"{"stages":[]}"#).unwrap();
        let (_, rx, wake) = Wake::channel();
        let mut s = Session::new(wake);
        s.project = Some(project::Project::open(&map).unwrap());
        s.prefs.chat.select_provider("codex");
        s.prefs.chat.turns.push(exchange(Mode::Ask, 0, false));
        start(&mut s, "检查", false, |_, _, _, sink| {
            let mut action = agents::Action::from("command_execution");
            action.started = true;
            sink(AgentEvent::Activity(action));
            sink(AgentEvent::Activity("command_execution".into()));
            sink(AgentEvent::Usage {
                counts: agents::UsageCounts {
                    input_tokens: Some(13),
                    cached_tokens: Some(0),
                    ..Default::default()
                },
                duration_ms: None,
            });
            sink(AgentEvent::Elapsed(Duration::from_millis(2250)));
            Err("本次运行失败".into())
        })
        .unwrap();
        while s.chat.busy() {
            rx.recv_timeout(Duration::from_secs(10)).unwrap();
            tick(&mut s);
        }
        let key = &s.project.as_ref().unwrap().key;
        let path = tmp.path().join("prefs.json");
        project::save_settings(&path, key, &s.prefs).unwrap();
        s.prefs = project::load_settings(&path).unwrap().remove(key).unwrap();
        let stored = json!(s.prefs.chat.turns);
        assert!(stored[0].get("usage").is_none());
        assert_eq!(
            stored[1]["usage"],
            json!({"actions":2,"seconds":2,"input_tokens":13,"cached_tokens":0})
        );
        let turns = &view(&s)["turns"];
        assert!(turns[0].get("usage").is_none());
        assert_eq!(turns[1]["failed"], true);
        assert_eq!(
            turns[1]["usage"],
            json!({"actions":2,"seconds":2,"inputTokens":13,"cachedTokens":0,
            "text":"用时 2 秒 · 2 个动作 · 输入 13 token","short":"2 秒 · 2 个动作 · 约 13 token"})
        );
    }

    #[test]
    fn legacy_turn_ids_are_reproducible_and_only_persist_on_save() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("prefs.json");
        let original = json!({"project": {"chat": {"turns": [
            exchange(Mode::Business, 7, true), exchange(Mode::Business, 7, false),
            exchange(Mode::Plan, 7, false), exchange(Mode::Business, 7, true),
            exchange(Mode::Business, 8, false), exchange(Mode::Business, 7, false)
        ]}}})
        .to_string();
        std::fs::write(&file, &original).unwrap();
        let modified = std::fs::metadata(&file).unwrap().modified().unwrap();
        let key = std::path::Path::new("project");
        let read = || project::load_settings(&file).unwrap().remove(key).unwrap();
        let prefs = read();
        let turns = &prefs.chat.turns;
        assert_eq!(turns[0].id, "b83efe85c9a955b4c0f46377959e8115");
        assert_eq!(turns[0].requirement, turns[0].id);
        assert_ne!(turns[0].id, turns[1].id);
        assert_eq!(turns[1].requirement, turns[1].id);
        assert!(turns[2].requirement.is_empty());
        assert_eq!(turns[3].requirement, turns[1].id);
        assert_eq!(turns[4].requirement, turns[4].id);
        assert_eq!(turns[5].requirement, turns[1].id);
        assert_eq!(prefs.chat.version(5), 2);
        let normalized = serde_json::to_value(&prefs.chat).unwrap();
        assert_eq!(normalized, serde_json::to_value(read().chat).unwrap());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), original);
        assert_eq!(
            std::fs::metadata(&file).unwrap().modified().unwrap(),
            modified
        );
        project::save_settings(&file, key, &prefs).unwrap();
        let stored: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        assert_eq!(stored["project"]["chat"], normalized);
        assert!(
            stored["project"]["chat"]["turns"][2]
                .get("requirement")
                .is_none()
        );
    }

    #[test]
    fn new_turns_keep_their_requirement_across_provider_model_session_and_restart() {
        let mut s = Session::new(Wake::channel().2);
        let add = |s: &mut Session, mode| {
            let chat = &mut s.prefs.chat;
            let mut turn = exchange(mode, chat.session, false);
            turn.provider.clone_from(&chat.provider);
            turn.model.clone_from(&chat.model);
            turn.assign_identity(chat);
            chat.turns.push(turn);
        };
        s.prefs.chat.select_provider("codex");
        add(&mut s, Mode::Business);
        let first = s.prefs.chat.turns[0].id.clone();
        s.prefs.chat.select_provider("claude");
        s.prefs.chat.model = "fixture-2".into();
        add(&mut s, Mode::Business);
        add(&mut s, Mode::Ask);
        new_conversation(&mut s);
        add(&mut s, Mode::Business);
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let key = std::path::Path::new("project");
        project::save_settings(&file, key, &s.prefs).unwrap();
        let loaded = &project::load_settings(&file).unwrap()[key].chat.turns;
        for (prior, after) in s.prefs.chat.turns.iter().zip(loaded) {
            assert_eq!(
                (&prior.id, &prior.requirement),
                (&after.id, &after.requirement)
            );
            assert!(after.id.len() == 32 && after.id.bytes().all(|b| b.is_ascii_hexdigit()));
        }
        assert_ne!(loaded[1].id, first);
        assert_eq!(loaded[1].requirement, first);
        assert!(loaded[2].requirement.is_empty());
        assert_ne!(loaded[3].requirement, first);
        assert_eq!(loaded[3].requirement, loaded[3].id);
    }

    #[test]
    fn a_business_proposal_is_not_imported_as_a_plan_and_says_why() {
        let mut s = Session::new(Wake::channel().2);
        let mut turn = exchange(Mode::Business, 0, false);
        turn.assign_identity(&s.prefs.chat);
        turn.steps.push("A1".into());
        s.prefs.chat.turns.push(turn);
        let refused = import_plan(&mut s, 0).unwrap_err();
        assert!(refused.contains("技术分解"), "{refused}");
        assert!(!refused.contains("新版"), "{refused}");
        assert!(s.prefs.todos.is_empty());
    }

    #[test]
    fn importing_a_revised_technical_plan_updates_its_turn_reference() {
        let mut s = Session::new(Wake::channel().2);
        for index in 0..2 {
            let mut turn = exchange(Mode::Plan, 0, false);
            turn.assign_identity(&s.prefs.chat);
            turn.steps.push("A1".into());
            s.prefs.chat.turns.push(turn);
            import_plan(&mut s, index).unwrap();
            assert_eq!(s.prefs.todos.len(), 1);
            assert_eq!(s.prefs.todos[0].proposal, Some(index));
            assert_eq!(
                s.prefs.todos[0].turn.as_ref(),
                Some(&s.prefs.chat.turns[index].id)
            );
        }
    }

    #[test]
    fn secret_attachment_requires_permission_for_each_actual_send() {
        let tmp = tempfile::tempdir().unwrap();
        let map = tmp.path().join("map.json");
        std::fs::write(&map, r#"{"stages":[]}"#).unwrap();
        let file = tmp.path().join("notes.txt");
        std::fs::write(&file, "普通资料").unwrap();
        let (_, wake_rx, wake) = Wake::channel();
        let mut s = Session::new(wake);
        s.project = Some(project::Project::open(&map).unwrap());
        s.prefs.chat.select_provider("codex");
        s.prefs.chat.draft = "检查 @notes.txt".into();
        s.prefs.chat.files.push("notes.txt".into());
        refresh_context(&mut s);
        assert_eq!(view(&s)["context"]["items"][0]["secret"], false);

        // A change after preview must still be caught at the send boundary.
        let marker = "api_key=synthetic-only";
        std::fs::write(&file, marker).unwrap();
        let prompt = s.prefs.chat.draft.clone();
        let error = send(&mut s, Mode::Ask, &prompt, false).unwrap_err();
        assert!(error.contains("notes.txt") && !error.contains(marker));
        assert!(!s.chat.busy());
        let preview = &view(&s)["context"];
        assert_eq!(preview["items"].as_array().unwrap().len(), 1);
        assert_eq!(preview["items"][0]["secret"], true);
        assert!(!preview.to_string().contains(marker));
        // As in the runtime fixture, a local git process stands in for the provider.
        start(&mut s, &prompt, true, move |turn, message, _, _| {
            use std::io::Write;
            use std::process::{Command, Stdio};
            assert_eq!(turn.access, Access::ReadOnly);
            assert_eq!(message.matches(marker).count(), 1);
            let mut child = Command::new("git")
                .args(["hash-object", "--stdin"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(message.as_bytes())
                .unwrap();
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success());
            Ok(String::from_utf8(output.stdout).unwrap())
        })
        .unwrap();
        wake_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        tick(&mut s);
        let turn = s.prefs.chat.turns.last().unwrap();
        assert!(!turn.failed && turn.response.trim().len() == 40);
        assert_eq!(turn.id.len(), 32);
        assert_eq!(
            attachment_evidence_label("宿主已读取 · private/notes.txt · 4 B · SHA-256 abc"),
            "已读取 · notes.txt · 4 B"
        );
        assert_eq!(
            attachment_evidence_label("宿主已读取 · src/refunds.py · 84 B"),
            "已读取 · refunds.py · 84 B"
        );
        assert!(send(&mut s, Mode::Ask, &prompt, false).is_err());
    }

    #[test]
    fn the_claude_picker_offers_only_exact_models_and_says_why() {
        let live = [
            "claude-opus-5-5",
            "claude-fable-5-2[1m]",
            "claude-sonnet-5-5",
        ]
        .map(|id| agents::ModelInfo {
            id: id.into(),
            label: id.into(),
            efforts: vec![],
        });
        assert_eq!(
            exact_claude(&live),
            ["claude-opus-5-5", "claude-sonnet-5-5"]
        );
        assert_eq!(
            catalog_status("claude", &live),
            "Claude 官方目录有 2 个可选型号。这些没法确认实际用的型号，先不提供：claude-fable-5-2[1m]"
        );
        assert_eq!(
            catalog_status("claude", &live[..1]),
            "Claude 官方目录有 1 个可选型号"
        );
        assert_eq!(catalog_status("codex", &live), "codex 返回 3 个模型");
        // The program's own default must be accepted while the official list resolves to it.
        let default = crate::dispatch::default_model("claude");
        assert_eq!(
            catalog_text("已查询", "claude", default, Some(&live[..])),
            "已查询"
        );
        let text = |provider, model, live| catalog_text("已查询", provider, model, live);
        assert_eq!(
            text("claude", "claude-sonnet-5-5", Some(&live[..])),
            "已查询"
        );
        assert!(
            text("claude", "claude-sonnet-5", Some(&live[..]))
                .contains("claude-sonnet-5 现在不能用")
        );
        for (provider, model, known) in [
            ("claude", "claude-sonnet-5", None),
            ("claude", "", Some(&live[..])),
            ("codex", "x", Some(&live[..])),
        ] {
            assert_eq!(text(provider, model, known), "已查询");
        }
    }
}
