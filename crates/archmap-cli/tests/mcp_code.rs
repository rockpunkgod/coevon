//! The MCP tools that read the code: a step's functions, a function's callers and callees, what is being changed and
//! where, and a first map. They need the code index installed with the program; without it the test says so and stops.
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

#[test]
fn agents_ask_the_map_about_the_code() {
    if !archmap_infra::facts::Index::installed().is_file() {
        eprintln!("skipped: the code index is not installed");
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
    let mut child = Command::new(env!("CARGO_BIN_EXE_archmap"))
        .env("ARCHMAP_ACTIVITY_ROOT", tmp.path().join("activity"))
        .arg("--map")
        .arg(&map)
        .arg("--repo")
        .arg(&repo)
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
    let replies: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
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
fn first_map_for_agents_stays_chinese_with_an_english_interface() {
    if !archmap_infra::facts::Index::installed().is_file() {
        eprintln!("skipped: the code index is not installed");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("shop");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("app.py"), "def main():\n    return 1\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_archmap"))
        .env("ARCHMAP_LANGUAGE", "en")
        .env("ARCHMAP_DATA_DIR", tmp.path().join("data"))
        .args(["first-map", "--root"])
        .arg(&repo)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let map: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(map["summary"]
        .as_str()
        .unwrap()
        .starts_with("由代码推出的草图"));
    assert_eq!(map["version"], "草图");
}
