use super::{
    config::{Config, ConfigIssue},
    machine::{Machine, Phase},
    templates::Template,
    workspace::{Candidate, Round, Workspace},
};
use archmap_infra::{
    activity::{inside, resolved},
    repo_group::file::data_dir,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

fn store_error(e: impl std::fmt::Display) -> String {
    format!("TEAM_STORE_ERROR: {e}")
}

fn sqlite_error(operation: &'static str, step: &'static str, e: rusqlite::Error) -> String {
    if let rusqlite::Error::SqliteFailure(details, _) = &e {
        let message = match details.code {
            rusqlite::ErrorCode::DatabaseBusy => "database is locked",
            rusqlite::ErrorCode::DatabaseLocked => "database table is locked",
            _ => return store_error(e),
        };
        return store_error(format_args!(
            "{message} [sqlite {operation}/{step} code={}]",
            details.extended_code
        ));
    }
    store_error(e)
}

/// How long a statement waits for another connection to let go of the database.
const LOCK_WAIT: Duration = Duration::from_secs(5);

/// Waits by the clock. SQLite's own timeout adds up the sleeps it asked for, however long they really took: on macOS
/// five seconds became more than ten, and a turn whose stop could not be read ran on for as long.
fn wait_for_lock(tries: i32) -> bool {
    thread_local!(static SINCE: Cell<Option<Instant>> = const { Cell::new(None) });
    let now = Instant::now();
    if tries == 0 {
        SINCE.set(Some(now));
    }
    if SINCE.get().is_none_or(|since| now - since >= LOCK_WAIT) {
        return false;
    }
    std::thread::sleep(Duration::from_millis(
        [1, 2, 5, 10].get(tries as usize).copied().unwrap_or(20),
    ));
    true
}

#[derive(Clone, Copy)]
pub(super) enum StopProbe {
    General,
    BeforeLaunch,
    InAdapter,
    Watchdog,
}
impl StopProbe {
    fn operation(self) -> &'static str {
        match self {
            Self::General => "stop-check",
            Self::BeforeLaunch => "stop-before-launch",
            Self::InAdapter => "stop-adapter",
            Self::Watchdog => "stop-watchdog",
        }
    }
}
pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
pub fn enabled(settings: &Path) -> bool {
    match fs::read(settings.with_file_name("extensions.json")) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes)
            .ok()
            .and_then(|v| v["team"].as_bool())
            .unwrap_or(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => std::env::var("ARCHMAP_EXTENSIONS")
            .unwrap_or_default()
            .split(',')
            .any(|s| s.trim() == "team"),
        Err(_) => false,
    }
}
#[derive(Clone)]
pub struct Project {
    pub(super) repo: PathBuf,
    pub(super) dir: PathBuf,
    settings: PathBuf,
    notify: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Pending {
    pub candidate: Candidate,
    pub next: Machine,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Run {
    pub id: String,
    pub config: Config,
    pub original: String,
    pub workspace: Workspace,
    pub machine: Machine,
    pub round: Option<Round>,
    pub sessions: BTreeMap<String, String>,
    #[serde(default)]
    pub usage: BTreeMap<String, archmap_infra::agents::RunUsage>,
    #[serde(default)]
    pub measured_tokens: BTreeMap<String, u64>,
    pub pending: Option<Pending>,
    pub shown: Option<super::integration::Confirmation>,
    // Durable cleanup intent, including evidence from checkouts already removed on retry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discard_dirty: Option<bool>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub seq: u64,
    pub source: String,
    pub kind: String,
    pub body: Value,
}
/// A run is owned only as long as its guard is alive.
pub(super) struct RunLease(fs::File);

impl Drop for RunLease {
    fn drop(&mut self) {
        // A concurrent fork can retain the same open file description
        // until exec despite close-on-exec. Release it before closing.
        let _ = self.0.unlock();
    }
}

fn lease(folder: &Path) -> Result<RunLease, String> {
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(folder.join("run.lock"))
        .map_err(store_error)?;
    lock.try_lock().map_err(|e| format!("TEAM_BUSY: {e}"))?;
    Ok(RunLease(lock))
}

impl Project {
    /// No filesystem writes on lookup, check, disabled or unconnected run.
    pub fn open(repo: &Path, settings: &Path) -> Result<Self, String> {
        let repo = dunce::canonicalize(repo).map_err(store_error)?;
        let repo = match archmap_infra::git::text(&repo, &["rev-parse", "--show-toplevel"]) {
            Ok(root) => dunce::canonicalize(root).map_err(store_error)?,
            Err(_) => repo,
        };
        let name = repo
            .to_str()
            .ok_or("TEAM_STORE_ERROR: non UTF-8 project identity")?;
        let identity = if cfg!(windows) {
            name.to_lowercase()
        } else {
            name.into()
        };
        let key = format!("{:x}", Sha256::digest(identity.as_bytes()));
        let dir = data_dir(settings)
            .ok_or("TEAM_STORE_ERROR: invalid data directory")?
            .join("teams")
            .join(key);
        let dir = resolved(&dir).map_err(store_error)?;
        if inside(&dir, &repo) {
            return Err("TEAM_STORE_ERROR: data directory inside project".into());
        }
        Ok(Self {
            repo,
            dir,
            notify: None,
            settings: std::path::absolute(settings).map_err(store_error)?,
        })
    }
    pub fn on_event(mut self, notify: impl Fn() + Send + Sync + 'static) -> Self {
        self.notify = Some(std::sync::Arc::new(notify));
        self
    }
    fn notify(&self) {
        if let Some(notify) = &self.notify {
            notify();
        }
    }
    pub(super) fn require_enabled(&self) -> Result<(), String> {
        if enabled(&self.settings) {
            Ok(())
        } else {
            Err("TEAM_DISABLED".into())
        }
    }
    pub fn config(&self) -> Result<Config, String> {
        self.config_checked()?.map_err(|issue| issue.to_string())
    }
    pub fn config_checked(&self) -> Result<Result<Config, ConfigIssue>, String> {
        match fs::read(self.dir.join("config.json")) {
            Ok(bytes) => Ok(Config::parse_checked(&bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(Ok(Template::default().config()))
            }
            Err(e) => Err(store_error(e)),
        }
    }
    pub fn import(&self, bytes: &[u8]) -> Result<(), String> {
        self.require_enabled()?;
        let c = Config::parse(bytes)?;
        fs::create_dir_all(&self.dir).map_err(store_error)?;
        let f = tempfile::NamedTempFile::new_in(&self.dir).map_err(store_error)?;
        serde_json::to_writer_pretty(f.as_file(), &c).map_err(store_error)?;
        f.as_file().sync_all().map_err(store_error)?;
        f.persist(self.dir.join("config.json"))
            .map_err(store_error)?;
        Ok(())
    }
    pub fn export(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec_pretty(&self.config()?).map_err(store_error)
    }
    fn db(&self) -> Result<Connection, String> {
        self.db_for("store")
    }

    fn db_for(&self, operation: &'static str) -> Result<Connection, String> {
        let db = Connection::open_with_flags(
            self.dir.join("runs.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
        )
        .map_err(|e| sqlite_error(operation, "open", e))?;
        db.busy_handler(Some(wait_for_lock))
            .map_err(|e| sqlite_error(operation, "busy-timeout", e))?;
        Ok(db)
    }
    pub(super) fn create(
        &self,
        original: String,
        config: Config,
    ) -> Result<(RunLease, Run), String> {
        self.require_enabled()?;
        fs::create_dir_all(&self.dir).map_err(store_error)?;
        let db = Connection::open(self.dir.join("runs.sqlite")).map_err(store_error)?;
        db.busy_handler(Some(wait_for_lock)).map_err(store_error)?;
        db.execute_batch("BEGIN IMMEDIATE; CREATE TABLE IF NOT EXISTS runs(id TEXT PRIMARY KEY, state TEXT NOT NULL, stop INTEGER NOT NULL DEFAULT 0);
            CREATE TABLE IF NOT EXISTS events(run TEXT NOT NULL,seq INTEGER NOT NULL,source TEXT NOT NULL,kind TEXT NOT NULL,body TEXT NOT NULL,PRIMARY KEY(run,seq)); COMMIT;").map_err(store_error)?;
        let folder = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(&self.dir)
            .map_err(store_error)?
            .keep();
        let id = folder
            .file_name()
            .and_then(|p| p.to_str())
            .ok_or("TEAM_STATE_INVALID: invalid run directory")?
            .into();
        let machine = Machine::new(&config, now());
        let lock = lease(&folder)?;
        let workspace = Workspace::create(&self.repo, &folder)?;
        let run = Run {
            id,
            config,
            original,
            workspace,
            machine,
            round: None,
            sessions: BTreeMap::new(),
            usage: BTreeMap::new(),
            measured_tokens: BTreeMap::new(),
            pending: None,
            shown: None,
            discard_dirty: None,
        };
        self.save(
            &run,
            "host",
            "created",
            json!({"base":run.workspace.base,"target":run.workspace.target}),
        )?;
        Ok((lock, run))
    }
    pub(super) fn load(&self, id: &str) -> Result<Run, String> {
        self.load_from(&self.db()?, id)
    }
    fn load_from(&self, db: &Connection, id: &str) -> Result<Run, String> {
        let state: String = db
            .query_row("SELECT state FROM runs WHERE id=?", [id], |r| r.get(0))
            .map_err(store_error)?;
        let run: Run = serde_json::from_str(&state).map_err(store_error)?;
        if run.id != id
            || run.workspace.main != self.repo
            || run.workspace.folder != self.dir.join(id)
        {
            return Err("TEAM_STATE_INVALID: project mismatch".into());
        }
        Ok(run)
    }
    pub(super) fn locked(&self, id: &str) -> Result<(RunLease, Run), String> {
        let old = self.load(id)?;
        let lock = lease(&old.workspace.folder)?;
        Ok((lock, self.load(id)?))
    }
    pub(super) fn save(
        &self,
        r: &Run,
        source: &str,
        kind: &str,
        body: Value,
    ) -> Result<(), String> {
        let operation = if kind == "usage" {
            "save-usage"
        } else {
            "save-state"
        };
        let mut db = self.db_for(operation)?;
        let tx = db
            .transaction()
            .map_err(|e| sqlite_error(operation, "begin", e))?;
        record(&tx, r, source, kind, &body, operation)?;
        tx.commit()
            .map_err(|e| sqlite_error(operation, "commit", e))?;
        self.notify();
        Ok(())
    }
    pub(super) fn checkpoint_discard(&self, r: &Run) -> Result<(), String> {
        self.db()?
            .execute(
                "UPDATE runs SET state=? WHERE id=?",
                params![serde_json::to_string(r).map_err(store_error)?, r.id],
            )
            .map_err(store_error)?;
        Ok(())
    }
    pub(super) fn unreleased_checkouts(&self, r: &Run) -> Result<Vec<PathBuf>, String> {
        let db = self.db()?;
        // 'dispatched' also identifies checkouts created before 'roundReserved' was recorded.
        let mut q = db.prepare(
            "SELECT json_extract(body,'$.round') FROM events WHERE run=?1 AND kind IN ('roundReserved','dispatched')
             EXCEPT SELECT json_extract(body,'$.round') FROM events WHERE run=?1 AND kind='roundAccepted'"
        ).map_err(store_error)?;
        let numbers = q
            .query_map([&r.id], |row| row.get::<_, u32>(0))
            .map_err(store_error)?;
        numbers
            .map(|n| {
                Ok(r.workspace
                    .folder
                    .join(format!("round-{}", n.map_err(store_error)?))
                    .join("work"))
            })
            .collect()
    }
    /// Serialize a late Stop against the transition to AwaitingConfirmation.
    pub(super) fn finish_round(
        &self,
        r: &mut Run,
        next: Machine,
        source: &str,
        kind: &str,
        mut body: Value,
    ) -> Result<(), String> {
        let operation = "finish-round";
        let mut db = self.db_for(operation)?;
        let tx = db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(|e| sqlite_error(operation, "begin", e))?;
        let stop: bool = tx
            .query_row("SELECT stop FROM runs WHERE id=?", [&r.id], |row| {
                row.get(0)
            })
            .map_err(|e| sqlite_error(operation, "read-stop", e))?;
        let guarded = r.machine.guard(now(), stop || !enabled(&self.settings));
        r.machine = if matches!(guarded.phase, Phase::Stopped(_)) {
            guarded
        } else {
            next
        };
        body["phase"] = json!(r.machine.phase);
        record(&tx, r, source, kind, &body, operation)?;
        tx.commit()
            .map_err(|e| sqlite_error(operation, "commit", e))?;
        self.notify();
        Ok(())
    }
    pub(super) fn event(
        &self,
        id: &str,
        source: &str,
        kind: &str,
        body: &Value,
    ) -> Result<(), String> {
        let operation = if kind == "raw" {
            "raw-journal"
        } else {
            "event-journal"
        };
        append(&self.db_for(operation)?, id, source, kind, body)
            .map_err(|e| sqlite_error(operation, "insert", e))?;
        self.notify();
        Ok(())
    }
    pub fn events(&self, id: &str) -> Result<Vec<Event>, String> {
        Self::read_events(&self.db()?, id)
    }
    pub(super) fn previous_commands(&self, run: &Run) -> Result<Option<String>, String> {
        let previous = run.machine.round - 1;
        if previous == 0 {
            return Ok(None);
        }
        let db = self.db()?;
        // A member can hit its limit before dispatch, in which case it ran no commands.
        let dispatch: Option<(String, Option<String>)> = db.query_row(
            "SELECT json_extract(body,'$.member'), json_extract(body,'$.cwd') FROM events
             WHERE run=? AND json_extract(body,'$.round')=? AND kind IN ('dispatched','memberBlocked')
             ORDER BY seq LIMIT 1", params![run.id, previous], |row| Ok((row.get(0)?, row.get(1)?))
        ).optional().map_err(store_error)?;
        let Some((member, cwd)) = dispatch else {
            return Ok(None);
        };
        if !run
            .config
            .member(&member)
            .is_some_and(|m| m.permission == super::config::Permission::Ws)
        {
            return Ok(None);
        }
        let mut text = String::from("来源：Coevon 的执行记录，非成员自报。");
        let mut query = db.prepare(
            "SELECT json_extract(body,'$.event.action.target'), json_extract(body,'$.event.action.exit_code')
             FROM events WHERE run=? AND kind='raw' AND json_extract(body,'$.round')=?
             AND json_extract(body,'$.event.type')='action'
             AND json_extract(body,'$.event.action.protocol_event')='command_execution'
             AND NOT coalesce(json_extract(body,'$.event.action.started'),0)
             AND json_type(body,'$.event.action.target')='text'
             AND json_type(body,'$.event.action.exit_code')='integer' ORDER BY seq LIMIT 20"
        ).map_err(store_error)?;
        let rows = query
            .query_map(params![run.id, previous], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(store_error)?;
        let mut count = 0;
        for row in rows {
            let (target, code) = row.map_err(store_error)?;
            let command = super::brief::display_command(
                &target,
                cwd.as_deref()
                    .ok_or("TEAM_STATE_INVALID: missing command directory")?,
            );
            text.push_str(&format!("\n{command}（退出码 {code}）"));
            count += 1;
        }
        if count == 0 {
            text.push_str("\n没有记录到命令");
        }
        Ok(Some(text))
    }
    fn read_events(db: &Connection, id: &str) -> Result<Vec<Event>, String> {
        let mut q = db
            .prepare("SELECT seq,source,kind,body FROM events WHERE run=? ORDER BY seq")
            .map_err(store_error)?;
        let rows = q
            .query_map([id], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, String>(3)?))
            })
            .map_err(store_error)?;
        rows.map(|row| {
            let (seq, source, kind, raw) = row.map_err(store_error)?;
            Ok(Event {
                seq,
                source,
                kind,
                body: serde_json::from_str(&raw).map_err(store_error)?,
            })
        })
        .collect()
    }
    pub fn stop(&self, id: &str) -> Result<(), String> {
        let mut db = self.db()?;
        let tx = db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(store_error)?;
        let state: String = tx
            .query_row("SELECT state FROM runs WHERE id=?", [id], |r| r.get(0))
            .map_err(store_error)?;
        let run: Run = serde_json::from_str(&state).map_err(store_error)?;
        if matches!(run.machine.phase, Phase::Ready | Phase::Running)
            && tx
                .execute("UPDATE runs SET stop=1 WHERE id=? AND stop=0", [id])
                .map_err(store_error)?
                != 0
        {
            append(&tx, id, "human", "stop", &json!({})).map_err(store_error)?;
        }
        tx.commit().map_err(store_error)
    }
    pub(super) fn stopped(&self, id: &str) -> Result<bool, String> {
        self.stopped_for(id, StopProbe::General)
    }

    pub(super) fn stopped_for(&self, id: &str, probe: StopProbe) -> Result<bool, String> {
        if !enabled(&self.settings) {
            return Ok(true);
        }
        let operation = probe.operation();
        self.db_for(operation)?
            .query_row("SELECT stop FROM runs WHERE id=?", [id], |r| r.get(0))
            .optional()
            .map_err(|e| sqlite_error(operation, "read", e))?
            .ok_or("TEAM_STATE_INVALID: unknown run".into())
    }
    pub fn runs(&self) -> Result<Vec<(String, Phase)>, String> {
        if !self
            .dir
            .join("runs.sqlite")
            .try_exists()
            .map_err(store_error)?
        {
            return Ok(vec![]);
        }
        let db = self.db()?;
        // Another host may be creating its first journal. Both tables become
        // visible in the same transaction, before the first run is recorded.
        let initialized: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='runs')",
                [],
                |row| row.get(0),
            )
            .map_err(store_error)?;
        if !initialized {
            return Ok(vec![]);
        }
        let mut query = db
            .prepare(
                "SELECT id,json_quote(json_extract(state,'$.machine.phase')) FROM runs ORDER BY rowid DESC",
            )
            .map_err(store_error)?;
        let rows = query
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(store_error)?;
        rows.map(|row| {
            let (id, value) = row.map_err(store_error)?;
            Ok((id, serde_json::from_str(&value).map_err(store_error)?))
        })
        .collect()
    }
    /// Read only list metadata; no candidate diffs or event journal needed.
    pub fn run_summaries(&self) -> Result<Vec<Value>, String> {
        let rows = self.runs()?;
        if rows.is_empty() {
            return Ok(vec![]);
        }
        let db = self.db()?;
        let mut query = db.prepare("SELECT json_extract(state,'$.original'), json_extract(state,'$.machine.deadline_ms'), json_extract(state,'$.config.guards.maxSeconds') FROM runs WHERE id=?").map_err(store_error)?;
        rows.into_iter().map(|(id, phase)| {
            let (brief, deadline, seconds): (String, u64, u64) = query.query_row([&id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).map_err(store_error)?;
            let first: String = brief.lines().find(|line| !line.trim().is_empty()).unwrap_or("").chars().take(180).collect();
            Ok(json!({"id":id,"phase":phase,"startedAtMs":deadline.saturating_sub(seconds.saturating_mul(1000)),"brief":first}))
        }).collect()
    }
    pub fn detail(&self, id: &str) -> Result<Value, String> {
        let mut db = self.db()?;
        let tx = db.transaction().map_err(store_error)?;
        let r = self.load_from(&tx, id)?;
        let events = Self::read_events(&tx, id)?;
        Ok(
            json!({"id":id,"phase":r.machine.phase,"members":r.config.members,"round":r.machine.round,"current":r.machine.current,
            "events":events,"usage":r.usage,"confirmation":r.shown,"summary":if r.machine.phase == Phase::AwaitingConfirmation {self.sheet(&r).ok()} else {None},"originalChanged":r.workspace.original_changed,"base":r.workspace.base,"tip":r.workspace.tip}),
        )
    }
    pub fn phase(&self, id: &str) -> Result<Phase, String> {
        Ok(self.load(id)?.machine.phase)
    }
}
fn record(
    db: &Connection,
    r: &Run,
    source: &str,
    kind: &str,
    body: &Value,
    operation: &'static str,
) -> Result<(), String> {
    db.execute(
        "INSERT INTO runs(id,state) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET state=excluded.state",
        params![r.id, serde_json::to_string(r).map_err(store_error)?],
    )
    .map_err(|e| sqlite_error(operation, "upsert-state", e))?;
    append(db, &r.id, source, kind, body).map_err(|e| sqlite_error(operation, "append-event", e))
}
fn append(
    db: &Connection,
    id: &str,
    source: &str,
    kind: &str,
    body: &Value,
) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO events SELECT ?1,COALESCE(MAX(seq),0)+1,?2,?3,?4 FROM events WHERE run=?1",
        params![id, source, kind, body.to_string()],
    )?;
    Ok(())
}

