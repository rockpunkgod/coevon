//! What a program leaves behind belongs to its run: a stop reaches it, and a finished turn has waited for it.
use super::super::process;
use std::{
    path::Path,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

fn shell(script: &str, file: &Path) -> Command {
    let mut c = Command::new("/bin/bash");
    c.args(["-c", script, "bash"]).arg(file);
    c
}

/// Starts a helper in a process group of its own, through a parent that ends at once, so neither the parent chain nor the
/// group leads back to the program. The helper adds a line to the file every 50 ms, for 20 seconds at most.
const DETACHED: &str = r#"set -m; ( ( trap '' HUP TERM; for i in {1..400}; do echo beat >> "$0"; sleep 0.05; done ) </dev/null >/dev/null 2>&1 & )"#;

fn detached(then: &str) -> String {
    format!(
        "bash -c '{}' \"$1\"; {then}",
        DETACHED.replace('\'', r"'\''")
    )
}
fn size(file: &Path) -> u64 {
    file.metadata().map_or(0, |m| m.len())
}
fn until_it_beats(file: &Path) {
    let start = Instant::now();
    while size(file) == 0 {
        assert!(start.elapsed() < Duration::from_secs(10), "no helper");
        thread::sleep(Duration::from_millis(10));
    }
}
fn assert_quiet(file: &Path) {
    let before = size(file);
    assert!(before > 0);
    thread::sleep(Duration::from_millis(400));
    assert_eq!(size(file), before, "the helper is still running");
}

#[test]
fn a_stop_reaches_a_helper_that_left_its_parent_and_group() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("beats");
    let cancel = AtomicBool::new(false);
    let error = process::stream(
        shell(&detached("echo started; sleep 30"), &file),
        vec![],
        &cancel,
        Duration::from_secs(20),
        |line| {
            assert_eq!(line.trim(), "started");
            until_it_beats(&file);
            cancel.store(true, Ordering::Release);
            Ok(())
        },
    )
    .unwrap_err();
    assert_eq!(error, "Agent cancelled");
    assert_quiet(&file);
}

#[test]
fn a_query_ends_with_its_program_and_stops_the_helper_it_left() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("beats");
    let wait = r#"while [ ! -s "$1" ]; do sleep 0.02; done; echo answer; exit 7"#;
    let start = Instant::now();
    let mut lines = vec![];
    let status = process::query(
        shell(&detached(wait), &file),
        vec![],
        &AtomicBool::new(false),
        Duration::from_secs(15),
        |line| {
            lines.push(line.trim().to_owned());
            Ok(())
        },
    )
    .unwrap();
    assert_eq!((status.code(), lines), (Some(7), vec!["answer".into()]));
    assert!(start.elapsed() < Duration::from_secs(10));
    assert_quiet(&file);
}

#[test]
fn a_turn_waits_for_a_helper_that_left_its_parent_and_group() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("done");
    let script = r#"bash -c 'set -m; ( ( sleep 1; echo finished > "$0" ) </dev/null >/dev/null 2>&1 & )' "$1"; echo answer"#;
    let status = process::stream(
        shell(script, &file),
        vec![],
        &AtomicBool::new(false),
        Duration::from_secs(20),
        |_| Ok(()),
    )
    .unwrap();
    assert!(status.success());
    assert!(file.exists(), "the turn ended before its helper");
}

#[test]
fn a_program_killed_by_a_signal_or_missing_is_reported() {
    use std::os::unix::process::ExitStatusExt;
    let dir = tempfile::tempdir().unwrap();
    let run = |cmd| {
        process::stream(
            cmd,
            vec![],
            &AtomicBool::new(false),
            Duration::from_secs(10),
            |_| Ok(()),
        )
    };
    let status = run(shell("kill -TERM $$", dir.path())).unwrap();
    assert_eq!(status.signal(), Some(15));
    let error = run(Command::new(dir.path().join("missing"))).unwrap_err();
    assert!(error.starts_with("Unable to launch process"), "{error}");
}

const HOST_FILE: &str = "COEVON_TEST_ENDED_HOST_FILE";

#[test]
#[ignore = "child process of the next test"]
fn host_that_is_killed() {
    let Some(file) = std::env::var_os(HOST_FILE) else {
        return;
    };
    let _ = process::stream(
        shell(&detached("sleep 30"), Path::new(&file)),
        vec![],
        &AtomicBool::new(false),
        Duration::from_secs(40),
        |_| Ok(()),
    );
}

#[test]
fn nothing_keeps_running_after_coevon_itself_is_killed() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("beats");
    let mut host = Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "agents::tests::unix_group::host_that_is_killed",
        ])
        .env(HOST_FILE, &file)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    until_it_beats(&file);
    host.kill().unwrap();
    host.wait().unwrap();
    thread::sleep(Duration::from_millis(500));
    assert_quiet(&file);
}
