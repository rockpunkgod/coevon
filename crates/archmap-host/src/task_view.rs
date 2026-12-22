pub mod compare;
use crate::wake::Wake;
use archmap_infra::i18n::say;
use archmap_infra::worktree::Worktree;
use archmap_runtime::{
    Plan,
    acceptance::{self, ItemStatus},
    journal::{Journal, LoggedEvent, StageUsage},
    limits::LimitReached,
    run_host::{
        MapKind, MapWork, Redline, RedlineReadback, RequirementOrigin, StageInput, TaskHost,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, btree_map::Entry},
    fs, io,
    path::{Path, PathBuf},
    sync::mpsc,
};

/// Identifies the precise journal evidence and worktree content the native
/// acceptance dialog showed, not just the task's attempt number.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptanceProof {
    pub revision: String,
    pub snapshot: String,
}

#[derive(Clone)]
pub struct Card {
    pub id: String,
    pub work: Worktree,
    folder: PathBuf,
    modern: bool,
    pub overview: Option<Overview>,
    pub requirements: Vec<RequirementOrigin>,
}

#[derive(Clone)]
pub struct Overview {
    pub attempt: u64,
    pub phase: String,
    /// Time of the latest journal entry, for ordering.
    pub updated: String,
    pub decision: Option<crate::decisions::Item>,
    pub map_work: Option<MapWork>,
    pub ended: bool,
    pub acceptance: AcceptanceCounts,
    pub merged: bool,
    pub merge_reverted: bool,
}

#[derive(Clone, Default)]
pub struct AcceptanceCounts {
    pub passed: usize,
    pub failed: usize,
    pub total: usize,
}

impl Card {
    pub fn open_editor(&self) -> Result<(), String> {
        let checkout = fs::canonicalize(&self.work.repo).map_err(|e| e.to_string())?;
        if checkout != fs::canonicalize(self.folder.join("work")).map_err(|e| e.to_string())? {
            return Err(say("tv-task-s-worktree-moved", &[]));
        }
        let code = crate::source_links::editor(&checkout)?;
        let uri = url::Url::from_directory_path(&checkout)
            .map_err(|_| say("tv-worktree-can-t-be", &[]))?;
        std::process::Command::new(code)
            .arg("--new-window")
            .arg("--folder-uri")
            .arg(uri.as_str())
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    pub fn folder(&self) -> &Path {
        &self.folder
    }
}
#[derive(Default)]
pub struct Listing {
    cards: Vec<Card>,
    pub warnings: Vec<String>,
    tasks_by_step: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    steps_by_task: HashMap<String, Vec<String>>,
}
impl std::ops::Deref for Listing {
    type Target = [Card];
    fn deref(&self) -> &[Card] {
        &self.cards
    }
}
impl Listing {
    pub fn pending_maps(&self) -> impl Iterator<Item = MapKind> + '_ {
        self.cards
            .iter()
            .filter_map(|c| c.overview.as_ref())
            .filter(|o| !o.ended)
            .filter_map(|o| o.map_work.as_ref().map(|m| m.kind))
    }
    fn card_index(&self, id: &str) -> Option<usize> {
        self.cards
            .binary_search_by_key(&id, |card| card.id.as_str())
            .ok()
    }

    pub fn card(&self, id: &str) -> Option<&Card> {
        self.card_index(id).map(|index| &self.cards[index])
    }

    pub fn assigned_steps(&self, id: &str) -> impl Iterator<Item = &str> {
        self.steps_by_task
            .get(id)
            .into_iter()
            .flatten()
            .map(String::as_str)
    }

    pub fn step_states(&self) -> impl Iterator<Item = (&str, impl Iterator<Item = (&str, &str)>)> {
        self.tasks_by_step.iter().map(|(step, tasks)| {
            let rows = tasks.iter().flat_map(|(task, states)| {
                states.iter().map(|state| (task.as_str(), state.as_str()))
            });
            (step.as_str(), rows)
        })
    }

    pub fn refresh_overview(&mut self, id: &str) {
        // A failed journal read leaves the last complete listing intact until a retry.
        if let Some(card) = self.card(id)
            && let Ok((detail, overview)) = Detail::open_for_listing(card)
        {
            self.update_task(&detail, overview);
        }
    }

