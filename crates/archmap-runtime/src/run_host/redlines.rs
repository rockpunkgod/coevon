use super::*;
use crate::{
    StageReview,
    TestResult::{self, Failed, NotApplicable, Passed, Stale, Unverified},
};
use archmap_infra::i18n::say;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RedlineKind {
    Workspace,
    Scope,
    ReadOnlyReview,
    Anchors,
    BusinessAcceptance,
    RequiredTest,
}

#[derive(Debug, Serialize)]
pub struct Redline {
    pub kind: RedlineKind,
    pub stage: Option<String>,
    pub test: Option<String>,
    pub result: TestResult,
    pub detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outside: Vec<String>,
}

impl Redline {
    fn row(kind: RedlineKind, result: TestResult, detail: impl Into<String>) -> Self {
        Self {
            kind,
            stage: None,
            test: None,
            result,
            detail: detail.into(),
            outside: Vec::new(),
        }
    }

    fn stage(mut self, stage: &str) -> Self {
        self.stage = Some(stage.into());
        self
    }

    fn checked(kind: RedlineKind, check: Result<String, String>) -> Self {
        match check {
            Ok(detail) => Self::row(kind, Passed, detail),
            Err(reason) => Self::row(kind, Failed, reason),
        }
    }
}

/// Read-only display evidence, never permission to accept a candidate.
pub struct RedlineReadback {
    pub journal_revision: u64,
    /// Absent for archived checks, which do not describe a live worktree.
    pub snapshot: Option<String>,
    pub rows: Vec<Redline>,
}

impl TaskHost {
    /// Read the evidence independently of the final acceptance action.
    pub fn redlines(&self) -> Result<Vec<Redline>, String> {
        self.redline_readback().map(|readback| readback.rows)
    }

