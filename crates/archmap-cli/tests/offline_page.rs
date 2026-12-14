//! `build --html` writes a page in the interface's language; `--drill` adds the code's functions when the code reader
//! can read them, and otherwise says so and writes the page without them.
use serde_json::json;
use std::{fs, path::Path, process::Command};

fn coevon(map: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_coevon"));
    command
        .env_remove("ARCHMAP_TASK_REPO")
        .env_remove("ARCHMAP_TASK_MAP")
        .arg("--map")
        .arg(map);
    command
}

#[test]
fn a_page_without_a_code_reader_is_still_written_without_functions() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    fs::create_dir_all(repo.join("docs")).unwrap();
    fs::write(repo.join("main.py"), "def run():\n    return 1\n").unwrap();
    let map = repo.join("docs/arch-map.json");
    let doc = json!({
        "schema": 2, "project": "Demo", "root": ".",
        "stages": [{"id": "A", "name": "start", "main": true,
            "nodes": [{"id": "A1", "title": "run", "what": "runs", "code": ["main.py:run"]}]}],
    });
    fs::write(&map, doc.to_string()).unwrap();
    let out = coevon(&map)
        .env("COEVON_CBM", repo.join("no-such-reader.exe"))
        .env("ARCHMAP_LANGUAGE", "en")
        .args(["build", "--html", "--drill"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(
        stderr.contains("Couldn't read the functions and calls"),
        "{stderr}"
    );
    // What to do, not the reader's own code and words.
    assert!(
        stderr.contains("The code-reading component installed with Coevon can't be found."),
        "{stderr}"
    );
    for internal in ["ENGINE_UNAVAILABLE", "CBM", "amd64"] {
        assert!(!stderr.contains(internal), "{stderr}");
    }
    let html = fs::read_to_string(repo.join("docs/arch-map.html")).unwrap();
    assert!(html.starts_with("<html lang=\"en\" dir=\"ltr\">"));
    assert!(html.contains("<title>Demo architecture map</title>"));
    assert!(!html.contains(r#""drill":"#));
    // The drill-down belongs to the web page.
    assert!(!coevon(&map)
        .args(["build", "--drill"])
        .output()
        .unwrap()
        .status
        .success());
}