    pub fn update_task(&mut self, detail: &Detail, overview: Option<Overview>) {
        let id = &detail.card.id;
        if let Some(index) = self.card_index(id) {
            self.cards[index].overview = overview;
            self.cards[index]
                .requirements
                .clone_from(&detail.card.requirements);
            self.update_steps(id, detail.step_states());
        }
    }

    fn update_steps(&mut self, id: &str, steps: BTreeMap<String, Vec<String>>) {
        if let Some(previous) = self.steps_by_task.get(id) {
            for step in previous.iter().filter(|step| !steps.contains_key(*step)) {
                if let Entry::Occupied(mut row) = self.tasks_by_step.entry(step.clone()) {
                    row.get_mut().remove(id);
                    if row.get().is_empty() {
                        row.remove();
                    }
                }
            }
        }
        if steps.is_empty() {
            self.steps_by_task.remove(id);
            return;
        }
        let assigned = steps
            .into_iter()
            .map(|(step, states)| {
                self.tasks_by_step
                    .entry(step.clone())
                    .or_default()
                    .insert(id.to_owned(), states);
                step
            })
            .collect();
        self.steps_by_task.insert(id.to_owned(), assigned);
    }
}
pub fn list(map: &Path, repo: &Path) -> Result<Listing, String> {
    list_in(map, repo, &crate::dispatch::task_root()?)
}

pub fn list_in(map: &Path, repo: &Path, root: &Path) -> Result<Listing, String> {
    let main = fs::canonicalize(repo).map_err(|e| e.to_string())?;
    let source = fs::canonicalize(map).map_err(|e| e.to_string())?;
    let iter = match fs::read_dir(root) {
        Ok(i) => i,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Listing::default()),
        Err(e) => return Err(e.to_string()),
    };
    let mut listing = Listing::default();
    for entry in iter {
        let ent = match entry {
            Ok(e) => e,
            Err(e) => {
                listing.warnings.push(e.to_string());
                continue;
            }
        };
        let id = ent.file_name().to_string_lossy().into_owned();
        if !id.starts_with("run-") {
            continue;
        }
        match load_card(id.clone(), ent.path(), &source, &main) {
            Ok(Some(mut card)) => {
                if card.modern && card.folder.join("v31.sqlite").is_file() {
                    match Detail::open_for_listing(&card) {
                        Ok((detail, overview)) => {
                            card.overview = overview;
                            listing.update_steps(&id, detail.step_states());
                            card.requirements = detail.card.requirements;
                        }
                        Err(e) => listing.warnings.push(format!("{id}: {e}")),
                    }
                }
                listing.cards.push(card);
            }
            Ok(None) => {}
            Err(e) => listing.warnings.push(format!("{id}: {e}")),
        }
    }
    listing.cards.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(listing)
}
fn load_card(
    id: String,
    folder: PathBuf,
    source: &Path,
    main: &Path,
) -> Result<Option<Card>, String> {
    let modern = folder.join("v31-worktree.json").is_file();
    let file = folder.join(if modern {
        "v31-worktree.json"
    } else {
        "task.json"
    });
    if !file.is_file() {
        return Ok(None);
    }
    let val: Value = serde_json::from_reader(fs::File::open(&file).map_err(|e| e.to_string())?)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    if val["main"]
        .as_str()
        .and_then(|p| fs::canonicalize(p).ok())
        .as_deref()
        != Some(main)
        || val["original_map"]
            .as_str()
            .and_then(|p| fs::canonicalize(p).ok())
            .as_deref()
            != Some(source)
    {
        return Ok(None);
    }
    let work: Worktree = if modern {
        serde_json::from_value(val).map_err(|e| e.to_string())?
    } else {
        Worktree {
            repo: folder.join("work"),
            map: val["map"].as_str().unwrap_or_default().into(),
            original_map: source.to_owned(),
            main: val["main"].as_str().unwrap_or_default().into(),
            branch: val["branch"].as_str().unwrap_or_default().into(),
            target: String::new(),
            base: val["base"].as_str().unwrap_or_default().into(),
        }
    };
    let verified = fs::canonicalize(folder.join("work")).ok();
    if verified.is_none() || verified != fs::canonicalize(&work.repo).ok() {
        return Err(say("tv-worktree-path-can-t", &[("id", &id)]));
    }
    if !matches!(work.base.len(), 40 | 64) || !work.base.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(say("tv-git-baseline-isn-t", &[("id", &id)]));
    }
    Ok(Some(Card {
        id,
        work,
        folder,
        modern,
        overview: None,
        requirements: Vec::new(),
    }))
}

