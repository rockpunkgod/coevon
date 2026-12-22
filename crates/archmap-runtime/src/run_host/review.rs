mod required;
use super::*;
use crate::{acceptance::ItemVerdict, StageReview, TestResult};
use archmap_infra::i18n::say;
pub(super) use required::test_readbacks;
pub use required::{RequiredTest, TestCommand};

/// Issued by the host test runner for an actual run, kept outside the task worktree.
/// Report files are verified again when their results are used. Model output is
/// never accepted as a test's exit code or as the identity of the tested tree.
#[derive(Debug)]
pub struct TestEvidence {
    task: String,
    attempt: u64,
    stage: String,
    name: String,
    snapshot: String,
    result: TestResult,
    path: PathBuf,
    hash: String,
}
pub struct TestRun {
    task: String,
    attempt: u64,
    stage: String,
    name: String,
    snapshot: String,
}
impl TestRun {
    pub fn begin(host: &TaskHost, stage: &str, name: &str) -> Result<Self, String> {
        let s = host.state()?;
        if !s
            .plan()
            .assignments
            .get(stage)
            .is_some_and(|a| a.required_tests.contains(name))
        {
            return Err("Test not required for this stage".into());
        }
        Ok(Self {
            task: s.plan().task.clone(),
            attempt: s.attempt(),
            stage: stage.into(),
            name: name.into(),
            snapshot: host.review_snapshot()?,
        })
    }

    pub fn finish(
        self,
        host: &TaskHost,
        exit: std::process::ExitStatus,
        report: &Path,
    ) -> Result<TestEvidence, String> {
        self.seal(host, exit.success(), report)
    }

    fn seal(self, host: &TaskHost, passed: bool, report: &Path) -> Result<TestEvidence, String> {
        let s = host.state()?;
        if self.task != s.plan().task || self.attempt != s.attempt() {
            return Err("Test started on another attempt".into());
        }
        let path = dunce::canonicalize(report).map_err(|e| e.to_string())?;
        if !path.starts_with(&host.folder) || path.starts_with(&host.work.repo) || !path.is_file() {
            return Err("Test output must be under host-owned task storage".into());
        }
        if host.work.snapshot()? != self.snapshot {
            return Err("Content changed during required test".into());
        }
        Ok(TestEvidence {
            task: s.plan().task.clone(),
            attempt: s.attempt(),
            stage: self.stage,
            name: self.name,
            snapshot: self.snapshot,
            result: if passed {
                TestResult::Passed
            } else {
                TestResult::Failed
            },
            hash: git::digest_file(&path)?,
            path,
        })
    }
}
fn tests(
    host: &TaskHost,
    s: &Session,
    id: &str,
    snapshot: &str,
    records: &[TestEvidence],
) -> Result<BTreeMap<String, TestResult>, String> {
    required::recheck_runs(host, s, id, snapshot, records)?;
    let mut out = BTreeMap::new();
    for t in records {
        if t.task != s.state.plan().task
            || t.attempt != s.state.attempt()
            || t.stage != id
            || t.snapshot != snapshot
            || git::digest_file(&t.path)? != t.hash
        {
            return Err("Test evidence is stale or belongs to a different stage".into());
        }
        if out.insert(t.name.clone(), t.result).is_some() {
            return Err("Duplicate test result".into());
        }
    }
    Ok(out)
}

