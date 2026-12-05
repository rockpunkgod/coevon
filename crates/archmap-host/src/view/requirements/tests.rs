use super::*;
use crate::{host_actions::Operation, task_view, wake::Wake};
use archmap_runtime::{
    Coordinator, Delivery, Plan, StageReview,
    acceptance::{ItemVerdict, Verdict},
    journal::{Event, Journal, Source},
};
use sha2::{Digest, Sha256};
use std::{fs, time::Duration};

struct History {
    root: tempfile::TempDir,
    session: Session,
}

struct TaskLog {
    state: Coordinator,
    journal: Journal,
    seq: u64,
}

impl History {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("map.json"), "{}").unwrap();
        Self {
            root,
            session: Session::new(Wake::channel().2),
        }
    }

    fn read(&mut self) -> Value {
        let root = self.root.path();
        self.session.tasks = task_view::list_in(&root.join("map.json"), root, root);
        assert!(self.session.tasks.as_ref().unwrap().warnings.is_empty());
        view(&self.session)
    }

    fn task(
        &self,
        id: &str,
        requirement: &str,
        version: usize,
        stages: &[&str],
        criteria: usize,
    ) -> TaskLog {
        let root = self.root.path();
        let folder = root.join(id);
        let work = folder.join("work");
        fs::create_dir_all(&work).unwrap();
        let base = "0".repeat(40);
        let metadata = folder.join("v31-worktree.json");
        fs::write(
            &metadata,
            json!({"repo":work, "main":root, "original_map":root.join("map.json"),
            "map":work.join("map.json"), "branch":"fixture", "target":"main", "base":base})
            .to_string(),
        )
        .unwrap();
        let assignment = json!({"role":"internal-role", "provider":"codex", "model":"fixture", "effort":"",
            "reviewer":"independent", "steps":["C2"], "files":[], "depends_on":[], "required_tests":[]});
        let assignments: BTreeMap<_, _> = stages.iter().map(|&id| (id, &assignment)).collect();
        let plan: Plan =
            serde_json::from_value(json!({"task":id, "base":base, "map_revision":"fixture",
            "branch":"main", "assignments":assignments}))
            .unwrap();
        let mut input =
            json!({"prompt":"已确认范围", "reviewer":{"provider":"manual","model":"","effort":""}});
        if criteria > 0 {
            input["acceptance"] = json!(
                (1..=criteria)
                    .map(|n| json!({"key":n.to_string(), "text":format!("条件 {n}")}))
                    .collect::<Vec<_>>()
            );
        }
        let inputs: BTreeMap<_, _> = stages.iter().map(|&id| (id, &input)).collect();
        let config = folder.join("v31-host.json");
        fs::write(
            &config,
            json!({"inputs":inputs, "requirements":[{"requirement":requirement,
            "version":version, "goal":"核对退款", "items":["展示进度"]}],
            "plan_hash":format!("{:x}", Sha256::digest(serde_json::to_vec(&plan).unwrap()))})
            .to_string(),
        )
        .unwrap();
        let mut log = TaskLog {
            state: Coordinator::new(plan).unwrap(),
            journal: Journal::open(&folder.join("v31.sqlite")).unwrap(),
            seq: 0,
        };
        log.event(
            Source::Manual,
            "confirmed",
            json!({
                "inputs":archmap_infra::git::digest_file(&config).unwrap(),
                "worktree":archmap_infra::git::digest_file(&metadata).unwrap()
            }),
        );
        log
    }
}

impl TaskLog {
    fn event(&mut self, source: Source, kind: &str, payload: Value) {
        self.seq = self
            .journal
            .save(
                self.seq,
                &self.state,
                &Event {
                    stage_id: String::new(),
                    role_id: String::new(),
                    agent: String::new(),
                    steps: vec![],
                    source,
                    kind: kind.to_owned(),
                    payload,
                },
            )
            .unwrap();
    }

    fn deliver(&mut self) {
        let stages: Vec<_> = self.state.plan().assignments.keys().cloned().collect();
        for stage in stages {
            self.state.start(&stage).unwrap();
            self.state
                .deliver(
                    &stage,
                    Delivery {
                        content: "snapshot".into(),
                        files: Default::default(),
                        note: "已交付".into(),
                        diff: None,
                        scope_hash: None,
                    },
                )
                .unwrap();
        }
        self.event(Source::Runner, "delivered", Value::Null);
    }

    fn review(&mut self, stage: &str, verdicts: &[Verdict]) {
        let items = verdicts
            .iter()
            .enumerate()
            .map(|(i, &verdict)| ItemVerdict {
                key: (i + 1).to_string(),
                verdict,
                reason: "已核对".into(),
            })
            .collect();
        self.state
            .review(StageReview {
                items,
                stage: stage.into(),
                attempt: self.state.attempt(),
                reviewer: "independent".into(),
                before: "snapshot".into(),
                after: "snapshot".into(),
                tests: Default::default(),
                passed: true,
                evidence: "已审阅交付".into(),
            })
            .unwrap();
        self.event(Source::Manual, "manual_review", Value::Null);
    }

