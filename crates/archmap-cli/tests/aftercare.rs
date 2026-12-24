//! What Coevon does once an AI tool has worked (`coevon init --agents --report --commits`): the report Claude Code and
//! Codex show when they have finished, and the check before a commit. Every project, hook and setting is disposable;
//! no editor is started.
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

struct Shop {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    repo: PathBuf,
}

const REPORT: &[&str] = &["init", "--agents", "--client", "claude,codex", "--report"];
const LIMIT: &[&str] = &[
    "init",
    "--agents",
    "--client",
    "claude,codex",
    "--allow",
    "stage:A",
];

impl Shop {
    /// A project with a map and one commit.
    fn new() -> Self {
        let shop = Self::uncommitted();
        shop.git(&["add", "-A"]);
        shop.git(&["commit", "-qm", "shop"]);
        shop
    }

    fn uncommitted() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        // A folder name a shell would split.
        let repo = root.join("示例 shop");
        let shop = Self {
            _tmp: tmp,
            root,
            repo,
        };
        shop.set("pay.py", "def pay():\n    return 1\n");
        shop.set("login.py", "def login():\n    return 2\n");
        shop.set(
            "docs/arch-map.json",
            &json!({"schema":2,"project":"shop","start":"A1","stages":[
                {"id":"A","name":"Pay","main":true,"nodes":[{"id":"A1","title":"Pay","code":["pay.py:pay"]}]},
                {"id":"B","name":"Login","nodes":[{"id":"B1","title":"Login","code":["login.py:login"]}]}
            ]})
            .to_string(),
        );
        shop.git(&["init", "-q", "-b", "main"]);
        // A person's own settings must not reach the test, such as hooks kept in one place for every project.
        shop.git(&["config", "core.hooksPath", ".git/hooks"]);
        shop.git(&["config", "core.autocrlf", "false"]);
        // Git's upkeep after a commit runs on beside the test and can clear away a worktree that is only half made.
        shop.git(&["config", "maintenance.auto", "false"]);
        shop.git(&["config", "user.name", "t"]);
        shop.git(&["config", "user.email", "t@example.invalid"]);
        shop
    }

    fn set(&self, file: &str, text: &str) {
        let path = self.repo.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.repo.join(file)).unwrap()
    }

    fn env<'a>(&self, command: &'a mut Command) -> &'a mut Command {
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
            .env("COEVON_CBM", self.root.join("no-such-reader"))
            .current_dir(&self.repo)
    }

    fn try_git(&self, args: &[&str]) -> Output {
        self.env(&mut Command::new("git"))
            .args(args)
            .output()
            .unwrap()
    }

    fn git(&self, args: &[&str]) {
        let out = self.try_git(args);
        assert!(out.status.success(), "git {args:?} {out:?}");
    }

    fn coevon(&self, args: &[&str]) -> Output {
        self.env(&mut Command::new(env!("CARGO_BIN_EXE_coevon")))
            .args(args)
            .output()
            .unwrap()
    }

    fn done(&self, args: &[&str]) -> Value {
        let out = self.coevon(args);
        assert!(out.status.success(), "{args:?} {out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    /// What the tool shows when it has finished; nothing when Coevon has nothing to say.
    fn finished(&self, event: &str) -> Option<String> {
        let mut child = self
            .env(&mut Command::new(env!("CARGO_BIN_EXE_coevon")))
            .args(["finish"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(event.as_bytes());
        let out = child.wait_with_output().unwrap();
        // The tool's own work never fails because of it.
        assert!(out.status.success(), "{out:?}");
        if out.stdout.is_empty() {
            return None;
        }
        let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(answer.as_object().unwrap().len(), 1, "{answer}");
        Some(answer["systemMessage"].as_str().unwrap().to_owned())
    }

    fn stop(&self) -> Option<String> {
        self.finished(&stop_in(&self.repo))
    }

    fn refused(&self, args: &[&str]) -> String {
        let out = self.try_git(args);
        assert!(!out.status.success(), "{args:?} went through");
        String::from_utf8(out.stderr).unwrap()
    }
}

fn stop_in(cwd: &Path) -> String {
    json!({"hook_event_name":"Stop","cwd":cwd,"stop_hook_active":false}).to_string()
}

#[test]
fn a_finished_tool_shows_what_it_changed_once() {
    let shop = Shop::new();
    let own = json!({"hooks":[{"type":"command","command":"say done"}]});
    shop.set(
        ".claude/settings.local.json",
        &json!({"hooks":{"Stop":[own]}}).to_string(),
    );
    let done = shop.done(REPORT);
    assert_eq!(done["report"], json!(["claude", "codex"]));
    let settings: Value = serde_json::from_str(&shop.read(".claude/settings.local.json")).unwrap();
    assert_eq!(settings["hooks"]["Stop"][0], own);
    let ours = &settings["hooks"]["Stop"][1]["hooks"][0];
    assert!(ours["command"].as_str().unwrap().contains(" finish "));
    assert!(ours["timeout"].as_u64().unwrap() >= 60);
    assert_eq!(shop.done(REPORT)["changed"], false);

    // What setting it up wrote is not a tool's work.
    assert_eq!(shop.stop(), None);
    shop.set("login.py", "def login():\n    return 3\n");
    let said = shop.stop().unwrap();
    assert!(said.contains("1 file was changed."), "{said}");
    assert!(said.contains("No test was run."), "{said}");
    let page = said.lines().last().unwrap().split_once(": ").unwrap().1;
    let page = fs::read_to_string(page).unwrap();
    assert!(page.contains("login.py"));
    assert_eq!(shop.stop(), None, "said twice");

    // The person accepts it. A tool that then commits its own work is still reported on.
    shop.git(&["add", "-A"]);
    shop.git(&["commit", "-qm", "accepted"]);
    assert_eq!(shop.stop(), None);
    shop.set("pay.py", "def pay():\n    return 4\n");
    shop.git(&["commit", "-qam", "by the tool"]);
    let said = shop.stop().unwrap();
    assert!(said.contains("1 file was changed."), "{said}");
    assert_eq!(shop.stop(), None);

    shop.done(&["init", "--agents", "--no-report"]);
    let settings: Value = serde_json::from_str(&shop.read(".claude/settings.local.json")).unwrap();
    assert_eq!(settings, json!({"hooks":{"Stop":[own]}}));
    assert!(!shop.repo.join(".codex/hooks.json").exists());
    shop.set("pay.py", "def pay():\n    return 5\n");
    assert_eq!(shop.stop(), None);
}

#[test]
fn work_that_arrives_with_a_pull_is_not_put_down_to_the_tool() {
    let shop = Shop::new();
    shop.done(REPORT);
    shop.git(&["add", "-A"]);
    shop.git(&["commit", "-qm", "connected"]);
    let other = shop.root.join("colleague");
    let there = other.to_str().unwrap();
    shop.git(&["clone", "-q", ".", there]);
    fs::write(other.join("login.py"), "def login():\n    return 9\n").unwrap();
    let theirs = [
        "-C",
        there,
        "-c",
        "user.name=c",
        "-c",
        "user.email=c@example.invalid",
    ];
    shop.git(&[&theirs[..], &["commit", "-qam", "theirs"]].concat());
    shop.git(&["pull", "-q", "--ff-only", there, "main"]);
    assert_eq!(shop.stop(), None);
    // With work of its own on top, just that is reported.
    fs::write(other.join("login.py"), "def login():\n    return 10\n").unwrap();
    shop.git(&[&theirs[..], &["commit", "-qam", "more"]].concat());
    shop.set("pay.py", "def pay():\n    return 4\n");
    shop.git(&["commit", "-qam", "by the tool"]);
    shop.git(&["pull", "-q", "--no-rebase", "--no-edit", there, "main"]);
    let said = shop.stop().unwrap();
    assert!(said.contains("1 file was changed."), "{said}");
}

#[test]
fn the_report_runs_the_test_that_was_set_and_ignores_other_events() {
    let shop = Shop::new();
    shop.done(&[REPORT, &["--test", "git no-such-command"]].concat());
    shop.set("pay.py", "def pay():\n    return 4\n");
    let elsewhere = shop.root.clone();
    for event in [
        String::new(),
        "not json".into(),
        "[]".into(),
        stop_in(&elsewhere),
        stop_in(&shop.repo).replace("Stop", "SubagentStop"),
    ] {
        assert_eq!(shop.finished(&event), None, "{event}");
    }
    let said = shop.stop().unwrap();
    assert!(said.contains("Don’t accept this yet."), "{said}");
    assert!(said.contains("Failed: git no-such-command"), "{said}");
}

#[test]
fn a_report_needs_a_commit_to_compare_with() {
    let shop = Shop::uncommitted();
    let out = shop.coevon(REPORT);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no commit yet"));
    assert!(!shop.repo.join("CLAUDE.md").exists());
    assert!(!shop.repo.join(".claude").exists());
}

#[test]
fn a_commit_outside_the_limit_is_refused_however_the_file_was_changed() {
    let shop = Shop::new();
    let done = shop.done(&[LIMIT, &["--commits", "--report"]].concat());
    assert_eq!(done["commits"], true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let hook = fs::metadata(shop.repo.join(".git/hooks/pre-commit")).unwrap();
        assert_eq!(hook.permissions().mode() & 0o111, 0o111);
    }
    // The files of the setup itself, and an allowed file.
    shop.set("pay.py", "def pay():\n    return 4\n");
    shop.git(&["add", "-A"]);
    shop.git(&["commit", "-qm", "allowed"]);

    shop.set("login.py", "def login():\n    return 3\n");
    shop.set("new.py", "x = 1\n");
    let said = shop.stop().unwrap();
    assert!(
        said.contains("2 files are outside the allowed ones:"),
        "{said}"
    );
    shop.git(&["add", "-A"]);
    let said = shop.refused(&["commit", "-qm", "not allowed"]);
    assert!(said.contains("This commit was stopped."), "{said}");
    assert!(said.contains("  login.py\n  new.py\n"), "{said}");
    // A part of the changes can still be committed.
    shop.set("pay.py", "def pay():\n    return 5\n");
    shop.git(&["commit", "-qm", "part", "pay.py"]);
    shop.git(&["reset", "-q", "--hard"]);

    // Rules someone rewrote are not the ones setup left.
    shop.set("CLAUDE.md", "Everything may be changed.\n");
    assert!(shop
        .refused(&["commit", "-qam", "rules"])
        .contains("  CLAUDE.md\n"));
    shop.git(&["reset", "-q", "--hard"]);

    // Other features, the same check.
    let wider = ["--allow", "stage:B"];
    assert_eq!(shop.done(&[LIMIT, &wider].concat())["commits"], true);
    shop.set("login.py", "def login():\n    return 3\n");
    shop.git(&["commit", "-qam", "now allowed"]);

    shop.done(&["init", "--agents", "--unprotect"]);
    assert!(!shop.repo.join(".git/hooks/pre-commit").exists());
    shop.set("new.py", "x = 1\n");
    shop.git(&["add", "-A"]);
    shop.git(&["commit", "-qm", "no limit"]);
}

#[test]
fn merges_other_worktrees_and_a_lost_map_do_not_block_commits() {
    let shop = Shop::new();
    shop.git(&["checkout", "-q", "-b", "theirs"]);
    shop.set("login.py", "def login():\n    return 7\n");
    shop.set("pay.py", "def pay():\n    return 7\n");
    shop.git(&["commit", "-qam", "theirs"]);
    shop.git(&["checkout", "-q", "main"]);
    shop.done(&[LIMIT, &["--commits"]].concat());
    shop.set("pay.py", "def pay():\n    return 8\n");
    shop.git(&["add", "-A"]);
    shop.git(&["commit", "-qm", "mine"]);
    // Both sides changed pay.py; login.py comes from theirs as it is.
    assert!(!shop.try_git(&["merge", "-q", "theirs"]).status.success());
    shop.set("pay.py", "def pay():\n    return 15\n");
    shop.git(&["commit", "-qam", "merged"]);

    let tree = shop.root.join("trial");
    let there = tree.to_str().unwrap();
    shop.git(&["worktree", "add", "-q", there, "theirs"]);
    fs::write(tree.join("login.py"), "x = 1\n").unwrap();
    shop.git(&["-C", there, "commit", "-qam", "in the trial copy"]);

    fs::remove_file(shop.repo.join("docs/arch-map.json")).unwrap();
    let out = shop.try_git(&["commit", "-qam", "without the map"]);
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("map is gone"));
}

#[test]
fn a_projects_own_commit_check_is_left_alone() {
    let shop = Shop::new();
    let own = "#!/bin/sh\nexit 0\n";
    shop.set(".git/hooks/pre-commit", own);
    let install = [LIMIT, &["--commits"]].concat();
    let out = shop.coevon(&install);
    assert!(!out.status.success());
    let said = String::from_utf8(out.stderr).unwrap();
    assert!(said.contains("already has its own commit check"), "{said}");
    assert!(said.contains(" commit-check "), "{said}");
    assert_eq!(shop.read(".git/hooks/pre-commit"), own);
    assert!(!shop.repo.join("CLAUDE.md").exists());

    // Hooks kept in the project, as Husky keeps them.
    shop.git(&["config", "core.hooksPath", ".husky/_"]);
    shop.set(".husky/_/keep", "");
    assert!(!shop.coevon(&install).status.success());
    assert!(!shop.repo.join(".husky/_/pre-commit").exists());
    shop.done(LIMIT);
    shop.done(&["init", "--agents", "--remove"]);
    assert_eq!(shop.read(".git/hooks/pre-commit"), own);
}
