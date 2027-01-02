//! The MCP tools that read the code: a step's functions, a function's callers and callees, what is being changed and
//! where, and a first map. They need the code index installed with the program; without it the test says so and stops
//! (or fails, with `COEVON_REQUIRE_CBM=1`).
mod common;
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

fn git(repo: &std::path::Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

#[cfg(unix)]
#[test]
fn connect_detects_claude_without_launching_it_for_automatic_setup() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let repo = tmp.path().join("repo");
    let bin = home.join(".local/bin");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    let marker = tmp.path().join("provider-started");
    let fixture = bin.join("claude");
    fs::write(&fixture, "#!/bin/sh\n: > \"$COEVON_TEST_CLAUDE_MARKER\"\n").unwrap();
    fs::set_permissions(&fixture, fs::Permissions::from_mode(0o700)).unwrap();
    let map = repo.join("arch-map.json");
    fs::write(
        &map,
        r#"{"schema":2,"project":"fixture","root":".","stages":[]}"#,
    )
    .unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_coevon"))
            .env("HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .env("ARCHMAP_LANGUAGE", "en")
            .env("ARCHMAP_ACTIVITY_ROOT", tmp.path().join("activity"))
            .env("COEVON_TEST_CLAUDE_MARKER", &marker)
            .env_remove("ARCHMAP_TASK_REPO")
            .arg("--repo")
            .arg(&repo)
            .arg("--map")
            .arg(&map)
            .args(args)
            .output()
            .unwrap()
    };

    let detected = run(&["connect", "--client", "claude"]);
    assert!(detected.status.success(), "{:?}", detected.stderr);
    let detected: Value = serde_json::from_slice(&detected.stdout).unwrap();
    assert_eq!(detected["clients"][0]["key"], "claude");
    assert_eq!(detected["clients"][0]["detected"], true);
    assert!(!marker.exists());

    let apply = run(&["connect", "--client", "claude", "--apply"]);
    assert!(!apply.status.success());
    assert!(String::from_utf8_lossy(&apply.stderr).contains("mcp-config"));
    assert!(!marker.exists());

    let print = run(&["mcp-config", "--agent", "Claude Code", "--read-only"]);
    assert!(print.status.success(), "{:?}", print.stderr);
    let config: Value = serde_json::from_slice(&print.stdout).unwrap();
    let args = config["mcpServers"]["coevon"]["args"].as_array().unwrap();
    assert!(args.contains(&json!("--read-only")));
    assert!(args.contains(&json!("Claude Code")));
    assert!(!marker.exists());
}