    fn sign(&mut self) {
        self.state.accept("snapshot", &Default::default()).unwrap();
        self.event(Source::Manual, "accepted", Value::Null);
    }
}

#[test]
fn split_tasks_count_latest_round_rows_and_failed_items_precede_human_actions() {
    use Verdict::*;
    let mut h = History::new();
    let mut first = h.task("run-first", "refund", 2, &["build", "design"], 2);
    let mut second = h.task("run-second", "refund", 2, &["build"], 2);
    second.deliver();
    second.review("build", &[Passed, Passed]);
    second.sign();
    second.event(Source::Git, "external_map_applied", Value::Null);
    first.deliver();
    first.review("build", &[Passed, Passed]);
    let pending = h.read();
    assert_eq!(
        pending["items"][0]["status"],
        json!({"state":"waiting","text":"验收这个阶段",
        "tone":"warn","version":2,"passed":2,"total":4})
    );
    first.review("design", &[NotApplicable, Failed]);
    first.event(Source::SelfReport, "review", json!({"passed":true}));
    h.session
        .tasks
        .as_mut()
        .unwrap()
        .refresh_overview("run-first");
    let failed = view(&h.session);
    let row = &failed["items"][0];
    assert_eq!(
        row["status"],
        json!({"state":"failed","text":"有 1 条没通过","tone":"danger",
        "version":2,"passed":3,"total":4})
    );
    assert_eq!(row["tasks"][0]["next"], "看退回的原因，新开一轮");
    assert_eq!(row["tasks"][0]["title"], "按第 2 版派出的任务");
    assert!(row["tasks"][1].get("next").is_none());
    assert_eq!(
        failed["steps"]["C2"],
        json!({"requirement":"refund","state":"failed",
        "text":"有 1 条没通过","tone":"danger","goal":"核对退款"})
    );
    first.state.retry(None).unwrap();
    first.event(Source::Manual, "retry", Value::Null);
    h.session.open_task("run-first");
    let retried = view(&h.session);
    assert_eq!(retried["items"][0]["status"]["state"], "waiting");
    assert_eq!(retried["items"][0]["status"]["passed"], 2);
}

#[test]
fn git_revert_then_a_running_new_version_then_reviewed_merge() {
    let mut h = History::new();
    let mut first = h.task("run-first", "refund", 1, &["build"], 1);
    first.deliver();
    first.review("build", &[Verdict::Passed]);
    first.sign();
    let merged = json!({"target":"main","files":["refund.rs"],"commit":"a".repeat(40)});
    let mut reverted = merged.clone();
    reverted["revert"] = json!("b".repeat(40));
    first.event(Source::SelfReport, "merged", merged.clone());
    assert_eq!(h.read()["items"][0]["status"]["state"], "waiting");
    first.event(Source::Git, "merged", merged.clone());
    first.event(Source::SelfReport, "merge_reverted", reverted.clone());
    assert_eq!(h.read()["items"][0]["status"]["state"], "done");
    first.event(Source::Git, "merge_reverted", reverted);
    for _ in 0..25 {
        first.event(Source::Runner, "activity", Value::Null);
    }
    h.session.open_task("run-first");
    let after_revert = view(&h.session);
    assert_eq!(
        after_revert["items"][0]["status"],
        json!({"state":"reverted",
        "text":"第 1 版已撤回","tone":"neutral","passed":1,"total":1,"version":1})
    );
    assert!(after_revert["items"][0]["tasks"][0].get("next").is_none());

    let mut second = h.task("run-second", "refund", 2, &["build"], 2);
    h.read();
    let s = &mut h.session;
    let card = s.tasks.as_ref().unwrap().card("run-second").unwrap();
    // The real host pool owns this operation until polled. No agent process is needed for Wait.
    s.work
        .start(card, 1, Operation::ExportTask, &s.wake)
        .unwrap();
    let working = view(s);
    assert_eq!(
        working["items"][0]["status"],
        json!({"state":"working","text":"进行中",
        "tone":"accent","passed":0,"total":2,"version":2})
    );
    assert!(working["items"][0]["tasks"][1].get("next").is_none());
    s.work.shutdown(Duration::from_secs(10));
    second.deliver();
    second.review("build", &[Verdict::Passed, Verdict::Passed]);
    second.sign();
    second.event(Source::Git, "merged", merged);
    let finished = h.read();
    assert_eq!(
        finished["items"][0]["status"],
        json!({"state":"done","text":"第 2 版已完成",
        "tone":"success","passed":2,"total":2,"version":2})
    );
    assert_eq!(finished["steps"]["C2"]["state"], "done");
}

