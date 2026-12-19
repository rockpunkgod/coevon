#[path = "../examples/ledger_seed/seed.rs"]
mod seed;

use archmap_infra::{board, git, worktree::Worktree};
use archmap_runtime::{
    integration::MergeOutcome,
    run_host::{RedlineKind, TaskHost},
    TestResult,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

#[test]
fn ledger_seed_recreates_all_six_window_cases() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap().join("fx");
    // Window scripts create this empty directory before invoking the example.
    fs::create_dir(&root).unwrap();
    let output = seed::generate(&root, false, false).unwrap();
    assert_eq!(output.lines().count(), 1);
    let manifest: Value = serde_json::from_str(&output).unwrap();
    let project = root.join("project");
    let foreign = root.join("foreign");
    let map = project.join("docs/arch-map.json");
    let tasks = root.join("tasks");
    for (key, expected) in [("project", &project), ("map", &map), ("tasks", &tasks)] {
        let actual = Path::new(manifest[key].as_str().unwrap());
        assert!(actual.is_absolute());
        assert_eq!(actual, expected);
    }
    let fixtures = manifest["fixtures"].as_array().unwrap();
    assert_eq!(fixtures.len(), 6);
    let cases: BTreeMap<_, _> = fixtures
        .iter()
        .map(|f| (f["case"].as_str().unwrap(), f["id"].as_str().unwrap()))
        .collect();
    assert_eq!(
        cases.keys().copied().collect::<BTreeSet<_>>(),
        BTreeSet::from([
            "passed",
            "stale",
            "missing",
            "out-of-scope",
            "not-applicable",
            "foreign"
        ])
    );
    assert_eq!(cases.values().copied().collect::<BTreeSet<_>>().len(), 6);
    assert_eq!(fs::read_dir(&tasks).unwrap().count(), 6);

    for repo in [&project, &foreign] {
        assert_eq!(
            git::text(repo, &["symbolic-ref", "--short", "HEAD"]).unwrap(),
            "qa-ledger"
        );
        assert!(git::text(repo, &["status", "--porcelain"])
            .unwrap()
            .is_empty());
        for name in [
            "passed",
            "stale",
            "missing",
            "out-of-scope",
            "not-applicable",
        ] {
            assert_eq!(
                fs::read_to_string(repo.join(format!("{name}.txt"))).unwrap(),
                "synthetic Git baseline\n"
            );
        }
    }
    for (case, step, test_result, scope, review) in [
        (
            "passed",
            "B1",
            TestResult::Passed,
            TestResult::Passed,
            TestResult::Passed,
        ),
        (
            "stale",
            "B2",
            TestResult::Stale,
            TestResult::Passed,
            TestResult::Stale,
        ),
        (
            "missing",
            "B3",
            TestResult::Unverified,
            TestResult::Passed,
            TestResult::Unverified,
        ),
        (
            "out-of-scope",
            "B4",
            TestResult::Failed,
            TestResult::Failed,
            TestResult::Unverified,
        ),
        (
            "not-applicable",
            "B5",
            TestResult::NotApplicable,
            TestResult::Passed,
            TestResult::Unverified,
        ),
        (
            "foreign",
            "B5",
            TestResult::NotApplicable,
            TestResult::Passed,
            TestResult::Unverified,
        ),
    ] {
        let id = cases[case];
        assert!(id.starts_with("run-"));
        let folder = tasks.join(id);
        for name in [
            "v31.sqlite",
            "v31-host.json",
            "v31-worktree.json",
            "v31-writer.lock",
        ] {
            assert!(folder.join(name).is_file(), "{case}: {name}");
        }
        let work: Worktree =
            serde_json::from_slice(&fs::read(folder.join("v31-worktree.json")).unwrap()).unwrap();
        let repo = if case == "foreign" {
            &foreign
        } else {
            &project
        };
        assert_eq!(&work.main, repo);
        assert_eq!(work.original_map, repo.join("docs/arch-map.json"));
        assert_eq!(work.repo, folder.join("work"));
        assert_eq!(work.map, work.repo.join("docs/arch-map.json"));
        assert_eq!(work.base, git::text(repo, &["rev-parse", "HEAD"]).unwrap());
        assert_eq!(work.target, "qa-ledger");
        assert_eq!(work.branch, format!("archmap/{id}"));
        assert_eq!(
            git::text(&work.repo, &["symbolic-ref", "--short", "HEAD"]).unwrap(),
            work.branch
        );
        let host = TaskHost::open(&folder).unwrap();
        let state = host.state().unwrap();
        assert_eq!(state.plan().task, id);
        assert_eq!(state.attempt(), 1);
        assert_eq!(state.active(), None);
        assert!(!state.stopped());
        let assignment = &state.plan().assignments["build"];
        let name = if case == "foreign" {
            "not-applicable"
        } else {
            case
        };
        let file = format!("{name}.txt");
        assert_eq!(assignment.steps, BTreeSet::from([step.to_owned()]));
        assert_eq!(assignment.files, BTreeSet::from([file.clone()]));
        assert_eq!(state.deliveries()["build"].files, assignment.files);
        assert_eq!(
            host.frozen_stage("build").unwrap().reviewer.provider,
            "manual"
        );
        assert_eq!(state.receipt().is_some(), case == "passed");
        assert_eq!(
            state.reviews().contains_key("build"),
            matches!(case, "passed" | "stale")
        );
        let expected_content = if case == "stale" {
            "edited after the test and independent review\n".into()
        } else {
            format!("synthetic delivery: {name}\n")
        };
        assert_eq!(
            fs::read_to_string(work.repo.join(&file)).unwrap(),
            expected_content
        );
        assert_eq!(
            work.repo.join("outside.txt").exists(),
            case == "out-of-scope"
        );
        if case == "out-of-scope" {
            assert_eq!(
                fs::read_to_string(work.repo.join("outside.txt")).unwrap(),
                "actual untracked write beyond the frozen assignment\n"
            );
        }
        let redlines = host.redlines().unwrap();
        for (kind, result) in [
            (RedlineKind::RequiredTest, test_result),
            (RedlineKind::Scope, scope),
            (RedlineKind::ReadOnlyReview, review),
            (RedlineKind::BusinessAcceptance, review),
        ] {
            let line = redlines.iter().find(|line| line.kind == kind).unwrap();
            assert_eq!(line.result, result, "{case}: {kind:?} ({})", line.detail);
        }
        let required = host.required_tests("build").unwrap();
        if test_result == TestResult::NotApplicable {
            assert!(required.is_empty());
        } else {
            assert_eq!(required.len(), 1);
            let test = &required[0];
            assert_eq!(test.name, format!("{name}-check"));
            let status = match test_result {
                TestResult::Passed => "passed",
                TestResult::Unverified => "unconfigured",
                TestResult::Stale => "stale",
                TestResult::Failed => "failed",
                _ => unreachable!(),
            };
            assert_eq!(test.status, status);
            if case == "missing" {
                assert!(test.command.is_none() && test.report.is_none());
            } else {
                let report = test.report.as_ref().unwrap();
                assert!(report.starts_with(folder.join("test-results")) && report.is_file());
                assert_eq!(test.exit_code, Some(i32::from(case == "out-of-scope")));
            }
        }
        assert_eq!(host.prepare_integration().is_ok(), case == "passed");
    }
    // The window's project-specific task board must never show the foreign task.
    let board = board::scan_project(&map, &project, None, &tasks).unwrap();
    assert!(board.warnings.is_empty(), "{:?}", board.warnings);
    assert_eq!(
        board
            .tasks
            .iter()
            .map(|v| v["id"].as_str().unwrap())
            .collect::<BTreeSet<_>>(),
        cases
            .iter()
            .filter(|(case, _)| **case != "foreign")
            .map(|(_, id)| *id)
            .collect()
    );

    // Mirroring behave.py: no required tests means a manual pass can move on.
    let manual = TaskHost::open(&tasks.join(cases["not-applicable"])).unwrap();
    manual
        .manual_review(
            "build",
            &manual.review_snapshot().unwrap(),
            "Checked fixture",
            true,
            &[],
        )
        .unwrap();
    manual.accept().unwrap();
    assert!(manual.prepare_integration().is_ok());

    // Mirroring more.py and v33_revert.py: merge and revert on the disposable
    // repository, never on the source tree containing this test.
    let passed = TaskHost::open(&tasks.join(cases["passed"])).unwrap();
    let base = git::text(&project, &["rev-parse", "HEAD"]).unwrap();
    let mut confirmation = passed.prepare_integration().unwrap();
    assert_eq!(confirmation.files, BTreeSet::from(["passed.txt".into()]));
    confirmation.message = "Merge fixture".into();
    let MergeOutcome::Merged { commit } = passed.integrate(&confirmation).unwrap() else {
        panic!("fixture should fast-forward");
    };
    assert_eq!(git::text(&project, &["rev-parse", "HEAD~1"]).unwrap(), base);
    assert_eq!(git::text(&project, &["rev-parse", "HEAD"]).unwrap(), commit);
    let prepared = passed.prepare_revert().unwrap();
    let form = serde_json::to_value(&prepared).unwrap();
    assert_eq!(form["ready"], true, "{form}");
    passed
        .revert(
            Some(&prepared),
            form["form"].as_str().unwrap(),
            "Revert fixture",
        )
        .unwrap();
    assert_eq!(
        git::text(&project, &["rev-parse", "HEAD~1"]).unwrap(),
        commit
    );
    assert!(git::text(&project, &["diff", "--name-only", &base, "HEAD"])
        .unwrap()
        .is_empty());
    assert!(git::text(&project, &["status", "--porcelain"])
        .unwrap()
        .is_empty());
    // Repeated seeding must not overwrite a previous run.
    assert!(seed::generate(&root, false, false).is_err());
}