#[test]
fn agents_ask_the_map_about_the_code() {
    if common::reader().is_none() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("shop");
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::write(
        repo.join("src/orders.py"),
        "def create(order):\n    check(order)\n    return order\n\n\ndef check(order):\n    return bool(order)\n",
    )
    .unwrap();
    fs::write(
        repo.join("src/store.py"),
        "def save(order):\n    return order\n",
    )
    .unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "base"]);
    let map = tmp.path().join("arch-map.json");
    fs::write(
        &map,
        json!({
            "schema": 2, "project": "shop", "repo": repo, "root": ".",
            "stages": [{"id": "A", "name": "下单", "main": true, "nodes": [
                {"id": "A1", "title": "创建", "what": "建订单", "code": ["src/orders.py:create", "src/orders.py:check"]},
                {"id": "A2", "title": "保存", "what": "存起来", "code": ["src/store.py:save"]},
            ]}],
            "modules": [], "history": [],
        })
        .to_string(),
    )
    .unwrap();
    // Someone changes a step's function and adds a file no step owns.
    fs::write(
        repo.join("src/orders.py"),
        "def create(order):\n    check(order)\n    return order\n\n\ndef check(order):\n    return order is not None\n",
    )
    .unwrap();
    fs::write(repo.join("src/extra.py"), "def helper():\n    return 1\n").unwrap();

    let calls = [
        ("functions", json!({"step": "A1"})),
        (
            "functions",
            json!({"file": "src/orders.py", "name": "create"}),
        ),
        ("changes", json!({"scope": ["src/orders.py:create"]})),
        ("changes", json!({})),
        ("functions", json!({"step": "A1", "name": "create"})),
        ("functions", json!({"file": "../outside.py", "name": "x"})),
        ("first_map", json!({})),
        ("library", json!({"query": "保存"})),
    ];
    let mut wire = vec![
        json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
    ];
    for (i, (name, args)) in calls.iter().enumerate() {
        wire.push(json!({"jsonrpc":"2.0","id":i + 2,"method":"tools/call","params":{"name":name,"arguments":args}}));
    }
    let replies = exchange(&repo, &map, &wire);
    let by_id = |id: usize| -> &Value { replies.iter().find(|r| r["id"] == id).unwrap() };
    let text = |id: usize| -> Value {
        let r = &by_id(id)["result"];
        assert_ne!(r["isError"], true, "{r}");
        serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    let error = |id: usize| -> String {
        let r = &by_id(id)["result"];
        assert_eq!(r["isError"], true, "{r}");
        r["content"][0]["text"].as_str().unwrap().to_owned()
    };

    let names: Vec<&str> = by_id(1)["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for tool in ["functions", "changes", "first_map", "library"] {
        assert!(names.contains(&tool), "{names:?}");
    }

    // A step's functions.
    let step = text(2);
    assert_eq!(step["step"], "A1");
    let found: Vec<&str> = step["code"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["functions"].as_array().unwrap())
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(found, ["create", "check"]);

    // A function's callees, each with the step it belongs to.
    let create = &text(3)[0];
    assert_eq!(create["function"]["steps"], json!(["A1"]));
    let check = create["callees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "check")
        .unwrap_or_else(|| panic!("{create}"));
    assert_eq!(check["steps"], json!(["A1"]));

    // What is being changed, and what is outside the order's scope.
    let changes = text(4);
    let touched: Vec<&str> = changes["steps"]["A1"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["function"].as_str().unwrap())
        .collect();
    assert_eq!(touched, ["check"]);
    assert_eq!(changes["steps"]["A1"][0]["inScope"], true);
    assert_eq!(
        changes["outsideMap"],
        json!([{"file": "src/extra.py", "inScope": false}])
    );
    assert_eq!(changes["outOfScope"], json!(["src/extra.py"]));
    assert_eq!(text(5)["outOfScope"], Value::Null);

    // Asked wrongly: said plainly, nothing read outside the code root.
    assert!(error(6).contains("step"));
    assert!(error(7).contains("相对"));

    // A first map, returned and not written.
    let first = text(8);
    assert!(!first["stages"].as_array().unwrap().is_empty(), "{first}");
    assert!(!repo.join("docs").exists());

    // With no repo group, the library is this map: found by a step's words, with its code locations.
    let library = text(9);
    assert_eq!(library["results"][0]["id"], "A2", "{library}");
    assert_eq!(library["results"][0]["code"], json!(["src/store.py:save"]));
}

#[test]
fn offline_kernel_map_includes_only_requested_maps_in_its_tree() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("linux");
    for dir in ["init", "include/linux", "kernel", "drivers"] {
        fs::create_dir_all(repo.join(dir)).unwrap();
    }
    for file in [
        "Kbuild",
        "Makefile",
        "init/main.c",
        "include/linux/kernel.h",
        "drivers/device.c",
    ] {
        fs::write(repo.join(file), "/* fixture */").unwrap();
    }
    git(&repo, &["init", "-q"]);
    let parent = tmp.path().join("root.json");
    let child = tmp.path().join("child.json");
    let archmap = || Command::new(env!("CARGO_BIN_EXE_coevon"));
    assert!(archmap()
        .arg("--repo")
        .arg(&repo)
        .args(["first-map", "--out"])
        .arg(&parent)
        .output()
        .unwrap()
        .status
        .success());
    let doc = json!({"schema":2,"project":"devices","repo":repo,"root":"drivers",
        "stages":[{"id":"A","name":"drivers","nodes":[{"id":"A1","title":"device entry","what":"device","code":["device.c"]}]}],
        "activity":{"secret":"local-only"}});
    fs::write(&child, doc.to_string()).unwrap();
    let build = |file: &std::path::Path| {
        archmap()
            .arg("--map")
            .arg(&parent)
            .args(["build", "--html", "--submap"])
            .arg(file)
            .output()
            .unwrap()
    };
    let out = build(&child);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let html = fs::read_to_string(parent.with_extension("html")).unwrap();
    assert!(html.contains("device entry") && !html.contains("local-only"));
    assert!(!build(&parent).status.success());
    assert_eq!(
        html,
        fs::read_to_string(parent.with_extension("html")).unwrap()
    );
}

