use archmap_core::{
    facts::{FactProvider, SymbolQuery},
    Direction,
};
use archmap_infra::{
    facts::{BuildContext, Index},
    Workspace,
};
use std::{fs, process::Command};

#[test]
#[ignore = "uses the separately installed, SHA-256 pinned CBM 0.9.0"]
fn attributed_globals_leave_one_verified_anchor_for_c_and_cpp() {
    for (file, prefix, declaration, symbol) in [
        ("port.c", "", "slot_count(void)", "slot_count"),
        (
            "port.cpp",
            "struct Queue { int count(); };\n",
            "Queue::count()",
            "Queue::count",
        ),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(temp.path()).unwrap();
        let ws = Workspace {
            source: repo.clone(),
            repo,
        };
        let start = prefix.lines().count() + 2;
        let src = format!("{prefix}static int slots __attribute__((unused));\nint {declaration}\n{{\n return slots;\n}}\n");
        fs::write(ws.repo.join(file), src).unwrap();
        let doc = serde_json::from_value(serde_json::json!({
            "schema":2, "project":"queues","stages":[{"id":"A","name":"Queues","main":true,"nodes":[
                {"id":"A1","title":"Count","what":"Count slots","code":[format!("{file}:{symbol}")],
                 "anchors":[{"id":"slot","kind":"symbol","file":file,"symbol":symbol}]}]}]
        }))
        .unwrap();
        archmap_infra::anchors::with_diagnostics(&doc, &ws, |rows| {
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0]["status"], "verified", "{rows:?}");
            assert_eq!(
                rows[0]["source"]["range"],
                serde_json::json!({"start_line":start,"end_line":start+3})
            );
            let (ok, message) = archmap_infra::check::run_with_diagnostics(&doc, &ws, &rows)?;
            assert!(ok, "{message}");
            Ok(())
        })
        .unwrap();
    }
}

#[test]
#[ignore = "uses the separately installed, SHA-256 pinned CBM 0.9.0"]
fn standalone_sources_keep_a_scoped_snapshot_without_git() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    let source = repo.join("nested");
    fs::create_dir(&source).unwrap();
    let file = source.join("unit.c");
    fs::write(&file, "int sample(void){return 3;}\n").unwrap();
    fs::write(source.join("en.ftl"), "pay = Pay\n").unwrap();
    fs::write(source.join("fr.ftl"), "pay = {\n").unwrap();
    fs::write(repo.join("outside.ftl"), "pay = {\n").unwrap();
    fs::create_dir(source.join("tests")).unwrap();
    fs::write(source.join("tests/sample.ftl"), "pay = {\n").unwrap();
    let ws = Workspace {
        repo: repo.clone(),
        source,
    };
    let index = Index::refresh(&Index::installed(), &ws).unwrap();
    assert_eq!(index.snapshot().commit, None);
    assert_eq!(index.snapshot().root, "nested");
    assert!(index.includes("nested/unit.c"));
    let map = archmap_infra::first_map::from_index(&repo, "App", "en", &index, &|_| {}).unwrap();
    assert_eq!(map["draft"]["coverage"]["files"], 1);
    assert_eq!(
        map["guideSources"]["files"],
        serde_json::json!(["en.ftl", "fr.ftl"])
    );
    let doc = serde_json::from_value(map).unwrap();
    let guide = archmap_infra::guide::overview(&doc, &ws).unwrap();
    let d = &guide["diagnostics"];
    assert_eq!(d["translationFiles"], 2);
    assert_eq!(d["errors"], 1);
    assert_eq!(d["entries"][0]["at"]["file"], "nested/fr.ftl");
    let query = SymbolQuery {
        symbol: Some("sample".into()),
        ..Default::default()
    };
    assert_eq!(index.locate(index.snapshot(), &query).unwrap().len(), 1);
    fs::write(repo.join("unrelated.txt"), "outside selected scope").unwrap();
    index.ensure_fresh().unwrap();
    fs::write(file, "int sample(void){return 4;}\n").unwrap();
    assert!(index
        .locate(index.snapshot(), &query)
        .unwrap_err()
        .starts_with("SOURCE_CHANGED"));
}

