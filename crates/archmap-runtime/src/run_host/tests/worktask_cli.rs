use super::*;

// Host injection is compiled only in this test module. Production CLI never accepts
// synthetic delivery or review events as authority.
#[test]
#[ignore = "explicit integration run requires the separately built native CLI"]
fn real_worktask_commands_freeze_observe_accept_and_merge() {
    let exe = std::env::var_os("ARCHMAP_TEST_WORKTASK_EXE").expect("native worktask CLI");
    let tmp = tempfile::tempdir().unwrap();
    let main = tmp.path().join("project");
    let storage = tmp.path().join("tasks");
    fs::create_dir_all(main.join("docs")).unwrap();
    fs::create_dir(&storage).unwrap();
    let map = main.join("docs/arch-map.json");
    fs::write(&map, r#"{"schema":2,"project":"Fixture","stages":[{"id":"A","name":"Fixture","nodes":[{"id":"A1","title":"Fixture","what":"Read fixture","code":["docs/arch-map.json"]}]}]}"#).unwrap();
    git_cmd(&main, &["init", "-q", "-b", "test-target"]);
    git_cmd(&main, &["config", "core.autocrlf", "true"]);
    git_cmd(&main, &["config", "user.name", "Fixture"]);
    git_cmd(&main, &["config", "user.email", "fixture@localhost"]);
    git_cmd(&main, &["add", "."]);
    git_cmd(&main, &["commit", "-qm", "baseline"]);
    let cli = |args: &[&str]| {
        let output = Command::new(&exe)
            .current_dir(&main)
            .env("ARCHMAP_TASK_ROOT", &storage)
            .env("ARCHMAP_ACTIVITY_ROOT", tmp.path().join("activity"))
            .args(["--map", map.to_str().unwrap(), "worktask"])
            .args(args)
            .output()
            .unwrap();
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        serde_json::from_slice::<Value>(&output.stdout).map_err(|e| e.to_string())
    };
    let mut draft = cli(&["baseline"]).unwrap();
    draft["assignments"] = json!({"build":{"role":"implementation","provider":"codex","model":"fixture","effort":"high","steps":["A1"],"files":["proof.txt"],"depends_on":[],"reviewer":"audit","required_tests":[]}});
    draft["inputs"] = json!({"build":{"prompt":"Write fixture","reviewer":{"provider":"manual","model":"","effort":""}}});
    let pending = cli(&["create", "--plan", &draft.to_string()]).unwrap();
    let dir = PathBuf::from(pending["folder"].as_str().unwrap());
    let id = pending["id"].as_str().unwrap();
    let h = TaskHost::open(&dir).unwrap();
    assert!(h.state().unwrap().deliveries().is_empty());
    assert_eq!(cli(&["board"]).unwrap()[0]["status"], "waiting");
    assert_eq!(cli(&["inspect", "--task", id]).unwrap()["id"], id);
    let requested = json!({"steps":["A1"],"files":["PROOF.TXT"]}).to_string();
    assert_eq!(
        cli(&["conflicts", "--data", &requested]).unwrap()[0]["task"],
        id
    );
    assert!(cli(&["create", "--plan", &draft.to_string()])
        .unwrap_err()
        .contains("冲突"));
    assert!(cli(&["event", "--task", id, "--kind", "accepted"]).is_err());
    let check0 = cli(&["checkpoint", "--task", id]).unwrap();
    let proof0 = check0["token"].as_str().unwrap();
    let reading = json!({"phase":"fixture","read_paths":["docs/arch-map.json"],"status":"reading"})
        .to_string();
    assert_eq!(
        cli(&["observe", "--task", id, "--data", &reading]).unwrap()["verified_process_read"],
        false
    );
    let v = cli(&["verify", "--task", id]).unwrap();
    assert!(!v["issues"].as_array().unwrap().is_empty());
    assert!(cli(&[
        "accept",
        "--task",
        id,
        "--proof",
        v["content"].as_str().unwrap()
    ])
    .is_err());
    h.implement_with("build", &AtomicBool::new(false), &mut |_, _, _| {
        fs::write(h.work.repo.join("proof.txt"), "fixture delivery\n")
            .map_err(|e| e.to_string())?;
        Ok("Delivered proof.txt".into())
    })
    .unwrap();
    let check = cli(&["checkpoint", "--task", id, "--previous", proof0]).unwrap();
    assert_eq!(check["changed"], json!(["proof.txt"]));
    assert!(check["out_of_scope"].as_array().unwrap().is_empty());
    let observed = json!({"phase":"fixture","read_paths":[],"status":"modified"}).to_string();
    assert_eq!(
        cli(&["observe", "--task", id, "--data", &observed]).unwrap()["files"],
        json!(["proof.txt"])
    );
    let snapshot = h.review_snapshot().unwrap();
    h.manual_review(
        "build",
        &snapshot,
        "Manually inspected the disposable fixture",
        true,
        &[],
    )
    .unwrap();
    let v = cli(&["verify", "--task", id]).unwrap();
    assert_eq!(v["issues"], json!([]), "{v}");
    assert!(cli(&["accept", "--task", id, "--proof", "stale"]).is_err());
    let accepted = cli(&["accept", "--task", id, "--proof", &snapshot]).unwrap();
    let before = h.session().unwrap().seq;
    assert!(h
        .implement_with("build", &AtomicBool::new(false), &mut |_, _, _| panic!(
            "must not launch"
        ))
        .is_err());
    assert_eq!(h.session().unwrap().seq, before);
    let mut confirmation = cli(&["prepare", "--task", id]).unwrap();
    assert_eq!(confirmation["files"], json!(["proof.txt"]));
    confirmation["message"] = "Integrate checked worktask CLI fixture".into();
    let mut wrong = confirmation.clone();
    wrong["target"] = "different".into();
    assert!(cli(&["merge", "--task", id, "--confirmation", &wrong.to_string()]).is_err());
    assert!(!main.join("proof.txt").exists());
    git_cmd(&h.work.repo, &["add", "proof.txt"]);
    git_cmd(
        &h.work.repo,
        &["commit", "-qm", "Acknowledged fixture delivery"],
    );
    let seq = h.session().unwrap().seq;
    assert!(h
        .implement_with("build", &AtomicBool::new(false), &mut |_, _, _| panic!(
            "must not launch"
        ))
        .is_err());
    assert_eq!(h.session().unwrap().seq, seq);
    let mut current = cli(&["prepare", "--task", id]).unwrap();
    current["message"] = "Integrate already committed task after re-review".into();
    let partial = cli(&[
        "merge",
        "--task",
        id,
        "--confirmation",
        &current.to_string(),
    ])
    .unwrap();
    assert_eq!(partial["status"], "committed_only", "{partial}");
    assert!(!main.join("proof.txt").exists());
    let seq = h.session().unwrap().seq;
    assert!(h
        .implement_with("build", &AtomicBool::new(false), &mut |_, _, _| panic!(
            "committed-only must not launch"
        ))
        .is_err());
    assert_eq!(h.session().unwrap().seq, seq);
    // Match target checkout bytes to the reviewed LF file in this disposable fixture only.
    git_cmd(&main, &["config", "core.autocrlf", "false"]);
    let mut current = cli(&["prepare", "--task", id]).unwrap();
    current["message"] = "Retry confirmed fixture with matching checkout bytes".into();
    let merged = cli(&[
        "merge",
        "--task",
        id,
        "--confirmation",
        &current.to_string(),
    ])
    .unwrap();
    assert_eq!(merged["status"], "merged", "{merged}");
    assert_eq!(
        merged["commit"],
        git::text(&main, &["rev-parse", "HEAD"]).unwrap()
    );
    assert_eq!(
        fs::read_to_string(main.join("proof.txt")).unwrap(),
        "fixture delivery\n"
    );
    assert_eq!(cli(&["board"]).unwrap()[0]["status"], "merged");
    let old = storage.join("run-legacy-fixture");
    fs::create_dir(&old).unwrap();
    git_cmd(
        &main,
        &[
            "worktree",
            "add",
            "--detach",
            "--",
            old.join("work").to_str().unwrap(),
            "HEAD",
        ],
    );
    let metadata = json!({"id":"run-legacy-fixture","original_map":map,"main":main,"repo":old.join("work"),"map":old.join("work/docs/arch-map.json"),"plan":{}});
    fs::write(old.join("task.json"), metadata.to_string()).unwrap();
    assert_eq!(
        cli(&["inspect", "--task", "run-legacy-fixture"]).unwrap()["id"],
        "run-legacy-fixture"
    );
    assert!(cli(&[
        "accept",
        "--task",
        "run-legacy-fixture",
        "--proof",
        &snapshot
    ])
    .is_err());
    let legacy = cli(&["verify", "--task", "run-legacy-fixture"]).unwrap();
    assert_eq!(legacy["legacy_read_only"], true);
    assert_eq!(legacy["issues"][0]["status"], "legacy_unverified");
    assert!(!old.join("v31.sqlite").exists());
    let ext = tmp.path().join("external-map.json");
    fs::copy(&map, &ext).unwrap();
    let original = fs::read(&ext).unwrap();
    let target_head = git::text(&main, &["rev-parse", "HEAD"]).unwrap();
    let external_cli = |args: &[&str]| {
        let output = Command::new(&exe)
            .current_dir(&main)
            .env("ARCHMAP_TASK_ROOT", &storage)
            .env("ARCHMAP_ACTIVITY_ROOT", tmp.path().join("activity"))
            .args([
                "--repo",
                main.to_str().unwrap(),
                "--map",
                ext.to_str().unwrap(),
                "worktask",
            ])
            .args(args)
            .output()
            .unwrap();
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        serde_json::from_slice::<Value>(&output.stdout).map_err(|e| e.to_string())
    };
    let mut ep = external_cli(&["baseline"]).unwrap();
    ep["inputs"] = draft["inputs"].clone();
    ep["assignments"] = draft["assignments"].clone();
    ep["assignments"]["build"]["files"] = json!(["@external-map"]);
    let ed = external_cli(&["create", "--plan", &ep.to_string()]).unwrap();
    let eid = ed["id"].as_str().unwrap();
    let eh = TaskHost::open(Path::new(ed["folder"].as_str().unwrap())).unwrap();
    eh.implement_with("build", &AtomicBool::new(false), &mut |_, _, _| {
        Ok(json!({"delivery":"Reviewed external copy","map_merge_patch":{"project":"Reviewed external map"}}).to_string())
    })
    .unwrap();
    // A stage that changes the map needs the host's own map check, collected the way the window's review collects it.
    let records = eh
        .tests_for_review("build", &AtomicBool::new(false))
        .unwrap();
    assert!(eh
        .required_tests("build")
        .unwrap()
        .iter()
        .any(|t| t.name == MAP_CHECK && t.status == "passed"));
    assert!(!records.is_empty());
    let digest = eh.review_snapshot().unwrap();
    eh.manual_review(
        "build",
        &digest,
        "Read the isolated map diff",
        true,
        &records,
    )
    .unwrap();
    external_cli(&["accept", "--task", eid, "--proof", &digest]).unwrap();
    let mut ec = external_cli(&["prepare", "--task", eid]).unwrap();
    assert!(ec["external_map"].is_object());
    ec["message"] = "Explicit external map review".into();
    ec["confirm_external"] = true.into(); // JSON alone must not authorize the file operation.
    assert!(external_cli(&["merge", "--task", eid, "--confirmation", &ec.to_string()]).is_err());
    assert_eq!(fs::read(&ext).unwrap(), original);
    let applied = external_cli(&[
        "merge",
        "--task",
        eid,
        "--confirmation",
        &ec.to_string(),
        "--confirm-external",
    ])
    .unwrap();
    assert_eq!(applied["status"], "external_map_applied");
    assert_eq!(applied["code_merged"], false);
    assert_eq!(
        fs::read(applied["backup"].as_str().unwrap()).unwrap(),
        original
    );
    assert_eq!(
        git::text(&main, &["rev-parse", "HEAD"]).unwrap(),
        target_head
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&ext).unwrap()).unwrap()["project"],
        "Reviewed external map"
    );
    let linked = cli(&[
        "link",
        "--task",
        id,
        "--system",
        "Dashi",
        "--reference",
        "QA-123",
    ])
    .unwrap();
    assert_eq!(linked["added"], 1);
    let mut packet = cli(&["export", "--task", id]).unwrap();
    assert_eq!(packet["references"][0]["reference"], "QA-123");
    packet["status"] = json!({"terminal":"overridden"});
    let exchange = tmp.path().join("task-exchange.json");
    fs::write(&exchange, serde_json::to_vec(&packet).unwrap()).unwrap();
    assert_eq!(
        cli(&[
            "import",
            "--task",
            id,
            "--input",
            exchange.to_str().unwrap()
        ])
        .unwrap()["added"],
        0
    );
    assert_eq!(
        cli(&["export", "--task", id]).unwrap()["status"]["terminal"],
        "merged"
    );
    if let Some(path) = std::env::var_os("ARCHMAP_WORKTASK_CLI_EVIDENCE") {
        fs::write(path,serde_json::to_vec_pretty(&json!({"task":id,"branch":draft["branch"],"baseline":draft["base"],
            "commands":["baseline","create","board","inspect","conflicts","checkpoint","observe","verify","accept","prepare","merge","link","export","import"],
            "attempt":accepted["receipt"]["attempt"],"snapshot":accepted["receipt"]["snapshot"],"commit":merged["commit"],"target_bytes_checked":true,
            "rejected":["forged event","scope conflict","missing review","stale proof","changed target","restart accepted/committed","legacy write"],
            "external_map_explicit_flag_required":true,"external_map_backup_verified":true,"external_map_keeps_target_head":true,"committed_only_retried":true,"providers":"deterministic implementation and manual review in test-only API","model_calls":0})).unwrap()).unwrap();
    }
}
