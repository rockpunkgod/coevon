//! `coevon trace` and `coevon report`: what they find and say, without a code reader (the places and files are there,
//! the functions below them are not) and, where the pinned reader is installed, with it. Never a browser, never a write
//! into the project.
mod common;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const ORDERS: &str = "from fastapi import APIRouter\n\nrouter = APIRouter()\n\n\ndef load(id):\n    if not id:\n        raise ValueError(f\"Order {id} was not found\")\n    return id\n\n\n@router.get(\"/orders/{id}\")\ndef read_order(id):\n    return load(id)\n";
const PAGE: &str = "export function show() { return 1; }\n";

struct Shop {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    repo: PathBuf,
}

impl Shop {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let repo = root.join("shop");
        fs::create_dir_all(repo.join("web")).unwrap();
        fs::write(repo.join("orders.py"), ORDERS).unwrap();
        fs::write(repo.join("web/page.js"), PAGE).unwrap();
        fs::write(repo.join("old.py"), "x = 1\n").unwrap();
        let shop = Self {
            _tmp: tmp,
            root,
            repo,
        };
        shop.git(&["init", "-q"]);
        shop.git(&["add", "-A"]);
        shop.git(&["commit", "-qm", "shop"]);
        shop
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// The command with a state folder of its own; `reader`: the reader to use, or one that isn't there.
    fn coevon(&self, reader: Option<&Path>) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_coevon"));
        for name in ["ARCHMAP_TASK_REPO", "ARCHMAP_TASK_MAP", "COEVON_MAPS"] {
            command.env_remove(name);
        }
        command
            .env("ARCHMAP_LANGUAGE", "en")
            .env(
                "ARCHMAP_DESKTOP_STATE",
                self.root.join("state/workspace.json"),
            )
            .env("ARCHMAP_ACTIVITY_ROOT", self.root.join("activity"))
            .env("COEVON_HOME", self.root.join("coevon"))
            .env(
                "COEVON_CBM",
                reader.map_or_else(|| self.root.join("no-such-reader"), Path::to_path_buf),
            )
            .current_dir(&self.repo);
        command
    }

    fn json(&self, args: &[&str]) -> Value {
        said(
            &self
                .coevon(None)
                .args(args)
                .args(["--no-open", "--json"])
                .output()
                .unwrap(),
        )
    }
}

fn said(out: &Output) -> Value {
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    let text = String::from_utf8(out.stdout.clone()).unwrap();
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}\n{stderr}"))
}

fn page(done: &Value) -> String {
    fs::read_to_string(done["html"].as_str().unwrap()).unwrap()
}

#[test]
fn a_trace_opens_the_page_on_the_code_behind_an_address_and_keeps_its_query_out() {
    let shop = Shop::new();
    let done = shop.json(&["trace", "GET /api/v1/orders/42?token=PRIVATE HTTP/1.1 500"]);
    let found = &done["found"];
    assert_eq!(found["headline"], "GET /api/v1/orders/42");
    assert_eq!(found["assumed"]["prefix"], "/api/v1");
    assert_eq!(found["places"][0]["name"], "read_order", "{found}");
    assert_eq!(found["places"][0]["file"], "orders.py");
    assert_eq!(found["places"][0]["start"], true);
    // What it calls is there too, after it.
    assert_eq!(found["places"][1]["name"], "load");
    assert_eq!(found["links"][0]["kind"], "call");
    let brief = found["brief"].as_str().unwrap();
    assert!(brief.contains("read_order  orders.py:12"), "{brief}");
    let page = page(&done);
    assert!(page.contains("\"found\"") && !page.contains("PRIVATE"));
    assert_eq!(shop.git(&["status", "--porcelain", "--ignored"]), "");

    // A page made afterwards by `coevon map` opens on the map again.
    let map = shop.json(&["map"]);
    assert!(map.get("found").is_none());
    assert!(!self::page(&map).contains("\"assumed\""));
}

