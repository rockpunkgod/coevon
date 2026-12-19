//! Launch the test build of the real JSON-lines host. Only this binary has the fixed fixture adapter.
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{Receiver, channel},
    thread,
    time::{Duration, Instant},
};

#[test]
fn serve_fixture() {
    if std::env::var_os("ARCHMAP_TEST_TEAM_SERVER").is_some() {
        crate::main();
    }
}

struct Host {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<Value>,
    team: Value,
}
impl Host {
    fn start(root: &Path) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "team::tests::serve_fixture",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("ARCHMAP_TEST_TEAM_SERVER", "1")
            .env("ARCHMAP_EXTENSIONS", "")
            .env("ARCHMAP_DESKTOP_STATE", root.join("state/workspace.json"))
            .env("ARCHMAP_TASK_ROOT", root.join("tasks"))
            .env("ARCHMAP_ACTIVITY_ROOT", root.join("activity"))
            .env("ARCHMAP_DATA_DIR", root.join("data"))
            .env("ARCHMAP_LEGACY_DATA_DIR", root.join("legacy"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let (tx, rx) = channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                // The Rust test harness prints a prefix before the server's first message.
                if let Some(start) = line.find('{')
                    && let Ok(v) = serde_json::from_str(&line[start..])
                    && tx.send(v).is_err()
                {
                    break;
                }
            }
        });
        let mut host = Self {
            child,
            stdin,
            rx,
            team: Value::Null,
        };
        assert_eq!(host.next()["event"], "ready");
        host
    }
    fn next(&mut self) -> Value {
        let message = self
            .rx
            .recv_timeout(Duration::from_secs(45))
            .expect("host response");
        if message["scope"] == "team" {
            self.team = message["data"].clone();
        }
        message
    }
    fn call(&mut self, method: &str, params: Value) -> Value {
        writeln!(
            self.stdin,
            "{}",
            json!({"id":1,"method":method,"params":params})
        )
        .unwrap();
        loop {
            let msg = self.next();
            if msg["id"] == 1 {
                return msg;
            }
        }
    }
    fn ok(&mut self, method: &str, params: Value) -> Value {
        let msg = self.call(method, params.clone());
        assert!(msg.get("error").is_none(), "{method} {params}: {msg}");
        msg["result"].clone()
    }
    fn until(&mut self, ready: impl Fn(&Value) -> bool) {
        let start = Instant::now();
        while !ready(&self.team) {
            assert!(start.elapsed() < Duration::from_secs(55), "{}", self.team);
            self.next();
        }
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

// Hold a handle to the exact child before killing the host. Unlike polling a PID,
// this also distinguishes a terminated process from a recycled process number.
#[cfg(windows)]
mod observed_process {
    use std::{
        ffi::c_void,
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    };

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn WaitForSingleObject(handle: *mut c_void, millis: u32) -> u32;
        fn TerminateProcess(handle: *mut c_void, exit_code: u32) -> i32;
    }

    pub struct Agent(OwnedHandle);
    impl Agent {
        pub fn running(pid: u32) -> Self {
            // SYNCHRONIZE for observing exit; TERMINATE solely for failure cleanup.
            let handle = unsafe { OpenProcess(0x0010_0001, 0, pid) };
            assert!(
                !handle.is_null(),
                "cannot open fake agent {pid}: {}",
                std::io::Error::last_os_error()
            );
            let agent = Self(unsafe { OwnedHandle::from_raw_handle(handle) });
            assert_eq!(
                unsafe { WaitForSingleObject(agent.0.as_raw_handle(), 0) },
                258,
                "fake agent must still be running before the host dies"
            );
            agent
        }

        pub fn assert_exited(self) {
            let handle = self.0.as_raw_handle();
            let result = unsafe { WaitForSingleObject(handle, 5000) };
            if result != 0 {
                // Don't let a failed regression check itself leak a test process.
                unsafe { TerminateProcess(handle, 1) };
                unsafe { WaitForSingleObject(handle, 5000) };
                panic!(
                    "the host's job did not stop its fake agent within five seconds (wait result {result})"
                );
            }
        }
    }
}

#[test]
fn failed_extension_persistence_does_not_enable_team() {
    let temp = tempfile::tempdir().unwrap();
    let blocked = temp.path().join("state/extensions.json");
    std::fs::create_dir_all(&blocked).unwrap();
    let marker = blocked.join("keep");
    std::fs::write(&marker, b"keep").unwrap();

    let mut host = Host::start(temp.path());
    assert_eq!(
        host.call("teamTemplate", json!({"template":"solo"}))["error"],
        "TEAM_DISABLED"
    );
    let denied = host.call("setExtension", json!({"name":"team","on":true}));
    assert!(
        denied["error"]
            .as_str()
            .is_some_and(|error| error.contains("replace extension settings")),
        "atomic replacement must fail and identify its phase: {denied}"
    );
    assert_eq!(
        host.call("teamTemplate", json!({"template":"solo"}))["error"],
        "TEAM_DISABLED",
        "failed save must not enable Team"
    );
    assert_eq!(std::fs::read(marker).unwrap(), b"keep");
}

