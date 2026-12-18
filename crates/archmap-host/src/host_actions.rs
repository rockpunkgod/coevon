use crate::{Session, task_view::Card, wake::Wake};
use archmap_infra::i18n::say;
use archmap_runtime::{
    acceptance::{ItemVerdict, Waiver},
    integration::{Confirmation, MergeOutcome},
    journal::Journal,
    run_host::{RequiredTest, RevertPreparation, TaskHost},
};
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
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
    Accept(Vec<Waiver>, bool, Option<(u64, String)>),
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
    fn label(&self) -> String {
        match self {
            Self::Implement(_) => say("ha-implementing", &[]),
            Self::Review(_) => say("ha-independent-review-running", &[]),
            Self::Manual(..) => say("ha-submitting-your-review", &[]),
            Self::Accept(..) => say("ha-checking-review-results", &[]),
            Self::Retry(..) => say("ha-starting-new-round", &[]),
            Self::Recover => say("tasks-check-unfinished-runs", &[]),
            Self::PrepareIntegration => say("ha-preparing-merge-review", &[]),
            Self::Integrate(_) => say("ha-merging", &[]),
            Self::PrepareRevert(_) => say("ha-preparing-revert-review", &[]),
            Self::Revert(..) => say("ha-reverting-merge", &[]),
            Self::Tests(_) => say("ha-reading-test-results", &[]),
            Self::Configure(..) => say("ha-saving-test-command", &[]),
            Self::RunTest(..) | Self::ConfigureRun(..) => say("ha-running-required-tests", &[]),
            Self::Handoff(..) => say("ha-handing-over-next-phase", &[]),
            Self::ExportTask => say("ha-exporting-summary", &[]),
            Self::LinkBoard(..) | Self::ImportLinks(_) => say("ha-updating-external-tracker", &[]),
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
    Tests(String, TestReadback),
    /// A test was run: the stage's tests as they are now, read whether the run ended well or not, and what went wrong if it
    /// did, so a saved command or a recorded interruption is shown even when the run failed or was stopped.
    TestsRan(String, TestReadback, Option<String>),
}

/// Unix readbacks are display evidence, not a durable verdict. Keep the journal
/// revision with the rows so another host's same-round edit cannot be hidden by
/// this window's cache. WinUI retains its existing refresh behavior.
pub struct TestReadback {
    pub rows: Vec<RequiredTest>,
    pub revision: Option<u64>,
}

fn read_tests(
    host: &TaskHost,
    stage: &str,
    journal: &Path,
    task: &str,
) -> Result<TestReadback, String> {
    let revision = || {
        Journal::open_readonly(journal)?
            .load(task)?
            .map(|(seq, _)| seq)
            .ok_or(say("calls-task-or-round-has", &[]))
    };
    let before = if cfg!(windows) {
        None
    } else {
        Some(revision()?)
    };
    let rows = host.required_tests(stage)?;
    if let Some(before) = before
        && revision()? != before
    {
        return Err(say("calls-task-or-round-has", &[]));
    }
    Ok(TestReadback {
        rows,
        revision: before,
    })
}

struct Work {
    attempt: u64,
    stop: Arc<AtomicBool>,
    rx: mpsc::Receiver<Result<Outcome, String>>,
    last: Instant,
    started: Instant,
    started_at: u64,
    label: String,
    folder: PathBuf,
    steps: BTreeSet<String>,
    stage: Option<String>,
    current: Option<String>,
    preparing_revert: bool,
    show_test_readback: bool,
}
/// What the activity bar, task page and graph need to know about live work.
pub struct Running<'a> {
    pub id: &'a str,
    pub label: &'a str,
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
            label: &self.label,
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
    pub fn invalidate_test_readbacks(&mut self) {
        for work in self.work.values_mut() {
            work.show_test_readback = false;
        }
    }
    pub fn cancel_revert(&self, id: &str) -> Result<(), String> {
        if let Some(work) = self.work.get(id) {
            if !work.preparing_revert {
                return Err(say("ha-wait-for-current-action", &[]));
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
        let work = self
            .work
            .get(id)
            .ok_or(say("ha-task-has-nothing-running", &[]))?;
        if work.stage.is_none() {
            return Err(say("tasks-step-quick-runs-end", &[]));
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
            return Err(say("ha-task-doing-another-step", &[]));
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
        let journal = folder.join("v31.sqlite");
        let id = card.id.clone();
        std::thread::spawn(move || {
            let read = |stage: &str| read_tests(&h, stage, &journal, &id);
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
                Operation::Accept(waivers, prepare, proof) => {
                    let accepted = if let Some((revision, snapshot)) = proof {
                        h.accept_reviewed(revision, &snapshot, &waivers)
                    } else {
                        h.accept_with_waivers(None, &waivers)
                    };
                    accepted.and_then(|_| {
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
                Operation::Tests(stage) => read(&stage).map(|ts| Outcome::Tests(stage, ts)),
                Operation::Configure(stage, name, cmd) => h
                    .configure_test(&stage, &name, cmd)
                    .and_then(|_| read(&stage))
                    .map(|ts| Outcome::Tests(stage, ts)),
                Operation::ConfigureRun(stage, name, cmd) => {
                    h.configure_test(&stage, &name, cmd).and_then(|_| {
                        let ran = h.run_required_test(&stage, &name, &stop).err();
                        read(&stage).map(|ts| Outcome::TestsRan(stage, ts, ran))
                    })
                }
                Operation::RunTest(stage, name) => {
                    let ran = h.run_required_test(&stage, &name, &stop).err();
                    read(&stage).map(|ts| Outcome::TestsRan(stage, ts, ran))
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
                        Err(say("ha-reference-material-over-64", &[]))
                    } else {
                        serde_json::from_str(&raw)
                            .map_err(|e| say("ha-external-reference-json-isn", &[("e", &e)]))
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
                attempt,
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
                show_test_readback: true,
            },
        );
        Ok(())
    }
}
/// How an operation that went wrong is told: a stop the user asked for is an outcome, not a fault, and its reason stays
/// visible as a notice; anything else is an error. A test's own reasons are said in plain words either way.
fn failure(name: &str, e: String, asked_to_stop: bool) -> Result<String, String> {
    let text = match crate::view::test_reason(&e) {
        known if known != e => say("ha-test", &[("name", &name), ("known", &known)]),
        _ if asked_to_stop => say("ha-stopped-as-asked", &[("name", &name), ("e", &e)]),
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
            Err(mpsc::TryRecvError::Disconnected) => done.push((
                id.clone(),
                Err(say("ha-step-was-interrupted-unexpectedly", &[])),
            )),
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
        let operation = s.work.work.remove(&id);
        let asked_to_stop = operation
            .as_ref()
            .is_some_and(|w| w.stop.load(Ordering::Acquire));
        let same_test_round = s.opened.as_ref().is_some_and(|d| {
            d.card.id == id
                && operation
                    .as_ref()
                    .is_some_and(|w| w.attempt == d.attempt && w.show_test_readback)
        });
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
                s.notice = say("ha-copied-s-summary-references", &[("name", &name)]);
            }
            Ok(Outcome::Linked(count)) => {
                s.notice = say("ha-added", &[("name", &name), ("count", &count)]);
            }
            Ok(Outcome::Tests(stage, tests)) => {
                if same_test_round {
                    s.test_states.insert(stage, tests);
                }
            }
            Ok(Outcome::TestsRan(stage, tests, ran)) => {
                if same_test_round {
                    s.test_states.insert(stage, tests);
                }
                if let Some(e) = ran {
                    match failure(&name, e, asked_to_stop) {
                        Ok(notice) => s.notice = notice,
                        Err(error) => errors.push(error),
                    }
                }
            }
            Ok(Outcome::Updated) => s.notice = say("ha-updated", &[("name", &name)]),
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
            Ok(Outcome::Reverted) => s.notice = say("ha-reverted-s-merge", &[("name", &name)]),
            Ok(Outcome::Integrated(outcome)) => {
                s.notice = match outcome {
                    // The commit and the backup are kept with the task. A notice says what happened.
                    MergeOutcome::CommittedOnly { reason, .. } => say(
                        "ha-committed-but-not-merged",
                        &[("name", &name), ("reason", &reason)],
                    ),
                    MergeOutcome::ExternalMapApplied { code_merged, .. } => say(
                        "ha-s-external-map-updated",
                        &[
                            ("name", &name),
                            (
                                "if",
                                &(if code_merged {
                                    say("ha-code-merged", &[])
                                } else {
                                    say("ha-target-unchanged", &[])
                                }),
                            ),
                        ],
                    ),
                    MergeOutcome::Merged { .. } => {
                        say("ha-merged-into-target-branch", &[("name", &name)])
                    }
                    MergeOutcome::MergedWithWarning { reason, .. } => say(
                        "ha-merged-into-target-branch-2",
                        &[("name", &name), ("reason", &reason)],
                    ),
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