#[test]
fn opt_in_ledger_seed_creates_two_isolated_lifecycle_tasks() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap().join("fx");
    let spec: Value = serde_json::from_str(&seed::generate(&root, true, false).unwrap()).unwrap();
    let fixtures = spec["fixtures"].as_array().unwrap();
    assert_eq!(fixtures.len(), 8);
    let cases: BTreeMap<_, _> = fixtures
        .iter()
        .map(|f| (f["case"].as_str().unwrap(), f["id"].as_str().unwrap()))
        .collect();
    let orphan_folder = root.join("tasks").join(cases["orphan"]);
    let returned_folder = root.join("tasks").join(cases["returned"]);
    assert_ne!(orphan_folder, returned_folder);
    let orphan = TaskHost::open(&orphan_folder).unwrap().state().unwrap();
    assert_eq!(orphan.attempt(), 1);
    assert_eq!(orphan.active(), Some("build"));
    assert!(orphan.deliveries().is_empty() && orphan.receipt().is_none());
    let returned = TaskHost::open(&returned_folder).unwrap().state().unwrap();
    assert_eq!(returned.attempt(), 1);
    assert_eq!(returned.active(), None);
    assert!(!returned.reviews()["build"].passed && returned.receipt().is_none());
    for (folder, name, contents) in [
        (
            orphan_folder,
            "orphan.txt",
            "synthetic interrupted work: orphan\n",
        ),
        (
            returned_folder,
            "returned.txt",
            "synthetic delivery: returned\n",
        ),
    ] {
        assert_eq!(
            fs::read_to_string(folder.join("work").join(name)).unwrap(),
            contents
        );
        assert_eq!(
            fs::read_to_string(root.join("project").join(name)).unwrap(),
            "synthetic Git baseline\n"
        );
    }
}