/// Records on one page of a task's log.
const LOG_PAGE: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LogPage {
    Latest,
    Older,
    Newer,
    Earliest,
}

pub struct Detail {
    pub usage: BTreeMap<String, StageUsage>,
    pub limit: Option<(String, LimitReached)>,
    pub card: Card,
    pub plan: Option<Plan>,
    pub deliveries: std::collections::BTreeMap<String, archmap_runtime::Delivery>,
    pub reviews: std::collections::BTreeMap<String, archmap_runtime::StageReview>,
    pub inputs: BTreeMap<String, StageInput>,
    pub receipt: Option<archmap_runtime::Receipt>,
    pub terminal: Option<archmap_runtime::journal::Event>,
    pub merged: bool,
    merge_reverted: bool,
    pub unmerged: Option<archmap_runtime::journal::Event>,
    pub attempt: u64,
    pub active: Option<String>,
    stopped: bool,
    revision: u64,
    pub logs: Vec<LoggedEvent>,
    pub older: bool,
    pub newer: bool,
    /// Which page of the log this is and how many there are. Pages are counted from the newest, LOG_PAGE records each.
    pub log_page: u64,
    pub log_pages: u64,
    pub stamp: Option<String>,
    pub changes: Option<(Vec<String>, String, bool)>,
    pub redlines: Option<Result<Vec<Redline>, String>>,
    redline_rx: Option<PendingRedlines>,
}

struct PendingRedlines {
    rx: mpsc::Receiver<Result<RedlineReadback, String>>,
    superseded: bool,
}

impl Detail {
    fn step_states(&self) -> BTreeMap<String, Vec<String>> {
        let mut steps = BTreeMap::<_, Vec<_>>::new();
        if let Some(plan) = &self.plan {
            for (stage, assignment) in &plan.assignments {
                let state = self.stage_state(stage);
                for step in &assignment.steps {
                    steps.entry(step.clone()).or_default().push(state.clone());
                }
            }
        }
        for states in steps.values_mut() {
            states.sort_unstable();
            states.dedup();
        }
        steps
    }

    pub fn open(card: &Card) -> Result<Self, String> {
        let (mut detail, journal) = Self::load_state(card)?;
        if let Some(journal) = journal {
            detail.usage = journal.stage_usage(&card.id, None, None)?;
            if detail.attempt > 1 {
                for (stage, input) in &mut detail.inputs {
                    if let Some(limits) = journal.retry_limits(&card.id, stage, detail.attempt)? {
                        input.limits = limits;
                    }
                }
            }
            detail.read_log_page(&journal, LogPage::Latest)?;
        }
        Ok(detail)
    }

    fn open_for_listing(card: &Card) -> Result<(Self, Option<Overview>), String> {
        let (detail, journal) = Self::load_state(card)?;
        let overview = if let Some(journal) = journal {
            let updated = journal.latest_event_at(&card.id)?.unwrap_or_default();
            detail.overview_at(updated)
        } else {
            None
        };
        Ok((detail, overview))
    }