#[test]
fn host_dispatch_stop_confirm_and_recover() {
    use archmap_infra::git;
    use std::fs;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let repo = root.join("repo");
    fs::create_dir_all(repo.join("docs")).unwrap();
    fs::create_dir(repo.join("backend")).unwrap();
    let map = repo.join("docs/arch-map.json");
    fs::write(&map,json!({"schema":2,"project":"Team","stages":[{"id":"A","main":true,"name":"Stage","nodes":[{"id":"A1","title":"Edit","what":"Edit","code":["backend/logic"]}]}]}).to_string()).unwrap();
    let file = repo.join("backend/logic");
    fs::write(&file, "base").unwrap();
    git::run(&repo, &["init", "-qb", "target"]).unwrap();
    git::run(&repo, &["add", "."]).unwrap();
    git::run(
        &repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "base",
        ],
    )
    .unwrap();
    let mut host = Host::start(root);
    host.ok("openProject", json!({"map":map,"repo":repo}));
    for (method, params) in [
        ("teamRun", json!({"brief":"edit"})),
        ("teamRunTodos", json!({})),
        ("teamImport", json!({"text":"{}"})),
        ("teamSave", json!({"config":{}})),
        ("teamTemplate", json!({"template":"solo"})),
        ("teamPrepareMerge", json!({"run":"old"})),
    ] {
        assert_eq!(host.call(method, params)["error"], "TEAM_DISABLED");
    }
    assert_eq!(host.ok("teamRuns", json!({})), json!([]));
    host.ok("setExtension", json!({"name":"team","on":true}));
    let solo = host.ok("teamTemplate", json!({"template":"solo"}))["config"].clone();
    let mut bad = solo.clone();
    bad["members"][0]["maxTokens"] = json!(0);
    let problems = host.ok("teamValidate", json!({"config":bad}));
    assert_eq!(
        problems["issues"][0],
        json!({"code":"TEAM_CONFIG_INVALID","path":"members[0].maxTokens","reason":"not-positive"})
    );
    assert_eq!(
        host.call("teamSave", json!({"config":bad}))["error"],
        "TEAM_CONFIG_INVALID"
    );
    host.ok("teamSave", json!({"config":solo}));
    let exported = host.ok("teamExport", json!({}));
    host.ok("teamImport", json!({"text":exported}));
    assert_eq!(host.ok("teamConfig", json!({}))["config"], solo);

    host.ok("teamRun", json!({"brief":"silent"}));
    host.until(|v| v["current"]["phase"] == "Running");
    let id = host.team["current"]["id"].clone();
    assert!(
        host.call("teamDiscardRun", json!({"run":id}))["error"]
            .as_str()
            .unwrap()
            .starts_with("TEAM_BUSY")
    );
    host.ok("setExtension", json!({"name":"team","on":false}));
    host.ok("teamStop", json!({"run":id}));
    host.until(|v| v["busy"] == false && v["current"]["phase"]["Stopped"] == "TEAM_STOPPED");
    let own_branch = format!("archmap/team/{}", id.as_str().unwrap());
    let sibling = format!("{own_branch}-keep");
    let separate = root.join("other-worktree");
    git::run(
        &repo,
        &[
            "worktree",
            "add",
            "-b",
            &sibling,
            separate.to_str().unwrap(),
        ],
    )
    .unwrap();
    fs::write(separate.join("draft"), "keep my changes").unwrap();
    let checkout = git::Identity::capture(&repo).unwrap();
    let other_checkout = git::Identity::capture(&separate).unwrap();
    host.ok("teamDiscardRun", json!({"run":id}));
    host.ok("teamDiscardRun", json!({"run":id}));
    assert_eq!(
        host.ok("teamOpenRun", json!({"run":id}))["phase"],
        "Discarded"
    );
    assert_eq!(git::Identity::capture(&repo).unwrap(), checkout);
    assert_eq!(git::Identity::capture(&separate).unwrap(), other_checkout);
    assert_eq!(
        git::text(&repo, &["symbolic-ref", "--short", "HEAD"]).unwrap(),
        "target"
    );
    assert_eq!(
        git::text(&separate, &["symbolic-ref", "--short", "HEAD"]).unwrap(),
        sibling
    );
    assert!(
        git::run(
            &repo,
            &["show-ref", "--verify", &format!("refs/heads/{own_branch}")]
        )
        .is_err()
    );
    assert_eq!(
        git::text(&repo, &["worktree", "list", "--porcelain"])
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("worktree "))
            .count(),
        2
    );
    host.ok("setExtension", json!({"name":"team","on":true}));
    host.ok("addTodos", json!({"steps":["A1"]}));
    let mut stale = solo.clone();
    stale["members"][0]["name"] = json!("Different member");
    assert_eq!(
        host.call("teamRunTodos", json!({"expectedConfig":stale}))["error"],
        "TEAM_CONFIG_CHANGED"
    );
    host.ok("teamRunTodos", json!({"expectedConfig":solo}));
    host.until(|v| v["busy"] == false && v["current"]["phase"] == "AwaitingConfirmation");
    let current = host.team["current"].clone();
    assert!(
        current["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["kind"] == "handoff")
    );
    assert!(current["usage"]["implement"].is_object());
    let rows = host.ok("teamRuns", json!({}));
    assert!(rows[0]["startedAtMs"].as_u64().unwrap() > 0);
    assert!(rows[0]["brief"].as_str().unwrap().contains("A1"));
    let usage = current["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "usage")
        .unwrap();
    assert!(usage["body"]["usage"]["short"].as_str().is_some());
    assert!(usage["body"]["usage"]["text"].as_str().is_some());
    assert!(usage["body"]["roundUsage"]["short"].as_str().is_some());
    assert_eq!(current["summary"]["files"], json!(["backend/logic"]));
    assert_eq!(current["summary"]["original_checkout_changed"], false);
    assert!(current["events"].as_array().unwrap().iter().any(|e| {
        e["body"]["event"]["ledger"]["brief"]["original"]
            .as_str()
            .is_some_and(|s| s.contains("backend/logic") && s.contains("A1"))
    }));
    let id = &current["id"];
    let sheet = host.ok("teamPrepareMerge", json!({"run":id}));
    assert_eq!(sheet["files"], json!(["backend/logic"]));
    assert_eq!(fs::read_to_string(&file).unwrap(), "base");
    host.ok("setExtension", json!({"name":"team","on":false}));
    host.ok("teamCancelMerge", json!({"run":id}));
    assert_eq!(
        host.call("teamConfirmMerge", json!({"confirmation":sheet}))["error"],
        "TEAM_DISABLED"
    );
    host.ok("setExtension", json!({"name":"team","on":true}));
    assert_eq!(
        host.call("teamConfirmMerge", json!({"confirmation":sheet}))["error"],
        "TEAM_CONFIRMATION_MISMATCH"
    );
    let sheet = host.ok("teamPrepareMerge", json!({"run":id}));
    host.ok("teamConfirmMerge", json!({"confirmation":sheet}));
    assert_eq!(host.ok("teamOpenRun", json!({"run":id}))["phase"], "Merged");
    assert_eq!(fs::read_to_string(&file).unwrap(), "modified");

    host.ok("teamRun", json!({"brief":"second edit"}));
    host.until(|v| v["busy"] == false && v["current"]["phase"] == "AwaitingConfirmation");
    let waiting = host.team["current"]["id"].clone();
    host.ok("teamDiscardRun", json!({"run":waiting}));
    assert_eq!(host.ok("teamRuns", json!({}))[0]["phase"], "Discarded");
    assert_eq!(fs::read_to_string(&file).unwrap(), "modified");

    host.ok("teamRun", json!({"brief":"silent"}));
    // Running is recorded before the child is spawned. The initialization event can only
    // arrive after the fake agent has started, and on Windows that means it is in the job.
    let started = |event: &Value| {
        event["kind"] == "raw"
            && event["body"]["member"] == "implement"
            && event["body"]["event"]["type"] == "thread.started"
            && event["body"]["event"]["thread_id"]
                .as_str()
                .is_some_and(|id| !id.is_empty())
    };
    host.until(|v| {
        v["current"]["phase"] == "Running"
            && v["current"]["events"]
                .as_array()
                .is_some_and(|events| events.iter().any(started))
    });
    let lost = host.team["current"]["id"].clone();
    #[cfg(windows)]
    let agent = {
        let event = host.team["current"]["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| started(event))
            .unwrap();
        let cwd = Path::new(event["body"]["event"]["ledger"]["cwd"].as_str().unwrap());
        let pid: u32 = fs::read_to_string(cwd.join("fake-agent.pid"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        observed_process::Agent::running(pid)
    };
    drop(host);
    #[cfg(windows)]
    agent.assert_exited();
    let mut reopened = Host::start(root);
    reopened.ok("openProject", json!({"map":map,"repo":repo}));
    let detail = reopened.ok("teamOpenRun", json!({"run":lost}));
    assert_eq!(detail["phase"], json!({"Failed":"TEAM_INTERRUPTED"}));
    reopened.ok("teamDiscardRun", json!({"run":lost}));
    assert_eq!(
        reopened.ok("teamOpenRun", json!({"run":lost}))["phase"],
        "Discarded"
    );
    assert_eq!(
        detail["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "interrupted")
            .count(),
        1
    );
}
