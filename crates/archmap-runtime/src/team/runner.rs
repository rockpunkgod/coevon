use super::{
    brief::Brief,
    config::{Client, Config, Edge, Kind, Permission},
    git_error,
    handoff::{Handoff, SCHEMA},
    machine::Phase,
    store::{now, Pending, Project, Run, StopProbe},
};
use archmap_infra::{
    agents::{AgentEvent, RunMeter, RunUsage},
    git::Identity,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnRequest {
    pub run: String,
    pub member: String,
    pub role: String,
    pub routes: Vec<Edge>,
    pub require_review: bool,
    pub max_actions: Option<u32>,
    pub round: u32,
    pub client: Client,
    pub model: String,
    pub effort: String,
    pub permission: Permission,
    pub allow: Vec<String>,
    pub deny: Vec<String>,
    pub cwd: PathBuf,
    pub start: String,
    pub resume: Option<String>,
    pub repair: Option<String>,
    pub brief: Brief,
    pub schema: Value,
    pub deadline_ms: u64,
}
#[derive(Debug)]
pub struct Receipt {
    pub client: Client,
    pub session: String,
    pub content: String,
}
pub struct Control<'a> {
    pub cancel: &'a AtomicBool,
    pub timeout: Duration,
    meter: RefCell<RunMeter>,
    token_limit: Option<u64>,
    action_limit: Option<u64>,
    project: &'a Project,
    run: &'a str,
}
impl Control<'_> {
    pub fn observe(&self, event: &AgentEvent) {
        let mut meter = self.meter.borrow_mut();
        meter.observe(event);
        if self.limit(meter.finish()).is_some() {
            self.cancel.store(true, Ordering::Release);
        }
    }
    fn limit(&self, usage: RunUsage) -> Option<&'static str> {
        if self
            .token_limit
            .is_some_and(|limit| tokens(usage).is_some_and(|n| n >= limit))
        {
            Some("TEAM_TOKEN_LIMIT")
        } else if self
            .action_limit
            .is_some_and(|limit| usage.actions >= limit)
        {
            Some("TEAM_ACTION_LIMIT")
        } else {
            None
        }
    }
    pub fn stopped(&self) -> Result<bool, String> {
        Ok(self.cancel.load(Ordering::Acquire)
            || self.project.stopped_for(self.run, StopProbe::InAdapter)?)
    }
}
/// Host-side typed turn boundary. No command, executable or launcher is
/// deserialized from a project, environment variable, or team configuration.
pub trait Adapter {
    fn turn(
        &mut self,
        request: &TurnRequest,
        control: &Control<'_>,
        raw: &mut dyn FnMut(&Value) -> Result<(), String>,
    ) -> Result<Receipt, String>;
}

fn tokens(u: RunUsage) -> Option<u64> {
    Some(
        u.counts
            .input_tokens?
            .saturating_add(u.counts.output_tokens?),
    )
}

