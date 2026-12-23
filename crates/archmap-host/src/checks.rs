//! The user sees the local capability results before confirming a dispatch.
//! Confirmation repeats the same checks for the exact frozen assignments.
use crate::{Session, dispatch::Review, tone::Tone, wake::Wake};
use archmap_infra::agents::{self, Access, Provider};
use archmap_infra::i18n::say;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

/// What a role's chosen agents cannot do here, by the same rules `agents::preflight` applies.
/// Showing it while choosing saves a check that is certain to fail.
pub fn limits(choice: &crate::dispatch::RoleSetting) -> Vec<(Tone, String)> {
    let name = |agent: &str| match agent {
        "claude" => "Claude Code".to_owned(),
        "gemini" => "Gemini".to_owned(),
        _ => say("hchecks-agent", &[]),
    };
    let mut notes = Vec::new();
    if matches!(choice.provider.as_str(), "claude" | "gemini") {
        notes.push((
            Tone::Danger,
            say(
                "hchecks-can-t-change-code",
                &[("name", &name(&choice.provider))],
            ),
        ));
    }
    match choice.review_agent.as_str() {
        "claude" => {
            // Claude Proxy Guard exists only for Windows.
            let note = if cfg!(windows) {
                "hchecks-claude-code-looks-only"
            } else {
                "hchecks-claude-code-looks-only-unix"
            };
            notes.push((Tone::Warn, say(note, &[])));
        }
        "gemini" => notes.push((Tone::Accent, say("hchecks-gemini-looks-only-at", &[]))),
        _ => {}
    }
    notes
}

pub struct Report {
    pub passed: bool,
    pub lines: Vec<String>,
}
struct Pending {
    review: Review,
    rx: mpsc::Receiver<Report>,
    stop: Arc<AtomicBool>,
    confirm: bool,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}
struct Preparing {
    key: std::path::PathBuf,
    rx: mpsc::Receiver<Result<Review, String>>,
    trial: bool,
}

#[derive(Default)]
pub struct Checks {
    last: Option<(Review, Report)>,
    pending: Option<Pending>,
    prepare: Option<Preparing>,
}
impl Checks {
    pub fn prepare_source(
        &mut self,
        p: &crate::project::Project,
        prefs: &crate::project::Prefs,
        proposal: Option<usize>,
        trial: Option<crate::dispatch::Trial>,
        wake: Wake,
    ) {
        self.last = None;
        self.pending = None;
        let key = p.key.clone();
        let path = p.path.clone();
        let repo = p.repo.clone();
        let prefs = prefs.clone();
        let (tx, rx) = mpsc::channel();
        self.prepare = Some(Preparing {
            key,
            rx,
            trial: trial.is_some(),
        });
        std::thread::spawn(move || {
            let result =
                crate::project::Project::open_bound(&path, Some(&repo)).and_then(|p| match trial {
                    Some(request) => request.prepare(&p, &prefs, &crate::dispatch::task_root()?),
                    None => match proposal {
                        Some(index) => Review::prepare_proposal(&p, &prefs, index),
                        None => Review::prepare(&p, &prefs),
                    },
                });
            let _ = tx.send(result);
            wake.now();
        });
    }
    fn discard_trial(&mut self) {
        // Dropping the receiver also discards a result already queued for a previous map.
        let _ = self.prepare.take_if(|p| p.trial);
        let _ = self.pending.take_if(|p| p.review.trial.is_some());
        let _ = self.last.take_if(|(r, _)| r.trial.is_some());
    }

