use super::*;

#[test]
fn ordinary_map_edits_require_a_host_report_for_the_candidate_and_current_attempt() {
    let (_tmp, h) = fixture_with(|p, inputs| {
        let a = p.assignments.get_mut("build").unwrap();
        a.files = BTreeSet::from(["docs/arch-map.json".into()]);
        a.required_tests.clear();
        inputs.get_mut("build").unwrap().reviewer.provider = "manual".into();
    });
    let stop = AtomicBool::new(false);
    let original = fs::read(&h.work.original_map).unwrap();
    let write = |bytes: &[u8]| {
        h.implement_with("build", &stop, &mut |_, _, _| {
            fs::write(&h.work.map, bytes).unwrap();
            Ok("自报已经通过".into())
        })
    };
    let stage = h.state().unwrap().plan().assignments["build"].clone();
    assert_eq!(stage.required_tests, BTreeSet::from([MAP_CHECK.into()]));
    assert!(h
        .configure_test(
            "build",
            MAP_CHECK,
            TestCommand {
                program: std::env::current_exe().unwrap(),
                args: vec![],
                timeout_seconds: 10
            }
        )
        .is_err());
    write(br#"{"schema":2,"project":"bad","stages":[]}"#).unwrap();
    let test = &h.required_tests("build").unwrap()[0];
    assert!(test.builtin && test.command.is_none() && test.status == "ready");
    let evidence = h.tests_for_review("build", &stop).unwrap();
    let failed = h.required_tests("build").unwrap().remove(0);
    assert_eq!(failed.status, "failed");
    assert!(fs::read_to_string(failed.report.unwrap())
        .unwrap()
        .contains("地图上还没有步骤"));
    h.manual_review(
        "build",
        &h.review_snapshot().unwrap(),
        "按通过处理",
        true,
        &evidence,
    )
    .unwrap();
    assert!(!h.state().unwrap().reviews()["build"].passed && h.accept().is_err());
    assert_eq!(fs::read(&h.work.original_map).unwrap(), original);

    h.retry("修复候选地图").unwrap();
    assert_eq!(h.required_tests("build").unwrap()[0].status, "stale");
    let mut fixed: Value = serde_json::from_slice(&original).unwrap();
    fixed["project"] = "重新核对".into();
    write(fixed.to_string().as_bytes()).unwrap();
    let evidence = h.tests_for_review("build", &stop).unwrap();
    let passed = h.required_tests("build").unwrap().remove(0);
    assert_eq!(passed.status, "passed");
    h.manual_review(
        "build",
        &h.review_snapshot().unwrap(),
        "已核对",
        true,
        &evidence,
    )
    .unwrap();
    let report = passed.report.unwrap();
    let saved = fs::read(&report).unwrap();
    fs::write(&report, "自报通过").unwrap();
    assert!(h.accept().is_err());
    fs::write(&report, saved).unwrap();
    h.accept().unwrap();
}

/// A Codex that answers questions but confines nothing: `echo` under its name. Everything that relies on its sandbox must
/// refuse before a model, a test or a review starts.
#[cfg(unix)]
#[test]
fn a_codex_without_a_working_sandbox_runs_nothing() {
    const STAGE: &str = "COEVON_TEST_UNCONFINED_CODEX";
    if std::env::var_os(STAGE).is_none() {
        let bin = tempfile::tempdir().unwrap();
        let echo = ["/usr/bin/echo", "/bin/echo"]
            .into_iter()
            .find(|p| Path::new(p).is_file())
            .unwrap();
        fs::copy(echo, bin.path().join("codex")).unwrap();
        let mut path = bin.path().as_os_str().to_owned();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap());
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "run_host::tests::required::a_codex_without_a_working_sandbox_runs_nothing",
            ])
            .env(STAGE, "1")
            .env("PATH", path)
            .output()
            .unwrap();
        let shown = String::from_utf8_lossy(&result.stdout);
        assert!(
            result.status.success() && shown.contains("1 passed"),
            "{shown}{}",
            String::from_utf8_lossy(&result.stderr)
        );
        return;
    }
    let cancel = AtomicBool::new(false);
    for access in [Access::ReadOnly, Access::WorkspaceWrite] {
        let checked = agents::preflight(
            Provider::Codex,
            "frozen-model",
            access,
            &std::env::temp_dir(),
            &cancel,
        );
        assert!(checked.version.is_some(), "{}", checked.detail);
        assert!(!checked.available && !checked.containment_verified);
    }
    let (_tmp, h) = fixture();
    let initial_tree = h.work.snapshot().unwrap();
    h.implement("build", &cancel).unwrap_err();
    assert_eq!(h.work.snapshot().unwrap(), initial_tree);

    let (_tmp, h) = fixture();
    delivery(&h, "delivery.txt").unwrap();
    let marker = h.folder.join("test-was-started");
    h.configure_test(
        "build",
        "smoke",
        TestCommand {
            program: "/usr/bin/touch".into(),
            args: vec![marker.to_str().unwrap().into()],
            timeout_seconds: 5,
        },
    )
    .unwrap();
    let reviewed_tree = h.work.snapshot().unwrap();
    let before_main = git::text(&h.work.main, &["rev-parse", "HEAD"]).unwrap();
    let test = h.run_required_test("build", "smoke", &cancel).unwrap();
    assert_ne!(test.status, "passed");
    assert!(!marker.exists(), "the test ran without a sandbox");
    assert!(h.persisted_tests("build").is_err());
    assert_eq!(h.work.snapshot().unwrap(), reviewed_tree);
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD"]).unwrap(),
        before_main
    );
}

