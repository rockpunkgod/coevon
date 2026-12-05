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
        Command::new(env!("CARGO_BIN_EXE_archmap"))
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
