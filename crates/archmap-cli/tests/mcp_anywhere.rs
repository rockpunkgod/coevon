//! `coevon mcp` started the way `coevon mcp-config` sets it up (no `--map`, in whatever project the agent is in), and
//! `coevon mcp-config` itself, as programs. Every run gets its own folders and a cleared environment where settings are
//! concerned: nothing here reads or changes the person's own agent settings.
use archmap_infra::i18n::say;
use serde_json::{json, Value};
use std::{
    ffi::OsStr,
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

const COEVON: &str = env!("CARGO_BIN_EXE_coevon");

/// Variables an agent or this computer may have set that would bind the server elsewhere or reach real settings.
const CLEARED: [&str; 12] = [
    "ARCHMAP_TASK_REPO",
    "ARCHMAP_TASK_MAP",
    "ARCHMAP_ACTIVITY_ROOT",
    "CLAUDE_PROJECT_DIR",
    "WORKSPACE_FOLDER_PATHS",
    "COEVON_ENTRY",
    "COEVON_MAPS",
    "CODEX_HOME",
    "CLAUDE_CONFIG_DIR",
    "XDG_STATE_HOME",
    "XDG_CACHE_HOME",
    "ARCHMAP_CBM",
];

fn git(repo: &Path, args: &[&str]) {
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

/// The small C repository the packaging checks draw (packaging/unix/smoke.sh), committed, without a map.
fn c_fixture(dir: &Path) -> PathBuf {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("types.h"), "typedef int count_t;\n").unwrap();
    fs::write(
        dir.join("entry.c"),
        "#include \"types.h\"\ncount_t next(count_t value);\nint main(void) { return next(1) == 2 ? 0 : 1; }\n",
    )
    .unwrap();
    fs::write(
        dir.join("util.c"),
        "#include \"types.h\"\ncount_t next(count_t value) { return value + 1; }\n",
    )
    .unwrap();
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "fixture"]);
    dunce::canonicalize(dir).unwrap()
}

/// A map with one step, `A1`, titled `title`.
fn map_text(title: &str) -> String {
    json!({
        "schema": 2, "project": "fixture", "root": ".",
        "stages": [{"id": "A", "name": "test", "nodes": [
            {"id": "A1", "title": title, "what": "read", "code": ["sensor.c:read_value"]},
        ]}],
        "modules": [], "history": [],
    })
    .to_string()
}

/// A repository with its own map (`docs/arch-map.json`).
fn mapped_repo(dir: &Path, title: &str) -> PathBuf {
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("docs/arch-map.json"), map_text(title)).unwrap();
    fs::write(dir.join("sensor.c"), "int read_value(void){return 3;}\n").unwrap();
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "sample"]);
    dunce::canonicalize(dir).unwrap()
}

/// Whether the code reader is here; with `COEVON_REQUIRE_CBM=1` (CI) it has to be.
fn reader() -> Option<PathBuf> {
    let found = archmap_infra::facts::Index::installed();
    if found.is_file() {
        return Some(found);
    }
    assert!(
        std::env::var_os("COEVON_REQUIRE_CBM").is_none(),
        "COEVON_REQUIRE_CBM is set but there is no code reader at {}",
        found.display()
    );
    eprintln!("skipped: the code reader is not installed");
    None
}

/// The server as an agent runs it, talked to one line at a time.
struct Server {
    child: Child,
    input: Option<ChildStdin>,
    lines: mpsc::Receiver<String>,
    next: u64,
}

/// The folders every server and command gets: Coevon's own data and settings in `root`, never the real ones.
fn isolated(command: &mut Command, root: &Path) {
    for name in CLEARED {
        command.env_remove(name);
    }
    let state = root.join("state");
    let temp = root.join("tmp");
    fs::create_dir_all(&state).unwrap();
    fs::create_dir_all(&temp).unwrap();
    for name in ["TEMP", "TMP", "TMPDIR"] {
        command.env(name, &temp);
    }
    command
        .env("COEVON_HOME", root.join("coevon-home"))
        .env("ARCHMAP_DESKTOP_STATE", state.join("workspace.json"))
        .env("ARCHMAP_LANGUAGE", "zh-CN");
    if let Some(reader) = reader_quiet() {
        command.env("COEVON_CBM", reader);
    }
}