    fn load_state(card: &Card) -> Result<(Self, Option<Journal>), String> {
        let host = fs::read(card.folder.join("v31-host.json"))
            .ok()
            .and_then(|raw| serde_json::from_slice::<Value>(&raw).ok())
            .unwrap_or_default();
        let mut card = card.clone();
        card.requirements = match host.get("requirements") {
            Some(value) => Vec::deserialize(value).map_err(|e| e.to_string())?,
            None => Vec::new(),
        };
        let mut d = Self {
            usage: BTreeMap::new(),
            limit: None,
            card,
            plan: None,
            deliveries: Default::default(),
            reviews: Default::default(),
            // Missing or unreadable settings leave both review methods available.
            inputs: BTreeMap::deserialize(&host["inputs"]).unwrap_or_default(),
            receipt: None,
            terminal: None,
            merged: false,
            merge_reverted: false,
            unmerged: None,
            attempt: 0,
            active: None,
            stopped: false,
            revision: 0,
            logs: vec![],
            older: false,
            newer: false,
            log_page: 0,
            log_pages: 0,
            changes: None,
            stamp: None,
            redlines: None,
            redline_rx: None,
        };
        let card = &d.card;
        if card.modern && card.folder.join("v31.sqlite").is_file() {
            let j = Journal::open_readonly(&card.folder.join("v31.sqlite"))?;
            if let Some((revision, s)) = j.load(&card.id)? {
                d.revision = revision;
                d.deliveries = s.deliveries().clone();
                d.reviews = s.reviews().clone();
                d.receipt = s.receipt().cloned();
                d.terminal = j.terminal(&card.id)?;
                if let Some(event) = &d.terminal {
                    let latest_is_revert = event.kind == "merge_reverted";
                    d.merged = !latest_is_revert || j.merged(&card.id)?.is_some();
                    d.merge_reverted = latest_is_revert || j.has_merge_reverted(&card.id)?;
                }
                d.plan = Some(s.plan().clone());
                d.attempt = s.attempt();
                if d.receipt.is_some() && d.terminal.is_none() {
                    d.unmerged = j.last_unmerged_outcome(&card.id, d.attempt)?;
                }
                d.active = s.active().map(str::to_owned);
                d.stopped = s.stopped();
                if d.stopped {
                    d.limit = j.reached_limit(&card.id, d.attempt)?;
                }
                return Ok((d, Some(j)));
            }
        }
        Ok((d, None))
    }
    /// Keeps the diff the user is reading across a refresh, as long as nothing was recorded
    /// since. Manual review still checks the files themselves against the stamp.
    pub fn keep_changes(&mut self, previous: &mut Self) {
        if self.attempt == previous.attempt && self.revision == previous.revision {
            self.changes = previous.changes.take();
            self.stamp = previous.stamp.take();
        }
    }
    pub fn journal_revision(&self) -> u64 {
        self.revision
    }
    pub fn acceptance_proof(&self) -> Option<AcceptanceProof> {
        Some(AcceptanceProof {
            // Transport as a string so the client need not preserve a JSON u64.
            revision: self.revision.to_string(),
            snapshot: self.stamp.clone()?,
        })
    }
    pub fn stopped(&self) -> bool {
        self.stopped
    }
    fn terminal_phase(&self) -> Option<String> {
        self.terminal
            .as_ref()
            .map(|event| match event.kind.as_str() {
                "merge_reverted" => say("graph-reverted", &[]),
                "merged_with_warning" => say("view-merged-check-found-problem", &[]),
                "external_map_applied" => say("tv-external-map-applied", &[]),
                _ => say("run-merged", &[]),
            })
    }
    /// The state people see for a stage and its steps. Journal event names stay in the journal.
    pub fn stage_state(&self, stage: &str) -> String {
        if let Some(phase) = self.terminal_phase() {
            return phase;
        }
        match self.reviews.get(stage) {
            Some(review) if review.passed => say("tv-review-passed", &[]),
            Some(_) => say("tasks-sent-back-2", &[]),
            None if self.deliveries.contains_key(stage) => {
                say("phase-delivered-awaiting-review", &[])
            }
            // Another process may still own this stage, so it is not called finished or lost.
            None if self.active.as_deref() == Some(stage) => say("tv-run-didn-t-finish", &[]),
            None if self.stopped => say("run-stopped", &[]),
            None => say("tv-assigned", &[]),
        }
    }
    pub fn phase(&self) -> Option<String> {
        let plan = self.plan.as_ref()?;
        Some(match self.terminal_phase() {
            Some(phase) => phase,
            None => match self.unmerged.as_ref().map(|event| event.kind.as_str()) {
                Some("committed_only") => say("tv-committed-waiting-merge", &[]),
                Some("merge_refused") => say("view-merge-refused", &[]),
                _ if self.receipt.is_some() => say("tv-review-confirmed-waiting-merge", &[]),
                _ if self.active.is_some() => say("tv-run-didn-t-finish", &[]),
                _ if self.reviews.values().any(|review| !review.passed) => {
                    say("tasks-sent-back-2", &[])
                }
                _ if self.stopped => say("run-stopped", &[]),
                _ if self.reviews.len() == plan.assignments.len() => {
                    say("tv-waiting-for-review-be", &[])
                }
                _ if self.deliveries.len() == plan.assignments.len() => {
                    say("run-waiting-for-review", &[])
                }
                _ if self.deliveries.is_empty() => say("tv-waiting-run", &[]),
                _ => say("tv-some-phases-delivered", &[]),
            },
        })
    }
    pub fn overview(&self) -> Option<Overview> {
        let updated = self
            .logs
            .first()
            .map(|row| row.at.clone())
            .unwrap_or_default();
        self.overview_at(updated)
    }