fn exchange(repo: &std::path::Path, map: &std::path::Path, wire: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_coevon"))
        .env(
            "ARCHMAP_ACTIVITY_ROOT",
            map.parent().unwrap().join("activity"),
        )
        .arg("--map")
        .arg(map)
        .arg("--repo")
        .arg(repo)
        .args(["mcp", "--read-only"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let input: String = wire.iter().map(|r| format!("{r}\n")).collect();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn scoped_changes_distinguish_identical_names_and_keep_spaces() {
    if common::reader().is_none() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join("sub")).unwrap();
    let files = ["same.py", "sub/same.py", "sub/space name.py"];
    for file in files {
        fs::write(repo.join(file), "def run():\n    return 1\n").unwrap();
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["config", "diff.noprefix", "true"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "base"]);
    for file in files {
        fs::write(repo.join(file), "def run():\n    return 2\n").unwrap();
    }
    let map = tmp.path().join("map.json");
    fs::write(&map, json!({"schema":2,"project":"example","root":"sub","repo":repo,
        "stages":[{"id":"A","name":"Main","nodes":[{"id":"A1","title":"Run","what":"Run","code":["space name.py:run"]}]}]}).to_string()).unwrap();
    let replies = exchange(
        &repo,
        &map,
        &[
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}),
            json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"changes","arguments":{"scope":["space name.py:run","same.py"]}}}),
        ],
    );
    let data: Value =
        serde_json::from_str(replies[1]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(data["steps"]["A1"][0]["file"], "space name.py");
    assert_eq!(data["steps"]["A1"][0]["inScope"], true);
    assert_eq!(
        data["outsideMap"],
        json!([{"file":"same.py","inScope":false},{"file":"sub/same.py","inScope":true}])
    );
    assert_eq!(data["outOfScope"], json!(["same.py"]));
}