    pub fn preparing(&self) -> bool {
        self.prepare.is_some()
    }
    pub fn result(&self, review: &Review) -> Option<&Report> {
        self.last
            .as_ref()
            .filter(|(r, _)| r == review)
            .map(|(_, v)| v)
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn start(&mut self, review: &Review, confirm: bool, wake: Wake) -> Result<(), String> {
        review.readiness()?;
        if self.busy() {
            return Err(say("hchecks-checking-permissions-on-computer", &[]));
        }
        if confirm && !self.result(review).is_some_and(|r| r.passed) {
            return Err(say("hchecks-check-permissions-on-computer", &[]));
        }
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let r = review.clone();
        std::thread::spawn(move || {
            let mut report = Report {
                passed: true,
                lines: vec![],
            };
            for (role, c) in r.choices {
                for (part, agent, model, effort, access) in [
                    (
                        say("tasks-implementation", &[]),
                        c.provider,
                        c.model,
                        c.effort,
                        Access::WorkspaceWrite,
                    ),
                    (
                        say("tasks-review-3", &[]),
                        c.review_agent,
                        c.review_model,
                        c.review_effort,
                        Access::ReadOnly,
                    ),
                ] {
                    if cancel.load(Ordering::Acquire) {
                        return;
                    }
                    if agent == "manual" && access == Access::ReadOnly {
                        report
                            .lines
                            .push(say("hchecks-treview-by-person", &[("role", &role)]));
                        continue;
                    }
                    let provider = match agent.as_str() {
                        "codex" => Provider::Codex,
                        "claude" => Provider::Claude,
                        "gemini" => Provider::Gemini,
                        _ => {
                            report.passed = false;
                            report.lines.push(say(
                                "hchecks-t-no-agent-set",
                                &[("role", &role), ("part", &part)],
                            ));
                            continue;
                        }
                    };
                    if provider.material_review() && access == Access::ReadOnly {
                        match agents::material_preflight(
                            provider,
                            &model,
                            (!effort.is_empty()).then_some(&effort),
                            &cancel,
                        ) {
                            Ok(actual) => report.lines.push(say(
                                "hchecks-tsees-only-what-s",
                                &[("role", &role), ("actual", &actual)],
                            )),
                            Err(e) => {
                                report.passed = false;
                                report.lines.push(say(
                                    "hchecks-tthis-kind-review-can",
                                    &[("role", &role), ("e", &e)],
                                ));
                            }
                        }
                        continue;
                    }
                    let result =
                        agents::preflight(provider, &model, access, &std::env::temp_dir(), &cancel);
                    report.passed &= result.available;
                    let name = match provider {
                        Provider::Codex => "Codex",
                        Provider::Claude => "Claude",
                        Provider::Gemini => "Gemini",
                    };
                    let unknown = say("hchecks-version-unknown", &[]);
                    let version = result.version.as_deref().unwrap_or(&unknown);
                    // Why it is blocked is something to act on. How it was found available is detail.
                    report.lines.push(if result.available {
                        say(
                            "hchecks-t-usable-t",
                            &[
                                ("role", &role),
                                ("part", &part),
                                ("name", &name),
                                ("model", &model),
                                ("version", &version),
                                ("detail", &result.detail),
                            ],
                        )
                    } else {
                        say(
                            "hchecks-t-blocked-t",
                            &[
                                ("role", &role),
                                ("part", &part),
                                ("name", &name),
                                ("model", &model),
                                ("detail", &result.detail),
                                ("version", &version),
                            ],
                        )
                    });
                }
            }
            let _ = tx.send(report);
            wake.now();
        });
        self.pending = Some(Pending {
            review: review.clone(),
            rx,
            stop,
            confirm,
        });
        Ok(())
    }
}
/// A beginner grant belongs to the visible guide, not the saved strict workflow.
pub fn discard_trial(s: &mut Session) {
    s.checks.discard_trial();
    if s.review.as_ref().is_some_and(|r| r.trial.is_some()) {
        s.review = None;
    }
}

pub fn poll(s: &mut Session) {
    if let Some(preparing) = &s.checks.prepare {
        if s.project.as_ref().is_none_or(|p| p.key != preparing.key) {
            s.checks.prepare = None;
        } else {
            let ready = match preparing.rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err(say("hchecks-preview-thread-was-interrupted", &[])))
                }
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(result) = ready {
                s.checks.prepare = None;
                match result {
                    Ok(r) => {
                        s.review = Some(r);
                        s.notice.clear();
                    }
                    Err(e) => s.error = e,
                }
            }
        }
    }
    let Some(pending) = s.checks.pending.as_ref() else {
        return;
    };
    if s.review.as_ref() != Some(&pending.review) {
        s.checks.pending = None;
        return;
    }
    let report = match pending.rx.try_recv() {
        Ok(r) => r,
        Err(mpsc::TryRecvError::Empty) => return,
        Err(mpsc::TryRecvError::Disconnected) => Report {
            passed: false,
            lines: vec![say("hchecks-pre-check-thread-has", &[])],
        },
    };
    let finish = pending.confirm && report.passed;
    s.checks.last = Some((pending.review.clone(), report));
    s.checks.pending = None;
    if finish {
        s.freeze_confirmed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_the_guide_disconnects_only_its_pending_preparation() {
        for trial in [true, false] {
            let (tx, rx) = mpsc::channel();
            let mut checks = Checks {
                prepare: Some(Preparing {
                    key: "same workspace".into(),
                    rx,
                    trial,
                }),
                ..Checks::default()
            };
            // A worker may finish while the map revision is being replaced.
            tx.send(Err("previous revision".into())).unwrap();
            checks.discard_trial();
            assert_eq!(checks.preparing(), !trial);
            assert_eq!(tx.send(Err("late result".into())).is_err(), trial);
        }
    }
}