impl TaskHost {
    pub fn review_snapshot(&self) -> Result<String, String> {
        self.check_original()?;
        self.work.snapshot()
    }
    pub fn review(
        &self,
        id: &str,
        tests: &[TestEvidence],
        cancel: &AtomicBool,
    ) -> Result<(), String> {
        agents::require_native_execution()?;
        self.review_with(id, tests, cancel, &mut |c, k, s| self.native(c, k, s))
    }
    pub(super) fn review_with(
        &self,
        id: &str,
        records: &[TestEvidence],
        cancel: &AtomicBool,
        exec: &mut Exec<'_>,
    ) -> Result<(), String> {
        let _lease = tree::lease(&self.folder)?;
        self.check_original()?;
        let mut s = self.session()?;
        let stage = s
            .state
            .plan()
            .assignments
            .get(id)
            .ok_or("Unknown stage")?
            .clone();
        if s.state.stopped
            || s.state.active().is_some()
            || s.state.deliveries.len() != s.state.plan().assignments.len()
        {
            return Err("All implementations must be delivered before review".into());
        }
        let rev = &self.config.inputs[id].reviewer;
        if rev.provider == "manual" {
            return Err("Manual review required".into());
        }
        let reviewer = provider(&rev.provider)?;
        let before = self.work.snapshot()?;
        let checked = tests(self, &s, id, &before, records)?;
        let material = if reviewer.material_review() {
            let tree = self.work.tree_object()?;
            let (bytes, cut) =
                self.work
                    .diff_scope(&self.work.base, &tree, Some(&stage.files), 96 * 1024)?;
            if cut {
                return Err(say("review-phase-s-changes-for", &[]));
            }
            let map: Value =
                serde_json::from_slice(&fs::read(&self.work.map).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            let objects = map["stages"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
                .chain(map["modules"].as_array().into_iter().flatten())
                .filter(|n| n["id"].as_str().is_some_and(|id| stage.steps.contains(id)))
                .collect::<Vec<_>>();
            let external = if stage.files.contains(archmap_infra::worktree::EXTERNAL_MAP) {
                self.work.external_diff()?
            } else {
                None
            };
            if external.as_ref().is_some_and(|e| e.truncated) {
                return Err(say("review-external-map-s-differences", &[]));
            }
            Some(
                json!({"external_map_diff":external.as_ref().map(|e|&e.diff),"kind":"material_only","files":stage.files,"business_objects":objects,"diff":String::from_utf8_lossy(&bytes),"tree":tree,"instructions":"Only the supplied evidence is available. Return a failed verdict when it is insufficient."}),
            )
        } else {
            None
        };
        let mut prompt=format!("Read-only independent review. Evaluate every frozen step and the stage as a whole. Return one JSON object with passed (boolean), reason (nonempty string) and steps (one object per required step containing id, passed, reason).\n{}",json!({
            "material":material,"stage":id,"goal":self.config.inputs[id].prompt,"steps":stage.steps,"snapshot":before,
            "delivery":s.state.deliveries[id].note,"required_tests":stage.required_tests,"host_results":checked,
        }));
        let frozen = &self.config.inputs[id].acceptance;
        if !frozen.is_empty() {
            prompt.push_str(&format!("\nAlso return an items array with one entry per frozen acceptance criterion. Copy its key exactly, choose a verdict (passed, failed, not_applicable or unverifiable), and give a nonempty reason based on independent evidence.\n{}", json!(frozen)));
        }
        let actor = (&*stage.reviewer, &*rev.provider);
        s.log(
            id,
            actor,
            Source::Runner,
            "review_requested",
            json!({"snapshot":before}),
        )?;
        let action = (|| {
            let limits = self.stage_limits(&s, id)?;
            let raw = metering::invoke(
                &mut s,
                id,
                actor,
                Call {
                    provider: reviewer,
                    model: &rev.model,
                    effort: &rev.effort,
                    access: Access::ReadOnly,
                    prompt: &prompt,
                },
                cancel,
                limits,
                exec,
            )?;
            self.check_original()?;
            let after = self.work.snapshot()?;
            if before != after {
                return Err("Content changed during read-only review".into());
            }
            let response: Value = serde_json::from_str(raw.trim())
                .map_err(|_| "Expected a structured review with evidence")?;
            let mut passed = response["passed"].as_bool().ok_or("Missing verdict")?
                && (!self.config.inputs[id].map_check
                    || checked.get(MAP_CHECK) == Some(&TestResult::Passed));
            reason(&response["reason"])?;
            let mut seen = BTreeSet::new();
            for item in response["steps"]
                .as_array()
                .ok_or("Missing per-step review")?
            {
                let step = item["id"].as_str().ok_or("Missing step ID")?;
                if !seen.insert(step.to_string()) {
                    return Err("Duplicate step".into());
                }
                passed &= item["passed"].as_bool().ok_or("Missing step verdict")?;
                reason(&item["reason"])?;
            }
            if seen != stage.steps {
                return Err("Review does not cover exactly the frozen steps".into());
            }
            let items: Vec<ItemVerdict> = if frozen.is_empty() {
                Vec::new()
            } else {
                let items = serde_json::from_value::<Vec<ItemVerdict>>(response["items"].clone())
                    .map_err(|_| say("review-give-valid-verdict-reason", &[]))?;
                acceptance::check_items(frozen, &items)?;
                items
            };
            s.state.review(StageReview {
                items,
                stage: id.into(),
                reviewer: stage.reviewer.clone(),
                attempt: s.state.attempt(),
                before,
                after,
                tests: checked,
                evidence: bound_evidence(&raw, records),
                passed,
            })?;
            let passed = s.state.reviews()[id].passed;
            s.log(
                id,
                actor,
                Source::Runner,
                "reviewed",
                json!({"passed":passed}),
            )
        })();
        if let Err(e) = &action {
            // Preserve the failed review and invalidate prior acceptance even if an
            // external client changed files before returning an error.
            s.state.stop();
            s.log(
                id,
                actor,
                Source::Runner,
                "review_interrupted",
                json!({"reason":e}),
            )?;
        }
        action
    }
    pub fn manual_review(
        &self,
        id: &str,
        viewed_snapshot: &str,
        comment: &str,
        passed: bool,
        records: &[TestEvidence],
    ) -> Result<(), String> {
        self.manual_review_items(id, viewed_snapshot, comment, passed, records, &[])
    }
    pub fn manual_review_items(
        &self,
        id: &str,
        viewed_snapshot: &str,
        comment: &str,
        passed: bool,
        records: &[TestEvidence],
        items: &[ItemVerdict],
    ) -> Result<(), String> {
        let _lease = tree::lease(&self.folder)?;
        let current = self.review_snapshot()?;
        if current != viewed_snapshot {
            return Err("Reviewed content changed before confirmation".into());
        }
        let mut s = self.session()?;
        let stage = s
            .state
            .plan()
            .assignments
            .get(id)
            .ok_or("Unknown stage")?
            .clone();
        if self.config.inputs[id].reviewer.provider != "manual" {
            return Err("This stage requires the configured independent reviewer".into());
        }
        acceptance::check_items(&self.config.inputs[id].acceptance, items)?;
        let checked = tests(self, &s, id, &current, records)?;
        let passed = passed
            && (!self.config.inputs[id].map_check
                || checked.get(MAP_CHECK) == Some(&TestResult::Passed));
        s.state.review(StageReview {
            items: items.to_vec(),
            stage: id.into(),
            reviewer: stage.reviewer.clone(),
            attempt: s.state.attempt(),
            before: current.clone(),
            after: current,
            tests: checked,
            evidence: bound_evidence(comment, records),
            passed,
        })?;
        let passed = s.state.reviews()[id].passed;
        s.log(
            id,
            (&stage.reviewer, "manual"),
            Source::Manual,
            "reviewed",
            json!({"passed":passed}),
        )
    }
}

fn reason(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "Missing review reason".into())
}

fn bound_evidence(review: &str, records: &[TestEvidence]) -> String {
    json!({"delivery":review,"artifacts":records.iter().map(|r|json!({"name":r.name,"path":r.path,"digest":r.hash})).collect::<Vec<_>>()}).to_string()
}
pub(super) fn recheck_artifacts(folder: &Path, repo: &Path, r: &StageReview) -> Result<(), String> {
    let e: Value = serde_json::from_str(&r.evidence).map_err(|_| "Invalid evidence bindings")?;
    let mut seen = BTreeSet::new();
    for artifact in e["artifacts"].as_array().ok_or("Missing artifact list")? {
        let name = artifact["name"].as_str().ok_or("Invalid artifact name")?;
        if !seen.insert(name) || !artifact_matches(folder, repo, artifact)? {
            return Err("Test artifact no longer matches reviewed evidence".into());
        }
    }
    if seen != r.tests.keys().map(|s| s.as_str()).collect() {
        return Err("Test binding mismatch".into());
    }
    Ok(())
}

pub(super) fn recheck_artifact(folder: &Path, repo: &Path, r: &StageReview, name: &str) -> bool {
    let Ok(e) = serde_json::from_str::<Value>(&r.evidence) else {
        return false;
    };
    let mut matches = e["artifacts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|artifact| artifact["name"] == name);
    let Some(artifact) = matches.next().filter(|_| matches.next().is_none()) else {
        return false;
    };
    artifact_matches(folder, repo, artifact).unwrap_or(false)
}

fn artifact_matches(folder: &Path, repo: &Path, artifact: &Value) -> Result<bool, String> {
    let p = dunce::canonicalize(artifact["path"].as_str().ok_or("Invalid artifact path")?)
        .map_err(|e| e.to_string())?;
    Ok(p.starts_with(folder)
        && !p.starts_with(repo)
        && Some(git::digest_file(&p)?.as_str()) == artifact["digest"].as_str())
}