#[test]
fn the_read_only_feature_map_matches_the_cli_without_a_code_index() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let map = repo.join("arch-map.json");
    let contents=json!({"schema":2,"project":"cart","stages":[
        {"id":"A","name":"Checkout","nodes":[{"id":"A1","title":"Buy","code":["page.tsx:Pay"]}]},
        {"id":"B","name":"Orders","nodes":[{"id":"B1","title":"Receive","code":["orders.py:order"]}]}
    ]}).to_string();
    fs::write(&map, &contents).unwrap();
    fs::write(
        repo.join("page.tsx"),
        "function Pay(){ return fetch('/orders'); }",
    )
    .unwrap();
    fs::write(
        repo.join("orders.py"),
        "@app.get('/orders')\ndef order(): pass\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_coevon"))
        .arg("--map")
        .arg(&map)
        .arg("--repo")
        .arg(repo)
        .arg("guide")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let via_cli: Value = serde_json::from_slice(&out.stdout).unwrap();
    let replies = exchange(
        repo,
        &map,
        &[
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}),
            json!({"jsonrpc":"2.0","method":"tools/list","id":1}),
            json!({"jsonrpc":"2.0","method":"tools/call","id":2,"params":{"name":"feature_map","arguments":{}}}),
            json!({"jsonrpc":"2.0","method":"tools/call","id":3,"params":{"name":"feature_map","arguments":{"repo":".."}}}),
            json!({"jsonrpc":"2.0","method":"tools/call","id":4,"params":{"name":"diagnose","arguments":{}}}),
            json!({"jsonrpc":"2.0","method":"tools/call","id":5,"params":{"name":"diagnose","arguments":{"repo":".."}}}),
        ],
    );
    assert!(replies[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .any(|t| t["name"] == "feature_map"));
    let guide: Value =
        serde_json::from_str(replies[2]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(guide, via_cli);
    assert_eq!(guide["links"][0]["label"], "GET /orders");
    assert!(replies[3]["result"]["isError"] == true || replies[3].get("error").is_some());
    assert!(replies[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .any(|t| t["name"] == "diagnose"));
    let via_mcp: Value =
        serde_json::from_str(replies[4]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let strict = || {
        Command::new(env!("CARGO_BIN_EXE_coevon"))
            .arg("--map")
            .arg(&map)
            .arg("--repo")
            .arg(repo)
            .args(["diagnose", "--strict"])
            .output()
            .unwrap()
    };
    let clean = strict();
    assert!(clean.status.success());
    assert_eq!(
        via_mcp,
        serde_json::from_slice::<Value>(&clean.stdout).unwrap()
    );
    assert_eq!(via_mcp["matchedHttp"], 1);
    assert_eq!(via_mcp["revision"], guide["revision"]);
    assert!(replies[5]["result"]["isError"] == true || replies[5].get("error").is_some());
    fs::write(
        repo.join("page.tsx"),
        "function Pay(){ return fetch('/missing'); }",
    )
    .unwrap();
    let review = strict();
    assert_eq!(review.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&review.stdout).unwrap();
    assert_eq!(report["entries"][0]["code"], "unmatchedRequest");
    assert_eq!(fs::read_to_string(&map).unwrap(), contents);
}

#[test]
fn locate_error_reads_text_only_and_the_cli_and_mcp_agree() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let map = repo.join("map.json");
    let doc = json!({"schema":2, "project":"Sample", "stages":[{"id":"A","name":"UI",
        "nodes":[{"id":"A1","title":"Home","what":"Show","code":["Home.cs"]}]}]})
    .to_string();
    fs::write(&map, &doc).unwrap();
    fs::write(repo.join("Home.cs"), "first\nsecond\n").unwrap();
    let trace =
        "private details\n at Show() in Home.cs:line 2\n at other() in /else/Home.cs:line 1";
    let mut cli = Command::new(env!("CARGO_BIN_EXE_coevon"))
        .arg("--map")
        .arg(&map)
        .arg("--repo")
        .arg(repo)
        .arg("locate-error")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    cli.stdin
        .take()
        .unwrap()
        .write_all(trace.as_bytes())
        .unwrap();
    let out = cli.wait_with_output().unwrap();
    assert!(out.status.success());
    let via_cli: Value = serde_json::from_slice(&out.stdout).unwrap();
    let replies = exchange(
        repo,
        &map,
        &[
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}),
            json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"locate_error","arguments":{"trace":trace}}}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"locate_error","arguments":{"path":"Home.cs"}}}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"locate_error","arguments":{}}}),
        ],
    );
    let result: Value =
        serde_json::from_str(replies[1]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(via_cli, result);
    assert_eq!(result["locations"].as_array().unwrap().len(), 1);
    assert_eq!(result["locations"][0]["line"], 2);
    assert_eq!(result["locations"][0]["steps"], json!(["A1"]));
    assert!(!result.to_string().contains("private"));
    for reply in &replies[2..] {
        assert!(reply["result"]["isError"] == true || reply.get("error").is_some());
    }
    assert_eq!(fs::read_to_string(map).unwrap(), doc);
}

