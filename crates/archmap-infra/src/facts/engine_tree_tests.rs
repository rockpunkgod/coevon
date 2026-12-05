use super::*;
use std::{env, sync::mpsc, thread};

const FIXTURE: &str = "facts::engine_tree_tests::process_fixture";

fn fixture(dir: &Path) -> Command {
    let mut cmd = Command::new(env::current_exe().unwrap());
    cmd.args(["--ignored", "--exact", FIXTURE])
        .env("ARCHMAP_ENGINE_TREE_FIXTURE", dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

#[test]
#[ignore = "subprocess fixture for the Windows engine job test"]
fn process_fixture() {
    let Some(dir) = env::var_os("ARCHMAP_ENGINE_TREE_FIXTURE").map(PathBuf::from) else {
        return;
    };
    if let Some(mode) = env::var_os("ARCHMAP_ENGINE_TREE_PARENT") {
        let mut child = fixture(&dir)
            .env_remove("ARCHMAP_ENGINE_TREE_PARENT")
            .spawn()
            .unwrap();
        if mode == "exit-first" {
            std::process::exit(0);
        }
        child.wait().unwrap();
    } else {
        fs::write(dir.join("ready"), b"").unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if dir.join("resume").is_file() {
                fs::write(dir.join("survived"), b"").unwrap();
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

#[test]
fn cancellation_and_timeout_reap_descendants_even_after_the_leader_exits() {
    for (cancel, mode) in [(true, "wait"), (false, "exit-first")] {
        let dir = tempfile::tempdir().unwrap();
        let mut command = fixture(dir.path());
        command
            .env("ARCHMAP_ENGINE_TREE_PARENT", mode)
            .stdout(Stdio::piped());
        let mut group = spawn_engine(command).unwrap();
        let mut pipe = group.stdout().take().unwrap();
        let (done, eof) = mpsc::channel();
        thread::spawn(move || {
            done.send(std::io::copy(&mut pipe, &mut std::io::sink()))
                .ok()
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while !dir.path().join("ready").exists() {
            assert!(Instant::now() < deadline, "grandchild did not start");
            thread::sleep(Duration::from_millis(5));
        }
        let result = wait_for_engine(
            group.as_mut(),
            &AtomicBool::new(cancel),
            Duration::from_millis(80),
        );
        fs::write(dir.path().join("resume"), b"").unwrap();
        assert_eq!(
            result.unwrap_err(),
            if cancel { "CANCELLED" } else { "TIMEOUT" }
        );
        eof.recv_timeout(Duration::from_secs(2))
            .expect("descendant kept its pipe open")
            .unwrap();
        assert!(
            !dir.path().join("survived").exists(),
            "descendant ran after engine shutdown"
        );
    }
}