    fn overview_at(&self, updated: String) -> Option<Overview> {
        let phase = self.phase()?;
        let plan = self.plan.as_ref()?;
        let mut acceptance = AcceptanceCounts::default();
        if !self.card.requirements.is_empty() {
            for row in acceptance::rows(&self.inputs, &self.reviews) {
                acceptance.total += 1;
                match row.status(self.receipt.is_some()) {
                    ItemStatus::Passed => acceptance.passed += 1,
                    ItemStatus::Failed => acceptance.failed += 1,
                    _ => {}
                }
            }
        }
        Some(Overview {
            map_work: self.inputs.values().find_map(|i| i.map_work.clone()),
            ended: self.stopped || self.terminal.is_some(),
            attempt: self.attempt,
            phase,
            decision: crate::decisions::task(self, plan, &updated),
            updated,
            acceptance,
            merged: self.merged,
            merge_reverted: self.merge_reverted,
        })
    }

    pub fn facts<'a>(&'a self, plan: &'a Plan, running: bool) -> crate::next::Facts<'a> {
        crate::next::Facts {
            plan,
            deliveries: &self.deliveries,
            reviews: &self.reviews,
            running,
            active: self.active.is_some(),
            stopped: self.stopped,
            receipt: self.receipt.is_some(),
            merged: self.terminal.as_ref().map(|event| event.kind.as_str()),
            unmerged: self.unmerged.as_ref().map(|event| event.kind.as_str()),
        }
    }