fn reader_quiet() -> Option<PathBuf> {
    Some(archmap_infra::facts::Index::installed()).filter(|p| p.is_file())
}

impl Server {
    fn start(cwd: &Path, root: &Path, args: &[&str], env: &[(&str, &OsStr)]) -> Self {
        let mut command = Command::new(COEVON);
        isolated(&mut command, root);
        for (name, value) in env {
            command.env(name, value);
        }
        let mut child = command
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let out = child.stdout.take().unwrap();
        let (send, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            input: child.stdin.take(),
            child,
            lines,
            next: 1,
        }
    }

    /// Sends a request and waits for its answer.
    fn ask(&mut self, method: &str, params: Value, within: Duration) -> Value {
        let id = self.next;
        self.next += 1;
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{request}").unwrap();
        input.flush().unwrap();
        let deadline = Instant::now() + within;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let line = self
                .lines
                .recv_timeout(left)
                .unwrap_or_else(|_| panic!("no answer to {method} within {within:?}"));
            let reply: Value = serde_json::from_str(&line)
                .unwrap_or_else(|_| panic!("not a protocol message: {line}"));
            if reply["id"] == id {
                assert!(reply.get("error").is_none(), "{method}: {reply}");
                return reply["result"].clone();
            }
        }
    }

    fn start_up(&mut self) -> Value {
        let started = Instant::now();
        let hello = self.ask(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}}),
            Duration::from_secs(10),
        );
        assert!(hello["protocolVersion"].is_string(), "{hello}");
        let input = self.input.as_mut().unwrap();
        writeln!(
            input,
            "{}",
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )
        .unwrap();
        let tools = self.ask("tools/list", json!({}), Duration::from_secs(10));
        // Codex gives a server ten seconds to start.
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "{:?}",
            started.elapsed()
        );
        tools
    }

    fn call(&mut self, name: &str, arguments: Value, within: Duration) -> Value {
        self.ask(
            "tools/call",
            json!({"name": name, "arguments": arguments}),
            within,
        )
    }

    /// Closes its input, as a client that is done does; the server has to end by itself.
    fn finish(mut self) {
        drop(self.input.take());
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success(), "{status}");
                return;
            }
            if Instant::now() > deadline {
                let _ = self.child.kill();
                panic!("the server kept running after its input was closed");
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

fn names(tools: &Value) -> Vec<String> {
    tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect()
}

fn text(result: &Value, part: usize) -> &str {
    result["content"][part]["text"].as_str().unwrap_or_default()
}

#[test]
fn a_project_without_a_map_gets_one_drawn_on_first_need() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let repo = c_fixture(&root.join("tiny"));
    let mut server = Server::start(&repo, &root, &["mcp", "--agent", "Codex"], &[]);
    let tools = server.start_up();
    let listed = names(&tools);
    assert!(listed.contains(&"where".to_owned()), "{listed:?}");
    assert!(
        !listed.contains(&"progress".to_owned()),
        "read only: {listed:?}"
    );
    let note = say("mcp-draft-tools", &[]);
    let described = tools["tools"].as_array().unwrap();
    assert!(described
        .iter()
        .filter(|t| t["name"] != "first_map")
        .all(|t| t["description"].as_str().unwrap().ends_with(&note)));
    if reader().is_none() {
        server.finish();
        return;
    }
    let first = server.call("where", json!({"ids": ["A1"]}), Duration::from_secs(120));
    assert_ne!(first["isError"], true, "{first}");
    assert!(!text(&first, 0).trim().is_empty(), "{first}");
    assert_eq!(
        text(&first, 1),
        say("mcp-draft-note", &[]),
        "said once: {first}"
    );
    let again = server.call("where", json!({"ids": ["A1"]}), Duration::from_secs(60));
    assert_eq!(again["content"].as_array().unwrap().len(), 1, "{again}");
    assert_eq!(text(&again, 0), text(&first, 0));
    let impact = server.call("impact", json!({"ids": ["A1"]}), Duration::from_secs(60));
    assert_ne!(impact["isError"], true, "{impact}");
    // Writing tools are not there for a map nobody has looked at.
    let refused = server.call(
        "progress",
        json!({"steps": ["A1"], "message": "x"}),
        Duration::from_secs(10),
    );
    assert_eq!(refused["isError"], true);
    assert_eq!(text(&refused, 0), say("mcp-draft-read-only", &[]));
    server.finish();
    let status = Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["status", "--porcelain", "--ignored"])
        .output()
        .unwrap();
    assert!(
        status.stdout.is_empty(),
        "wrote into the repository: {status:?}"
    );
    // The drawn map was kept outside the project, and went with the session.
    let drafts = if cfg!(windows) {
        root.join("tmp/coevon-mcp-drafts")
    } else {
        root.join("coevon-home/cache/mcp-drafts")
    };
    let left: Vec<_> = fs::read_dir(&drafts).unwrap().flatten().collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_home_folder_or_a_root_is_no_project() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let home = root.join("home");
    fs::create_dir_all(&home).unwrap();
    let home_env = [
        ("HOME", home.as_os_str()),
        ("USERPROFILE", home.as_os_str()),
    ];
    let mut server = Server::start(&home, &root, &["mcp"], &home_env);
    let tools = server.start_up();
    assert!(names(&tools).contains(&"where".to_owned()));
    let refused = server.call("where", json!({"ids": ["A1"]}), Duration::from_secs(10));
    assert_eq!(refused["isError"], true, "{refused}");
    assert_eq!(
        text(&refused, 0),
        say("mcp-open-a-project", &[("folder", &home.display())])
    );
    let refused = server.call("first_map", json!({}), Duration::from_secs(10));
    assert_eq!(refused["isError"], true, "{refused}");
    server.finish();
    // A drive's or the file system's root, named by Claude Code.
    let top = root.ancestors().last().unwrap().to_owned();
    let mut server = Server::start(
        &root,
        &root,
        &["mcp"],
        &[("CLAUDE_PROJECT_DIR", top.as_os_str())],
    );
    server.start_up();
    let refused = server.call("criteria", json!({"ids": ["A1"]}), Duration::from_secs(10));
    assert_eq!(
        text(&refused, 0),
        say("mcp-open-a-project", &[("folder", &top.display())])
    );
    server.finish();
}