#[test]
#[ignore = "uses the separately installed, SHA-256 pinned CBM 0.9.0"]
fn cached_impact_preserves_direction_limits_and_source_binding() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    let file = repo.join("worker.py");
    fs::write(&file, "def leaf():\n    return 1\n\ndef middle():\n    return leaf()\n\ndef top():\n    return middle()\n").unwrap();
    let index = Index::refresh(
        &Index::installed(),
        &Workspace {
            source: repo.clone(),
            repo,
        },
    )
    .unwrap();
    let query = SymbolQuery {
        symbol: Some("middle".into()),
        ..Default::default()
    };
    let impact = |dir, limit| index.impact(index.snapshot(), &query, dir, 1, limit);
    fn pairs(view: &serde_json::Value) -> Vec<(&str, &str)> {
        view["relations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|edge| {
                (
                    edge["from"]["qualified_name"].as_str().unwrap(),
                    edge["to"]["qualified_name"].as_str().unwrap(),
                )
            })
            .collect::<Vec<_>>()
    }
    let calls_leaf = ("middle", "leaf");
    let from_top = ("top", "middle");
    assert_eq!(pairs(&impact(Direction::Up, 3).unwrap()), [from_top]);
    assert_eq!(pairs(&impact(Direction::Down, 3).unwrap()), [calls_leaf]);
    assert_eq!(
        pairs(&impact(Direction::Both, 3).unwrap()),
        [calls_leaf, from_top]
    );
    let limited = impact(Direction::Both, 2).unwrap();
    assert_eq!(pairs(&limited), [calls_leaf]);
    assert_eq!(limited["truncated"], true);
    fs::write(file, "def middle():\n    return 0\n").unwrap();
    assert!(impact(Direction::Both, 2)
        .unwrap_err()
        .starts_with("SOURCE_CHANGED"));
}

#[test]
#[ignore = "uses the separately installed, SHA-256 pinned CBM 0.9.0"]
fn changed_source_invalidates_a_view_built_from_anchor_diagnostics() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    let file = repo.join("unit.c");
    fs::write(&file, "int sample(void){return 3;}\n").unwrap();
    let ws = Workspace {
        source: repo.clone(),
        repo,
    };
    // A map without steps fails the check by design (v3.3), so the fixture has one step besides its module.
    let doc = serde_json::from_value(serde_json::json!({
        "schema": 2, "project": "fixture",
        "stages": [{"id":"A","name":"Run","main":true,"nodes":[{"id":"A1","title":"Run","what":"Runs the sample",
                     "code":["unit.c"],"anchors":[{"id":"a1","kind":"file","file":"unit.c"}]}]}],
        "modules": [{"id":"unit","name":"unit","code":["unit.c"],
                     "anchors":[{"id":"a1","kind":"file","file":"unit.c"}]}]
    }))
    .unwrap();
    let error = archmap_infra::anchors::with_diagnostics(&doc, &ws, |rows| {
        assert_eq!(rows[0]["status"], "verified");
        assert_eq!(rows[0]["snapshot"]["engine"], "cbm");
        assert!(archmap_infra::check::run_with_diagnostics(&doc, &ws, &rows)?.0);
        fs::write(&file, "int sample(void){return 4;}\n").unwrap();
        Ok(())
    })
    .unwrap_err();
    assert!(error.starts_with("SOURCE_CHANGED"), "{error}");
}

#[test]
#[ignore = "uses the separately installed, SHA-256 pinned CBM 0.9.0"]
fn pinned_build_inputs_invalidate_a_live_index() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("work");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("unit.c"), "int sample(void){ return 7; }\n").unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    ] {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    let repo = dunce::canonicalize(repo).unwrap();
    let ws = Workspace {
        source: repo.clone(),
        repo,
    };
    let db = temp.path().join("compile_commands.json");
    let driver = temp.path().join("fixture-driver");
    fs::write(&db, "[]").unwrap();
    fs::write(&driver, "identity only").unwrap();
    let refresh = || {
        Index::refresh_with_context(
            &Index::installed(),
            &ws,
            Some(BuildContext::open(&db, &driver).unwrap()),
        )
        .unwrap()
    };
    let first = refresh();
    fs::write(
        ws.repo.join("activity.log"),
        "new log outside the source manifest",
    )
    .unwrap();
    first.ensure_fresh().unwrap();
    let query = SymbolQuery {
        symbol: Some("sample".into()),
        ..Default::default()
    };
    assert_eq!(first.locate(first.snapshot(), &query).unwrap().len(), 1);
    fs::write(&db, "[ ]").unwrap();
    assert!(first
        .locate(first.snapshot(), &query)
        .unwrap_err()
        .starts_with("SOURCE_CHANGED"));
    let second = refresh();
    assert_ne!(
        first.snapshot().build_context_fingerprint,
        second.snapshot().build_context_fingerprint
    );
    assert!(second
        .locate(first.snapshot(), &query)
        .unwrap_err()
        .starts_with("INDEX_STALE"));
    fs::write(&driver, "replaced compiler").unwrap();
    assert!(second
        .locate(second.snapshot(), &query)
        .unwrap_err()
        .starts_with("SOURCE_CHANGED"));
    fs::remove_file(&driver).unwrap();
    assert!(second
        .ensure_fresh()
        .unwrap_err()
        .starts_with("SOURCE_CHANGED"));
}
