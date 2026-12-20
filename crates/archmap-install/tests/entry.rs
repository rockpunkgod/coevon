//! The installed `bin\coevon.exe` is the `coevon` command: it runs the selected release's CLI with the same arguments,
//! output and exit code. The release's "CLI" here is a copy of the manager itself, which answers `--version` and
//! `status` and rejects unknown commands with exit code 2.
#![cfg(windows)]
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    process::{Command, Output},
};

const MANAGER: &str = env!("CARGO_BIN_EXE_coevon-install");

fn digest(path: &Path) -> String {
    format!("{:x}", Sha256::digest(fs::read(path).unwrap()))
}

fn run(program: &Path, args: &[&str]) -> Output {
    Command::new(program).args(args).output().unwrap()
}

#[test]
fn the_coevon_command_forwards_arguments_output_and_exit_code() {
    let area = tempfile::tempdir().unwrap();
    let package = area.path().join("payload");
    let mut files = BTreeMap::new();
    for name in [
        "coevon.exe",
        "coevon-desktop.exe",
        "coevon-desktop.dll",
        "coevon-host.exe",
        "third-party/dependencies.json",
    ] {
        let file = package.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        if name == "coevon.exe" {
            fs::copy(MANAGER, &file).unwrap();
        } else {
            fs::write(&file, name).unwrap();
        }
        files.insert(name.to_owned(), digest(&file));
    }
    let manifest = serde_json::json!({"format": 1, "release": "entry-test", "files": files});
    fs::write(package.join("manifest.json"), manifest.to_string()).unwrap();

    let root = area.path().join("root");
    let installed = run(
        Path::new(MANAGER),
        &[
            "--root",
            root.to_str().unwrap(),
            "install",
            "--package",
            package.to_str().unwrap(),
        ],
    );
    assert!(installed.status.success(), "{installed:?}");
    let entry = root.join("bin").join("coevon.exe");
    assert_eq!(digest(&entry), digest(Path::new(MANAGER)));

    let version = run(&entry, &["--version"]);
    assert!(version.status.success(), "{version:?}");
    let text = String::from_utf8(version.stdout).unwrap();
    assert!(text.starts_with("coevon-install "), "{text}");

    let status = run(&entry, &["status", "--root", root.to_str().unwrap()]);
    assert!(status.status.success(), "{status:?}");
    let selected: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(selected["release"], "entry-test");

    let refused = run(&entry, &["no-such-command"]);
    assert_eq!(refused.status.code(), Some(2), "{refused:?}");
    assert!(!refused.stderr.is_empty());

    // The launcher in the root keeps working as before.
    let launcher = run(
        &root.join("Coevon.exe"),
        &["launch", "--cli", "--", "--version"],
    );
    assert!(launcher.status.success(), "{launcher:?}");
    assert!(String::from_utf8(launcher.stdout)
        .unwrap()
        .starts_with("coevon-install "));
}