#[test]
fn the_project_is_the_one_the_agent_names_and_unexpanded_names_are_passed_over() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let project = mapped_repo(&root.join("named"), "唯一项目功能");
    let elsewhere = root.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    // Cursor without a folder open passes `${workspaceFolder}` as it is; Claude Code says where its project is.
    let literal = ["mcp", "--agent", "Cursor", "--repo", "${workspaceFolder}"];
    for env in [
        [("CLAUDE_PROJECT_DIR", project.as_os_str())],
        [("WORKSPACE_FOLDER_PATHS", project.as_os_str())],
    ] {
        let mut server = Server::start(&elsewhere, &root, &literal, &env);
        server.start_up();
        let found = server.call("where", json!({"ids": ["A1"]}), Duration::from_secs(30));
        assert_ne!(found["isError"], true, "{found}");
        assert!(text(&found, 0).contains("唯一项目功能"), "{found}");
        server.finish();
    }
    // --repo as Cursor fills it in.
    let mut server = Server::start(
        &elsewhere,
        &root,
        &["mcp", "--repo", project.to_str().unwrap()],
        &[],
    );
    server.start_up();
    let found = server.call("where", json!({"ids": ["A1"]}), Duration::from_secs(30));
    assert!(text(&found, 0).contains("唯一项目功能"), "{found}");
    server.finish();
}

