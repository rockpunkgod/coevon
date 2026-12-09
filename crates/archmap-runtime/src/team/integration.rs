use super::{
    checkout_error, git_error, io_error,
    machine::Phase,
    store::{Project, Run},
    workspace::Candidate,
};
use crate::integration::{check_checkout, fast_forward, merge_lock};
use archmap_infra::{git, worktree};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Confirmation {
    pub run: String,
    pub target: String,
    pub base: String,
    pub tip: String,
    pub files: Vec<String>,
    /// At least one running checkpoint observed a different original checkout fingerprint.
    #[serde(default)]
    pub original_checkout_changed: bool,
}

impl Project {
    pub(super) fn apply_round(&self, r: &mut Run) -> Result<(), String> {
        self.observe_checkout(r, "apply_round")?;
        let p = r
            .pending
            .take()
            .ok_or("TEAM_STATE_INVALID: no pending candidate")?;
        r.workspace.advance(&p.candidate)?;
        let Candidate {
            tip,
            start,
            evidence,
            rejected,
        } = p.candidate;
        r.workspace.tip = tip.clone();
        let checkout = r
            .round
            .take()
            .ok_or("TEAM_STATE_INVALID: missing pending round")?
            .checkout;
        if checkout.try_exists().map_err(io_error)? {
            worktree::release_detached(&r.workspace.main, &checkout).map_err(git_error)?;
        }
        self.finish_round(
            r,
            p.next,
            "git",
            "roundAccepted",
            json!({
                "round": r.machine.round, "start": start, "tip": tip,
                "files": evidence.files, "rejected": rejected
            }),
        )
    }
    pub(super) fn sheet(&self, r: &Run) -> Result<Confirmation, String> {
        let w = &r.workspace;
        if w.ref_tip()? != w.tip {
            return Err("TEAM_CANDIDATE_MOVED".into());
        }
        let bytes = git::run(
            &w.main,
            &[
                "diff",
                "--no-renames",
                "--name-only",
                "-z",
                &w.base,
                &w.tip,
                "--",
            ],
        )
        .map_err(git_error)?;
        let names = std::str::from_utf8(&bytes)
            .map_err(git_error)?
            .split_terminator('\0')
            .map(str::to_owned)
            .collect();
        Ok(Confirmation {
            run: r.id.clone(),
            target: w.target.clone(),
            base: w.base.clone(),
            tip: w.tip.clone(),
            files: names,
            original_checkout_changed: w.original_changed,
        })
    }
    pub fn prepare_merge(&self, id: &str) -> Result<Confirmation, String> {
        self.require_enabled()?;
        let (_lock, mut r) = self.locked(id)?;
        if r.pending.is_some() {
            self.apply_round(&mut r)?
        }
        if r.machine.phase != Phase::AwaitingConfirmation || r.discard_dirty.is_some() {
            return Err("TEAM_NOT_AWAITING_CONFIRMATION".into());
        }
        r.workspace.target_at_base()?;
        let sheet = self.sheet(&r)?;
        if r.shown.as_ref() != Some(&sheet) {
            r.shown = Some(sheet.clone());
            self.save(&r, "host", "candidateShown", json!(sheet))?;
        }
        Ok(sheet)
    }
    pub fn confirm_merge(&self, shown: &Confirmation) -> Result<String, String> {
        self.require_enabled()?;
        let (_run_lock, mut r) = self.locked(&shown.run)?;
        if r.discard_dirty.is_some() || r.shown.as_ref() != Some(shown) {
            return Err("TEAM_CONFIRMATION_MISMATCH".into());
        }
        if r.machine.phase == Phase::Merged {
            return Ok(shown.tip.clone());
        }
        let _target_lock = merge_lock(&r.workspace.main, &r.workspace.target)
            .map_err(|e| format!("TEAM_BUSY: {e}"))?;
        if self.sheet(&r)? != *shown {
            return Err("TEAM_CONFIRMATION_MISMATCH".into());
        }
        if r.machine.phase == Phase::AwaitingConfirmation {
            check_checkout(&r.workspace.main, &r.workspace.target, &shown.base)
                .map_err(checkout_error)?;
            worktree::clean(&r.workspace.main).map_err(|e| format!("TEAM_CHECKOUT_DIRTY: {e}"))?;
            r.machine.phase = Phase::Merging;
            self.save(&r, "human", "mergeAuthorized", json!(shown))?;
        }
        if r.machine.phase != Phase::Merging {
            return Err("TEAM_NOT_AWAITING_CONFIRMATION".into());
        }
        // Only a persisted human authorization permits crash reconciliation.
        let w = &r.workspace;
        if git::text(&w.main, &["rev-parse", "HEAD"]).map_err(git_error)? != shown.tip {
            fast_forward(&w.main, &w.target, &shown.base, &shown.tip).map_err(checkout_error)?;
        }
        self.record_landing(&mut r, shown)?;
        Ok(shown.tip.clone())
    }
    pub fn cancel_merge(&self, id: &str) -> Result<(), String> {
        let (_lock, mut r) = self.locked(id)?;
        if r.machine.phase != Phase::AwaitingConfirmation {
            return Err("TEAM_NOT_AWAITING_CONFIRMATION".into());
        }
        if r.shown.take().is_some() {
            self.save(&r, "human", "mergeCancelled", json!({}))?;
        }
        Ok(())
    }
    fn record_landing(&self, r: &mut Run, shown: &Confirmation) -> Result<(), String> {
        check_checkout(&r.workspace.main, &r.workspace.target, &shown.tip)
            .map_err(checkout_error)?;
        r.machine.phase = Phase::Merged;
        self.save(
            r,
            "git",
            "merged",
            json!({"base":shown.base,"actual":shown.tip}),
        )
    }
    /// Reconcile durable intents. A child interrupted without a complete receipt
    /// is never replayed. The checkout remains available for inspection.
    pub fn recover(&self, id: &str) -> Result<Phase, String> {
        let (_lock, mut r) = self.locked(id)?;
        if r.pending.is_some() {
            self.apply_round(&mut r)?
        }
        if r.machine.phase == Phase::Merging {
            let shown = r
                .shown
                .clone()
                .ok_or("TEAM_STATE_INVALID: missing human authorization")?;
            let _target_lock = merge_lock(&r.workspace.main, &r.workspace.target)
                .map_err(|e| format!("TEAM_BUSY: {e}"))?;
            if self.sheet(&r)? != shown {
                return Err("TEAM_CONFIRMATION_MISMATCH".into());
            }
            if git::text(&r.workspace.main, &["rev-parse", "HEAD"]).map_err(git_error)? == shown.tip
            {
                self.record_landing(&mut r, &shown)?;
            } else {
                // No observed landing. Reopening a journal is a read of Git,
                // never an implicit invitation to move the user's branch.
                check_checkout(&r.workspace.main, &r.workspace.target, &shown.base)
                    .map_err(checkout_error)?;
                r.machine.phase = Phase::AwaitingConfirmation;
                self.save(&r, "git", "mergeNotObserved", json!(shown))?;
            }
            return Ok(r.machine.phase);
        }
        let guarded = r.machine.guard(super::store::now(), self.stopped(id)?);
        if guarded.phase != r.machine.phase {
            r.machine = guarded;
            self.save(&r, "host", "dispatchEnded", json!(r.machine.phase))?;
        } else if matches!(r.machine.phase, Phase::Ready | Phase::Running) {
            r.machine.phase = Phase::Failed("TEAM_INTERRUPTED".into());
            self.save(&r, "host", "interrupted", json!({}))?;
        }
        Ok(r.machine.phase)
    }
}
