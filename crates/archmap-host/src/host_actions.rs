use crate::{Session, task_view::Card, wake::Wake};
use archmap_runtime::{
    acceptance::{ItemVerdict, Waiver},
    integration::{Confirmation, MergeOutcome},
    run_host::{RevertPreparation, TaskHost},
};
use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

#[derive(Debug, Clone)]
pub enum Operation {
    Implement(String),
    ExportTask,
    LinkBoard(String, String),
    ImportLinks(String),
    Review(String),
    Manual(String, String, bool, String, Vec<ItemVerdict>),
    /// Verifies the receipt; with `true` it then prepares the merge form.
    Accept(Vec<Waiver>, bool),
    Retry(String, Option<archmap_runtime::limits::RunLimits>),
    Recover,
    PrepareIntegration,
    Integrate(Confirmation),
    PrepareRevert(String),
    Revert(Option<Arc<RevertPreparation>>, String, String),
    Tests(String),
    Configure(String, String, archmap_runtime::run_host::TestCommand),
    /// Saves the command and runs the test in one go.
    ConfigureRun(String, String, archmap_runtime::run_host::TestCommand),
    RunTest(String, String),
    Handoff(String, String, String, String, String),
}
impl Operation {
    fn label(&self) -> &'static str {
        match self {
            Self::Implement(_) => "实施中",
            Self::Review(_) => "独立验收中",
            Self::Manual(..) => "提交你的验收",
            Self::Accept(..) => "核对验收结果",
            Self::Retry(..) => "新开轮次",
            Self::Recover => "核对未结束的执行",
            Self::PrepareIntegration => "准备合入审阅",
            Self::Integrate(_) => "合入中",
            Self::PrepareRevert(_) => "准备撤回审阅",
            Self::Revert(..) => "撤回合入中",
            Self::Tests(_) => "读取测试结果",
            Self::Configure(..) => "保存测试命令",
            Self::RunTest(..) | Self::ConfigureRun(..) => "执行必需测试",
            Self::Handoff(..) => "交给下一阶段",
            Self::ExportTask => "导出摘要",
            Self::LinkBoard(..) | Self::ImportLinks(_) => "更新外部台账",
        }
    }
    /// The stage whose steps are being worked on, for operations that also honour a stop.
    /// Everything else is a short transaction that must run to its end.
    fn stoppable_stage(&self) -> Option<&str> {
        match self {
            Self::Implement(stage)
            | Self::Review(stage)
            | Self::RunTest(stage, _)
            | Self::ConfigureRun(stage, ..) => Some(stage),
            _ => None,
        }
    }
}
enum Outcome {
    Updated,
    Exported(String),
    Linked(usize),
    Prepared(Confirmation),
    Integrated(MergeOutcome),
    RevertPrepared(Arc<RevertPreparation>),
    Reverted,
    Tests(String, Vec<archmap_runtime::run_host::RequiredTest>),
    /// A test was run: the stage's tests as they are now, read whether the run ended well or not, and what went wrong if it
    /// did, so a saved command or a recorded interruption is shown even when the run failed or was stopped.
    TestsRan(
        String,
        Vec<archmap_runtime::run_host::RequiredTest>,
        Option<String>,
    ),
}
struct Work {
    stop: Arc<AtomicBool>,
    rx: mpsc::Receiver<Result<Outcome, String>>,
    last: Instant,
    started: Instant,
    started_at: u64,
    label: &'static str,
    folder: PathBuf,
    steps: BTreeSet<String>,
    stage: Option<String>,
    current: Option<String>,
    preparing_revert: bool,
}
/// What the activity bar, task page and graph need to know about live work.
pub struct Running<'a> {
    pub id: &'a str,
    pub label: &'static str,
    pub stage: Option<&'a str>,
    /// Milliseconds since the Unix epoch, for the window's own clock.
    pub started_at: u64,
    elapsed: Duration,
    /// Latest concrete action from the task journal.
    pub current: Option<&'a str>,
    pub stopping: bool,
}
impl Work {
    fn view<'a>(&'a self, id: &'a str) -> Running<'a> {
        Running {
            id,
            label: self.label,
            stage: self.stage.as_deref(),
            started_at: self.started_at,
            elapsed: self.started.elapsed(),
            current: self.current.as_deref(),
            stopping: self.stop.load(Ordering::Acquire),
        }
    }
    fn refresh_action(&mut self, id: &str) {
        let rows =
            archmap_runtime::journal::Journal::open_readonly(&self.folder.join("v31.sqlite"))
                .and_then(|journal| journal.events(id, None, 12));
        // A busy journal keeps the previous text; the next poll reads it again.
        if let Ok(rows) = rows {
            self.current = crate::timeline::current(&rows);
        }
    }
}
impl Drop for Work {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}
#[derive(Default)]
pub struct Pool {
    work: HashMap<String, Work>,
}
impl Pool {
    pub fn next_tick(&self) -> Option<Duration> {
        let last = self.work.values().map(|work| work.last).min()?;
        Some(Duration::from_secs(1).saturating_sub(last.elapsed()))
    }
    pub fn active(&self, id: &str) -> bool {
        self.work.contains_key(id)
    }
    pub fn cancel_revert(&self, id: &str) -> Result<(), String> {
        if let Some(work) = self.work.get(id) {
            if !work.preparing_revert {
                return Err("请等待当前操作结束".into());
            }
            work.stop.store(true, Ordering::Release);
        }
        Ok(())
    }
    /// Longest running first, so the leading entry does not change as tasks start.
    pub fn running(&self) -> Vec<Running<'_>> {
        let mut items: Vec<_> = self.work.iter().map(|(id, w)| w.view(id)).collect();
        items.sort_by(|a, b| b.elapsed.cmp(&a.elapsed).then(a.id.cmp(b.id)));
        items
    }
    pub fn get<'a>(&'a self, id: &'a str) -> Option<Running<'a>> {
        self.work.get(id).map(|w| w.view(id))
    }
    /// Steps this process is working on right now. A lost host never looks alive.
    pub fn steps(&self) -> BTreeSet<&str> {
        self.work
            .values()
            .flat_map(|w| w.steps.iter().map(String::as_str))
            .collect()
    }
    pub fn stop(&self, id: &str) -> Result<(), String> {
        let work = self.work.get(id).ok_or("这个任务没有正在执行的操作。")?;
        if work.stage.is_none() {
            return Err("这一步很快，需要完整执行，不能中途停止。".into());
        }
        work.stop.store(true, Ordering::Release);
        Ok(())
    }
    /// Asks everything to stop and waits, so executors can end their processes and record the
    /// interruption before this process exits.
    pub fn shutdown(&mut self, limit: Duration) {
        for work in self.work.values() {
            work.stop.store(true, Ordering::Release);
        }
        let deadline = Instant::now() + limit;
        for (_, work) in self.work.drain() {
            let left = deadline.saturating_duration_since(Instant::now());
            let _ = work.rx.recv_timeout(left);
        }
    }
    pub fn start(
        &mut self,
        card: &Card,
        attempt: u64,
        operation: Operation,
        wake: &Wake,
    ) -> Result<(), String> {
        if self.active(&card.id) {
            return Err("这个任务正在做另一步，等它做完再试。".into());
        }
        let label = operation.label();
        let preparing_revert = matches!(operation, Operation::PrepareRevert(_));
        let folder = card.folder().to_owned();
        let h = TaskHost::open(&folder)?.at_attempt(attempt);
        let stage = operation.stoppable_stage().map(str::to_owned);
        let steps = match &stage {
            Some(stage) => h
                .state()?
                .plan()
                .assignments
                .get(stage)
                .map(|assignment| assignment.steps.iter().cloned().collect())
                .unwrap_or_default(),
            None => BTreeSet::new(),
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let (tx, rx) = mpsc::channel();
        let wake = wake.clone();
        std::thread::spawn(move || {
            let result = match operation {
                Operation::Implement(stage) => h.implement(&stage, &stop).map(|_| Outcome::Updated),
                Operation::Review(stage) => h
                    .tests_for_review(&stage, &stop)
                    .and_then(|tests| h.review(&stage, &tests, &stop))
                    .map(|_| Outcome::Updated),
                Operation::Manual(stage, reason, passed, stamp, items) => h
                    .tests_for_review(&stage, &stop)
                    .and_then(|tests| {
                        h.manual_review_items(&stage, &stamp, &reason, passed, &tests, &items)
                    })
                    .map(|_| Outcome::Updated),
                Operation::Accept(waivers, prepare) => {
                    h.accept_with_waivers(None, &waivers).and_then(|_| {
                        if prepare {
                            h.prepare_integration().map(Outcome::Prepared)
                        } else {
                            Ok(Outcome::Updated)
                        }
                    })
                }
                Operation::Retry(reason, limits) => h
                    .retry_with_limits(&reason, limits)
                    .map(|_| Outcome::Updated),
                Operation::Recover => h.recover_orphan().map(|_| Outcome::Updated),
                Operation::Handoff(stage, agent, model, effort, reason) => h
                    .handoff(&stage, &agent, &model, &effort, &reason)
                    .map(|_| Outcome::Updated),
                Operation::Tests(stage) => {
                    h.required_tests(&stage).map(|ts| Outcome::Tests(stage, ts))
                }
                Operation::Configure(stage, name, cmd) => h
                    .configure_test(&stage, &name, cmd)
                    .and_then(|_| h.required_tests(&stage))
                    .map(|ts| Outcome::Tests(stage, ts)),
                Operation::ConfigureRun(stage, name, cmd) => {
                    h.configure_test(&stage, &name, cmd).and_then(|_| {
                        let ran = h.run_required_test(&stage, &name, &stop).err();
                        h.required_tests(&stage)
                            .map(|ts| Outcome::TestsRan(stage, ts, ran))
                    })
                }
                Operation::RunTest(stage, name) => {
                    let ran = h.run_required_test(&stage, &name, &stop).err();
                    h.required_tests(&stage)
                        .map(|ts| Outcome::TestsRan(stage, ts, ran))
                }
                Operation::ExportTask => h
                    .export_exchange()
                    .and_then(|packet| {
                        serde_json::to_string_pretty(&packet).map_err(|e| e.to_string())
                    })
                    .map(Outcome::Exported),
                Operation::LinkBoard(system, reference) => {
                    h.link_board(system, reference).map(Outcome::Linked)
                }
                Operation::ImportLinks(raw) => {
                    if raw.len() > 65536 {
                        Err("引用资料超过64 KiB".into())
                    } else {
                        serde_json::from_str(&raw)
                            .map_err(|e| format!("外部引用 JSON 无效：{e}"))
                            .and_then(|packet| h.import_links(&packet))
                            .map(Outcome::Linked)
                    }
                }
                Operation::PrepareIntegration => h.prepare_integration().map(Outcome::Prepared),
                Operation::Integrate(confirmed) => h.integrate(&confirmed).map(Outcome::Integrated),
                Operation::PrepareRevert(task_name) => h
                    .prepare_revert_with_name(&task_name)
                    .map(|p| Outcome::RevertPrepared(Arc::new(p))),
                Operation::Revert(prepared, form, message) => h
                    .revert(prepared.as_deref(), &form, &message)
                    .map(|_| Outcome::Reverted),
            };
            let _ = tx.send(result);
            wake.now();
        });
        let now = Instant::now();
        self.work.insert(
            card.id.clone(),
            Work {
                stop: cancel,
                rx,
                last: now,
                started: now,
                started_at: crate::timeline::epoch_millis(),
                label,
                folder,
                steps,
                stage,
                current: None,
                preparing_revert,
            },
        );
        Ok(())
    }
}
/// How an operation that went wrong is told: a stop the user asked for is an outcome, not a fault, and its reason stays
/// visible as a notice; anything else is an error. A test's own reasons are said in plain words either way.
fn failure(name: &str, e: String, asked_to_stop: bool) -> Result<String, String> {
    let text = match crate::view::test_reason(&e) {
        known if known != e => format!("{name}的测试{known}"),
        _ if asked_to_stop => format!("{name}已按要求停止 · {e}"),
        _ => format!("{name} · {e}"),
    };
    if asked_to_stop { Ok(text) } else { Err(text) }
}
pub fn poll(s: &mut Session) {
    let mut done = vec![];
    let mut refresh = None;
    let mut errors = Vec::new();
    let shown = s.opened.as_ref().map(|d| d.card.id.as_str());
    for (id, w) in &mut s.work.work {
        match w.rx.try_recv() {
            Ok(result) => done.push((id.clone(), result)),
            Err(mpsc::TryRecvError::Disconnected) => {
                done.push((id.clone(), Err("这一步意外中断了，请再试一次。".into())))
            }
            Err(mpsc::TryRecvError::Empty) if w.last.elapsed() >= Duration::from_secs(1) => {
                w.last = Instant::now();
                w.refresh_action(id);
                if shown == Some(id.as_str()) {
                    refresh = Some(id.clone());
                }
            }
            _ => {}
        }
    }
    for (id, result) in done {
        let asked_to_stop = s
            .work
            .work
            .remove(&id)
            .is_some_and(|w| w.stop.load(Ordering::Acquire));
        s.repo_status.refresh();
        if shown == Some(id.as_str()) {
            refresh = Some(id.clone());
        } else if let Ok(listing) = &mut s.tasks {
            listing.refresh_overview(&id);
        }
        let name = crate::view::task_name(s, &id);
        match result {
            Ok(Outcome::Exported(raw)) => {
                s.events.push(
                    serde_json::json!({"event":"copy","text":crate::task_info::display(&raw)}),
                );
                s.notice = format!("已复制{name}的摘要及引用");
            }
            Ok(Outcome::Linked(count)) => {
                s.notice = format!("{name}已添加 {count} 条外部台账引用");
            }
            Ok(Outcome::Tests(stage, tests)) => {
                if shown == Some(id.as_str()) {
                    s.test_states.insert(stage, tests);
                }
            }
            Ok(Outcome::TestsRan(stage, tests, ran)) => {
                if shown == Some(id.as_str()) {
                    s.test_states.insert(stage, tests);
                }
                if let Some(e) = ran {
                    match failure(&name, e, asked_to_stop) {
                        Ok(notice) => s.notice = notice,
                        Err(error) => errors.push(error),
                    }
                }
            }
            Ok(Outcome::Updated) => s.notice = format!("{name}已更新"),
            Ok(Outcome::Prepared(form)) => {
                if shown == Some(id.as_str()) {
                    s.merge = Some((id.clone(), form));
                }
            }
            Ok(Outcome::RevertPrepared(prepared)) => {
                if shown == Some(id.as_str()) && !asked_to_stop {
                    s.revert = Some((id.clone(), prepared));
                }
            }
            Ok(Outcome::Reverted) => s.notice = format!("已撤回{name}的合入"),
            Ok(Outcome::Integrated(outcome)) => {
                s.notice = match outcome {
                    // The commit and the backup are kept with the task. A notice says what happened.
                    MergeOutcome::CommittedOnly { reason, .. } => {
                        format!("{name}已提交，但还没有合入目标分支 · {reason}")
                    }
                    MergeOutcome::ExternalMapApplied { code_merged, .. } => format!(
                        "{name}的外置地图已更新，{}。原件已备份到任务目录",
                        if code_merged {
                            "代码已合入目标分支"
                        } else {
                            "目标分支没有变化"
                        }
                    ),
                    MergeOutcome::Merged { .. } => format!("{name}已合入目标分支"),
                    MergeOutcome::MergedWithWarning { reason, .. } => {
                        format!("{name}已合入目标分支 · {reason}")
                    }
                };
            }
            Err(e) => match failure(&name, e, asked_to_stop) {
                Ok(notice) => s.notice = notice,
                Err(error) => errors.push(error),
            },
        }
    }
    if let Some(id) = refresh {
        s.open_task(&id);
    }
    if !errors.is_empty() {
        s.error = errors.join("\n");
    }
}
