use super::*;

#[test]
fn external_map_is_confirmed_separately_and_preserves_the_original_backup() {
    exercise(false);
}

#[test]
fn external_map_and_code_are_both_published_only_after_explicit_confirmation() {
    exercise(true);
}

#[test]
fn external_fix_returns_only_scoped_steps_and_moves_deletions_to_retired() {
    let (tmp, initial) = fixture();
    let original = tmp.path().join("repair.json");
    let map = json!({"schema":2, "project":"Fixture", "stages":[{"id":"A","name":"主路","nodes":[
        {"id":"A1","title":"另一步","what":"无关内容不发送","code":["docs/arch-map.json"]},
        {"id":"A2","title":"需要修复","what":"引用旧位置","code":["gone.py"]},
        {"id":"A3","title":"旧入口","what":"已删除","code":["missing.py"]}
    ]}]});
    fs::write(&original, map.to_string()).unwrap();
    let work = Worktree::create(&initial.work.main, &original, &tmp.path().join("runs")).unwrap();
    let mut plan = initial.state().unwrap().plan().clone();
    plan.task = work
        .repo
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .into();
    plan.map_revision = map_edit::revision(&original, &fs::read(&original).unwrap()).unwrap();
    let stage = plan.assignments.get_mut("build").unwrap();
    stage.steps = BTreeSet::from(["A2".into(), "A3".into()]);
    stage.files = BTreeSet::from([archmap_infra::worktree::EXTERNAL_MAP.into()]);
    stage.required_tests.clear();
    let mut inputs = initial.config.inputs.clone();
    inputs.get_mut("build").unwrap().map_work = Some(MapWork {
        kind: MapKind::Fix,
        steps: vec!["A2".into(), "A3".into()],
    });
    let h = TaskHost::initialize(work, plan, inputs).unwrap();
    let submit = |patch: Value| {
        h.implement_with("build", &AtomicBool::new(false), &mut |call, _, _| {
            assert!(call.prompt.contains("map_steps") && !call.prompt.contains("无关内容不发送"));
            Ok(json!({"delivery":"修复代码位置", "map_steps":patch}).to_string())
        })
    };
    assert!(submit(json!({"A1":"越界"})).is_err());
    assert_eq!(fs::read_to_string(&h.work.map).unwrap(), map.to_string());
    h.retry("按列出的步骤修复").unwrap();
    let updated =
        json!({"id":"A2","title":"新入口","what":"使用当前入口","code":["docs/arch-map.json"]});
    submit(json!({"A2":updated,"A3":"合并到 A2"})).unwrap();
    let mut candidate: Value = serde_json::from_slice(&fs::read(&h.work.map).unwrap()).unwrap();
    assert_eq!(
        candidate["stages"][0]["nodes"],
        json!([map["stages"][0]["nodes"][0], updated])
    );
    assert_eq!(candidate["retired"], json!({"A3":"合并到 A2"}));
    assert!(h.verify_map().is_ok());
    candidate["stages"][0]["nodes"][0]["title"] = "偷偷改了另一步".into();
    fs::write(&h.work.map, candidate.to_string()).unwrap();
    assert!(h.verify_map().unwrap_err().contains("超出"));
    assert_eq!(fs::read_to_string(original).unwrap(), map.to_string());
}

