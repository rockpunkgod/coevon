use super::*;
use archmap_infra::i18n::say;
use rusqlite::{params, Connection, OpenFlags};
use std::{
    fs::{File, OpenOptions},
    io::Write,
};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TestCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub timeout_seconds: u64,
}
#[derive(Serialize, Debug, Clone)]
pub struct RequiredTest {
    pub name: String,
    pub command: Option<TestCommand>,
    pub status: String,
    pub report: Option<PathBuf>,
    pub exit_code: Option<i32>,
    pub detail: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub builtin: bool,
}
#[derive(Default)]
struct History {
    builtin: bool,
    config: Option<(u64, TestCommand, String)>,
    run: Option<(u64, String, Value)>,
}

fn required<'a>(session: &'a Session, stage: &str) -> Result<&'a BTreeSet<String>, String> {
    session
        .state
        .plan()
        .assignments
        .get(stage)
        .map(|a| &a.required_tests)
        .ok_or_else(|| "Unknown stage".into())
}
fn mutable(session: &Session, stage: &str, name: &str) -> Result<(), String> {
    if !required(session, stage)?.contains(name) {
        return Err("Test name is outside the frozen stage".into());
    }
    if session.state.stopped
        || session.state.receipt.is_some()
        || session.state.reviews.contains_key(stage)
    {
        return Err("Use a new attempt to change a reviewed or stopped stage".into());
    }
    Ok(())
}
/// The name under which the ledger records Codex's sandbox.
const SANDBOX: &str = if cfg!(windows) {
    "mxc"
} else {
    "codex-sandbox"
};

fn checked_program(c: &TestCommand) -> Result<String, String> {
    if !c.program.is_absolute()
        || !c.program.is_file()
        || cfg!(windows)
            && !c
                .program
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
    {
        return Err("Select the absolute path of a native executable".into());
    }
    if !(1..=86400).contains(&c.timeout_seconds)
        || c.args.len() > 512
        || c.args.iter().any(|x| x.len() > 32767 || x.contains('\0'))
    {
        return Err("Invalid argv or test timeout".into());
    }
    git::digest_file(&c.program)
}
fn history(host: &TaskHost, s: &Session, stage: &str) -> Result<BTreeMap<String, History>, String> {
    let mut tests: BTreeMap<_, _> = required(s, stage)?
        .iter()
        .map(|k| {
            (
                k.clone(),
                History {
                    builtin: host.is_map_check(stage, k),
                    ..History::default()
                },
            )
        })
        .collect();
    let conn = Connection::open_with_flags(
        host.folder.join("v31.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(|e| e.to_string())?;
    let mut q=conn.prepare("SELECT seq,attempt,body FROM v31_activity WHERE task=?1 AND json_extract(body,'$.stage_id')=?2 AND json_extract(body,'$.kind') IN ('test_command','test_started','test_finished','test_interrupted','test_stale') ORDER BY seq").map_err(|e|e.to_string())?;
    let mut rows = q
        .query(params![s.state.plan().task, stage])
        .map_err(|e| e.to_string())?;
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let seq: u64 = row.get(0).map_err(|e| e.to_string())?;
        let attempt = row.get(1).map_err(|e| e.to_string())?;
        let body: String = row.get(2).map_err(|e| e.to_string())?;
        let event: Event = serde_json::from_str(&body).map_err(|e| e.to_string())?;
        let p = event.payload;
        let Some(test) = p["name"].as_str().and_then(|n| tests.get_mut(n)) else {
            continue;
        };
        match (&event.source, event.kind.as_str()) {
            (Source::Manual, "test_command") if !test.builtin => {
                test.config = Some((
                    seq,
                    serde_json::from_value(p["command"].clone()).map_err(|e| e.to_string())?,
                    p["binary_sha256"]
                        .as_str()
                        .ok_or("Missing test binary identity")?
                        .into(),
                ))
            }
            (
                Source::Runner,
                "test_started" | "test_finished" | "test_stale" | "test_interrupted",
            ) => test.run = Some((attempt, event.kind, p)),
            _ => {}
        }
    }
    Ok(tests)
}
fn report_path(host: &TaskHost, run: u64, ext: &str) -> PathBuf {
    host.folder
        .join("test-results")
        .join(format!("test-{run}.{ext}"))
}
fn live(p: &Path) -> bool {
    File::open(p)
        .ok()
        .is_some_and(|f| matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock)))
}
fn artifact_valid(h: &TaskHost, path: &Path, hash: &Value) -> bool {
    path.starts_with(h.folder.join("test-results"))
        && dunce::canonicalize(path).ok().as_deref() == Some(path)
        && git::digest_file(path)
            .ok()
            .is_some_and(|digest| hash.as_str() == Some(&digest))
}
fn observed(
    host: &TaskHost,
    s: &Session,
    name: String,
    h: &History,
    snapshot: &str,
) -> RequiredTest {
    let mut item = RequiredTest {
        builtin: h.builtin,
        name,
        command: h.config.as_ref().map(|(_, c, _)| c.clone()),
        status: "unconfigured".into(),
        report: None,
        exit_code: None,
        detail: String::new(),
    };
    let config = if h.builtin {
        0
    } else if let Some((seq, _, _)) = &h.config {
        *seq
    } else {
        return item;
    };
    item.status = "ready".into();
    let Some((attempt, kind, p)) = &h.run else {
        return item;
    };
    let Some(run) = p["run"].as_u64() else {
        item.status = "stale".into();
        return item;
    };
    let path = report_path(host, run, "log");
    item.report = Some(path.clone());
    item.exit_code = p["exit_code"].as_i64().and_then(|n| i32::try_from(n).ok());
    if *attempt != s.state.attempt()
        || p["snapshot"] != snapshot
        || p["command_seq"].as_u64() != Some(config)
    {
        item.status = "stale".into();
        item.detail = "Attempt, command or worktree snapshot changed".into();
        return item;
    }
    item.status = match kind.as_str() {
        "test_started" if live(&report_path(host, run, "live")) => "running",
        "test_started" | "test_interrupted" => "interrupted",
        "test_finished" if artifact_valid(host, &path, &p["log_hash"]) => {
            if item.exit_code == Some(0) {
                "passed"
            } else {
                "failed"
            }
        }
        _ => "stale",
    }
    .into();
    if let Some(reason) = p["reason"].as_str() {
        item.detail = reason.into();
    }
    item
}
pub(super) fn recheck_runs(
    host: &TaskHost,
    session: &Session,
    stage: &str,
    snapshot: &str,
    records: &[TestEvidence],
) -> Result<(), String> {
    let histories = history(host, session, stage)?;
    for record in records {
        let Some(h) = histories
            .get(&record.name)
            .filter(|h| h.builtin || h.config.is_some())
        else {
            continue;
        };
        let actual = observed(host, session, record.name.clone(), h, snapshot);
        let status = match record.result {
            TestResult::Passed => "passed",
            TestResult::Failed => "failed",
            _ => "stale",
        };
        if actual.status != status || actual.report.as_ref() != Some(&record.path) {
            return Err(format!(
                "Required test {} changed since review input was collected",
                record.name
            ));
        }
    }
    Ok(())
}
impl TaskHost {
    fn is_map_check(&self, stage: &str, name: &str) -> bool {
        self.config
            .inputs
            .get(stage)
            .is_some_and(|i| i.is_map_check(name))
    }