#[test]
fn a_trace_reads_a_log_from_standard_input_and_says_plainly_when_nothing_is_found() {
    use std::{io::Write, process::Stdio};
    let shop = Shop::new();
    let mut child = shop
        .coevon(None)
        .args(["trace", "--no-open", "--json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"started\nValueError: Order 42 was not found\n")
        .unwrap();
    let done = said(&child.wait_with_output().unwrap());
    assert_eq!(done["found"]["places"][0]["name"], "load");
    assert_eq!(done["found"]["assumed"]["kind"], "template");

    let out = shop
        .coevon(None)
        .args(["trace", "nothing says this here", "--no-open"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.starts_with("Nothing in the code matches this."),
        "{text}"
    );
}

#[test]
fn a_report_says_what_changed_and_whether_it_kept_to_the_allowed_files() {
    let shop = Shop::new();
    // Nothing changed: nothing to open.
    let out = shop.coevon(None).arg("report").output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("Nothing has changed since"));

    fs::write(
        shop.repo.join("orders.py"),
        ORDERS.replace("not id", "id is None"),
    )
    .unwrap();
    fs::write(shop.repo.join("web/new.js"), PAGE).unwrap();
    fs::remove_file(shop.repo.join("old.py")).unwrap();
    let open = shop.json(&["report"]);
    let report = &open["report"];
    let files: Vec<_> = report["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["file"].as_str().unwrap(), f["state"].as_str().unwrap()))
        .collect();
    assert_eq!(
        files,
        [
            ("old.py", "deleted"),
            ("orders.py", "changed"),
            ("web/new.js", "new")
        ]
    );
    assert_eq!(report["scope"]["state"], "none");
    assert_eq!(report["verdict"], "look");
    // Without the code reader it doesn't claim that nothing is affected.
    assert_eq!(report["read"], false);
    assert!(report["brief"]
        .as_str()
        .unwrap()
        .contains("what it affects is unknown"));

    let out_of = &shop.json(&["report", "--allow", "orders.py", "--allow", "we"])["report"];
    assert_eq!(out_of["scope"]["state"], "out");
    assert_eq!(
        out_of["scope"]["out"],
        serde_json::json!(["old.py", "web/new.js"])
    );
    assert_eq!(out_of["verdict"], "stop");
    let inside = &shop.json(&[
        "report",
        "--allow",
        "orders.py",
        "--allow",
        "web/",
        "--allow",
        "old.py",
    ])["report"];
    assert_eq!(inside["scope"]["state"], "in");
    // No test: still for the person to check.
    assert_eq!(inside["verdict"], "look");
    let outside = shop
        .coevon(None)
        .args(["report", "--allow", "../other", "--no-open"])
        .output()
        .unwrap();
    assert!(!outside.status.success());

    shop.git(&["add", "-A"]);
    shop.git(&["commit", "-qm", "change"]);
    let since = shop.json(&["report", "--since", "HEAD~1"]);
    assert_eq!(since["report"]["count"], 3);
    assert_eq!(since["report"]["base"], "HEAD~1");
}

#[test]
fn a_report_runs_the_persons_test_and_strict_ends_with_an_error() {
    let shop = Shop::new();
    fs::write(shop.repo.join("web/page.js"), "export const a = 1;\n").unwrap();
    let passed = &shop.json(&["report", "--allow", "web", "--test", "git --version"])["report"];
    assert_eq!(passed["test"]["passed"], true, "{passed}");
    assert_eq!(passed["verdict"], "ok");
    let failing = ["report", "--allow", "web", "--test", "git no-such-command"];
    let failed = &shop.json(&failing)["report"];
    assert_eq!(failed["test"]["passed"], false);
    assert_eq!(failed["verdict"], "stop");
    let strict = shop
        .coevon(None)
        .args(failing)
        .args(["--strict", "--no-open"])
        .output()
        .unwrap();
    assert!(!strict.status.success());
    // What the test itself leaves behind is not part of the change.
    let left = &shop.json(&["report", "--test", "git init -q left-by-test"])["report"];
    assert_eq!(left["count"], 1);
    assert_eq!(left["test"]["passed"], true);
}

#[test]
fn a_report_needs_git_and_a_commit_that_is_there() {
    let shop = Shop::new();
    let plain = shop.root.join("plain");
    fs::create_dir(&plain).unwrap();
    fs::write(plain.join("a.py"), "a = 1\n").unwrap();
    let out = shop
        .coevon(None)
        .arg("report")
        .arg(&plain)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("needs a Git repository"));
    let out = shop
        .coevon(None)
        .args(["report", "--since", "no-such-branch"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).contains("no-such-branch"));
}

#[test]
fn with_the_reader_a_report_names_the_functions_that_use_what_changed() {
    let Some(reader) = common::reader() else {
        return;
    };
    let shop = Shop::new();
    fs::write(
        shop.repo.join("orders.py"),
        ORDERS.replace("not id", "id is None"),
    )
    .unwrap();
    let out = shop
        .coevon(Some(&reader))
        .args(["report", "--no-open", "--json"])
        .output()
        .unwrap();
    let done = said(&out);
    let report = &done["report"];
    assert_eq!(
        report["files"][0]["functions"][0]["name"], "load",
        "{report}"
    );
    assert_eq!(report["affected"][0]["name"], "read_order");
    assert_eq!(report["affected"][0]["uses"], "load");
}

#[test]
fn setting_up_a_project_and_its_first_map_are_in_the_persons_language() {
    let chinese = |s: &str| s.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c));
    for (tag, expected) in [("en_US.UTF-8", false), ("zh_CN.UTF-8", true)] {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("linux");
        // The shape of a kernel tree gets a folder overview, which needs no code reader.
        for file in [
            "Kbuild",
            "Makefile",
            "init/main.c",
            "include/linux/kernel.h",
            "kernel/fork.c",
            "drivers/device.c",
        ] {
            let file = repo.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "/* fixture */").unwrap();
        }
        assert!(std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success());
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_coevon"))
            .arg("--repo")
            .arg(&repo)
            .args(["init", "--agents"])
            .env_remove("ARCHMAP_LANGUAGE")
            .env("LC_ALL", tag)
            .env("ARCHMAP_DATA_DIR", tmp.path().join("data"))
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success() && !said.is_empty(), "{said}");
        assert_eq!(chinese(&said), expected, "{said}");
        let map = std::fs::read_to_string(repo.join("docs/arch-map.json")).unwrap();
        assert_eq!(chinese(&map), expected, "{map}");
    }
}
