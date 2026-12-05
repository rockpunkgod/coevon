use archmap_infra::{git, worktree::Worktree};
use archmap_runtime::{
    integration::MergeOutcome, Assignment, Coordinator, Delivery, Plan, StageReview,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
#[test]
fn only_confirmed_current_files_enter_original_feature_branch() {
    exercise(false);
}
#[test]
fn checkout_conversion_preserves_original_target() {
    exercise(true);
}
fn exercise(convert: bool) {
    let tmp = tempfile::tempdir().unwrap();
    let main = tmp.path().join("original");
    let storage = tmp.path().join("tasks");
    fs::create_dir(&main).unwrap();
    fs::create_dir(&storage).unwrap();
    let g = |args: &[&str]| git::run(&main, args).unwrap();
    g(&["init", "-q", "-b", "release/train"]);
    g(&[
        "config",
        "core.autocrlf",
        if convert { "true" } else { "false" },
    ]);
    g(&["config", "user.name", "Test"]);
    g(&["config", "user.email", "fixture@localhost"]);
    fs::write(main.join("map.json"), "{}").unwrap();
    g(&["add", "map.json"]);
    g(&["commit", "-qm", "baseline"]);
    let task = Worktree::create(&main, &main.join("map.json"), &storage).unwrap();
    let id = task
        .repo
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    let stage = "implement";
    let files = BTreeSet::from(["a.rs".into()]);
    let a = Assignment {
        role: "engineer".into(),
        provider: "codex".into(),
        model: "fixture".into(),
        effort: "high".into(),
        steps: BTreeSet::from(["A2".into()]),
        files: files.clone(),
        depends_on: BTreeSet::new(),
        reviewer: "qa".into(),
        required_tests: BTreeSet::new(),
    };
    let mut c = Coordinator::new(Plan {
        task: id.into(),
        map_revision: "test-map".into(),
        branch: task.target.clone(),
        base: task.base.clone(),
        assignments: BTreeMap::from([(stage.into(), a)]),
    })
    .unwrap();
    c.start(stage).unwrap();
    fs::write(task.repo.join("a.rs"), "fn real() {}\n").unwrap();
    let snapshot = task.snapshot().unwrap();
    c.deliver(
        stage,
        Delivery {
            diff: None,
            scope_hash: None,
            content: snapshot.clone(),
            files: files.clone(),
            note: "fixture delivery".into(),
        },
    )
    .unwrap();
    assert!(c.prepare(&task).is_err());
    c.review(StageReview {
        items: vec![],
        stage: stage.into(),
        attempt: c.attempt(),
        reviewer: "qa".into(),
        before: snapshot.clone(),
        after: snapshot.clone(),
        tests: BTreeMap::new(),
        evidence: "read-only fixture review".into(),
        passed: true,
    })
    .unwrap();
    c.accept(&snapshot, &files).unwrap();
    let mut confirmed = c.prepare(&task).unwrap();
    assert!(c.commit_and_merge(&task, &confirmed).is_err());
    confirmed.message = "Integrate accepted fixture".into();
    fs::write(task.repo.join("extra"), "new").unwrap();
    assert!(c.commit_and_merge(&task, &confirmed).is_err());
    fs::remove_file(task.repo.join("extra")).unwrap();
    fs::write(main.join("draft"), "human edit").unwrap();
    assert!(c.commit_and_merge(&task, &confirmed).is_err());
    assert_eq!(git::text(&main, &["rev-parse", "HEAD"]).unwrap(), task.base);
    fs::remove_file(main.join("draft")).unwrap();
    let outcome = c.commit_and_merge(&task, &confirmed).unwrap();
    if convert {
        assert!(
            matches!(outcome, MergeOutcome::CommittedOnly { reason, .. } if reason.contains("过滤器"))
        );
        assert_eq!(git::text(&main, &["rev-parse", "HEAD"]).unwrap(), task.base);
        assert!(!main.join("a.rs").exists());
        return;
    }
    let MergeOutcome::Merged { commit } = outcome else {
        panic!("expected verified fast-forward, got {outcome:?}")
    };
    assert_eq!(git::text(&main, &["rev-parse", "HEAD"]).unwrap(), commit);
    assert_eq!(
        git::text(&main, &["branch", "--show-current"]).unwrap(),
        "release/train"
    );
    assert_eq!(fs::read(main.join("a.rs")).unwrap(), b"fn real() {}\n");
}