    /// A review action may collect missing map evidence. Reading the tests view never does.
    pub fn tests_for_review(
        &self,
        stage: &str,
        cancel: &AtomicBool,
    ) -> Result<Vec<TestEvidence>, String> {
        if self.is_map_check(stage, MAP_CHECK) {
            let available = self
                .required_tests(stage)?
                .into_iter()
                .any(|t| t.builtin && matches!(t.status.as_str(), "passed" | "failed"));
            if !available {
                self.run_required_test(stage, MAP_CHECK, cancel)?;
            }
        }
        self.persisted_tests(stage)
    }

    pub fn configure_test(
        &self,
        stage: &str,
        name: &str,
        command: TestCommand,
    ) -> Result<(), String> {
        let _lease = tree::lease(&self.folder)?;
        let mut s = self.session()?;
        mutable(&s, stage, name)?;
        if self.is_map_check(stage, name) {
            return Err(say("review-required-map-check-run-by", &[]));
        }
        let hash = checked_program(&command)?;
        if history(self, &s, stage)?
            .get(name)
            .and_then(|h| h.config.as_ref())
            .is_some_and(|(_, c, h)| c == &command && h == &hash)
        {
            return Ok(());
        }
        s.log(
            stage,
            ("user", "manual"),
            Source::Manual,
            "test_command",
            json!({"name":name,"command":command,"binary_sha256":hash}),
        )
    }
    pub fn required_tests(&self, stage: &str) -> Result<Vec<RequiredTest>, String> {
        let s = self.session()?;
        let histories = history(self, &s, stage)?;
        if histories.is_empty() {
            return Ok(vec![]);
        }
        let snapshot = self.work.snapshot()?;
        Ok(readbacks(self, &s, histories, &snapshot))
    }
    pub fn run_required_test(
        &self,
        stage: &str,
        name: &str,
        cancel: &AtomicBool,
    ) -> Result<RequiredTest, String> {
        // Built-in map validation is data-only host work, not an external test command.
        let builtin = self.is_map_check(stage, name);
        if !builtin {
            agents::require_native_execution()?;
        }
        let _lease = tree::lease(&self.folder)?;
        self.check_original()?;
        let mut s = self.session()?;
        mutable(&s, stage, name)?;
        if !s.state.deliveries.contains_key(stage) || s.state.active().is_some() {
            return Err("The stage must be delivered and its writer stopped before testing".into());
        }
        let config = if builtin {
            None
        } else {
            let config = history(self, &s, stage)?
                .remove(name)
                .and_then(|h| h.config)
                .ok_or("No confirmed test command")?;
            if checked_program(&config.1)? != config.2 {
                return Err(
                    "Test executable changed; review and configure the command again".into(),
                );
            }
            Some(config)
        };
        let pending = TestRun::begin(self, stage, name)?;
        let run = s.seq.checked_add(1).ok_or("Task event overflow")?;
        let folder = self.folder.join("test-results");
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        if dunce::canonicalize(&folder).map_err(|e| e.to_string())? != folder {
            return Err("Redirected host test storage".into());
        }
        let path = report_path(self, run, "log");
        let live_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(report_path(self, run, "live"))
            .map_err(|e| e.to_string())?;
        live_file.try_lock().map_err(|e| e.to_string())?;
        let mut binding =
            json!({"name":name,"run":run,"command_seq":0,"snapshot":pending.snapshot});
        if let Some((seq, _, hash)) = &config {
            binding["command_seq"] = json!(seq);
            binding["binary_sha256"] = json!(hash);
        }
        s.log(
            stage,
            ("host", SANDBOX),
            Source::Runner,
            "test_started",
            binding.clone(),
        )?;
        let execution = (|| {
            let mut log = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|e| e.to_string())?;
            let passed = if let Some((_, command, hash)) = &config {
                writeln!(
                    log,
                    "{}",
                    json!({"command":command,"binding":binding,"attempt":s.state.attempt()})
                )
                .map_err(|e| e.to_string())?;
                let exit = agents::run_isolated_test(
                    &self.work.repo,
                    &command.program,
                    &command.args,
                    Duration::from_secs(command.timeout_seconds),
                    cancel,
                    log,
                )?;
                if checked_program(command)? != *hash {
                    return Err("Test executable changed during execution".into());
                }
                binding["exit_code"] = json!(exit.code());
                exit.success()
            } else {
                let checked = self.verify_map();
                if cancel.load(std::sync::atomic::Ordering::Acquire) {
                    return Err("Required test cancelled".into());
                }
                let passed = checked.is_ok();
                let report = checked.unwrap_or_else(|problem| problem);
                writeln!(log, "{report}").map_err(|e| e.to_string())?;
                binding["exit_code"] = json!(i32::from(!passed));
                passed
            };
            self.check_original()?;
            let sealed = pending.seal(self, passed, &path)?;
            binding["log_hash"] = sealed.hash.into();
            Ok::<(), String>(())
        })();
        let event = match execution {
            Ok(()) => "test_finished",
            Err(reason) => {
                binding["reason"] = reason.into();
                if self.work.snapshot().ok().as_deref() != binding["snapshot"].as_str() {
                    "test_stale"
                } else {
                    "test_interrupted"
                }
            }
        };
        s.log(stage, ("host", SANDBOX), Source::Runner, event, binding)?;
        self.required_tests(stage)?
            .into_iter()
            .find(|t| t.name == name)
            .ok_or_else(|| "Required test disappeared".into())
    }
    pub fn persisted_tests(&self, stage: &str) -> Result<Vec<TestEvidence>, String> {
        let s = self.session()?;
        let records = history(self, &s, stage)?;
        if records.is_empty() {
            return Ok(vec![]);
        }
        let snapshot = self.review_snapshot()?;
        records
            .into_iter()
            .map(|(name, h)| {
                let row = observed(self, &s, name.clone(), &h, &snapshot);
                let result = match row.status.as_str() {
                    "passed" => TestResult::Passed,
                    "failed" => TestResult::Failed,
                    "stale" => {
                        return Err(say(
                            "review-required-result-required-test-has",
                            &[("name", &name)],
                        ));
                    }
                    _ => {
                        return Err(say(
                            "review-required-required-test-has-no",
                            &[("name", &name)],
                        ))
                    }
                };
                let (_, _, p) = h.run.ok_or("Missing run")?;
                Ok(TestEvidence {
                    task: s.state.plan().task.clone(),
                    attempt: s.state.attempt(),
                    stage: stage.into(),
                    name,
                    snapshot: snapshot.clone(),
                    result,
                    path: row.report.ok_or("Missing test log")?,
                    hash: p["log_hash"].as_str().ok_or("Missing test digest")?.into(),
                })
            })
            .collect()
    }
}

pub(in crate::run_host) fn test_readbacks(
    host: &TaskHost,
    session: &Session,
    stage: &str,
    snapshot: &str,
) -> Result<Vec<RequiredTest>, String> {
    Ok(readbacks(
        host,
        session,
        history(host, session, stage)?,
        snapshot,
    ))
}

fn readbacks(
    host: &TaskHost,
    session: &Session,
    histories: BTreeMap<String, History>,
    snapshot: &str,
) -> Vec<RequiredTest> {
    histories
        .into_iter()
        .map(|(name, h)| observed(host, session, name, &h, snapshot))
        .collect()
}