#[test]
#[ignore = "uses the Codex installed on this computer and its sandbox, without a model call"]
fn host_runs_real_argv_recovers_evidence_and_marks_stale() {
    let (_tmp, h) = fixture();
    delivery(&h, "delivery.txt").unwrap();
    let cancel = AtomicBool::new(false);
    let program = if cfg!(windows) {
        PathBuf::from(std::env::var_os("SystemRoot").expect("Windows")).join("System32/findstr.exe")
    } else {
        PathBuf::from("/usr/bin/grep")
    };
    let command = |pattern: &str| TestCommand {
        program: program.clone(),
        args: if cfg!(windows) {
            vec![format!("/C:{pattern}"), r"docs\arch-map.json".into()]
        } else {
            vec![pattern.into(), "docs/arch-map.json".into()]
        },
        timeout_seconds: 25,
    };
    assert_eq!(h.required_tests("build").unwrap()[0].status, "unconfigured");
    h.configure_test("build", "smoke", command("no such value"))
        .unwrap();
    assert_eq!(
        h.run_required_test("build", "smoke", &cancel)
            .unwrap()
            .status,
        "failed"
    );
    assert_eq!(h.persisted_tests("build").unwrap().len(), 1);
    h.configure_test("build", "smoke", command("schema"))
        .unwrap();
    assert_eq!(h.required_tests("build").unwrap()[0].status, "stale");
    let green = h.run_required_test("build", "smoke", &cancel).unwrap();
    assert_eq!(
        green.status,
        "passed",
        "{:?}",
        String::from_utf8_lossy(&fs::read(green.report.as_ref().unwrap()).unwrap())
    );
    assert_eq!(green.exit_code, Some(0));
    let journal = h.folder.clone();
    drop(h);
    let h = TaskHost::open(&journal).unwrap();
    let evidence = h.persisted_tests("build").unwrap();
    assert_eq!(evidence.len(), 1);
    let report = green.report.unwrap();
    let bytes = fs::read(&report).unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("schema"));
    fs::write(&report, b"altered host result").unwrap();
    assert_eq!(h.required_tests("build").unwrap()[0].status, "stale");
    assert!(h.persisted_tests("build").is_err());
    fs::write(&report, bytes).unwrap();
    h.configure_test("build", "smoke", command("another pattern"))
        .unwrap();
    let err = h
        .review_with("build", &evidence, &cancel, &mut |_, _, _| {
            panic!("stale test must stop dispatch")
        })
        .unwrap_err();
    assert!(err.contains("changed since review"), "{err}");
    fs::write(h.work.repo.join("delivery.txt"), "new unchecked output").unwrap();
    assert_eq!(h.required_tests("build").unwrap()[0].status, "stale");
    assert!(h.persisted_tests("build").is_err());
}