    /// Drain a completed observation and say whether another read is needed.
    /// Keep a superseded receiver until it finishes, but never publish it.
    fn needs_redline_readback(&mut self) -> bool {
        if self.redlines.is_some() {
            return false;
        }
        let Some(pending) = &self.redline_rx else {
            return true;
        };
        let result = match pending.rx.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Disconnected) => Err(say("tv-red-line-checking-thread", &[])),
            Err(mpsc::TryRecvError::Empty) => return false,
        };
        let superseded = pending.superseded;
        self.redline_rx = None;
        if superseded {
            return true;
        }
        self.redlines = Some(result.and_then(|readback| {
            if !cfg!(windows)
                && (readback.journal_revision != self.revision
                    || (readback.snapshot.is_none() && self.terminal.is_none())
                    || self
                        .stamp
                        .as_deref()
                        .is_some_and(|stamp| readback.snapshot.as_deref() != Some(stamp)))
            {
                return Err(say("redlines-task-s-content-changed", &[]));
            }
            Ok(readback.rows)
        }));
        false
    }

    pub fn poll_redlines(&mut self, wake: &Wake) {
        if self.plan.is_none() || !self.needs_redline_readback() {
            return;
        }
        let folder = self.card.folder.clone();
        let wake = wake.clone();
        let (tx, rx) = mpsc::channel();
        self.redline_rx = Some(PendingRedlines {
            rx,
            superseded: false,
        });
        std::thread::spawn(move || {
            let _ = tx.send(TaskHost::open(&folder).and_then(|h| h.redline_readback()));
            wake.now();
        });
    }
    pub fn log_page(&mut self, page: LogPage) -> Result<(), String> {
        let j = Journal::open_readonly(&self.card.folder.join("v31.sqlite"))?;
        self.read_log_page(&j, page)
    }
    fn read_log_page(&mut self, j: &Journal, page: LogPage) -> Result<(), String> {
        let id = &self.card.id;
        let (_, total) = j.position(id, None)?;
        let mut rows = match page {
            LogPage::Latest => j.events(id, None, LOG_PAGE)?,
            LogPage::Older => j.events(id, self.logs.last().map(|l| l.seq), LOG_PAGE)?,
            LogPage::Newer => {
                let mut rows = j.events_after(id, self.logs.first().map(|l| l.seq), LOG_PAGE)?;
                rows.reverse();
                rows
            }
            // The oldest page holds what is left over, so every page lines up from the newest and has its own number.
            LogPage::Earliest => {
                let last = match total as usize % LOG_PAGE {
                    0 => LOG_PAGE,
                    rest => rest,
                };
                let mut rows = j.events_after(id, None, last)?;
                rows.reverse();
                rows
            }
        };
        // Records that arrived while an older page was open leave less than a page above it: that is the newest page.
        if matches!(page, LogPage::Newer) && rows.len() < LOG_PAGE {
            rows = j.events(id, None, LOG_PAGE)?;
        }
        // A turn past either end, for example a second press before the first page arrived, keeps the page that is open.
        if rows.is_empty() && !matches!(page, LogPage::Latest) && !self.logs.is_empty() {
            return Ok(());
        }
        let (minimum, maximum) = j.sequence_bounds(id)?;
        self.older = rows
            .last()
            .zip(minimum)
            .is_some_and(|(last, min)| last.seq > min);
        self.newer = rows
            .first()
            .zip(maximum)
            .is_some_and(|(first, max)| first.seq < max);
        // Where the page is and how many there are come from one count, so the two always agree.
        let (before, total) = j.position(id, rows.first().map(|row| row.seq))?;
        let size = LOG_PAGE as u64;
        self.log_pages = total.div_ceil(size);
        self.log_page = if rows.is_empty() {
            0
        } else {
            (before / size + 1).min(self.log_pages)
        };
        self.logs = rows;
        Ok(())
    }
    pub fn stage_diff(&mut self, stage: &str) -> Result<(), String> {
        let delivery = self
            .deliveries
            .get(stage)
            .ok_or(say("tv-phase-has-no-delivery", &[]))?;
        let diff = delivery
            .diff
            .as_ref()
            .ok_or(say("tv-past-delivery-has-no", &[]))?;
        let body = diff.read(self.card.folder())?;
        self.stamp = None;
        self.changes = Some((
            delivery.files.iter().cloned().collect(),
            // The two snapshots it was taken between are in the delivery's raw record.
            say("tv-changes-when-phase-delivered", &[("body", &body)]),
            diff.truncated,
        ));
        Ok(())
    }
    /// Explicit export only. The desktop cannot choose a destination or overwrite
    /// any existing file, and a raced snapshot is never reported as the preview.
    pub fn export_diff(&self) -> Result<PathBuf, String> {
        let work = &self.card.work;
        let before = work.snapshot()?;
        if self.stamp.as_ref().is_some_and(|stamp| stamp != &before) {
            return Err(say("tv-worktree-changed-while-reading", &[]));
        }
        let file = tempfile::Builder::new()
            .prefix("changes-")
            .suffix(".diff")
            .tempfile_in(self.card.folder())
            .map_err(|e| e.to_string())?;
        work.write_diff(file.as_file())?;
        if work.snapshot()? != before {
            return Err(say("tv-worktree-changed-while-reading", &[]));
        }
        file.as_file().sync_all().map_err(|e| e.to_string())?;
        file.keep().map(|(_, path)| path).map_err(|e| e.to_string())
    }

    fn begin_diff_readback(&mut self) {
        self.stamp = None;
        if !cfg!(windows) && self.terminal.is_none() {
            // A new preview must not combine new bytes with old checks. Even an
            // unchanged tree can have new review records or test artifacts.
            self.changes = None;
            self.redlines = None;
            if let Some(pending) = &mut self.redline_rx {
                // Finish the existing read without publishing it. Do not grow
                // a queue of Git reads when a user presses the button again.
                pending.superseded = true;
            }
        }
    }

    pub fn diff(&mut self) -> Result<(), String> {
        self.begin_diff_readback();
        let host = if self.terminal.is_none() && self.card.folder.join("v31-host.json").is_file() {
            Some(archmap_runtime::run_host::TaskHost::open(
                &self.card.folder,
            )?)
        } else {
            None
        };
        let before = host.as_ref().map(|h| h.review_snapshot()).transpose()?;
        let (bytes, mut truncated) = self.card.work.diff(48 * 1024)?;
        let mut changed = self.card.work.changed_files()?;
        let mut text = say(
            "tv-every-change-since-dispatch",
            &[("from_utf8_lossy", &String::from_utf8_lossy(&bytes))],
        );
        if host.is_some()
            && let Some(map) = self.card.work.external_diff()?
        {
            changed.insert(archmap_infra::worktree::EXTERNAL_MAP.into());
            text.push_str(&say("tv-candidate-changes-external-map", &[]));
            text.push_str(&map.diff);
            truncated |= map.truncated;
        }
        if host.as_ref().map(|h| h.review_snapshot()).transpose()? != before {
            return Err(say("tv-worktree-changed-while-reading", &[]));
        }
        self.stamp = before;
        self.changes = Some((changed.into_iter().collect(), text, truncated));
        Ok(())
    }
}