#[test]
fn opt_in_ledger_seed_keeps_later_stage_test_reports_with_their_own_worktrees() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap().join("fx");
    let spec: Value = serde_json::from_str(&seed::generate(&root, false, true).unwrap()).unwrap();
    let fixtures = spec["fixtures"].as_array().unwrap();
    assert_eq!(fixtures.len(), 8);
    let cases: BTreeMap<_, _> = fixtures
        .iter()
        .map(|f| (f["case"].as_str().unwrap(), f["id"].as_str().unwrap()))
        .collect();
    assert!(!cases.contains_key("orphan") && !cases.contains_key("returned"));
    let name = "validate-delivery-file";
    let mut reports = BTreeSet::new();
    let project = root.join("project");
    let head = git::text(&project, &["rev-parse", "HEAD"]).unwrap();
    for case in ["stage-proof-one", "stage-proof-two"] {
        let folder = root.join("tasks").join(cases[case]);
        let host = TaskHost::open(&folder).unwrap();
        let state = host.state().unwrap();
        assert_eq!(state.attempt(), 1);
        assert!(state.active().is_none() && state.receipt().is_none());
        assert_eq!(state.deliveries().len(), 2);
        assert_eq!(state.reviews().len(), 2);
        assert!(state.reviews()["build"].passed && state.reviews()["validate"].passed);
        assert!(state.plan().assignments["build"].required_tests.is_empty());
        assert_eq!(
            state.plan().assignments["validate"].depends_on,
            BTreeSet::from(["build".into()])
        );
        assert_eq!(state.reviews()["validate"].tests[name], TestResult::Passed);
        assert!(host.required_tests("build").unwrap().is_empty());
        let results = host.required_tests("validate").unwrap();
        let [test] = results.as_slice() else {
            panic!("Expected one test: {results:?}")
        };
        assert_eq!(
            (&*test.name, &*test.status, test.exit_code),
            (name, "passed", Some(0))
        );
        let log = test.report.as_ref().unwrap();
        assert_eq!(log.parent(), Some(folder.join("test-results").as_path()));
        assert!(reports.insert(log.clone()));
        let witness = format!("{case}-validated.txt");
        assert!(fs::read_to_string(log).unwrap().contains(&witness));
        assert!(folder.join("work").join(&witness).is_file());
        assert!(!project.join(witness).exists());
    }
    assert_eq!(git::text(&project, &["rev-parse", "HEAD"]).unwrap(), head);
    assert!(git::text(&project, &["status", "--porcelain"])
        .unwrap()
        .is_empty());
}
