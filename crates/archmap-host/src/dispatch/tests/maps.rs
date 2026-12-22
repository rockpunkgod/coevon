use super::*;
use archmap_runtime::run_host::MapKind;

fn checkout(root: &Path) -> PathBuf {
    let repo = root.join("project");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("main.py"), "def main():\n    return 42\n").unwrap();
    git(&repo, &["init", "-q", "-b", "fixture"]);
    git(&repo, &["add", "."]);
    git(
        &repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@localhost",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    repo
}

fn prepare(p: &Project, tasks: &Path, kind: MapKind) -> Result<(Review, Prefs), String> {
    let prefs = Prefs {
        todos: vec![p.map_todo(kind)?],
        ..Prefs::default()
    };
    Ok((Review::prepare_in(p, &prefs, tasks)?, prefs))
}

#[test]
fn draft_freezes_the_method_scan_map_and_four_criteria_in_the_map_owners_stage() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = checkout(tmp.path());
    let storage = tmp.path().join("tasks");
    let (path, _) = crate::project::maps::create(
        &repo,
        Some(Path::new("maps/arch-map.json")),
        &tmp.path().join("state.json"),
    )
    .unwrap();
    let p = Project::open(&path).unwrap();
    let (r, prefs) = prepare(&p, &storage, MapKind::Draft).unwrap();
    assert_eq!(r.assignments.len(), 1);
    let role = &r.assignments["design"];
    assert_eq!(
        role.files,
        BTreeSet::from([archmap_infra::worktree::EXTERNAL_MAP.into()])
    );
    assert_eq!(role.required_tests, BTreeSet::from([MAP_CHECK.into()]));
    assert!(role.steps.is_empty());
    let id = r.freeze(&p, &prefs, &storage).unwrap();
    let h = TaskHost::open(&storage.join(id)).unwrap();
    let input = h.frozen_stage("design").unwrap();
    for expected in [
        "## 为一个项目建立地图",
        "## 维护规则",
        "## json 结构",
        "main.py",
        "handoffs",
        &fs::read_to_string(path).unwrap(),
    ] {
        assert!(input.prompt.contains(expected), "{expected}");
    }
    assert!(!input.prompt.contains("## 嵌入式项目"));
    assert_eq!(
        json!(input.acceptance),
        json!([
            {"key":"1","text":"地图核对通过"},
            {"key":"2","text":"主路的段按执行顺序排列，每段 2 到 17 步"},
            {"key":"3","text":"每一步至少有一个代码位置"},
            {"key":"4","text":"程序和外界之间的每个接口都有接口模块，或者在交付单里说明为什么没有"}
        ])
    );
    assert_eq!(input.map_work.as_ref().unwrap().kind, MapKind::Draft);
    assert!(input.map_check);
    let listing = list_in(&p.path, &p.repo, &storage).unwrap();
    let mut candidate: Value =
        serde_json::from_slice(&fs::read(&listing[0].work.map).unwrap()).unwrap();
    candidate["summary"] = "供人审阅的候选改动".into();
    fs::write(&listing[0].work.map, candidate.to_string()).unwrap();
    let mut detail = Detail::open(&listing[0]).unwrap();
    detail.diff().unwrap();
    let (files, diff, _) = detail.changes.unwrap();
    assert_eq!(files, [archmap_infra::worktree::EXTERNAL_MAP]);
    assert!(diff.contains("供人审阅的候选改动"));
    assert_eq!(listing.pending_maps().collect::<Vec<_>>(), [MapKind::Draft]);
    assert_eq!(
        Review::prepare_in(&p, &prefs, &storage).err().unwrap(),
        "已经有一项画地图的工作"
    );
}

fn repair_map(repo: &Path) -> Value {
    json!({"schema":2,"project":"核对","repo":repo,"stages":[{"id":"A","name":"主路","nodes":[
        {"id":"A1","title":"无需修改","what":"不在材料里","code":["main.py:main"]},
        {"id":"A2","title":"两个问题","what":"读取","code":["missing.py","main.py:former"]},
        {"id":"A3","title":"设置","what":"检查","code":["main.py"],"settings":["gone"]}
    ]}],"settings_source":["main.py"]})
}

#[test]
fn fix_freezes_grouped_problems_and_only_the_listed_nodes_with_custom_map_ownership() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = tmp.path().join("tasks");
    let repo = checkout(tmp.path());
    let path = tmp.path().join("external.json");
    let mut raw = repair_map(&repo);
    raw["team"] = json!({"roles":[{"id":"backend","owns":["docs/arch-map.json"],"except":[]},
        {"id":"design","owns":["ui/**"]}]});
    fs::write(&path, raw.to_string()).unwrap();
    let p = Project::open(&path).unwrap();
    assert_eq!(p.problems.as_ref().unwrap().len(), 3);
    let (r, prefs) = prepare(&p, &storage, MapKind::Fix).unwrap();
    let role = &r.assignments["backend"];
    assert_eq!(role.steps, BTreeSet::from(["A2".into(), "A3".into()]));
    assert_eq!(
        role.files,
        BTreeSet::from([archmap_infra::worktree::EXTERNAL_MAP.into()])
    );
    let id = r.freeze(&p, &prefs, &storage).unwrap();
    let h = TaskHost::open(&storage.join(id)).unwrap();
    let input = h.frozen_stage("backend").unwrap();
    assert_eq!(input.map_work.as_ref().unwrap().steps, ["A2", "A3"]);
    assert_eq!(
        json!(input.acceptance),
        json!([{"key":"1","text":"地图核对通过"},
        {"key":"2","text":"只改了列出的步骤（编号不变，删掉的步骤移到 retired）"}])
    );
    for phrase in [
        "## 维护规则",
        "A2：找不到文件 missing.py",
        "A2：main.py 里找不到 former",
        "A3：设置 gone",
        "两个问题",
    ] {
        assert!(input.prompt.contains(phrase), "{phrase}");
    }
    for phrase in [
        "无需修改",
        "## json 结构",
        "## 为一个项目建立地图",
        "本机扫描",
    ] {
        assert!(!input.prompt.contains(phrase), "{phrase}");
    }
    assert_eq!(
        Review::prepare_in(&p, &prefs, &storage).err().unwrap(),
        "已经有一项补地图的工作"
    );
}

