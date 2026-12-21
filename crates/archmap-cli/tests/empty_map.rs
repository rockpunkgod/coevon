use serde_json::{json, Value};
use std::{fs, process::Command};

#[test]
fn export_and_check_an_empty_external_map() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir(&repo).unwrap();
    let map = tmp.path().join("arch-map.json");
    let raw = json!({"schema":2,"project":"空地图","repo":repo,"root":".","stages":[],"modules":[],"history":[]}).to_string();
    fs::write(&map, &raw).unwrap();
    let run = |command: &str| {
        Command::new(env!("CARGO_BIN_EXE_coevon"))
            .env("ARCHMAP_ACTIVITY_ROOT", tmp.path().join("activity"))
            .arg("--map")
            .arg(&map)
            .arg("--repo")
            .arg(&repo)
            .arg(command)
            .output()
            .unwrap()
    };
    let export = run("export");
    assert!(
        export.status.success(),
        "{}",
        String::from_utf8_lossy(&export.stderr)
    );
    let view: Value = serde_json::from_slice(&export.stdout).unwrap();
    assert_eq!(view["stages"], json!([]));
    assert_eq!(view["resolved"]["problems"], json!(["地图上还没有步骤"]));
    let check = run("check");
    assert_eq!(check.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(check.stdout)
            .unwrap()
            .lines()
            .last()
            .unwrap()
            .trim(),
        "地图上还没有步骤"
    );
    assert_eq!(fs::read_to_string(map).unwrap(), raw);
}

#[test]
fn missing_reader_keeps_locations_but_reports_one_incomplete_check() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir(&repo).unwrap();
    let map = repo.join("map.json");
    let files = ["a.rs", "b.rs"];
    for file in files {
        fs::write(repo.join(file), "").unwrap();
    }
    let raw = json!({"schema":2, "project":"App", "root":".", "stages":[{
        "id":"A","name":"App","nodes":[
            {"id":"A1","title":"Go","what":"Go","code":files,"anchors":[
                {"id":"a1","file":"a.rs","kind":"file"},
                {"id":"a2","file":"b.rs","kind":"file"}
            ]},
            {"id":"A2","title":"Gone","what":"Gone","code":["removed.rs"]}
        ]
    }]})
    .to_string();
    fs::write(&map, &raw).unwrap();
    let run = |command: &str| {
        Command::new(env!("CARGO_BIN_EXE_coevon"))
            .env("ARCHMAP_ACTIVITY_ROOT", tmp.path().join("activity"))
            .env("COEVON_CBM", repo.join("missing.exe"))
            .env("ARCHMAP_LANGUAGE", "en")
            .arg("--map")
            .arg(&map)
            .arg("--repo")
            .arg(&repo)
            .arg(command)
            .output()
            .unwrap()
    };
    let export = run("export");
    assert!(export.status.success(), "{export:?}");
    let view: Value = serde_json::from_slice(&export.stdout).unwrap();
    let resolved = &view["resolved"];
    assert_eq!(resolved["check_incomplete"], true);
    assert_eq!(resolved["problems"].as_array().unwrap().len(), 1);
    let anchors = resolved["anchors"].as_array().unwrap();
    assert_eq!(anchors.len(), 3);
    assert_eq!(
        anchors
            .iter()
            .filter(|a| a["flags"] == json!(["index_unavailable"]))
            .count(),
        2
    );
    for command in ["check", "build"] {
        let result = run(command);
        assert_eq!(result.status.code(), Some(1));
        let error = String::from_utf8(result.stderr).unwrap();
        assert_eq!(error.matches("ENGINE_UNAVAILABLE").count(), 1, "{error}");
        assert!(error.contains("removed.rs"), "{error}");
    }
    assert!(!map.with_extension("md").exists());
    assert_eq!(fs::read_to_string(map).unwrap(), raw);
}