#[test]
fn a_revert_without_a_merge_ends_the_task_but_leaves_the_requirement_stopped() {
    let mut h = History::new();
    let mut task = h.task("run-orphan", "refund", 1, &["build"], 1);
    task.deliver();
    task.review("build", &[Verdict::Passed]);
    task.sign();
    task.event(
        Source::Git,
        "merge_reverted",
        json!({"commit":"a".repeat(40), "revert":"b".repeat(40),
            "target":"main", "files":["refund.rs"]}),
    );
    let row = &h.read()["items"][0];
    assert_eq!(row["tasks"][0]["state"], "已撤回");
    assert_eq!(row["status"]["passed"], 1);
    assert_eq!(row["status"]["state"], "stopped");
    let overview = h.session.tasks.as_ref().unwrap()[0]
        .overview
        .as_ref()
        .unwrap();
    assert!(overview.ended);
    assert!(!overview.merged);
    assert!(overview.merge_reverted);
}

#[test]
fn stopped_rounds_and_merge_warnings_keep_their_human_next_step_until_resolved() {
    let mut h = History::new();
    let mut task = h.task("run-returned", "refund", 1, &["build"], 1);
    task.state.stop();
    task.event(Source::Manual, "stopped", Value::Null);
    let waiting = |h: &mut History, text: &str| {
        let row = &h.read()["items"][0];
        assert_eq!(row["status"]["state"], "waiting");
        assert_eq!(row["status"]["text"], text);
        assert_eq!(row["tasks"][0]["next"], text);
    };
    waiting(&mut h, "写清理由，新开一轮");
    task.state.retry(None).unwrap();
    task.deliver();
    task.review("build", &[Verdict::Passed]);
    task.sign();
    let mut outcome = json!({"target":"main", "commit":"a".repeat(40), "files":["refund.rs"]});
    task.event(Source::Git, "committed_only", outcome.clone());
    waiting(&mut h, "处理原因，再审阅一次");
    task.event(Source::Git, "merged_with_warning", outcome.clone());
    task.event(
        Source::Git,
        "revert_refused",
        json!({"reason":"签出已有改动"}),
    );
    waiting(&mut h, "查看合入后发现的异常");
    outcome["revert"] = json!("b".repeat(40));
    task.event(Source::Git, "merge_reverted", outcome);
    let row = &h.read()["items"][0];
    assert_eq!(row["status"]["state"], "reverted");
    assert!(row["tasks"][0].get("next").is_none());
}

#[test]
fn missing_item_history_and_manual_waivers_never_supply_a_pass() {
    let mut h = History::new();
    let mut old = h.task("run-old", "refund", 1, &["build"], 0);
    old.deliver();
    old.review("build", &[]);
    old.sign();
    old.event(Source::Git, "merged", Value::Null);
    assert_eq!(
        h.read()["items"][0]["status"],
        json!({"state":"stopped","text":"第 1 版没有做完",
        "tone":"warn","total":0,"version":1})
    );
    let mut waived = h.task("run-waived", "refund", 2, &["build"], 1);
    waived.deliver();
    waived.review("build", &[Verdict::Unverifiable]);
    waived.event(
        Source::Manual,
        "acceptance_waived",
        json!({"snapshot":"snapshot",
        "waivers":[{"key":"1","reason":"签收时记录了无法核验的原因"}]}),
    );
    waived.sign();
    waived.event(Source::Git, "merged", Value::Null);
    assert_eq!(
        h.read()["items"][0]["status"],
        json!({"state":"stopped","text":"第 2 版没有做完",
        "tone":"warn","passed":0,"total":1,"version":2})
    );
    let _legacy = h.task("run-mixed-old", "refund", 2, &["build"], 0);
    let mixed = h.read();
    assert!(mixed["items"][0]["status"].get("passed").is_none());
    assert_eq!(mixed["items"][0]["status"]["total"], 1);
}

#[test]
fn shared_steps_rank_urgency_then_activity_and_count_distinct_requirements() {
    let mut h = History::new();
    assert!(h.read().get("steps").is_none());
    let turn = |id: &str, session: u64, goal: &str, at: &str| {
        json!({
            "requirement":id, "session":session, "mode":"Business", "user":goal, "model":"fixture",
            "actual":"fixture", "response":"", "failed":false, "completed_at":at,
            "plan":{"goal":goal,"journey":["查看"],"acceptance":["可见"],"work":[
                {"role":"backend","title":"查询","detail":"已确认","targets":["C2","C2","C4"]}]}
        })
    };
    h.session.prefs.chat = serde_json::from_value(json!({"turns":[
        turn("newer", 1, "查库存", "2099-01-01T00:05:00Z"),
        turn("older", 2, "查订单", "2099-01-01T09:00:00+09:00")
    ]}))
    .unwrap();
    let open = h.read();
    assert_eq!(
        open["steps"]["C2"],
        json!({"requirement":"newer","goal":"查库存",
        "state":"open","text":"第 1 版还没派工","tone":"neutral","more":1})
    );
    let _waiting = h.task("run-fix", "refund", 1, &["build", "design"], 1);
    let ranked = h.read();
    assert_eq!(
        ranked["steps"]["C2"],
        json!({"requirement":"refund","goal":"核对退款",
        "state":"waiting","text":"可以启动这个阶段","tone":"warn","more":2})
    );
    assert_eq!(ranked["steps"]["C4"], open["steps"]["C4"]);
}