/// Captured on submission so editing the team while the worker starts only
/// affects later runs. Git setup and all client work happen on the worker.
pub struct Submission {
    project: Project,
    config: Config,
    brief: String,
}
impl Submission {
    pub fn drive(self, cancel: &AtomicBool, adapter: &mut impl Adapter) -> Result<String, String> {
        let (_lock, run) = self.project.create(self.brief, self.config)?;
        self.project.dispatch_loop(run, cancel, adapter)
    }
}
impl Project {
    pub fn submission(&self, brief: String) -> Result<Submission, String> {
        self.submission_checked(brief, None)
    }
    /// A confirmed window preview is checked against the same configuration we freeze.
    pub fn submission_checked(
        &self,
        brief: String,
        expected: Option<&Config>,
    ) -> Result<Submission, String> {
        self.require_enabled()?;
        if brief.trim().is_empty() {
            return Err("TEAM_BRIEF_EMPTY".into());
        }
        let mut config = self.config()?;
        if expected.is_some_and(|expected| expected != &config) {
            return Err("TEAM_CONFIG_CHANGED".into());
        }
        config.validate()?;
        for member in &mut config.members {
            if member.model == "default" {
                member.model = member.client.default_model().into();
            }
        }
        Ok(Submission {
            project: self.clone(),
            config,
            brief,
        })
    }
    pub fn run(&self, brief: &str) -> Result<String, String> {
        self.drive(brief, &AtomicBool::new(false), &mut super::clients::Clients)
    }
    pub fn drive(
        &self,
        brief: &str,
        cancel: &AtomicBool,
        adapter: &mut impl Adapter,
    ) -> Result<String, String> {
        self.submission(brief.to_owned())?.drive(cancel, adapter)
    }
    /// Continue only from a reconciled round boundary, never rerun a lost turn.
    pub fn continue_run(
        &self,
        id: &str,
        cancel: &AtomicBool,
        adapter: &mut impl Adapter,
    ) -> Result<String, String> {
        self.require_enabled()?;
        let (_lock, mut r) = self.locked(id)?;
        if r.pending.is_some() {
            self.apply_round(&mut r)?
        }
        if r.machine.phase != Phase::Ready {
            return Err("TEAM_STATE_INVALID: no ready turn".into());
        }
        self.dispatch_loop(r, cancel, adapter)
    }
    fn dispatch_loop(
        &self,
        mut r: Run,
        cancel: &AtomicBool,
        adapter: &mut impl Adapter,
    ) -> Result<String, String> {
        while r.machine.phase == Phase::Ready {
            let stop = cancel.load(Ordering::Acquire) || self.stopped(&r.id)?;
            r.machine = r.machine.dispatch(&r.config, now(), stop);
            if r.machine.phase != Phase::Running {
                self.save(&r, "host", "dispatchEnded", json!(r.machine.phase))?;
                break;
            }
            if let Err(e) = self.round(&mut r, cancel, adapter) {
                // A journaled commit may already have reached the Git ref.
                // Leave that intent intact for OID reconciliation on reopen.
                let stored = self.load(&r.id)?;
                if stored.pending.is_some()
                    || stored.machine.phase != Phase::Running
                        && stored.machine.round == r.machine.round
                {
                    return Err(e);
                }
                r.pending = None;
                let guarded = r.machine.guard(
                    now(),
                    cancel.load(Ordering::Acquire) || self.stopped(&r.id)?,
                );
                r.machine.phase = if matches!(guarded.phase, Phase::Stopped(_)) {
                    guarded.phase
                } else {
                    Phase::Failed(e.clone())
                };
                self.save(
                    &r,
                    "host",
                    "roundEnded",
                    json!({"round":r.machine.round,"member":r.machine.current.as_ref().map(|job| &job.member),"reason":e,"phase":r.machine.phase}),
                )?;
            }
        }
        Ok(r.id)
    }
    fn member_limit(&self, r: &mut Run, reason: &str) -> Result<(), String> {
        let job = r.machine.current.clone().ok_or("TEAM_STATE_INVALID")?;
        let mut next = r.machine.clone();
        next.member_limit(reason);
        self.finish_round(r,next,"host","memberBlocked",json!({
            "code":reason,"round":r.machine.round,"member":job.member,"upstream":job.from,"status":"blocked"
        }))
    }
    fn round(
        &self,
        r: &mut Run,
        cancel: &AtomicBool,
        adapter: &mut impl Adapter,
    ) -> Result<(), String> {
        let job = r
            .machine
            .current
            .clone()
            .ok_or("TEAM_STATE_INVALID: missing dispatch")?;
        let m = r
            .config
            .member(&job.member)
            .ok_or("TEAM_STATE_INVALID: unknown member")?
            .clone();
        if m.max_tokens
            .is_some_and(|limit| r.measured_tokens.get(&m.id).is_some_and(|n| *n >= limit))
        {
            return self.member_limit(r, "TEAM_TOKEN_LIMIT");
        }
        let deadline_ms = r
            .machine
            .deadline_ms
            .min(now().saturating_add(u64::from(m.max_seconds) * 1000));
        let budget = Instant::now() + Duration::from_millis(deadline_ms.saturating_sub(now()));
        self.observe_checkout(r, "begin")?;
        let round = r
            .workspace
            .begin(r.machine.round, m.permission == Permission::Ws, || {
                self.event(
                    &r.id,
                    "host",
                    "roundReserved",
                    &json!({"round":r.machine.round}),
                )
            })?;
        let cwd = if m.client == Client::Codex {
            round.checkout.clone()
        } else {
            round.materials.clone()
        };
        let summary_at_entry = job.from.is_some() && m.id == r.config.entry;
        let evidence = if job.kind == Some(Kind::Review) || summary_at_entry {
            r.workspace.review_evidence(job.evidence, m.include_diff)?
        } else {
            job.evidence
        };
        let mut brief = Brief::new(
            &r.original,
            &job.task,
            &job.summary,
            &evidence,
            m.include_diff,
        );
        brief.recorded_commands = self.previous_commands(r)?;
        let resume = if job.kind == Some(Kind::Rework) && m.resume_rework {
            Some(
                r.sessions
                    .get(&m.id)
                    .ok_or("TEAM_SESSION_MISMATCH: missing prior session")?
                    .clone(),
            )
        } else {
            None
        };
        let mut request = TurnRequest {
            run: r.id.clone(),
            member: m.id.clone(),
            role: m.role.clone(),
            routes: r
                .config
                .edges
                .iter()
                .filter(|e| e.from == m.id)
                .cloned()
                .collect(),
            require_review: m.require_review,
            max_actions: m.max_actions,
            round: r.machine.round,
            client: m.client,
            model: m.model.clone(),
            effort: m.effort.clone(),
            permission: m.permission,
            allow: m.allow.clone(),
            deny: m.deny.clone(),
            cwd,
            start: round.start.clone(),
            resume,
            repair: None,
            brief,
            schema: serde_json::from_str(SCHEMA)
                .map_err(|e| format!("TEAM_HANDOFF_INVALID: schema: {e}"))?,
            deadline_ms,
        };
        r.round = Some(round.clone());
        self.save(r,"host","dispatched",json!({
            "round": request.round, "member": m.id, "from": job.from, "kind": job.kind,
            "returned": job.returned, "returnReason": job.return_reason, "task": job.task, "summary": job.summary, "start": request.start, "cwd": request.cwd, "resume": request.resume
        }))?;
        let mut round_usage: Option<RunUsage> = None;
        let mut repair_snapshot = None;
        let run_id = r.id.clone();
        let h =
            loop {
                let invocation_cancel = AtomicBool::new(false);
                let known = r.measured_tokens.get(&m.id).copied().unwrap_or_default();
                let control = Control {
                    cancel: &invocation_cancel,
                    meter: RefCell::default(),
                    token_limit: m.max_tokens.map(|n| n.saturating_sub(known)),
                    action_limit: m
                        .max_actions
                        .map(|n| u64::from(n).saturating_sub(round_usage.map_or(0, |u| u.actions))),
                    timeout: budget.saturating_duration_since(Instant::now()),
                    project: self,
                    run: &run_id,
                };
                if cancel.load(Ordering::Acquire)
                    || self.stopped_for(&run_id, StopProbe::BeforeLaunch)?
                {
                    return Err("TEAM_STOPPED".into());
                }
                if now() >= r.machine.deadline_ms {
                    return Err("TEAM_DEADLINE".into());
                }
                if control.token_limit == Some(0) {
                    return self.member_limit(r, "TEAM_TOKEN_LIMIT");
                }
                if control.timeout.is_zero() {
                    return self.member_limit(r, "TEAM_MEMBER_TIMEOUT");
                }
                let started = Instant::now();
                let result = std::thread::scope(|scope| {
                    let (done, rx) = std::sync::mpsc::channel::<()>();
                    let id = &run_id;
                    let stop = &invocation_cancel;
                    let watchdog = scope.spawn(move || {
                        while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
                            rx.recv_timeout(Duration::from_millis(50))
                        {
                            let stopped =
                                if cancel.load(Ordering::Acquire) || Instant::now() >= budget {
                                    Ok(true)
                                } else {
                                    self.stopped_for(id, StopProbe::Watchdog)
                                };
                            if !matches!(stopped, Ok(false)) {
                                // Still stop on a failed read, but do not turn a
                                // control-store error into an unexplained cancellation.
                                stop.store(true, Ordering::Release);
                                return stopped.map(|_| ());
                            }
                        }
                        Ok(())
                    });
                    let result = adapter.turn(&request, &control, &mut |event| {
                        self.event(
                            &r.id,
                            "agent",
                            "raw",
                            &json!({"round":request.round,"member":m.id,"event":event}),
                        )
                    });
                    drop(done);
                    watchdog
                        .join()
                        .expect("Team stop watchdog panicked")
                        .and(result)
                });
                let elapsed = started.elapsed();
                control
                    .meter
                    .borrow_mut()
                    .observe(&AgentEvent::Elapsed(elapsed));
                let usage = control.meter.borrow().finish();
                if let Some(total) = round_usage.as_mut() {
                    total.add(usage);
                } else {
                    round_usage = Some(usage);
                }
                if let Some(n) = tokens(usage) {
                    r.measured_tokens
                        .insert(m.id.clone(), known.saturating_add(n));
                }
                r.usage
                    .entry(m.id.clone())
                    .and_modify(|total| total.add(usage))
                    .or_insert(usage);
                self.save(r,"host","usage",json!({
                "round":request.round, "member":m.id, "repair":request.repair.is_some(),
                "usage":usage, "roundUsage":round_usage, "elapsedMs":elapsed.as_millis() as u64,
                "memberUsage":r.usage[&m.id]
            }))?;
                self.verify_round(r, &round)?;
                if cancel.load(Ordering::Acquire) || self.stopped(&run_id)? {
                    return Err("TEAM_STOPPED".into());
                }
                if now() >= r.machine.deadline_ms {
                    return Err("TEAM_DEADLINE".into());
                }
                if elapsed >= control.timeout {
                    return self.member_limit(r, "TEAM_MEMBER_TIMEOUT");
                }
                if let Some(reason) = control.limit(usage) {
                    return self.member_limit(r, reason);
                }
                let receipt = result.map_err(|detail| {
                    if detail.starts_with("TEAM_") {
                        detail
                    } else {
                        format!("TEAM_AGENT_ERROR: {detail}")
                    }
                })?;
                if receipt.client != m.client
                    || receipt.session.trim().is_empty()
                    || request
                        .resume
                        .as_ref()
                        .is_some_and(|s| s != &receipt.session)
                    || r.sessions.iter().any(|(id, s)| {
                        id != &m.id
                            && s == &receipt.session
                            && r.config
                                .member(id)
                                .is_some_and(|other| other.client == m.client)
                    })
                {
                    return Err("TEAM_SESSION_MISMATCH".into());
                }
                if let Some(snapshot) = &repair_snapshot {
                    if &Identity::capture(&round.checkout).map_err(git_error)? != snapshot {
                        return Err("TEAM_ROUND_CHANGED: format repair".into());
                    }
                }
                r.sessions.insert(m.id.clone(), receipt.session.clone());
                match Handoff::parse(&receipt.content) {
                    Ok(h) => break h,
                    Err(e) => {
                        r.machine = r.machine.malformed(e.clone());
                        self.save(
                            r,
                            "host",
                            "invalidHandoff",
                            json!({"round":request.round,"reason":e,"session":receipt.session}),
                        )?;
                        if r.machine.phase != Phase::Running {
                            return Ok(());
                        }
                        repair_snapshot =
                            Some(Identity::capture(&round.checkout).map_err(git_error)?);
                        request.resume = Some(receipt.session);
                        request.repair = Some(e);
                    }
                }
            };
        self.event(
            &r.id,
            "agent",
            "handoff",
            &json!({"round":request.round,"member":m.id,"client":m.client,"session":r.sessions[&m.id],"receipt":h}),
        )?;
        self.verify_round(r, &round)?;
        let candidate = r.workspace.measure(&round, &m)?;
        self.verify_round(r, &round)?;
        let downstream = if m.permission == Permission::Ro && candidate.rejected.is_none() {
            &evidence
        } else {
            &candidate.evidence
        };
        let next = r.machine.finish(&r.config, &h, downstream);
        if matches!(next.phase, Phase::Failed(_) | Phase::Blocked(_)) {
            r.machine = next;
            return self.save(r, "host", "roundEnded", json!(r.machine.phase));
        }
        let guarded = r.machine.guard(
            now(),
            cancel.load(Ordering::Acquire) || self.stopped(&r.id)?,
        );
        if guarded.phase != Phase::Running {
            r.machine = guarded;
            return self.save(r, "host", "dispatchEnded", json!(r.machine.phase));
        }
        let tip = candidate.tip.clone();
        r.pending = Some(Pending { candidate, next });
        self.save(
            r,
            "host",
            "candidatePrepared",
            json!({"round":request.round,"tip":tip}),
        )?;
        self.apply_round(r)
    }
}