    pub fn redline_readback(&self) -> Result<RedlineReadback, String> {
        use RedlineKind::*;

        let s = self.session()?;
        let terminal = s.journal.merged(&s.state.plan().task)?;
        if let Some(event) = terminal {
            let mut rows = archived(&s.state, &event);
            rows.extend(self.item_redlines(&s.state, None, false));
            return Ok(RedlineReadback {
                journal_revision: s.seq,
                snapshot: None,
                rows,
            });
        }
        let snapshot = self.work.snapshot()?;
        let accepted_commit = s.state.receipt().is_some_and(|receipt| {
            receipt.snapshot != snapshot
                && receipt
                    .accepted_tree
                    .as_ref()
                    .is_some_and(|proof| proof.matches_commit(&self.work).unwrap_or(false))
        });
        let workspace = if accepted_commit {
            self.check_map()
                .and_then(|_| s.state.prepare(&self.work).map(|_| ()))
        } else {
            self.check_original()
        };
        let mut rows = vec![
            Redline::checked(
                Workspace,
                workspace.map(|()| say("redlines-checked-task-worktree-target", &[])),
            ),
            self.redline_scope(&s)
                .unwrap_or_else(|error| Redline::row(Scope, Failed, error)),
            Redline::checked(Anchors, self.verify_map()),
        ];
        for (stage, assignment) in &s.state.plan().assignments {
            let review = s.state.reviews().get(stage);
            let bound = review_identity(&s.state, review, &snapshot, accepted_commit);
            let interrupted = s.journal.latest_host_stage_payload(
                &s.state.plan().task,
                s.state.attempt(),
                stage,
                "runner",
                "review_interrupted",
            )?;
            let read_only = if interrupted.as_ref().is_some_and(|payload| {
                payload["reason"] == "Content changed during read-only review"
            }) {
                (Failed, say("redlines-worktree-changed-during-read", &[]))
            } else {
                match (review, bound) {
                    (None, _) => (
                        Unverified,
                        say("redlines-waiting-for-independent-review", &[]),
                    ),
                    (Some(_), false) => (Stale, say("redlines-review-snapshot-doesn-t", &[])),
                    (Some(_), true) => {
                        (Passed, say("redlines-worktree-snapshots-before-after", &[]))
                    }
                }
            };
            rows.push(Redline::row(ReadOnlyReview, read_only.0, read_only.1).stage(stage));
            let business = match (review, bound) {
                (None, _) => (
                    Unverified,
                    say("redlines-waiting-for-business-verdict", &[]),
                ),
                (Some(_), false) => (Stale, say("redlines-business-verdict-for-earlier", &[])),
                (Some(r), true) if r.passed => {
                    (Passed, say("redlines-independent-review-passed", &[]))
                }
                (Some(_), true) => (Failed, say("redlines-independent-review-sent-back", &[])),
            };
            rows.push(Redline::row(BusinessAcceptance, business.0, business.1).stage(stage));
            if assignment.required_tests.is_empty() {
                rows.push(
                    Redline::row(
                        RequiredTest,
                        NotApplicable,
                        say("redlines-phase-has-no-frozen", &[]),
                    )
                    .stage(stage),
                );
                continue;
            }
            let test_snapshot = if accepted_commit {
                &s.state
                    .receipt()
                    .expect("accepted commit requires a receipt")
                    .snapshot
            } else {
                &snapshot
            };
            for test in review::test_readbacks(self, &s, stage, test_snapshot)? {
                let (result, detail) = match test.status.as_str() {
                    "passed" => (Passed, say("redlines-checked-host-s-report", &[])),
                    "failed" => (Failed, say("redlines-required-test-ended-with", &[])),
                    "stale" => (Stale, say("redlines-test-report-command-round", &[])),
                    "running" => (Unverified, say("redlines-test-running", &[])),
                    "interrupted" => (
                        Unverified,
                        say("redlines-test-was-interrupted-without", &[]),
                    ),
                    "ready" if test.builtin => {
                        (Unverified, say("redlines-candidate-map-will-be", &[]))
                    }
                    "ready" => (Unverified, say("redlines-command-saved-waiting-run", &[])),
                    _ => match review.and_then(|r| r.tests.get(&test.name).map(|v| (r, *v))) {
                        Some((r, result @ (Passed | Failed))) => {
                            if bound
                                && review::recheck_artifact(
                                    &self.folder,
                                    &self.work.repo,
                                    r,
                                    &test.name,
                                )
                            {
                                (result, say("redlines-checked-host-test-report", &[]))
                            } else {
                                (Stale, say("redlines-snapshot-or-test-report", &[]))
                            }
                        }
                        Some((_, Stale)) => {
                            (Stale, say("redlines-existing-test-evidence-has", &[]))
                        }
                        _ => (Unverified, say("redlines-host-test-evidence-missing", &[])),
                    },
                };
                let mut row = Redline::row(RequiredTest, result, detail).stage(stage);
                row.test = Some(test.name);
                rows.push(row);
            }
        }
        rows.extend(self.item_redlines(&s.state, Some(&snapshot), accepted_commit));
        if self.session()?.seq != s.seq || self.work.snapshot()? != snapshot {
            return Err(say("redlines-task-s-content-changed", &[]));
        }
        Ok(RedlineReadback {
            journal_revision: s.seq,
            snapshot: Some(snapshot),
            rows,
        })
    }

    fn item_redlines(
        &self,
        state: &Coordinator,
        snapshot: Option<&str>,
        accepted_commit: bool,
    ) -> Vec<Redline> {
        use acceptance::ItemStatus;
        acceptance::rows(&self.config.inputs, state.reviews())
            .into_iter()
            .map(|row| {
                let stale = snapshot.is_some_and(|snapshot| {
                    row.stages.iter().any(|(id, item)| {
                        item.is_some()
                            && !review_identity(
                                state,
                                state.reviews().get(*id),
                                snapshot,
                                accepted_commit,
                            )
                    })
                });
                let (result, detail) = if stale {
                    (Stale, say("redlines-review-verdict-for-earlier", &[]))
                } else {
                    match row.status(state.receipt().is_some()) {
                        ItemStatus::Passed => (Passed, say("tasks-passed-3", &[])),
                        ItemStatus::Failed => (Failed, say("redlines-phase-didn-t-pass", &[])),
                        ItemStatus::Open => {
                            (Unverified, say("redlines-waiting-for-phases-review", &[]))
                        }
                        ItemStatus::NeedsReason => {
                            (Unverified, say("redlines-waiting-for-sign-off", &[]))
                        }
                        ItemStatus::Waived => (Passed, say("redlines-signed-off-with-reason", &[])),
                    }
                };
                Redline::row(
                    RedlineKind::BusinessAcceptance,
                    result,
                    say(
                        "redlines-item",
                        &[
                            ("key", &row.item.key),
                            ("text", &row.item.text),
                            ("detail", &detail),
                        ],
                    ),
                )
            })
            .collect()
    }

