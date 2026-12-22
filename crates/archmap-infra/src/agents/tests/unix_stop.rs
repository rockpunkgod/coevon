//! Offline stop proof for the actual process supervisor. Two cooperating processes each
//! hold a separate lease until exit. A returned error alone is not a termination witness.
use super::super::{process, AgentEvent};
use std::{
    fs::{File, TryLockError},
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

const FIXTURE: &str = "agents::tests::unix_stop::lease_fixture";
const FIXTURE_DIR: &str = "COEVON_TEST_PROCESS_LEASE_DIR";
const FIXTURE_ROLE: &str = "COEVON_TEST_PROCESS_LEASE_ROLE";
const LIMIT: Duration = Duration::from_secs(15);

fn fixture(dir: &Path, role: &str) -> Command {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--ignored", "--exact", FIXTURE])
        .env_clear()
        .env(FIXTURE_DIR, dir)
        .env(FIXTURE_ROLE, role)
        .current_dir(dir);
    c
}

#[test]
#[ignore = "child process of the Unix supervisor tests, not a provider"]
fn lease_fixture() {
    let Some(dir) = std::env::var_os(FIXTURE_DIR) else {
        return;
    };
    let dir = Path::new(&dir);
    let role = std::env::var(FIXTURE_ROLE).unwrap();
    assert!(matches!(role.as_str(), "primary" | "helper"));
    let _lease = {
        let f = File::options()
            .read(true)
            .write(true)
            .open(dir.join(&role))
            .unwrap();
        f.lock().unwrap();
        f
    };

    if role == "primary" {
        // Same ordinary process group, but no inherited stdio to use as an exit witness.
        let status = fixture(dir, "helper")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
    } else {
        // A broken supervisor must not leave the fixture running indefinitely. The parent test
        // requires both leases to be released long before this limit or removal of the tempdir.
        let start = Instant::now();
        while dir.is_dir() && start.elapsed() < LIMIT * 4 {
            thread::sleep(Duration::from_millis(25));
        }
    }
}

struct Witnesses {
    dir: tempfile::TempDir,
    leases: [File; 2],
}

impl Witnesses {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let leases =
            ["primary", "helper"].map(|role| File::create_new(dir.path().join(role)).unwrap());
        Self { dir, leases }
    }

    // Each observer opened a different file description from the process that holds the lock.
    fn live(&self) -> [bool; 2] {
        self.leases.each_ref().map(|f| match f.try_lock() {
            Ok(()) => {
                f.unlock().unwrap();
                false
            }
            Err(TryLockError::WouldBlock) => true,
            Err(e) => panic!("cannot observe fixture lease: {e}"),
        })
    }

    fn assert_released(&self) {
        let since = Instant::now();
        while self.live() != [false, false] {
            assert!(
                since.elapsed() < Duration::from_secs(2),
                "a previously live fixture still holds its lease"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }
}

#[test]
fn stopping_a_silent_turn_releases_both_live_processes() {
    let witnesses = Witnesses::new();
    let cancel = AtomicBool::new(false);
    let mut requested = false;
    let result = process::agent_stream(
        fixture(witnesses.dir.path(), "primary"),
        vec![],
        &cancel,
        LIMIT,
        false,
        &mut |event| {
            if !requested
                && matches!(event, AgentEvent::Elapsed(_))
                && witnesses.live() == [true, true]
            {
                requested = true;
                cancel.store(true, Ordering::Release);
            }
        },
        |_, _| Ok(()),
    );
    assert!(
        requested,
        "both leases must have been held together before Stop"
    );
    assert_eq!(result.unwrap_err(), "Agent cancelled");
    witnesses.assert_released();
}

#[test]
fn a_durable_stop_or_failed_read_releases_both_silent_processes() {
    for (token, expected) in [
        (Ok(true), "Agent cancelled"),
        (
            Err("test stop record lost".to_string()),
            "test stop record lost",
        ),
    ] {
        let witnesses = Witnesses::new();
        let mut requested = false;
        let result = process::turn_pipe(
            fixture(witnesses.dir.path(), "primary"),
            vec![],
            &AtomicBool::new(false),
            LIMIT,
            || {
                requested |= witnesses.live() == [true, true];
                if requested {
                    token.clone()
                } else {
                    Ok(false)
                }
            },
            |_| Ok(()),
        );
        assert!(requested, "no stop before two live processes were observed");
        assert_eq!(result.unwrap_err(), expected);
        witnesses.assert_released();
    }
}

#[test]
fn a_set_or_unreadable_stop_token_refuses_before_launch() {
    let dir = tempfile::tempdir().unwrap();
    for (token, expected) in [
        (Ok(true), "Cancelled before launch"),
        (
            Err("test stop record unreadable".to_string()),
            "test stop record unreadable",
        ),
    ] {
        // No timing assertion: trying to spawn this deliberately nonexistent program
        // would yield a launch error instead of the durable-stop decision.
        let result = process::turn_pipe(
            Command::new(dir.path().join("does not exist")),
            vec![],
            &AtomicBool::new(false),
            LIMIT,
            || token.clone(),
            |_| panic!("pre-cancelled input was launched"),
        );
        assert_eq!(result.unwrap_err(), expected);
    }
}
