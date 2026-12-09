use std::{fs, process::Command};
#[test]
fn mapless_check_and_release_run_have_no_launcher_or_side_effects() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("repo");
    fs::create_dir(&repo).unwrap();
    let brief = temp.path().join("brief");
    fs::write(&brief, "do work").unwrap();
    let invoke = |on: &str, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_archmap"))
            .current_dir(&repo)
            .env("ARCHMAP_EXTENSIONS", on)
            .env(
                "ARCHMAP_DESKTOP_STATE",
                temp.path().join("data/workspace.json"),
            )
            .args(args)
            .output()
            .unwrap()
    };
    assert!(invoke("", &["team", "check"]).status.success());
    let o = invoke(
        "strict",
        &["team", "run", "--brief", brief.to_str().unwrap()],
    );
    assert!(!o.status.success());
    assert_eq!(String::from_utf8_lossy(&o.stderr).trim(), "TEAM_DISABLED");
    assert!(!invoke(
        "team",
        &[
            "team",
            "run",
            "--brief",
            brief.to_str().unwrap(),
            "--launcher",
            "fake"
        ]
    )
    .status
    .success());
    assert!(!temp.path().join("data").exists());
    assert_eq!(fs::read_dir(repo).unwrap().count(), 0);
}