#[test]
fn the_projects_own_map_or_the_one_kept_for_it_is_used() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    // Started in a folder below the project's own map.
    let own = mapped_repo(&root.join("own"), "自己的地图");
    let mut server = Server::start(&own.join("src"), &root, &["mcp"], &[]);
    let tools = server.start_up();
    assert!(
        names(&tools).contains(&"progress".to_owned()),
        "a real map can be recorded on"
    );
    let found = server.call("where", json!({"ids": ["A1"]}), Duration::from_secs(30));
    assert!(text(&found, 0).contains("自己的地图"), "{found}");
    assert_eq!(
        found["content"].as_array().unwrap().len(),
        1,
        "nothing drawn: {found}"
    );
    server.finish();
    // A repository whose map Coevon keeps (where `coevon map` saves it), filed by name and place.
    let kept_repo = c_fixture(&root.join("kept"));
    fs::write(
        kept_repo.join("sensor.c"),
        "int read_value(void){return 3;}\n",
    )
    .unwrap();
    git(&kept_repo, &["add", "-A"]);
    git(&kept_repo, &["commit", "-qm", "sensor"]);
    let state = dunce::canonicalize({
        let dir = root.join("state");
        fs::create_dir_all(&dir).unwrap();
        dir
    })
    .unwrap();
    use sha2::Digest;
    let hash = format!(
        "{:x}",
        sha2::Sha256::digest(kept_repo.to_str().unwrap().as_bytes())
    );
    let kept = state
        .join("maps")
        .join(format!("kept-{}", &hash[..8]))
        .join("arch-map.json");
    fs::create_dir_all(kept.parent().unwrap()).unwrap();
    fs::write(&kept, map_text("保存的地图")).unwrap();
    let mut server = Server::start(&kept_repo, &root, &["mcp"], &[]);
    server.start_up();
    let found = server.call("where", json!({"ids": ["A1"]}), Duration::from_secs(30));
    assert!(text(&found, 0).contains("保存的地图"), "{found}");
    assert_eq!(
        found["content"].as_array().unwrap().len(),
        1,
        "nothing drawn: {found}"
    );
    server.finish();
}

/// The line `functions` gives for step A1's function, as the code reader finds it.
fn line_of_a1(server: &mut Server) -> Value {
    let found = server.call("functions", json!({"step": "A1"}), Duration::from_secs(120));
    assert_ne!(found["isError"], true, "{found}");
    let parsed: Value = serde_json::from_str(text(&found, 0)).unwrap();
    parsed["code"][0]["functions"][0]["line"].clone()
}

/// A project's own map records the folder it was drawn in; in another worktree, or where that folder is not there, the
/// server still reads the code of the checkout the agent works in.
#[test]
fn an_own_map_is_read_in_the_agents_checkout_not_the_one_it_names() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let shop = root.join("shop");
    fs::create_dir_all(shop.join("docs")).unwrap();
    let mut map: Value = serde_json::from_str(&map_text("店里的地图")).unwrap();
    map["repo"] = shop.to_str().unwrap().into();
    fs::write(shop.join("docs/arch-map.json"), map.to_string()).unwrap();
    fs::write(shop.join("sensor.c"), "int read_value(void){return 3;}\n").unwrap();
    git(&shop, &["init", "-q"]);
    git(&shop, &["add", "-A"]);
    git(&shop, &["commit", "-qm", "shop"]);
    // A second worktree of the same project, where the function moved down.
    let worktree = root.join("shop-wt");
    git(
        &shop,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "moved",
            worktree.to_str().unwrap(),
        ],
    );
    fs::write(
        worktree.join("sensor.c"),
        "\n\n\n\nint read_value(void){return 3;}\n",
    )
    .unwrap();
    git(&worktree, &["commit", "-qam", "moved"]);
    // A clone whose map names a folder this computer does not have.
    let clone = root.join("clone");
    fs::create_dir_all(clone.join("docs")).unwrap();
    map["repo"] = root.join("gone").join("shop").to_str().unwrap().into();
    fs::write(clone.join("docs/arch-map.json"), map.to_string()).unwrap();
    fs::write(
        clone.join("sensor.c"),
        "\n\nint read_value(void){return 3;}\n",
    )
    .unwrap();
    git(&clone, &["init", "-q"]);
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-qm", "clone"]);
    let elsewhere = root.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    let reads = reader().is_some();
    for (project, line) in [(&worktree, 5), (&clone, 3)] {
        let by_folder = (project.as_path(), vec!["mcp"]);
        let by_repo = (
            elsewhere.as_path(),
            vec!["mcp", "--repo", project.to_str().unwrap()],
        );
        for (cwd, args) in [by_folder, by_repo] {
            let mut server = Server::start(cwd, &root, &args, &[]);
            server.start_up();
            let found = server.call("where", json!({"ids": ["A1"]}), Duration::from_secs(30));
            assert_ne!(found["isError"], true, "{project:?} {args:?}: {found}");
            assert!(text(&found, 0).contains("店里的地图"), "{found}");
            if reads {
                assert_eq!(line_of_a1(&mut server), line, "{project:?} {args:?}");
            }
            server.finish();
        }
    }
}