#[test]
fn oversized_material_is_refused_with_all_three_byte_counts_before_a_worktree_exists() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = tmp.path().join("tasks");
    let repo = checkout(tmp.path());
    let path = tmp.path().join("external.json");
    let mut raw = repair_map(&repo);
    raw["stages"][0]["nodes"][1]["what"] = "x".repeat(64 * 1024).into();
    fs::write(&path, raw.to_string()).unwrap();
    let p = Project::open(&path).unwrap();
    for (kind, labels) in [
        (MapKind::Draft, ["建图方法", "本机扫描", "当前地图全文"]),
        (MapKind::Fix, ["步骤核对问题", "维护规则", "待补步骤"]),
    ] {
        let error = prepare(&p, &storage, kind).err().unwrap();
        assert!(
            error.contains("65536") && labels.iter().all(|s| error.contains(s)),
            "{error}"
        );
    }
    assert!(!storage.exists());
}

#[test]
fn a_mixed_basket_keeps_the_map_writer_separate_from_code_owned_by_the_same_role() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = tmp.path().join("tasks");
    let repo = checkout(tmp.path());
    let path = tmp.path().join("external.json");
    let mut raw = repair_map(&repo);
    raw["team"] = json!({"roles":[{"id":"design","owns":["docs/arch-map.json","main.py"]}]});
    fs::write(&path, raw.to_string()).unwrap();
    let p = Project::open(&path).unwrap();
    let prefs = Prefs {
        todos: vec![
            Todo {
                step: "A1".into(),
                checked: true,
                ..Todo::default()
            },
            p.map_todo(MapKind::Fix).unwrap(),
        ],
        ..Prefs::default()
    };
    let review = Review::prepare_in(&p, &prefs, &storage).unwrap();
    let id = review.freeze(&p, &prefs, &storage).unwrap();
    let h = TaskHost::open(&storage.join(id)).unwrap();
    let state = h.state().unwrap();
    let stages = &state.plan().assignments;
    assert_eq!(stages.len(), 2);
    assert!(stages.values().all(|a| a.role == "design"));
    for (stage, a) in stages {
        let input = h.frozen_stage(stage).unwrap();
        if a.files.contains("main.py") {
            assert!(a.files.len() == 1 && input.acceptance.is_empty() && !input.map_check);
            assert!(input.map_work.is_none() && !input.prompt.contains("步骤核对问题"));
        } else {
            assert_eq!(
                a.files,
                BTreeSet::from([archmap_infra::worktree::EXTERNAL_MAP.into()])
            );
            assert_eq!(a.steps, BTreeSet::from(["A2".into(), "A3".into()]));
            assert!(input.map_check && input.acceptance.len() == 2);
        }
    }
}

#[test]
fn deselecting_the_map_preserves_tests_named_by_the_step_or_the_user() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = checkout(tmp.path());
    fs::create_dir(repo.join("docs")).unwrap();
    let path = repo.join("docs/arch-map.json");
    let files = ["main.py", "docs/arch-map.json"];
    let map = json!({"schema":2,"project":"范围","repo":repo,
    "team":{"roles":[{"id":"design","owns":files}]},
    "stages":[{"id":"A","nodes":[
        {"id":"A1","title":"入口","code":files},
        {"id":"A2","title":"校验","code":files,"tests":[MAP_CHECK]}
    ]}]});
    fs::write(&path, map.to_string()).unwrap();
    git(&repo, &["add", "docs/arch-map.json"]);
    git(
        &repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@localhost",
            "commit",
            "-qm",
            "map",
        ],
    );
    let p = Project::open(&path).unwrap();
    for (step, manual, required) in [
        ("A1", false, false),
        ("A1", true, true),
        ("A2", false, true),
    ] {
        let tasks = tmp.path().join(format!("tasks-{step}-{manual}"));
        let prefs = Prefs {
            todos: vec![Todo {
                step: step.into(),
                checked: true,
                ..Todo::default()
            }],
            ..Prefs::default()
        };
        let mut review = Review::prepare_in(&p, &prefs, &tasks).unwrap();
        assert!(
            review.assignments["design"]
                .required_tests
                .contains(MAP_CHECK)
        );
        if manual {
            review.require_test("design", MAP_CHECK).unwrap();
        }
        review
            .set_scope("design", p.map_file.clone(), false)
            .unwrap();
        assert_eq!(
            review.assignments["design"]
                .required_tests
                .contains(MAP_CHECK),
            required
        );
        let id = review.freeze(&p, &prefs, &tasks).unwrap();
        let h = TaskHost::open(&tasks.join(id)).unwrap();
        assert!(!h.frozen_stage("design").unwrap().map_check);
        assert_eq!(
            h.state().unwrap().plan().assignments["design"]
                .required_tests
                .contains(MAP_CHECK),
            required
        );
    }
}