#[cfg(all(test, not(windows)))]
mod readback_tests {
    use super::*;
    use archmap_runtime::{TestResult, run_host::RedlineKind};

    #[test]
    fn diff_discards_late_readback_without_starting_another_read_while_pending() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().to_path_buf();
        let card = Card {
            id: "run-readback-fixture".into(),
            work: Worktree {
                main: folder.join("source"),
                original_map: folder.join("source/map.json"),
                repo: folder.join("work"),
                map: folder.join("work/map.json"),
                base: "fixture-base".into(),
                branch: "fixture-branch".into(),
                target: "fixture-target".into(),
            },
            folder,
            modern: false,
            overview: None,
            requirements: Vec::new(),
        };
        // Drive the same preparation and completion helpers as taskDiff and
        // the Host poll loop. The channels are controlled by this test, so no
        // background thread, filesystem checkout, clock or timing is involved.
        let (mut detail, _) = Detail::load_state(&card).unwrap();
        let revision = 7;
        let snapshot = "same-worktree-snapshot";
        detail.attempt = 1;
        detail.revision = revision;
        detail.stamp = Some(snapshot.into());
        let readback = |result| RedlineReadback {
            journal_revision: revision,
            snapshot: Some(snapshot.into()),
            rows: vec![Redline {
                kind: RedlineKind::RequiredTest,
                stage: Some("build".into()),
                test: Some("fixture-check".into()),
                result,
                detail: "Read-only fixture evidence".into(),
                outside: Vec::new(),
            }],
        };
        let (old_tx, rx) = mpsc::channel();
        detail.redline_rx = Some(PendingRedlines {
            rx,
            superseded: false,
        });
        for _ in 0..2 {
            detail.begin_diff_readback();
            detail.stamp = Some(snapshot.into());
            assert!(
                !detail.needs_redline_readback(),
                "the previous read is still in flight"
            );
            assert!(detail.redlines.is_none());
        }

        // An old result can agree on both the journal and the bytes even when
        // required-test artifacts changed outside the worktree snapshot.
        assert!(old_tx.send(Ok(readback(TestResult::Passed))).is_ok());
        assert!(
            detail.needs_redline_readback(),
            "the latest request needs a new read"
        );
        assert!(detail.redline_rx.is_none());
        assert!(
            detail.redlines.is_none(),
            "a superseded pass must not be shown"
        );

        let (fresh_tx, rx) = mpsc::channel();
        detail.redline_rx = Some(PendingRedlines {
            rx,
            superseded: false,
        });
        assert!(fresh_tx.send(Ok(readback(TestResult::Stale))).is_ok());
        assert!(!detail.needs_redline_readback());
        assert_eq!(
            detail.redlines.as_ref().unwrap().as_ref().unwrap()[0].result,
            TestResult::Stale
        );
    }
}