#[cfg(test)]
mod sqlite_diagnostics_tests {
    use super::*;

    #[test]
    fn a_held_database_is_waited_for_by_the_clock() {
        let scratch = tempfile::tempdir().unwrap();
        let path = scratch.path().join("runs.sqlite");
        let owner = Connection::open(&path).unwrap();
        owner
            .execute_batch("CREATE TABLE runs(id TEXT); BEGIN EXCLUSIVE")
            .unwrap();
        let reader = Connection::open(&path).unwrap();
        reader.busy_handler(Some(wait_for_lock)).unwrap();
        // The second wait starts afresh instead of finding the first one's time used up.
        for _ in 0..2 {
            let started = Instant::now();
            let refused = reader.execute_batch("SELECT id FROM runs").unwrap_err();
            let waited = started.elapsed();
            assert_eq!(
                refused.sqlite_error_code(),
                Some(rusqlite::ErrorCode::DatabaseBusy)
            );
            assert!(waited >= LOCK_WAIT, "gave up early: {waited:?}");
            assert!(waited < LOCK_WAIT * 3 / 2, "waited too long: {waited:?}");
        }
        owner.execute_batch("ROLLBACK").unwrap();
        reader.execute_batch("SELECT id FROM runs").unwrap();
    }

    #[test]
    fn lock_errors_keep_watchdog_reads_and_raw_appends_distinct() {
        let scratch = tempfile::tempdir().unwrap();
        let path = scratch.path().join("runs.sqlite");
        let owner = Connection::open(&path).unwrap();
        owner
            .execute_batch(
                "CREATE TABLE runs(id TEXT PRIMARY KEY, stop INTEGER NOT NULL);
                 INSERT INTO runs VALUES('fixture',0);
                 CREATE TABLE events(run TEXT NOT NULL,seq INTEGER NOT NULL,
                     source TEXT NOT NULL,kind TEXT NOT NULL,body TEXT NOT NULL,PRIMARY KEY(run,seq));",
            )
            .unwrap();
        let reader = Connection::open(&path).unwrap();
        // Only these two disposable handles avoid waiting so the test is deterministic.
        // The production five-second wait and default journal mode are untouched.
        reader.busy_timeout(Duration::ZERO).unwrap();
        owner.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let stopped_error = reader
            .query_row("SELECT stop FROM runs WHERE id='fixture'", [], |row| {
                row.get::<_, bool>(0)
            })
            .unwrap_err();
        let append_error = append(&reader, "fixture", "agent", "raw", &json!({})).unwrap_err();
        assert_eq!(
            sqlite_error(StopProbe::Watchdog.operation(), "read", stopped_error),
            "TEAM_STORE_ERROR: database is locked [sqlite stop-watchdog/read code=5]"
        );
        assert_eq!(
            sqlite_error("raw-journal", "insert", append_error),
            "TEAM_STORE_ERROR: database is locked [sqlite raw-journal/insert code=5]"
        );
        owner.execute_batch("ROLLBACK").unwrap();

        let count: i64 = reader
            .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0, "a blocked append was never recorded or replayed");
        append(&reader, "fixture", "agent", "raw", &json!({})).unwrap();
        let sequence: i64 = reader
            .query_row("SELECT seq FROM events", [], |row| row.get(0))
            .unwrap();
        assert_eq!(sequence, 1);
        let unknown = reader
            .query_row("SELECT absent FROM runs", [], |row| row.get::<_, i64>(0))
            .unwrap_err();
        let message = store_error(&unknown);
        assert_eq!(
            sqlite_error(StopProbe::InAdapter.operation(), "read", unknown),
            message,
            "a non-lock stop failure must keep its original error"
        );
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn run_lease_releases_on_scope_exit_even_when_another_descriptor_remains() {
        let folder = tempfile::tempdir().unwrap();
        let owner = lease(folder.path()).unwrap();
        // Like a concurrent fork before exec, this is another reference to
        // the same open file description, not another lock owner.
        let inherited = owner.0.try_clone().unwrap();
        let busy = || matches!(lease(folder.path()), Err(error) if error.starts_with("TEAM_BUSY:"));
        assert!(busy(), "a live run must exclude another writer");
        drop(owner);

        let next = lease(folder.path()).expect("a finished run no longer owns the lock");
        drop(inherited);
        assert!(busy(), "the new owner must still exclude another writer");
        drop(next);
        assert!(lease(folder.path()).is_ok());
    }
}
