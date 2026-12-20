mod acceptance_items;
mod external;
mod metering;
mod required;
mod revert;
mod samples;
mod worktask_cli;
use super::*;
use std::process::Command;

fn git_cmd(p: &Path, args: &[&str]) {
    git::run(p, args).unwrap();
}

fn assert_revert_message(h: &TaskHost, prepared: &RevertPreparation, merged: &str) {
    let committed = git::text(&h.work.main, &["log", "-1", "--format=%B"]).unwrap();
    assert_eq!(json!(prepared)["message"], committed);
    assert!(!committed.contains(merged));
}

#[test]
fn frozen_config_roundtrips_with_and_without_requirement_origins() {
    let old = json!({"inputs": {}, "plan_hash": "unchanged"});
    let mut config: Config = serde_json::from_value(old.clone()).unwrap();
    assert!(config.requirements.is_empty());
    assert_eq!(serde_json::to_value(&config).unwrap(), old);
    let origin = RequirementOrigin {
        requirement: "stable".into(),
        version: 2,
        goal: "查订单".into(),
        items: vec!["查状态".into()],
    };
    config.requirements.push(origin.clone());
    let saved = serde_json::to_vec(&config).unwrap();
    let restored: Config = serde_json::from_slice(&saved).unwrap();
    assert_eq!(restored.requirements, [origin]);
    assert_eq!(restored.plan_hash, config.plan_hash);
}

fn fixture() -> (tempfile::TempDir, TaskHost) {
    fixture_with(|_, _| {})
}