    fn redline_scope(&self, s: &Session) -> Result<Redline, String> {
        let plan = s.state.plan();
        plan.validate()?;
        let changes = self.final_changes()?;
        let mut outside = changes
            .iter()
            .filter(|file| !plan.assignments.values().any(|a| a.files.contains(*file)))
            .cloned()
            .collect::<BTreeSet<_>>();
        for (stage, assignment) in &plan.assignments {
            if let Some(payload) = s.journal.latest_host_stage_payload(
                &plan.task,
                s.state.attempt(),
                stage,
                "git",
                "stage_changes",
            )? {
                outside.extend(
                    payload["files"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .filter(|file| !assignment.files.contains(*file))
                        .map(str::to_owned),
                );
            }
        }
        if outside.is_empty() {
            Ok(Redline::row(
                RedlineKind::Scope,
                Passed,
                say(
                    "redlines-checked-frozen-role-scope",
                    &[("changes_count", &changes.len())],
                ),
            ))
        } else {
            let outside = outside.into_iter().collect::<Vec<_>>();
            let mut row = Redline::row(
                RedlineKind::Scope,
                Failed,
                say(
                    "redlines-outside-frozen-scope",
                    &[("into_iter", &outside.join(&say("list-sep", &[])))],
                ),
            );
            row.outside = outside;
            Ok(row)
        }
    }
}

fn review_identity(
    state: &Coordinator,
    review: Option<&StageReview>,
    snapshot: &str,
    accepted_commit: bool,
) -> bool {
    review.is_some_and(|r| {
        r.attempt == state.attempt()
            && r.before == r.after
            && (r.after == snapshot
                || accepted_commit
                    && state
                        .receipt()
                        .is_some_and(|receipt| receipt.snapshot == r.after))
    })
}

fn archived(state: &Coordinator, event: &Event) -> Vec<Redline> {
    use RedlineKind::*;
    let mut rows = vec![
        if event.kind == "merged_with_warning" {
            Redline::row(
                Workspace,
                Failed,
                event.payload["reason"]
                    .as_str()
                    .unwrap_or(&say("redlines-problem-found-in-check", &[])),
            )
        } else {
            Redline::row(
                Workspace,
                Passed,
                say("redlines-checked-at-final-review", &[]),
            )
        },
        Redline::row(Scope, Passed, say("redlines-checked-at-final-review", &[])),
        Redline::row(
            Anchors,
            Passed,
            say("redlines-checked-at-final-review-2", &[]),
        ),
    ];
    for (stage, assignment) in &state.plan().assignments {
        rows.push(
            Redline::row(
                ReadOnlyReview,
                Passed,
                say("redlines-checked-at-final-review-2", &[]),
            )
            .stage(stage),
        );
        rows.push(
            Redline::row(
                BusinessAcceptance,
                Passed,
                say("redlines-checked-at-final-review-2", &[]),
            )
            .stage(stage),
        );
        if assignment.required_tests.is_empty() {
            rows.push(
                Redline::row(
                    RequiredTest,
                    NotApplicable,
                    say("redlines-phase-has-no-frozen", &[]),
                )
                .stage(stage),
            );
        }
        for test in &assignment.required_tests {
            let mut row = Redline::row(
                RequiredTest,
                Passed,
                say("redlines-checked-at-final-review-2", &[]),
            )
            .stage(stage);
            row.test = Some(test.clone());
            rows.push(row);
        }
    }
    rows
}