#[test]
fn self_check_reproduces_broken_trial_requests_in_disposable_copies() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path();
    let map = repo.join("arch-map.json");
    let sources = [
        "win/Model/HostClient.cs",
        "win/MainWindow.Host.cs",
        "win/Views/GuideView.Actions.cs",
        "crates/archmap-host/src/calls.rs",
        "crates/archmap-host/src/dispatch/trial.rs",
    ];
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for file in sources {
        let dest = repo.join(file);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(base.join(file), dest).unwrap();
    }
    let contents = json!({"schema":2, "project":"Trial", "root":".","stages":[
        {"id":"A","name":"Desktop","nodes":[{"id":"A1","title":"Trial","what":"Send","code":&sources[..3]}]},
        {"id":"B","name":"Host","nodes":[{"id":"B1","title":"Trial","what":"Receive","code":&sources[3..]}]}
    ]}).to_string();
    fs::write(&map, &contents).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_coevon"))
            .arg("--map")
            .arg(&map)
            .arg("--repo")
            .arg(repo)
            .args(args)
            .output()
            .unwrap()
    };
    let trial = repo.join(sources[2]);
    let original = fs::read_to_string(&trial).unwrap();
    let host = repo.join(sources[0]);
    let sender = fs::read_to_string(&host).unwrap();
    for (before, after, code) in [
        ("@params =", "payload =", "requestEnvelope"),
        ("id, method,", "id, action = method,", "requestEnvelope"),
        ("new { id, method,", "new { rid = id, method,", "replyId"),
        ("new { id, method,", "new { id = 0, method,", "replyId"),
    ] {
        let edited = sender.replacen(before, after, 1);
        assert_ne!(edited, sender);
        fs::write(&host, edited).unwrap();
        assert!(run(&["check"]).status.success());
        let strict = run(&["diagnose", "--strict"]);
        let report: Value = serde_json::from_slice(&strict.stdout).unwrap();
        assert_eq!(strict.status.code(), Some(1), "{code} {report}");
        assert_eq!(report["review"], 1);
        let finding = &report["entries"][0];
        assert_eq!(finding["code"], code);
        assert_eq!(finding["at"]["file"], sources[0]);
        if code == "replyId" {
            assert_eq!(finding["receiver"]["file"], sources[0]);
            assert_ne!(finding["at"]["line"], finding["receiver"]["line"]);
        } else {
            assert_eq!(finding["receiver"]["file"], sources[3]);
            assert_eq!(report["passed"], 0);
        }
    }
    fs::write(&host, &sender).unwrap();
    for (before, after, code) in [
        ("prepareTrial", "prepareTrail", "unknownMethod"),
        ("scope.Files, note", "scope.Files", "missingFields"),
        (
            "scope.Files, note",
            "scope.Files, note = false",
            "typeMismatch",
        ),
        (
            "scope.Files, note",
            "scope.Files, note = 1199",
            "typeMismatch",
        ),
        (
            "scope.Files, note",
            "scope.Files, note = new { text = note }",
            "typeMismatch",
        ),
        (
            "scope.Files, note",
            r#"files = "not-in-report", note"#,
            "typeMismatch",
        ),
        (
            "scope.Files, note",
            r#"scope.Files, note, memo = "not-in-report""#,
            "rejectedFields",
        ),
        ("", "", "matched"),
    ] {
        let edited = original.replacen(before, after, 1);
        let ok = code == "matched";
        assert_eq!(edited == original, ok);
        fs::write(&trial, &edited).unwrap();
        let old = run(&["check"]);
        assert!(
            old.status.success(),
            "{} {}",
            String::from_utf8_lossy(&old.stdout),
            String::from_utf8_lossy(&old.stderr)
        );
        let strict = run(&["diagnose", "--strict"]);
        let report: Value = serde_json::from_slice(&strict.stdout).unwrap();
        assert_eq!(strict.status.code(), Some(i32::from(!ok)), "{report}");
        let finding = report["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["caller"] == "StartTrial")
            .unwrap();
        assert_eq!(finding["code"], code, "{report}");
        assert_eq!(finding["at"]["file"], sources[2]);
        assert_eq!(finding["receiver"]["file"], sources[3]);
        if code != "unknownMethod" {
            assert_eq!(finding["schema"]["file"], sources[4]);
            assert_eq!(finding["handler"]["file"], sources[3]);
        }
        if code == "missingFields" {
            assert_eq!(finding["missing"], json!(["note"]));
        }
        if code == "rejectedFields" {
            assert_eq!(finding["extra"], json!(["memo"]));
        }
        if code == "typeMismatch" {
            let mismatch = &finding["types"][0];
            match mismatch["field"].as_str() {
                Some("files") => assert_eq!(mismatch["expected"], "list"),
                Some("note") => assert_eq!(mismatch["expected"], "text"),
                _ => panic!("{finding}"),
            }
            assert!(!finding.to_string().contains("1199"));
        }
        assert!(!report.to_string().contains("not-in-report"));
        assert_eq!(fs::read_to_string(&trial).unwrap(), edited);
        assert_eq!(fs::read_to_string(&map).unwrap(), contents);
    }
}