/// `coevon mcp-config` with a cleared environment: its own home, PATH and nothing else of this computer's.
fn mcp_config(
    root: &Path,
    cwd: &Path,
    args: &[&str],
    env: &[(&str, &OsStr)],
) -> (bool, String, String) {
    let home = root.join("home");
    let bin = root.join("bin");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let mut command = Command::new(COEVON);
    command
        .env_clear()
        .env("PATH", &bin)
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .env("ARCHMAP_LANGUAGE", "zh-CN");
    for name in ["SYSTEMROOT", "TEMP", "TMP", "TMPDIR"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    for (name, value) in env {
        command.env(name, value);
    }
    let out = command
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn mcp_config_prints_the_stable_command_for_cursor() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let args = ["mcp-config", "--print", "--client", "cursor"];
    let (ok, out, err) = mcp_config(&root, &root, &args, &[]);
    assert!(ok, "{err}");
    let printed: Value = serde_json::from_str(&out).unwrap();
    let server = &printed["mcpServers"]["coevon"];
    assert_eq!(
        printed,
        json!({"mcpServers": {"coevon": {"command": server["command"], "args": ["mcp", "--agent", "Cursor", "--repo", "${workspaceFolder}"]}}})
    );
    let command = PathBuf::from(server["command"].as_str().unwrap());
    assert!(command.is_absolute());
    assert_eq!(
        dunce::canonicalize(&command).unwrap(),
        dunce::canonicalize(COEVON).unwrap()
    );
    // Started by Windows' `coevon` command (`bin\coevon.exe`), it names that command, exactly.
    let entry = root.join("Coevon").join("bin").join("coevon.exe");
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    fs::write(&entry, "shim").unwrap();
    let (ok, out, _) = mcp_config(&root, &root, &args, &[("COEVON_ENTRY", entry.as_os_str())]);
    assert!(ok);
    let printed: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        printed["mcpServers"]["coevon"]["command"],
        entry.to_str().unwrap()
    );
    // Even in a project with a map: the new options are not the map's configuration.
    let project = mapped_repo(&root.join("project"), "x");
    let (ok, out, _) = mcp_config(
        &root,
        &project,
        &args,
        &[("COEVON_ENTRY", entry.as_os_str())],
    );
    assert!(ok);
    let printed: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        printed["mcpServers"]["coevon"]["command"],
        entry.to_str().unwrap()
    );
}

#[test]
fn mcp_config_without_a_terminal_or_yes_changes_nothing_and_removing_nothing_is_fine() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let home = root.join("home");
    for dir in [".codex", ".cursor"] {
        fs::create_dir_all(home.join(dir)).unwrap();
    }
    let (ok, out, err) = mcp_config(&root, &root, &["mcp-config"], &[]);
    assert!(ok, "{err}");
    assert!(out.contains(&say("mcp-config-plan-set", &[])), "{out}");
    assert!(out.contains(&say("mcp-config-not-terminal", &[])), "{out}");
    assert!(!home.join(".codex/config.toml").exists());
    assert!(!home.join(".cursor/mcp.json").exists());
    let (ok, out, err) = mcp_config(
        &root,
        &root,
        &["mcp-config", "--remove", "--client", "all", "--yes"],
        &[],
    );
    assert!(ok, "{err}");
    assert!(
        out.contains(&say("mcp-config-removed-none", &[("client", &"Codex")])),
        "{out}"
    );
    // Set up, then removed, as the installer's uninstall does.
    let (ok, _, err) = mcp_config(&root, &root, &["mcp-config", "--yes"], &[]);
    assert!(ok, "{err}");
    assert!(fs::read_to_string(home.join(".cursor/mcp.json"))
        .unwrap()
        .contains("coevon"));
    let (ok, _, err) = mcp_config(
        &root,
        &root,
        &["mcp-config", "--remove", "--client", "all", "--yes"],
        &[],
    );
    assert!(ok, "{err}");
    assert!(!fs::read_to_string(home.join(".cursor/mcp.json"))
        .unwrap()
        .contains("coevon"));
    assert!(!fs::read_to_string(home.join(".codex/config.toml"))
        .unwrap()
        .contains("coevon"));
}

