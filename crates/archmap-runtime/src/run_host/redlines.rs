use super::*;
use crate::{
    StageReview,
    TestResult::{self, Failed, NotApplicable, Passed, Stale, Unverified},
};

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
}

impl Redline {
    fn row(kind: RedlineKind, result: TestResult, detail: impl Into<String>) -> Self {
        Self {
            kind,
            stage: None,
            test: None,
            result,
            detail: detail.into(),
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

impl TaskHost {
    /// Read the evidence independently of the final acceptance action.
    pub fn redlines(&self) -> Result<Vec<Redline>, String> {
        use RedlineKind::*;

        let s = self.session()?;
        let terminal = s.journal.merged(&s.state.plan().task)?;
        if let Some(event) = terminal {
            let mut rows = archived(&s.state, &event);
            rows.extend(self.item_redlines(&s.state, None, false));
            return Ok(rows);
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
                workspace.map(|()| "已核对任务工作树、目标分支和原地图".into()),
            ),
            Redline::checked(Scope, self.redline_scope(&s)),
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
                (Failed, "只读验收期间工作树发生变化")
            } else {
                match (review, bound) {
                    (None, _) => (Unverified, "等待独立验收"),
                    (Some(_), false) => (Stale, "验收快照与当前内容不一致"),
                    (Some(_), true) => (Passed, "验收前后的工作树快照一致"),
                }
            };
            rows.push(Redline::row(ReadOnlyReview, read_only.0, read_only.1).stage(stage));
            let business = match (review, bound) {
                (None, _) => (Unverified, "等待业务结论"),
                (Some(_), false) => (Stale, "业务结论对应先前快照"),
                (Some(r), true) if r.passed => (Passed, "独立验收已通过"),
                (Some(_), true) => (Failed, "独立验收已退回"),
            };
            rows.push(Redline::row(BusinessAcceptance, business.0, business.1).stage(stage));
            if assignment.required_tests.is_empty() {
                rows.push(
                    Redline::row(RequiredTest, NotApplicable, "此阶段没有冻结的必需测试")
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
                    "passed" => (Passed, "已核验宿主报告和退出码"),
                    "failed" => (Failed, "必需测试以非零退出码结束"),
                    "stale" => (Stale, "测试报告、命令、轮次或工作树快照已变化"),
                    "running" => (Unverified, "测试正在运行"),
                    "interrupted" => (Unverified, "测试中断，没有完整结果"),
                    "ready" if test.builtin => (Unverified, "将在验收时核对候选地图"),
                    "ready" => (Unverified, "已保存命令，等待执行"),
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
                                (result, "已核对验收绑定的宿主测试报告")
                            } else {
                                (Stale, "验收绑定的快照或测试报告已变化")
                            }
                        }
                        Some((_, Stale)) => (Stale, "既有测试证据已过期"),
                        _ => (Unverified, "缺少宿主测试证据"),
                    },
                };
                let mut row = Redline::row(RequiredTest, result, detail).stage(stage);
                row.test = Some(test.name);
                rows.push(row);
            }
        }
        rows.extend(self.item_redlines(&s.state, Some(&snapshot), accepted_commit));
        if self.session()?.seq != s.seq || self.work.snapshot()? != snapshot {
            return Err("核对期间任务内容已变化，请刷新任务中心。".into());
        }
        Ok(rows)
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
                    (Stale, "验收结论对应先前快照")
                } else {
                    match row.status(state.receipt().is_some()) {
                        ItemStatus::Passed => (Passed, "已通过"),
                        ItemStatus::Failed => (Failed, "有阶段未通过"),
                        ItemStatus::Open => (Unverified, "等待阶段验收结论"),
                        ItemStatus::NeedsReason => (Unverified, "等待人工填写签收理由"),
                        ItemStatus::Waived => (Passed, "已凭人工理由签收"),
                    }
                };
                Redline::row(
                    RedlineKind::BusinessAcceptance,
                    result,
                    format!("第 {} 条：{}。{}", row.item.key, row.item.text, detail),
                )
            })
            .collect()
    }

    fn redline_scope(&self, s: &Session) -> Result<String, String> {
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
            Ok(format!("已核对冻结角色范围和 {} 个净变更", changes.len()))
        } else {
            Err(format!(
                "超出冻结范围：{}",
                outside.into_iter().collect::<Vec<_>>().join("、")
            ))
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
                event.payload["reason"].as_str().unwrap_or("合入后复核异常"),
            )
        } else {
            Redline::row(Workspace, Passed, "最终验收与合入时已核对")
        },
        Redline::row(Scope, Passed, "最终验收与合入时已核对"),
        Redline::row(Anchors, Passed, "最终验收时已核对"),
    ];
    for (stage, assignment) in &state.plan().assignments {
        rows.push(Redline::row(ReadOnlyReview, Passed, "最终验收时已核对").stage(stage));
        rows.push(Redline::row(BusinessAcceptance, Passed, "最终验收时已核对").stage(stage));
        if assignment.required_tests.is_empty() {
            rows.push(
                Redline::row(RequiredTest, NotApplicable, "此阶段没有冻结的必需测试").stage(stage),
            );
        }
        for test in &assignment.required_tests {
            let mut row = Redline::row(RequiredTest, Passed, "最终验收时已核对").stage(stage);
            row.test = Some(test.clone());
            rows.push(row);
        }
    }
    rows
}
