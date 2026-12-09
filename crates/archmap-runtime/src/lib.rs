//! Host-side coordinator. Agent messages carry proposals and evidence, never authority.
use archmap_infra::i18n::say;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub mod acceptance;
pub mod journal;
pub mod limits;
pub mod team;
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Assignment {
    pub role: String,
    pub provider: String,
    pub model: String,
    pub effort: String,
    pub steps: BTreeSet<String>,
    pub files: BTreeSet<String>,
    pub depends_on: BTreeSet<String>,
    pub reviewer: String,
    pub required_tests: BTreeSet<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Plan {
    pub task: String,
    pub map_revision: String,
    pub branch: String,
    pub base: String,
    pub assignments: BTreeMap<String, Assignment>,
}
impl Plan {
    pub fn validate(&self) -> Result<(), String> {
        if [&self.task, &self.map_revision, &self.branch, &self.base]
            .iter()
            .any(|s| s.trim().is_empty())
            || self.assignments.is_empty()
        {
            return Err(say("lib-task-baseline-or-implementing", &[]));
        }
        for (id, role) in &self.assignments {
            if [id, &role.role, &role.provider, &role.model, &role.reviewer]
                .iter()
                .any(|v| v.trim().is_empty())
            {
                return Err(say("lib-phase-or-role-settings", &[]));
            }
            if role.reviewer == role.role {
                return Err(say("lib-implementing-role-can-t", &[]));
            }
            if role.files.iter().any(|s| {
                s.is_empty()
                    || s.contains('\\')
                    || s.contains(':')
                    || s.split('/')
                        .any(|c| matches!(c, "" | ".." | ".") || c.eq_ignore_ascii_case(".git"))
            }) {
                return Err(say("lib-dispatch-scope-must-use", &[]));
            }
        }
        let mut resolved = BTreeSet::new();
        while resolved.len() < self.assignments.len() {
            let old = resolved.len();
            for (id, stage) in &self.assignments {
                if stage.depends_on.is_subset(&resolved) {
                    resolved.insert(id.clone());
                }
            }
            if resolved.len() == old {
                return Err(say("lib-phase-dependencies-have-cycle", &[]));
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestResult {
    Passed,
    Failed,
    Unverified,
    Stale,
    NotApplicable,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Delivery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff: Option<run_host::StageDiff>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_hash: Option<String>,
    pub content: String,
    pub files: BTreeSet<String>,
    pub note: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StageReview {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<acceptance::ItemVerdict>,
    pub stage: String,
    pub reviewer: String,
    pub attempt: u64,
    pub before: String,
    pub after: String,
    pub tests: BTreeMap<String, TestResult>,
    pub evidence: String,
    pub passed: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Receipt {
    pub task: String,
    pub attempt: u64,
    pub snapshot: String,
    pub map_revision: String,
    pub plan_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_tree: Option<integration::AcceptedTree>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Coordinator {
    plan: Plan,
    attempt: u64,
    active: Option<String>,
    deliveries: BTreeMap<String, Delivery>,
    reviews: BTreeMap<String, StageReview>,
    stopped: bool,
    receipt: Option<Receipt>,
}
impl Coordinator {
    pub fn new(plan: Plan) -> Result<Self, String> {
        plan.validate()?;
        Ok(Self {
            plan,
            attempt: 1,
            active: None,
            deliveries: BTreeMap::new(),
            reviews: BTreeMap::new(),
            stopped: false,
            receipt: None,
        })
    }
    pub fn deliveries(&self) -> &BTreeMap<String, Delivery> {
        &self.deliveries
    }
    pub fn reviews(&self) -> &BTreeMap<String, StageReview> {
        &self.reviews
    }
    pub fn receipt(&self) -> Option<&Receipt> {
        self.receipt.as_ref()
    }
    pub fn plan(&self) -> &Plan {
        &self.plan
    }
    pub fn attempt(&self) -> u64 {
        self.attempt
    }
    pub fn active(&self) -> Option<&str> {
        self.active.as_deref()
    }
    pub fn stopped(&self) -> bool {
        self.stopped
    }
    pub fn start(&mut self, stage: &str) -> Result<(), String> {
        let a = self
            .plan
            .assignments
            .get(stage)
            .ok_or(say("lib-unknown-phase", &[]))?;
        if self.stopped
            || self.active.is_some()
            || self.deliveries.contains_key(stage)
            || self.receipt.is_some()
        {
            return Err(say("lib-task-isn-t-ready", &[]));
        }
        if a.depends_on
            .iter()
            .any(|id| !self.deliveries.contains_key(id))
        {
            return Err(say("lib-dependency-hasn-t-delivered", &[]));
        }
        self.active = Some(stage.into());
        Ok(())
    }
    pub fn deliver(&mut self, stage: &str, d: Delivery) -> Result<(), String> {
        if self.active() != Some(stage) || d.content.is_empty() || d.note.trim().is_empty() {
            return Err(say("lib-no-matching-active-phase", &[]));
        }
        if !d.files.is_subset(&self.plan.assignments[stage].files) {
            return Err(say("lib-what-was-actually-written", &[]));
        }
        self.deliveries.insert(stage.into(), d);
        self.active = None;
        Ok(())
    }
    pub fn stop(&mut self) {
        self.active = None;
        self.stopped = true;
        self.receipt = None
    }
    pub fn retry(
        &mut self,
        assignments: Option<BTreeMap<String, Assignment>>,
    ) -> Result<(), String> {
        if self.active.is_some() {
            return Err(say("lib-stop-current-writer-first", &[]));
        }
        let mut plan = self.plan.clone();
        if let Some(a) = assignments {
            plan.assignments = a
        }
        plan.validate()?;
        self.plan = plan;
        self.attempt = self.attempt.checked_add(1).ok_or("attempt overflow")?;
        self.stopped = false;
        self.deliveries.clear();
        self.reviews.clear();
        self.receipt = None;
        Ok(())
    }
    pub fn review(&mut self, mut r: StageReview) -> Result<(), String> {
        let role = self
            .plan
            .assignments
            .get(&r.stage)
            .ok_or(say("lib-unknown-phase", &[]))?;
        if self.stopped
            || self.active.is_some()
            || self.deliveries.len() != self.plan.assignments.len()
        {
            return Err(say("lib-all-implementation-handovers-must", &[]));
        }
        if r.attempt != self.attempt
            || r.before.is_empty()
            || r.after != r.before
            || r.reviewer != role.reviewer
            || r.evidence.trim().is_empty()
        {
            return Err(say("lib-review-identity-read-only", &[]));
        }
        if r.items
            .iter()
            .any(|item| item.verdict == acceptance::Verdict::Failed)
        {
            r.passed = false;
        }
        self.receipt = None;
        self.reviews.insert(r.stage.clone(), r);
        Ok(())
    }
    /// The host supplies the final tree identity after rechecking scope and required evidence.
    pub fn accept(
        &mut self,
        final_content: &str,
        actual_files: &BTreeSet<String>,
    ) -> Result<&Receipt, String> {
        if self.stopped
            || self.active.is_some()
            || self.reviews.len() != self.plan.assignments.len()
        {
            return Err(say("lib-reviews-aren-t-all", &[]));
        }
        if actual_files
            .iter()
            .any(|f| !self.plan.assignments.values().any(|a| a.files.contains(f)))
        {
            return Err(say("lib-net-changes-go-outside", &[]));
        }
        for (id, role) in &self.plan.assignments {
            let r = &self.reviews[id];
            if !r.passed
                || r.attempt != self.attempt
                || r.after != final_content
                || role
                    .required_tests
                    .iter()
                    .any(|test| r.tests.get(test) != Some(&TestResult::Passed))
            {
                return Err(say("lib-review-didn-t-pass", &[]));
            }
        }
        use sha2::{Digest, Sha256};
        let plan_sha256 = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&self.plan).map_err(|e| e.to_string())?)
        );
        self.receipt = Some(Receipt {
            task: self.plan.task.clone(),
            attempt: self.attempt,
            snapshot: final_content.into(),
            map_revision: self.plan.map_revision.clone(),
            plan_sha256,
            accepted_tree: None,
        });
        Ok(self.receipt.as_ref().unwrap())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Coordinator {
        let role = Assignment {
            role: "design".into(),
            provider: "gemini".into(),
            model: "frozen".into(),
            effort: "high".into(),
            steps: BTreeSet::from(["A1".into()]),
            files: BTreeSet::from(["ui.rs".into()]),
            depends_on: BTreeSet::new(),
            reviewer: "review".into(),
            required_tests: BTreeSet::from(["gui".into()]),
        };
        Coordinator::new(Plan {
            task: "T".into(),
            map_revision: "map".into(),
            branch: "my-feature".into(),
            base: "base".into(),
            assignments: BTreeMap::from([("D".into(), role)]),
        })
        .unwrap()
    }
    #[test]
    fn design_only_requires_current_independent_review() {
        let mut c = fixture();
        let files = BTreeSet::from(["ui.rs".into()]);
        c.start("D").unwrap();
        assert!(c.start("D").is_err());
        c.deliver(
            "D",
            Delivery {
                diff: None,
                scope_hash: None,
                content: "tree".into(),
                files: files.clone(),
                note: "done".into(),
            },
        )
        .unwrap();
        assert!(c.accept("tree", &files).is_err());
        let mut r = StageReview {
            items: vec![],
            stage: "D".into(),
            reviewer: "design".into(),
            attempt: 1,
            before: "tree".into(),
            after: "tree".into(),
            tests: BTreeMap::new(),
            evidence: "report".into(),
            passed: true,
        };
        assert!(c.review(r.clone()).is_err());
        r.reviewer = "review".into();
        c.review(r.clone()).unwrap();
        assert!(c.accept("tree", &files).is_err());
        r.tests.insert("gui".into(), TestResult::Passed);
        c.review(r.clone()).unwrap();
        assert!(c.accept("modified", &files).is_err());
        assert!(c.accept("tree", &BTreeSet::from(["extra".into()])).is_err());
        let receipt = c.accept("tree", &files).unwrap();
        assert_eq!(receipt.attempt, 1);
        // The digest of this fixture's v3.1 serialized Plan.
        assert_eq!(
            receipt.plan_sha256,
            "50fbb3f0cfa421b706ba06fcd86c59160c5229b78a5dff106bba6daf7d1e94a3"
        );
        c.retry(None).unwrap();
        assert!(c.review(r).is_err());
        assert!(c.accept("tree", &files).is_err());
    }
    #[test]
    fn unknown_and_cyclic_dependencies_refused() {
        let mut p = fixture().plan;
        p.assignments
            .get_mut("D")
            .unwrap()
            .depends_on
            .insert("D".into());
        assert!(p.validate().is_err());
        p.assignments.get_mut("D").unwrap().depends_on = BTreeSet::from(["unknown".into()]);
        assert!(p.validate().is_err());
    }
}
pub mod integration;
pub mod run_host;