/// Claude Code from npm on Windows is a script Coevon does not run: the person gets the exact commands. Elsewhere a
/// stand-in `claude` records what it was asked to do.
#[test]
fn claude_code_is_set_up_through_its_own_command() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let log = root.join("claude.log");
    let args = ["mcp-config", "--client", "claude", "--yes"];
    #[cfg(windows)]
    {
        fs::write(
            bin.join("claude.cmd"),
            format!("@echo %* >> \"{}\"\r\n", log.display()),
        )
        .unwrap();
        let (ok, out, err) = mcp_config(&root, &root, &args, &[]);
        assert!(ok, "{err}");
        assert!(
            out.contains(&say(
                "mcp-config-do-yourself",
                &[("client", &"Claude Code")]
            )),
            "{out}"
        );
        assert!(
            out.contains("    claude mcp add coevon --scope user '--' "),
            "{out}"
        );
        assert!(!log.exists(), "the script was not run");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let claude = bin.join("claude");
        fs::write(
            &claude,
            format!(
                "#!/bin/sh\nprintf '%s|' \"$@\" >>'{}'\necho >>'{}'\n",
                log.display(),
                log.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&claude, fs::Permissions::from_mode(0o755)).unwrap();
        let (ok, out, err) = mcp_config(&root, &root, &args, &[]);
        assert!(ok, "{err}");
        assert!(
            out.contains(&say("mcp-config-done", &[("client", &"Claude Code")])),
            "{out}"
        );
        let logged = fs::read_to_string(&log).unwrap();
        let fields: Vec<&str> = logged.trim_end().trim_end_matches('|').split('|').collect();
        assert_eq!(fields[..4], ["mcp", "add-json", "coevon", fields[3]]);
        assert_eq!(fields[fields.len() - 2..], ["--scope", "user"]);
        let server: Value = serde_json::from_str(fields[3]).unwrap();
        assert_eq!(server["args"], json!(["mcp", "--agent", "Claude Code"]));
        // Removing: Claude Code's own removal, of the entry its settings now have (the stand-in keeps none).
        fs::write(
            root.join("home/.claude.json"),
            json!({"mcpServers": {"coevon": server}}).to_string(),
        )
        .unwrap();
        fs::remove_file(&log).unwrap();
        let (ok, _, err) = mcp_config(
            &root,
            &root,
            &["mcp-config", "--remove", "--client", "claude", "--yes"],
            &[],
        );
        assert!(ok, "{err}");
        assert_eq!(
            fs::read_to_string(&log).unwrap().trim_end(),
            "mcp|remove|coevon|--scope|user|"
        );
    }
}

/// The words of `git rev-parse --sq-quote` output: each argument in single quotes.
#[cfg(windows)]
fn sq_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut parts = text.trim().split('\'');
    // Between the quotes: outside, inside, outside, ...; arguments here hold no quote of their own.
    parts.next();
    while let (Some(inside), _) = (parts.next(), parts.next()) {
        words.push(inside.to_owned());
    }
    words
}