fn exercise(with_code: bool) -> (tempfile::TempDir, TaskHost, Vec<u8>, PathBuf) {
    let (tmp, initial) = fixture();
    let original = tmp.path().join("external.json");
    fs::copy(&initial.work.original_map, &original).unwrap();
    let old = fs::read(&original).unwrap();
    let work = Worktree::create(&initial.work.main, &original, &tmp.path().join("runs")).unwrap();
    let mut plan = initial.state().unwrap().plan().clone();
    plan.task = work
        .repo
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .into();
    plan.map_revision = map_edit::revision(&original, &old).unwrap();
    let a = plan.assignments.get_mut("build").unwrap();
    a.required_tests.clear();
    a.files.clear();
    a.files.insert(archmap_infra::worktree::EXTERNAL_MAP.into());
    if with_code {
        a.files.insert("delivery.txt".into());
    }
    let host = TaskHost::initialize(work, plan, initial.config.inputs.clone()).unwrap();
    git_cmd(&host.work.repo, &["config", "user.name", "Fixture"]);
    git_cmd(
        &host.work.repo,
        &["config", "user.email", "fixture@localhost"],
    );
    host.implement_with("build", &AtomicBool::new(false), &mut |call,_,_|{
        assert!(call.prompt.contains("map_merge_patch"));
        if with_code { fs::write(host.work.repo.join("delivery.txt"), b"reviewed").unwrap(); }
        Ok(json!({"delivery":"Renamed project label","map_merge_patch":{"project":"Updated fixture"}}).to_string())
    }).unwrap();
    let stage_diff = host.state().unwrap().deliveries()["build"]
        .diff
        .as_ref()
        .unwrap()
        .read(&host.folder)
        .unwrap();
    assert!(
        stage_diff.contains("@external-map (before)") && stage_diff.contains("Updated fixture")
    );
    let tests = host
        .tests_for_review("build", &AtomicBool::new(false))
        .unwrap();
    assert_eq!(host.required_tests("build").unwrap()[0].name, MAP_CHECK);
    host.review_with("build", &tests, &AtomicBool::new(false), &mut |_, _, _| {
        Ok(verdict())
    })
    .unwrap();
    host.accept().unwrap();
    let base = git::text(&host.work.main, &["rev-parse", "HEAD"]).unwrap();
    let mut confirmation = host.prepare_integration().unwrap();
    assert!(confirmation
        .external_map
        .as_ref()
        .unwrap()
        .diff
        .contains("Updated fixture"));
    confirmation.message = "Apply reviewed external map".into();
    assert!(host.integrate(&confirmation).unwrap_err().contains("单独"));
    assert_eq!(fs::read(&original).unwrap(), old);
    assert_eq!(
        git::text(&host.work.main, &["rev-parse", "HEAD"]).unwrap(),
        base
    );
    confirmation.confirm_external = true;
    fs::write(&original, b"concurrent edit").unwrap();
    assert!(host.integrate(&confirmation).is_err());
    let session = host.session().unwrap();
    let latest = session
        .journal
        .events(&session.state.plan().task, None, 2)
        .unwrap();
    assert_eq!(latest[0].event.kind, "merge_refused");
    assert!(latest[0].event.payload["reason"]
        .as_str()
        .unwrap()
        .contains("原地图已变化"));
    assert_eq!(latest[1].event.kind, "merge_requested");
    assert_eq!(fs::read(&original).unwrap(), b"concurrent edit");
    fs::write(&original, &old).unwrap();
    let crate::integration::MergeOutcome::ExternalMapApplied {
        commit,
        backup,
        code_merged,
    } = host.integrate(&confirmation).unwrap()
    else {
        panic!("External map result missing");
    };
    assert_eq!(code_merged, with_code);
    assert_eq!(commit == base, !with_code);
    assert_eq!(fs::read(&backup).unwrap(), old);
    assert_eq!(
        fs::read(&original).unwrap(),
        fs::read(&host.work.map).unwrap()
    );
    assert!(host.integrate(&confirmation).is_err());
    (tmp, host, old, backup)
}

