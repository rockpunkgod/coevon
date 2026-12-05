//! What a task can do now, by the same rules the coordinator enforces.
//!
//! The page offers only actions the host will accept, and says why the others must wait.
use archmap_infra::i18n::say;
use archmap_runtime::{Delivery, Plan, StageReview};
use std::collections::BTreeMap;

pub struct Facts<'a> {
    pub plan: &'a Plan,
    pub deliveries: &'a BTreeMap<String, Delivery>,
    pub reviews: &'a BTreeMap<String, StageReview>,
    /// This process is running an operation for the task.
    pub running: bool,
    /// The journal says a stage is active. Without `running`, its host is gone.
    pub active: bool,
    pub stopped: bool,
    pub receipt: bool,
    pub merged: Option<&'a str>,
    pub unmerged: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    Wait,
    Recover,
    Start(String),
    Review(String),
    /// Work was returned or stopped, and only a new round can continue.
    Rework,
    Accept,
    Merge,
    /// An accepted task did not reach its target branch.
    Resolve,
    /// Merged, but the check afterwards found a problem.
    Inspect,
    Done,
}

impl Next {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Wait => "wait",
            Self::Recover => "recover",
            Self::Start(_) => "start",
            Self::Review(_) => "review",
            Self::Rework => "rework",
            Self::Accept => "accept",
            Self::Merge => "merge",
            Self::Resolve => "resolve",
            Self::Inspect => "inspect",
            Self::Done => "done",
        }
    }
}