/// What `mcp-config --print --client claude` prints on Windows, pasted into Windows PowerShell (and PowerShell 7 when it
/// is here) with stand-ins shaped like npm's `claude.ps1` and `claude.cmd`: Claude Code gets every argument whole. The
/// stand-ins hand their arguments to `git rev-parse --sq-quote`, a program that says what it received; PATH holds only
/// them, Git and Windows, so no real Claude Code is reached.
#[cfg(windows)]
#[test]
fn the_printed_claude_code_command_works_pasted_into_powershell() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let entry = root.join("Coevon Apps").join("bin").join("coevon.exe");
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    fs::write(&entry, "shim").unwrap();
    let (ok, line, err) = mcp_config(
        &root,
        &root,
        &["mcp-config", "--print", "--client", "claude", "--read-only"],
        &[("COEVON_ENTRY", entry.as_os_str())],
    );
    assert!(ok, "{err}");
    let expected = [
        "mcp",
        "add",
        "coevon",
        "--scope",
        "user",
        "--",
        entry.to_str().unwrap(),
        "mcp",
        "--agent",
        "Claude Code",
        "--read-only",
    ];
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .find(|dir| dir.join("git.exe").is_file())
        .expect("Git on PATH");
    let windows = std::env::var_os("SystemRoot").map_or_else(
        || PathBuf::from(r"C:\Windows\System32"),
        |r| PathBuf::from(r).join("System32"),
    );
    let shims = [
        (
            "claude.ps1",
            "& git rev-parse --sq-quote $args\r\nexit $LASTEXITCODE\r\n",
        ),
        ("claude.cmd", "@git rev-parse --sq-quote %*\r\n"),
    ];
    let shells: Vec<&str> = ["powershell", "pwsh"]
        .into_iter()
        .filter(|shell| {
            Command::new(shell)
                .args(["-NoProfile", "-Command", "exit 0"])
                .output()
                .is_ok_and(|o| o.status.success())
        })
        .collect();
    assert!(shells.contains(&"powershell"), "Windows PowerShell");
    for (name, body) in shims {
        let bin = root.join(name.replace('.', "-"));
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join(name), body).unwrap();
        let path = std::env::join_paths([&bin, &git, &windows]).unwrap();
        let script = root.join(format!("paste-{name}.ps1"));
        let text = format!(
            "\u{feff}$env:PATH = '{}'\r\n{}\r\n",
            path.to_str().unwrap().replace('\'', "''"),
            line.trim_end()
        );
        fs::write(&script, text).unwrap();
        for shell in &shells {
            let out = Command::new(shell)
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                ])
                .arg(&script)
                .output()
                .unwrap();
            let said = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success(),
                "{shell} {name}: {said} {}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(sq_words(&said), expected, "{shell} {name}: {line}");
        }
    }
}

/// With a map in the project and none of the new options, `mcp-config` prints that map's configuration as it always
/// has.
#[test]
fn mcp_config_in_a_project_with_a_map_prints_the_maps_configuration_as_before() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let project = mapped_repo(&root.join("项目 A"), "x");
    let journal = root.join("活动 日志");
    for (opts, agent, read_only) in [
        (&[][..], "external", false),
        (&["--agent", "Cursor", "--read-only"][..], "Cursor", true),
    ] {
        let mut command = Command::new(COEVON);
        isolated(&mut command, &root);
        let out = command
            .env("ARCHMAP_ACTIVITY_ROOT", &journal)
            .arg("mcp-config")
            .args(opts)
            .current_dir(&project)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let config: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(config.as_object().unwrap().len(), 1);
        let server = &config["mcpServers"]["coevon"];
        assert_eq!(
            dunce::canonicalize(server["command"].as_str().unwrap()).unwrap(),
            dunce::canonicalize(COEVON).unwrap()
        );
        let map = project.join("docs").join("arch-map.json");
        let mut expected = vec![
            "--map".to_owned(),
            map.to_str().unwrap().to_owned(),
            "--repo".into(),
            project.to_str().unwrap().to_owned(),
            "mcp".into(),
            "--agent".into(),
            agent.into(),
            "--activity-root".into(),
            journal.to_str().unwrap().to_owned(),
        ];
        if read_only {
            expected.push("--read-only".into());
        }
        assert_eq!(server["args"], json!(expected));
    }
}