fn fixture_with(
    configure: impl FnOnce(&mut Plan, &mut BTreeMap<String, StageInput>),
) -> (tempfile::TempDir, TaskHost) {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("project");
    let storage = tmp.path().join("runs");
    fs::create_dir_all(repo.join("docs")).unwrap();
    fs::create_dir(&storage).unwrap();
    let map = repo.join("docs/arch-map.json");
    fs::write(&map,r#"{"schema":2,"project":"Fixture","stages":[{"id":"A","name":"Fixture","nodes":[{"id":"A1","title":"Fixture","what":"Read fixture","code":["docs/arch-map.json"]}]}]}"#).unwrap();
    git_cmd(&repo, &["init", "-q", "-b", "test-target"]);
    git_cmd(&repo, &["add", "docs/arch-map.json"]);
    git_cmd(
        &repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    let w = Worktree::create(&repo, &map, &storage).unwrap();
    let mut plan = Plan {
        task: w
            .repo
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .into(),
        map_revision: map_edit::revision(&map, &fs::read(&map).unwrap()).unwrap(),
        base: w.base.clone(),
        branch: w.target.clone(),
        assignments: BTreeMap::from([(
            "build".into(),
            Assignment {
                role: "implementation".into(),
                provider: "codex".into(),
                model: "frozen-model".into(),
                effort: "high".into(),
                steps: BTreeSet::from(["A1".into()]),
                files: BTreeSet::from(["delivery.txt".into()]),
                depends_on: BTreeSet::new(),
                reviewer: "audit".into(),
                required_tests: BTreeSet::from(["smoke".into()]),
            },
        )]),
    };
    let mut inputs = BTreeMap::from([(
        "build".into(),
        StageInput {
            trial_goal: None,
            map_work: None,
            map_check: false,
            limits: RunLimits::default(),
            acceptance: vec![],
            prompt: "feature".into(),
            reviewer: Reviewer {
                provider: "claude".into(),
                model: "frozen-reviewer".into(),
                effort: "medium".into(),
            },
        },
    )]);
    configure(&mut plan, &mut inputs);
    (tmp, TaskHost::initialize(w, plan, inputs).unwrap())
}

fn delivery(host: &TaskHost, write_file: &str) -> Result<(), String> {
    host.implement_with("build", &AtomicBool::new(false), &mut |call, _, sink| {
        assert_eq!(call.provider, Provider::Codex);
        assert_eq!(call.access, Access::WorkspaceWrite);
        assert!(call.prompt.contains("allowed_files"));
        // A separate, deterministic client process writes its delivery in the task
        // checkout; only its observed exit and the new Git evidence are used.
        let status = Command::new("git")
            .current_dir(&host.work.repo)
            .args([
                "show",
                &format!("--output={write_file}"),
                "HEAD:docs/arch-map.json",
            ])
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("fixture CLI failed".into());
        }
        sink(AgentEvent::Model("fixture".into()));
        Ok("Wrote one visible file".into())
    })
}
fn verdict() -> String {
    r#"{"passed":true,"reason":"reviewed the artifact","steps":[{"id":"A1","passed":true,"reason":"observed fixture output"}]}"#.into()
}

#[test]
fn fake_cli_delivery_and_readonly_review_require_matching_test_receipts() {
    complete_host(false);
}
#[test]
fn ide_commit_can_use_the_same_verified_receipt() {
    complete_host(true);
}
fn complete_host(manual_commit: bool) {
    let (_tmp, h) = fixture();
    let config: Value =
        serde_json::from_slice(&fs::read(h.folder.join("v31-host.json")).unwrap()).unwrap();
    assert!(config["inputs"]["build"].get("acceptance").is_none());
    delivery(&h, "delivery.txt").unwrap();
    let h = TaskHost::open(&h.folder).unwrap();
    let captured = h.state().unwrap();
    let patch = captured.deliveries()["build"].diff.as_ref().unwrap();
    assert!(patch.read(&h.folder).unwrap().contains("new file mode"));
    let net = h.work.diff(4096).unwrap();
    assert!(String::from_utf8_lossy(&net.0).contains("delivery.txt"));
    assert!(!net.1);
    let snapshot = h.review_snapshot().unwrap();
    let report = h.folder.join("test.txt");
    let pending = TestRun::begin(&h, "build", "smoke").unwrap();
    let result = Command::new("git")
        .current_dir(&h.work.repo)
        .args(["hash-object", "delivery.txt"])
        .output()
        .unwrap();
    fs::write(&report, result.stdout).unwrap();
    let test = pending.finish(&h, result.status, &report).unwrap();
    let mut check = |call: Call<'_>, _: &AtomicBool, sink: &mut Sink<'_>| {
        assert!(!call.prompt.contains("items array"));
        assert_eq!(call.provider, Provider::Claude);
        assert_eq!(call.access, Access::ReadOnly);
        let out = Command::new("git")
            .current_dir(&h.work.repo)
            .args(["hash-object", "delivery.txt"])
            .output()
            .unwrap();
        assert!(out.status.success());
        sink(AgentEvent::Activity("fixture_review".into()));
        Ok(verdict())
    };
    h.review_with("build", &[], &AtomicBool::new(false), &mut check)
        .unwrap();
    assert!(h.accept().is_err());
    h.review_with("build", &[test], &AtomicBool::new(false), &mut check)
        .unwrap();
    let receipt = h.accept().unwrap();
    assert!(json!(h.state().unwrap().reviews()["build"])
        .get("items")
        .is_none());
    assert_eq!(receipt.attempt, 1);
    assert_eq!(receipt.snapshot, snapshot);
    let mut confirmation = h.prepare_integration().unwrap();
    confirmation.message = "Integrate verified fixture".into();
    let artifact = fs::read(&report).unwrap();
    fs::write(&report, "different evidence").unwrap();
    assert!(h.integrate(&confirmation).is_err());
    fs::write(&report, artifact).unwrap();
    let delivery = fs::read(h.work.repo.join("delivery.txt")).unwrap();
    fs::write(h.work.repo.join("delivery.txt"), "changed").unwrap();
    assert!(h.accept().is_err());
    assert!(h.integrate(&confirmation).is_err());
    fs::write(h.work.repo.join("delivery.txt"), &delivery).unwrap();
    git_cmd(&h.work.main, &["config", "user.name", "Fixture"]);
    git_cmd(&h.work.main, &["config", "user.email", "fixture@localhost"]);
    if manual_commit {
        git_cmd(&h.work.repo, &["add", "delivery.txt"]);
        git_cmd(&h.work.repo, &["commit", "-qm", "IDE verified delivery"]);
        assert!(h.integrate(&confirmation).is_err());
        confirmation = h.prepare_integration().unwrap();
        confirmation.message = "Fast-forward reviewed IDE commit".into();
    }
    let outcome = h.integrate(&confirmation).unwrap();
    assert!(
        matches!(outcome, crate::integration::MergeOutcome::Merged { .. }),
        "{outcome:?}"
    );
    assert_eq!(
        fs::read(h.work.main.join("delivery.txt")).unwrap(),
        delivery
    );
    let session = h.session().unwrap();
    let latest = session
        .journal
        .events(&session.state.plan().task, None, 1)
        .unwrap();
    assert_eq!(latest[0].event.kind, "merged");
    assert!(session
        .journal
        .merged(&session.state.plan().task)
        .unwrap()
        .is_some());
    assert!(h.prepare_integration().unwrap_err().contains("已合入"));
    assert!(h.integrate(&confirmation).unwrap_err().contains("已合入"));
    assert_eq!(h.session().unwrap().seq, session.seq);
    assert_eq!(latest[0].event.payload["snapshot"], receipt.snapshot);
}

#[test]
fn concurrent_writer_and_scope_violation_are_rejected() {
    let (_tmp, h) = fixture();
    let lease = tree::lease(&h.folder).unwrap();
    assert!(delivery(&h, "delivery.txt").is_err());
    drop(lease);
    assert!(delivery(&h, "unexpected.txt").is_err());
    assert!(h.work.repo.join("unexpected.txt").is_file());
    assert!(h.state().unwrap().stopped);
    assert!(h.accept().is_err());
}
#[test]
fn review_rejects_mutation_even_if_agent_reports_pass() {
    let (_tmp, h) = fixture();
    delivery(&h, "delivery.txt").unwrap();
    let result = h.review_with("build", &[], &AtomicBool::new(false), &mut |_, _, _| {
        fs::write(h.work.repo.join("delivery.txt"), "mutated").unwrap();
        Ok(verdict())
    });
    assert!(result.is_err());
    assert!(h.state().unwrap().stopped);
    assert!(h.accept().is_err());
}

#[test]
fn handoff_changes_only_frozen_model_and_requires_fresh_review() {
    let (_scratch, h) = fixture();
    assert!(h
        .handoff("build", "gemini", "neon", "high", "new engineer")
        .is_err());
    assert!(delivery(&h, "unexpected.txt").is_err());
    assert!(h
        .handoff(
            "build",
            "claude",
            "frozen-reviewer",
            "medium",
            "new engineer"
        )
        .is_err());
    h.handoff(
        "build",
        "gemini",
        "neon",
        "high",
        "continue after interruption",
    )
    .unwrap();
    assert!(h.state().is_err());
    let h = TaskHost::open(&h.folder).unwrap();
    let state = h.state().unwrap();
    let a = &state.plan().assignments["build"];
    assert_eq!(state.attempt(), 2);
    assert_eq!(
        (&a.provider, &a.model, &a.effort),
        (&"gemini".to_owned(), &"neon".to_owned(), &"high".to_owned())
    );
    assert_eq!(a.files, BTreeSet::from(["delivery.txt".into()]));
    assert_eq!(a.steps, BTreeSet::from(["A1".into()]));
    assert!(state.receipt().is_none() && state.reviews().is_empty());
    assert!(h.config.inputs["build"]
        .prompt
        .contains("continue after interruption"));
    assert!(h.work.repo.join("unexpected.txt").is_file());
    let saved = fs::read_dir(&h.folder)
        .unwrap()
        .flatten()
        .find(|p| p.file_name().to_string_lossy().starts_with("v31-handoff-"))
        .unwrap()
        .path();
    fs::write(saved, "{}").unwrap();
    assert!(TaskHost::open(&h.folder).is_err());
}

#[test]
fn board_reads_frozen_native_scopes_and_reports_corrupt_sibling() {
    let (_tmp, host) = fixture();
    let root = host.folder.parent().unwrap();
    let record = archmap_infra::board::scan_in(&host.work.original_map, None, root).unwrap();
    assert!(record.warnings.is_empty(), "{:?}", record.warnings);
    assert_eq!(record.tasks.len(), 1);
    assert_eq!(record.tasks[0]["scope_reserved"], true);
    assert_eq!(record.tasks[0]["plan"]["steps"], json!(["A1"]));
    assert_eq!(record.tasks[0]["plan"]["files"], json!(["delivery.txt"]));
    let bad = root.join("run-broken");
    fs::create_dir(&bad).unwrap();
    fs::write(bad.join("v31-worktree.json"), "broken").unwrap();
    let record = archmap_infra::board::scan_in(&host.work.original_map, None, root).unwrap();
    assert_eq!((record.tasks.len(), record.warnings.len()), (1, 1));
}

#[test]
fn company_links_round_trip_without_importing_execution_authority() {
    let (_temp, host) = fixture();
    let mut packet = host.export_exchange().unwrap();
    packet.status = json!({"accepted_snapshot":"untrusted","terminal":"merged"});
    packet.references.insert(BoardLink {
        system: "Dashi".into(),
        reference: "https://example.test/tasks/123".into(),
    });
    assert_eq!(host.import_links(&packet).unwrap(), 1);
    assert_eq!(host.import_links(&packet).unwrap(), 0);
    let now = host.export_exchange().unwrap();
    assert_eq!(now.references, packet.references);
    assert!(now.status["accepted_snapshot"].is_null() && now.status["terminal"].is_null());
    packet.base = "unrelated".into();
    assert!(host.import_links(&packet).is_err());
}