#[test]
fn advertised_file_symbols_operation_matches_its_cli_alias() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    fs::write(repo.join("pool.c"), "void release_pool(void) {}\n").unwrap();
    let facts = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_coevon"))
            .arg("--repo")
            .arg(repo)
            .arg("facts")
            .args(args)
            .output()
            .unwrap();
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let caps = facts(&["capabilities"]);
    assert!(caps["data"]["operations"]
        .as_array()
        .unwrap()
        .contains(&json!("symbols_in_file")));
    for op in ["symbols", "symbols_in_file"] {
        assert_eq!(facts(&[op])["error"]["code"], "INVALID_ARGUMENT");
        if common::reader().is_some() {
            let response = facts(&[op, "--file", "pool.c"]);
            assert_eq!(response["status"], "ok", "{response}");
            assert!(response["data"].to_string().contains("release_pool"));
        }
    }
}

#[test]
fn first_map_for_agents_accepts_a_language_and_defaults_to_english() {
    if common::reader().is_none() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("shop");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("app.py"), "def main():\n    return 1\n").unwrap();
    let cli = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_coevon"))
            .env("ARCHMAP_LANGUAGE", "ru")
            .env("ARCHMAP_DATA_DIR", tmp.path().join("data"))
            .args(["first-map", "--root"])
            .arg(&repo)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let english = cli(&[]);
    assert_eq!(english["version"], "Draft");
    assert_eq!(english["stages"][0]["nodes"][0]["title"], "main");
    let path = tmp.path().join("map.json");
    fs::write(&path, english.to_string()).unwrap();
    let languages = [
        ("en", "Draft"),
        ("zh-CN", "草图"),
        ("ru", "Черновик"),
        ("fr", "Ébauche"),
        ("es", "Borrador"),
        ("ar", "مسودة"),
    ];
    let mut requests = vec![
        json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}),
        json!({"jsonrpc":"2.0","method":"tools/call","id":1,"params":{"name":"first_map","arguments":{}}}),
    ];
    for (code, version) in languages {
        assert_eq!(cli(&["--lang", code])["version"], version);
        requests.push(
            json!({"jsonrpc":"2.0","method":"tools/call","id":requests.len(),
            "params":{"name":"first_map","arguments":{"lang":code}}}),
        );
    }
    let replies = exchange(&repo, &path, &requests);
    assert_eq!(replies.len(), requests.len());
    let expected = std::iter::once("Draft").chain(languages.map(|(_, version)| version));
    for (reply, version) in replies[1..].iter().zip(expected) {
        let content = reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_else(|| panic!("unexpected MCP reply: {reply}"));
        let doc: Value = serde_json::from_str(content).unwrap();
        assert_eq!(doc["version"], version);
    }
}

#[test]
fn signals_mcp_accepts_only_read_only_queries_and_matches_the_cli() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let map = repo.join("map.json");
    let doc = json!({"schema":2,"project":"Shop","stages":[{"id":"A","name":"UI","nodes":[
        {"id":"A1","title":"Submit","what":"Send","code":["app.js:submit"]}
    ]}]})
    .to_string();
    fs::write(&map, &doc).unwrap();
    fs::write(
        repo.join("app.js"),
        "function submit(){ store.amount = 0; throw Error('order declined') }",
    )
    .unwrap();
    let mut cli = Command::new(env!("CARGO_BIN_EXE_coevon"))
        .arg("--map")
        .arg(&map)
        .arg("--repo")
        .arg(repo)
        .args(["signals", "--commits", "4"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    cli.stdin
        .take()
        .unwrap()
        .write_all(b"order declined")
        .unwrap();
    let out = cli.wait_with_output().unwrap();
    assert!(out.status.success());
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["nodes"][0]["steps"], json!(["A1"]));
    assert_eq!(data["nodes"][0]["events"][0]["key"], "store.amount");
    assert!(!data.to_string().contains("declined"));
    let replies = exchange(
        repo,
        &map,
        &[
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}),
            json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"signals","arguments":{"query":"order declined","commits":4}}}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"signals","arguments":{"query":"","commits":0}}}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"signals","arguments":{"query":"","entry":"app.js"}}}),
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"signal_probe","arguments":{}}}),
        ],
    );
    let mcp: Value =
        serde_json::from_str(replies[1]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(mcp, data);
    for reply in &replies[2..] {
        assert!(reply["result"]["isError"] == true || reply.get("error").is_some());
    }
    assert_eq!(fs::read_to_string(map).unwrap(), doc);
}