#[test]
fn revert_external_only_keeps_the_base_tree_and_resumes_after_a_lost_result() {
    let (_tmp, h, old, backup) = exercise(false);
    let applied = fs::read(&h.work.original_map).unwrap();
    fs::write(
        &h.work.map,
        b"the task copy is no longer the applied version",
    )
    .unwrap();
    let p = h.prepare_revert_with_name("「外置地图」").unwrap();
    let view = json!(p);
    assert_eq!(view["external"], true);
    assert_eq!(view["files"], json!([]));
    let form = view["form"].as_str().unwrap();
    assert_eq!(fs::read(&h.work.original_map).unwrap(), applied);
    let db = rusqlite::Connection::open(h.folder.join("v31.sqlite")).unwrap();
    db.execute_batch("CREATE TRIGGER interrupt_result BEFORE INSERT ON v31_activity
        WHEN json_extract(NEW.body,'$.kind')='merge_reverted' BEGIN SELECT RAISE(FAIL,'test interruption'); END").unwrap();
    assert!(h
        .revert(Some(&p), form, "恢复原地图")
        .unwrap_err()
        .contains("日志"));
    assert_revert_message(&h, &p, &h.work.base);
    drop(p);
    let landed = git::text(&h.work.main, &["rev-parse", "HEAD"]).unwrap();
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD^"]).unwrap(),
        h.work.base
    );
    assert!(
        git::run(&h.work.main, &["diff", "--name-only", "HEAD^", "HEAD"])
            .unwrap()
            .is_empty()
    );
    assert_eq!(fs::read(&h.work.original_map).unwrap(), old);
    assert_eq!(fs::read(backup).unwrap(), old);
    let copies: Vec<_> = fs::read_dir(&h.folder)
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("external-before-revert-")
        })
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(fs::read(copies[0].path()).unwrap(), applied);

    db.execute_batch("DROP TRIGGER interrupt_result").unwrap();
    let reopened = TaskHost::open(&h.folder).unwrap();
    let recovered = reopened.prepare_revert().unwrap();
    let data = json!(recovered);
    assert_eq!(data["message"], view["message"]);
    fs::write(&h.work.original_map, &applied).unwrap();
    assert_eq!(
        reopened
            .revert(
                Some(&recovered),
                data["form"].as_str().unwrap(),
                "核对恢复后的地图"
            )
            .unwrap_err(),
        "撤回表单已变化，请重新准备"
    );
    assert_eq!(fs::read(&h.work.original_map).unwrap(), applied);
    drop(recovered);
    fs::write(&h.work.original_map, &old).unwrap();
    let recovered = reopened.prepare_revert().unwrap();
    let data = json!(recovered);
    reopened
        .revert(
            Some(&recovered),
            data["form"].as_str().unwrap(),
            "核对恢复后的地图",
        )
        .unwrap();
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD"]).unwrap(),
        landed
    );
    assert_eq!(
        reopened.export_exchange().unwrap().status["terminal"],
        "merge_reverted"
    );
}

#[test]
fn revert_checks_the_external_map_and_backup_before_any_code_fast_forward() {
    let (_tmp, h, old, backup) = exercise(true);
    let applied = fs::read(&h.work.original_map).unwrap();
    let head = git::text(&h.work.main, &["rev-parse", "HEAD"]).unwrap();
    let p = h.prepare_revert().unwrap();
    let view = json!(p);
    assert_eq!(view["files"], json!(["delivery.txt"]));
    assert_eq!(view["external"], true);
    let form = view["form"].as_str().unwrap();

    fs::write(&h.work.original_map, b"later map").unwrap();
    fs::write(&h.work.map, b"later map").unwrap();
    assert_eq!(
        json!(h.prepare_revert().unwrap())["why"],
        "地图在合入后又改过"
    );
    assert_eq!(
        h.revert(Some(&p), form, "撤回").unwrap_err(),
        "地图在合入后又改过"
    );
    assert_eq!(fs::read(&h.work.original_map).unwrap(), b"later map");
    fs::write(&h.work.original_map, &applied).unwrap();
    fs::write(&backup, b"damaged").unwrap();
    assert!(h
        .revert(Some(&p), form, "撤回")
        .unwrap_err()
        .contains("备份"));
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD"]).unwrap(),
        head
    );
    assert_eq!(
        fs::read(h.work.main.join("delivery.txt")).unwrap(),
        b"reviewed"
    );

    fs::write(backup, &old).unwrap();
    h.revert(Some(&p), form, "同时撤回地图和代码").unwrap();
    assert_eq!(fs::read(&h.work.original_map).unwrap(), old);
    assert!(!h.work.main.join("delivery.txt").exists());
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD^"]).unwrap(),
        head
    );
}