impl Facts<'_> {
    pub fn can_start(&self, stage: &str) -> Result<(), String> {
        if self.receipt {
            Err(say("next-round-has-already-passed", &[]))
        } else if self.deliveries.contains_key(stage) {
            Err(say("next-phase-has-already-delivered", &[]))
        } else if self.active {
            Err(say("next-run-didn-t-end", &[]))
        } else if self.stopped {
            Err(say("next-task-has-stopped-start", &[]))
        } else if self.plan.assignments.get(stage).is_none_or(|a| {
            a.depends_on
                .iter()
                .any(|id| !self.deliveries.contains_key(id))
        }) {
            Err(say("next-finish-phase-depends-on", &[]))
        } else {
            Ok(())
        }
    }

    pub fn can_review(&self) -> Result<(), String> {
        if self.receipt {
            Err(say("next-round-has-already-passed", &[]))
        } else if self.active {
            Err(say("next-run-didn-t-end", &[]))
        } else if self.stopped {
            Err(say("next-task-has-stopped-start", &[]))
        } else if self.deliveries.len() != self.plan.assignments.len() {
            Err(say("next-can-be-reviewed-once", &[]))
        } else {
            Ok(())
        }
    }

    /// Stages in an order that respects their dependencies.
    pub fn order(&self) -> Vec<&str> {
        let mut order: Vec<&str> = Vec::new();
        let all = &self.plan.assignments;
        while order.len() < all.len() {
            let ready = all.iter().find(|(id, stage)| {
                !order.contains(&id.as_str())
                    && stage
                        .depends_on
                        .iter()
                        .all(|dep| order.contains(&dep.as_str()) || !all.contains_key(dep))
            });
            // A cycle cannot pass plan validation. Showing every stage still beats looping.
            let Some((id, _)) =
                ready.or_else(|| all.iter().find(|(id, _)| !order.contains(&id.as_str())))
            else {
                break;
            };
            order.push(id);
        }
        order
    }

    pub fn next(&self) -> Next {
        if self.running {
            return Next::Wait;
        }
        match self.merged {
            Some("merged_with_warning") => return Next::Inspect,
            Some(_) => return Next::Done,
            None => {}
        }
        if self.receipt {
            return if self.unmerged.is_some() {
                Next::Resolve
            } else {
                Next::Merge
            };
        }
        if self.active {
            return Next::Recover;
        }
        if self.stopped || self.reviews.values().any(|review| !review.passed) {
            return Next::Rework;
        }
        let order = self.order();
        if let Some(stage) = order.iter().find(|stage| self.can_start(stage).is_ok()) {
            return Next::Start((*stage).to_owned());
        }
        match order
            .iter()
            .find(|stage| !self.reviews.contains_key(**stage))
        {
            Some(stage) => Next::Review((*stage).to_owned()),
            None => Next::Accept,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use archmap_runtime::{Assignment, Coordinator};
    use std::collections::BTreeSet;

    fn set(values: &[&str]) -> BTreeSet<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }
    fn coordinator() -> Coordinator {
        let stage = |step: &str, file: &str, depends_on: &[&str]| Assignment {
            role: "implementation".into(),
            provider: "codex".into(),
            model: "fixture".into(),
            effort: String::new(),
            steps: set(&[step]),
            files: set(&[file]),
            depends_on: set(depends_on),
            reviewer: "audit".into(),
            required_tests: BTreeSet::new(),
        };
        // Alphabetical order would start the dependent stage first.
        let assignments = BTreeMap::from([
            ("a-view".to_owned(), stage("B1", "view.rs", &["z-core"])),
            ("z-core".to_owned(), stage("A1", "core.rs", &[])),
        ]);
        let plan: Plan = serde_json::from_value(serde_json::json!({
            "task": "run-fixture",
            "map_revision": "r1",
            "branch": "archmap/run-fixture",
            "base": "b1",
            "assignments": assignments,
        }))
        .unwrap();
        Coordinator::new(plan).unwrap()
    }
    fn deliver(state: &mut Coordinator, stage: &str, file: &str) {
        state.start(stage).unwrap();
        state
            .deliver(
                stage,
                Delivery {
                    diff: None,
                    scope_hash: None,
                    content: "snapshot".into(),
                    files: set(&[file]),
                    note: "done".into(),
                },
            )
            .unwrap();
    }
    fn review(state: &Coordinator, stage: &str, passed: bool) -> StageReview {
        StageReview {
            items: vec![],
            stage: stage.into(),
            reviewer: "audit".into(),
            attempt: state.attempt(),
            before: "snapshot".into(),
            after: "snapshot".into(),
            tests: Default::default(),
            evidence: "checked".into(),
            passed,
        }
    }
    fn facts(state: &Coordinator) -> Facts<'_> {
        Facts {
            plan: state.plan(),
            deliveries: state.deliveries(),
            reviews: state.reviews(),
            running: false,
            active: state.active().is_some(),
            stopped: state.stopped(),
            receipt: state.receipt().is_some(),
            merged: None,
            unmerged: None,
        }
    }
    /// The page and the coordinator must agree on every stage in every state.
    fn agrees(state: &Coordinator) {
        for stage in state.plan().assignments.keys() {
            assert_eq!(
                facts(state).can_start(stage).is_ok(),
                state.clone().start(stage).is_ok(),
                "start {stage}"
            );
            assert_eq!(
                facts(state).can_review().is_ok(),
                state.clone().review(review(state, stage, true)).is_ok(),
                "review {stage}"
            );
        }
    }

    #[test]
    fn suggested_actions_are_the_ones_the_coordinator_accepts() {
        let mut state = coordinator();
        agrees(&state);
        assert_eq!(facts(&state).order(), ["z-core", "a-view"]);
        assert_eq!(facts(&state).next(), Next::Start("z-core".into()));

        let mut lost = state.clone();
        lost.start("z-core").unwrap();
        agrees(&lost);
        assert_eq!(facts(&lost).next(), Next::Recover);
        lost.stop();
        agrees(&lost);
        assert_eq!(facts(&lost).next(), Next::Rework);
        lost.retry(None).unwrap();
        agrees(&lost);
        assert_eq!(facts(&lost).next(), Next::Start("z-core".into()));

        deliver(&mut state, "z-core", "core.rs");
        agrees(&state);
        assert_eq!(facts(&state).next(), Next::Start("a-view".into()));
        deliver(&mut state, "a-view", "view.rs");
        agrees(&state);
        assert_eq!(facts(&state).next(), Next::Review("z-core".into()));

        let mut returned = state.clone();
        let rejected = review(&returned, "z-core", false);
        returned.review(rejected).unwrap();
        assert_eq!(facts(&returned).next(), Next::Rework);

        for stage in ["z-core", "a-view"] {
            let passed = review(&state, stage, true);
            state.review(passed).unwrap();
        }
        assert_eq!(facts(&state).next(), Next::Accept);
    }

    #[test]
    fn accepted_work_waits_for_the_user_until_it_is_merged() {
        let state = coordinator();
        let mut view = facts(&state);
        view.receipt = true;
        assert_eq!(view.next(), Next::Merge);
        view.unmerged = Some("merge_refused");
        assert_eq!(view.next(), Next::Resolve);
        view.merged = Some("merged_with_warning");
        assert_eq!(view.next(), Next::Inspect);
        view.merged = Some("merged");
        assert_eq!(view.next(), Next::Done);
        view.running = true;
        assert_eq!(view.next(), Next::Wait);
    }
}
