//! Drives real Git, CLI, journal and integration on disposable sample copies prepared by migration/oracle/project_runs.py.
use super::*;
#[test]
#[ignore = "requires the migration runner's isolated source, release CLI and task storage"]
fn sample_project_delivery() {
    let variable = |k: &str| std::env::var_os(k).map(PathBuf::from).unwrap();
    let repo = variable("ARCHMAP_SAMPLE_REPO");
    let storage = variable("ARCHMAP_SAMPLE_STORAGE");
    let exe = variable("ARCHMAP_SAMPLE_CLI");
    let map = repo.join("docs/arch-map.json");
    let data: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    let step = data["stages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        .next()
        .unwrap()["id"]
        .as_str()
        .unwrap();
    let w = Worktree::create(&repo, &map, &storage).unwrap();
    let id = w
        .repo
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let file = "docs/archmap-migration-evidence.md";
    let plan = Plan {
        task: id.clone(),
        map_revision: map_edit::revision(&map, &fs::read(&map).unwrap()).unwrap(),
        base: w.base.clone(),
        branch: w.target.clone(),
        assignments: BTreeMap::from([(
            "implementation".into(),
            Assignment {
                role: "sample-delivery".into(),
                provider: "codex".into(),
                model: "fixture".into(),
                effort: "high".into(),
                steps: BTreeSet::from([step.into()]),
                files: BTreeSet::from([file.into()]),
                depends_on: BTreeSet::new(),
                reviewer: "sample-audit".into(),
                required_tests: BTreeSet::from(["lookup".into()]),
            },
        )]),
    };
    let inputs = BTreeMap::from([(
        "implementation".into(),
        StageInput {
            trial_goal: None,
            map_work: None,
            map_check: false,
            limits: RunLimits::default(),
            acceptance: vec![],
            prompt: "Write the native CLI step projection into the synthetic delivery.".into(),
            reviewer: Reviewer {
                provider: "manual".into(),
                model: String::new(),
                effort: String::new(),
            },
        },
    )]);
    let h = TaskHost::initialize(w.clone(), plan, inputs).unwrap();
    let lookup = || {
        Command::new(&exe)
            .current_dir(&w.repo)
            .arg("--map")
            .arg(&w.map)
            .args(["where", step])
            .output()
            .unwrap()
    };
    h.implement_with(
        "implementation",
        &AtomicBool::new(false),
        &mut |call, _, _| {
            assert_eq!(call.access, Access::WorkspaceWrite);
            let result = lookup();
            if !result.status.success() {
                return Err(String::from_utf8_lossy(&result.stderr).into());
            }
            fs::write(w.repo.join(file), result.stdout).map_err(|e| e.to_string())?;
            Ok("Replayed one source-mapped business step with the native release".into())
        },
    )
    .unwrap();
    let h = TaskHost::open(w.repo.parent().unwrap()).unwrap();
    let snapshot = h.review_snapshot().unwrap();
    h.manual_review(
        "implementation",
        &snapshot,
        "Fixture reviewed source projection",
        true,
        &[],
    )
    .unwrap();
    assert!(h.accept().is_err());
    let pending = TestRun::begin(&h, "implementation", "lookup").unwrap();
    let result = lookup();
    assert!(result.status.success());
    assert_eq!(result.stdout, fs::read(w.repo.join(file)).unwrap());
    let report = w.repo.parent().unwrap().join("lookup.stdout");
    fs::write(&report, &result.stdout).unwrap();
    let evidence = pending.finish(&h, result.status, &report).unwrap();
    h.manual_review(
        "implementation",
        &snapshot,
        "Compared preserved Markdown to an independent release CLI run",
        true,
        &[evidence],
    )
    .unwrap();
    let receipt = h.accept().unwrap();
    let mut confirm = h.prepare_integration().unwrap();
    assert_eq!(confirm.files, BTreeSet::from([file.into()]));
    confirm.message = "Integrate disposable ArchMap migration fixture".into();
    let result = h.integrate(&confirm).unwrap();
    let crate::integration::MergeOutcome::Merged { commit } = result else {
        panic!("{result:?}")
    };
    assert_eq!(
        fs::read(repo.join(file)).unwrap(),
        fs::read(&report).unwrap()
    );
    assert_eq!(git::text(&repo, &["rev-parse", "HEAD"]).unwrap(), commit);
    let session = h.session().unwrap();
    let latest = session.journal.events(&id, None, 1).unwrap();
    assert_eq!(latest[0].event.payload["snapshot"], receipt.snapshot);
    let summary = json!({"project":data["project"],"step":step,"branch":w.target,"base":w.base,"task":id,"attempt":receipt.attempt,"reviewed_snapshot":receipt.snapshot,"merge":commit,"source_projection":git::digest_file(&report).unwrap(),"required_test":"lookup","missing_test_refused":true});
    fs::write(
        variable("ARCHMAP_SAMPLE_RESULT"),
        serde_json::to_vec_pretty(&summary).unwrap(),
    )
    .unwrap();
}
