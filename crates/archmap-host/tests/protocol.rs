//! Drives the real executable the way the window does. No model, provider or network is used.
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{Receiver, channel},
    time::{Duration, Instant},
};

struct Host {
    child: Child,
    stdin: Option<ChildStdin>,
    rx: Receiver<Value>,
    state: HashMap<String, Value>,
    events: Vec<Value>,
    next: u64,
}

impl Host {
    fn start(root: &Path) -> Self {
        Self::start_with(root, &[])
    }

    fn start_with(root: &Path, extra: &[(&str, &Path)]) -> Self {
        // Preview CI runs this same contract against the release sidecar from the
        // verified, unpacked archive. A bad explicit selection must not silently
        // fall back to Cargo's debug host. This setting is test-only.
        let binary = std::env::var_os("COEVON_TEST_PACKAGED_HOST").map_or_else(
            || std::path::PathBuf::from(env!("CARGO_BIN_EXE_coevon-host")),
            |path| {
                let path = std::path::PathBuf::from(path);
                assert!(
                    path.is_absolute() && path.is_file(),
                    "COEVON_TEST_PACKAGED_HOST must name an absolute file: {}",
                    path.display()
                );
                path
            },
        );
        let mut command = Command::new(binary);
        // Most of these tests drive the strict workflow, an extension; a test of the core turns it off.
        command
            .env("ARCHMAP_EXTENSIONS", "strict")
            .env("ARCHMAP_DESKTOP_STATE", root.join("state/workspace.json"))
            .env("ARCHMAP_TASK_ROOT", root.join("tasks"))
            .env("ARCHMAP_ACTIVITY_ROOT", root.join("activity"))
            .env("ARCHMAP_DATA_DIR", root.join("data"))
            .env("ARCHMAP_LEGACY_DATA_DIR", root.join("legacy"));
        // A test's own settings come last, so they win.
        for (key, value) in extra {
            if *key == "ARCHMAP_CBM" {
                // The current name takes precedence over the legacy override.
                // A configured workstation must not mask a missing-reader test.
                command.env_remove("COEVON_CBM");
            }
            if value.as_os_str().is_empty() {
                command.env_remove(key); // The way an installed desktop starts it.
            } else {
                command.env(key, value);
            }
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                // Every line must be one JSON message.
                if tx.send(serde_json::from_str(&line).unwrap()).is_err() {
                    break;
                }
            }
        });
        let stdin = child.stdin.take();
        let host = Self {
            child,
            stdin,
            rx,
            state: HashMap::new(),
            events: Vec::new(),
            next: 0,
        };
        let ready = host.rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(ready, json!({"event": "ready", "protocol": 1}));
        host
    }

    fn take(&mut self, message: Value) -> Option<Value> {
        match message["event"].as_str() {
            Some("state") => {
                let scope = message["scope"].as_str().unwrap().to_owned();
                self.state.insert(scope, message["data"].clone());
            }
            Some(_) => self.events.push(message),
            None => return Some(message),
        }
        None
    }

    fn raw(&mut self, line: &str) -> Value {
        writeln!(self.stdin.as_mut().unwrap(), "{line}").unwrap();
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let message = self.rx.recv_timeout(left).expect("reply");
            if let Some(reply) = self.take(message) {
                return reply;
            }
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next += 1;
        let request = json!({"id": self.next, "method": method, "params": params});
        let reply = self.raw(&request.to_string());
        assert_eq!(reply["id"], self.next);
        match reply["error"].as_str() {
            Some(error) => Err(error.to_owned()),
            None => Ok(reply["result"].clone()),
        }
    }

    fn until(&mut self, what: &str, ready: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(90);
        while !ready(self) {
            let left = deadline.saturating_duration_since(Instant::now());
            let message = self
                .rx
                .recv_timeout(left)
                .unwrap_or_else(|_| panic!("timed out: {what}"));
            assert!(self.take(message).is_none(), "unexpected reply");
        }
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "user.name=Fixture"])
        .args(["-c", "user.email=fixture@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{error}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// Host::start_with explicitly sets ARCHMAP_DESKTOP_STATE in the child,
/// so the fixture's maps live beside that settings file, not in the test
/// process's own default platform map directory.
fn fixture_kept_map(root: &Path, repo: &Path) -> std::path::PathBuf {
    use sha2::{Digest, Sha256};
    let repo = dunce(repo);
    let name = repo.file_name().unwrap().to_str().unwrap();
    let hash = format!("{:x}", Sha256::digest(repo.to_str().unwrap().as_bytes()));
    root.join("state/maps")
        .join(format!("{name}-{}", &hash[..8]))
        .join("arch-map.json")
}

// Publish a complete edit while another process is watching the checkout.
// In-place truncation can fail while Windows Git has the old contents mapped.
// Keep the original precondition on every attempt, like the production editor.
fn publish_edit(path: &Path, bytes: impl AsRef<[u8]>) {
    let before = fs::read(path).unwrap();
    let mut pending = tempfile::NamedTempFile::new_in(path.parent().unwrap()).unwrap();
    pending.write_all(bytes.as_ref()).unwrap();
    pending.as_file().sync_all().unwrap();
    archmap_infra::map_edit::persist_checked(pending, path, || {
        assert_eq!(fs::read(path)?, before);
        Ok(())
    })
    .unwrap();
    assert_eq!(fs::read(path).unwrap(), bytes.as_ref());
}

fn project(root: &Path) -> std::path::PathBuf {
    let repo = root.join("repo");
    fs::create_dir_all(repo.join("docs")).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    for name in ["a", "b"] {
        fs::write(
            repo.join(format!("src/{name}.py")),
            format!("def {name}():\n    return 1\n"),
        )
        .unwrap();
    }
    let map = repo.join("docs/arch-map.json");
    let body = json!({"schema": 2, "project": "协议测试", "stages": [
        {"id": "A", "main": true, "name": "订单", "nodes": [
            {"id": "A1", "title": "创建", "what": "创建订单", "code": ["src/a.py:a"]},
            {"id": "A2", "title": "核对", "what": "核对订单", "code": ["src/b.py:b"]},
        ]},
    ]});
    fs::write(&map, body.to_string()).unwrap();
    git(&repo, &["init", "-q", "-b", "work"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "base"]);
    map
}

#[test]
fn local_guard_changes_notify_an_open_window_without_sending_notes_or_account_data() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let repo = root.join("repo");
    let ws = archmap_infra::Workspace {
        repo: repo.clone(),
        source: repo.clone(),
    };
    let path = |name| {
        archmap_infra::guide::index::local_file(&ws, &map, Some(&root.join("activity")), name)
            .unwrap()
    };
    let selection = path("selection.json");
    let receipt = path("widened.jsonl");
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map})).unwrap();
    let generation = |h: &Host| h.state["guardReview"].as_u64().unwrap();
    let initial = generation(&host);
    fs::create_dir_all(selection.parent().unwrap()).unwrap();
    fs::write(&selection, "{}").unwrap();
    host.until("a newly configured limit", |h| generation(h) > initial);
    let active = generation(&host);
    fs::write(
        &receipt,
        "{\"actor\":\"LOCAL-ACCOUNT\",\"reason\":\"LOCAL-REASON\"}\n",
    )
    .unwrap();
    host.until("approval without any Git change", |h| {
        generation(h) > active
    });
    let published = serde_json::to_string(&host.state).unwrap();
    assert!(!published.contains("LOCAL-ACCOUNT") && !published.contains("LOCAL-REASON"));
    let approved = generation(&host);
    fs::remove_file(&selection).unwrap();
    host.until("guard disconnected", |h| generation(h) > approved);
    assert!(git(&repo, &["status", "--porcelain"]).is_empty());
}

#[test]
fn discovered_pages_need_confirmation_and_stay_independent_after_draft_review() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let baseline = project(&root);
    let repo = baseline.parent().unwrap().parent().unwrap();
    let src = repo.join("src");
    let page = "export default function Orders(){return fetch('/orders')}";
    fs::create_dir_all(src.join("app/orders")).unwrap();
    fs::write(src.join("app/orders/page.tsx"), page).unwrap();
    fs::write(
        src.join("private.py"),
        "@app.get('/private')\ndef private(): pass",
    )
    .unwrap();
    git(repo, &["add", "src/app/orders/page.tsx"]);
    git(repo, &["commit", "-qm", "one new page"]);
    let map = root.join("external.json");
    let original = json!({"schema":2,"project":"Shop","repo":repo,"root":"src",
        "draft":{"by":"code","unreviewed":["A"]},"retired":{"feature-1":{}},
        "stages":[{"id":"A","name":"Checkout","nodes":[
            {"id":"A1","title":"Checkout","what":"Checkout","code":["a.py:a","b.py:b"]}]}]});
    fs::write(&map, original.to_string()).unwrap();
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map,"repo":repo}))
        .unwrap();
    let p = &host.state["project"];
    let add = json!({"map":p["map"],"repo":p["repo"],"revision":p["revision"],
        "file":"src/app/orders/page.tsx","name":"Orders page"});
    for (field, value) in [
        ("file", "src/private.py"),
        ("file", "src/a.py"),
        ("file", "src/../docs/arch-map.json"),
        ("map", "elsewhere"),
        ("repo", "another"),
        ("name", " "),
        ("revision", "outdated"),
    ] {
        let mut invalid = add.clone();
        invalid[field] = json!(value);
        assert!(host.call("addFeature", invalid).is_err(), "{field}={value}");
    }
    assert_eq!(fs::read_to_string(&map).unwrap(), original.to_string());
    host.call("addFeature", add.clone()).unwrap();
    host.until("added file anchor", |h| {
        h.state["project"]["revision"] != add["revision"]
    });
    let read = || serde_json::from_slice::<Value>(&fs::read(&map).unwrap()).unwrap();
    let saved = read();
    assert_eq!(saved["modules"][0]["id"], "feature-2");
    assert_eq!(saved["modules"][0]["code"], json!(["app/orders/page.tsx"]));
    assert_eq!(saved["modules"][0]["anchors"][0]["file"], add["file"]);
    assert_eq!(saved["stages"], original["stages"]);
    assert!(host.call("addFeature", add).is_err());
    assert_eq!(read(), saved);
    assert!(host.state["review"].is_null());
    host.call("reviewDraft", json!({})).unwrap();
    host.until("reviewed", |h| {
        h.state["project"]["mapState"].get("draft").is_none()
    });
    let reviewed = read();
    assert_eq!(reviewed["guideGrouping"], "web-files");
    let p = &host.state["project"];
    let request = json!({"map":p["map"],"repo":p["repo"],"revision":p["revision"],
        "groups":["module:feature-2"],"files":["src/app/orders/page.tsx"],"note":"Change receipt wording"});
    host.call("prepareTrial", request.clone()).unwrap();
    host.until("only the pinned page", |h| h.state["review"].is_object());
    assert_eq!(host.state["review"]["roles"][0]["files"], request["files"]);
    assert_eq!(
        fs::read_to_string(src.join("app/orders/page.tsx")).unwrap(),
        page
    );
    assert_eq!(git(repo, &["status", "--porcelain"]), "?? src/private.py");
}

#[test]
fn two_windows_keep_the_other_windows_todos_and_drafts() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut first = Host::start(&root);
    let mut second = Host::start(&root);
    let open = |host: &mut Host| {
        host.call("openProject", json!({"map":map})).unwrap();
    };
    open(&mut first);
    open(&mut second);
    first.call("addTodos", json!({"steps":["A1"]})).unwrap();
    open(&mut first); // Flush this window before the stale window saves.
    let saved = first.state["todos"]["items"].clone();
    assert_eq!(saved.as_array().unwrap().len(), 1);
    second
        .call("chatDraft", json!({"text":"keep this draft"}))
        .unwrap();
    open(&mut second);
    assert_eq!(second.state["todos"]["items"], saved);
    first.call("addTodos", json!({"steps":["A2"]})).unwrap();
    open(&mut first);
    let settings: Value =
        serde_json::from_slice(&fs::read(root.join("state/workspace.json")).unwrap()).unwrap();
    let prefs = settings.as_object().unwrap().values().next().unwrap();
    assert_eq!(prefs["chat"]["draft"], "keep this draft");
    assert_eq!(prefs["todos"].as_array().unwrap().len(), 2);
}

#[test]
fn another_window_cannot_review_or_confirm_an_obsolete_order() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut a = Host::start(&root);
    a.call("openProject", json!({"map":map})).unwrap();
    a.call("addTodos", json!({"steps":["A1","A2"]})).unwrap();
    let first = a.state["todos"]["items"][0]["key"].clone();
    let second = a.state["todos"]["items"][1]["key"].clone();
    a.call("checkTodo", json!({"key":second,"on":false}))
        .unwrap();
    a.call("savePreferences", json!({})).unwrap();
    let mut b = Host::start(&root);
    b.call("openProject", json!({"map":map})).unwrap();
    let old = b.state["todos"]["revision"].clone();
    assert!(old.is_string());
    a.call("editTodo", json!({"key":second,"note":"unselected"}))
        .unwrap();
    a.call("chatDraft", json!({"text":"private","flush":true}))
        .unwrap();
    assert_eq!(a.state["todos"]["revision"], old);
    b.call("copyTodos", json!({"revision":old})).unwrap();
    a.call("editTodo", json!({"key":first,"note":"updated"}))
        .unwrap();
    a.call("savePreferences", json!({})).unwrap();
    assert!(b.call("prepareReview", json!({"revision":old})).is_err());
    assert!(b.state["review"].is_null());
    assert_eq!(b.state["todos"]["items"][0]["note"], "updated");
    assert_eq!(b.state["todos"]["items"][1]["note"], "unselected");
    assert_eq!(b.state["chat"]["draft"], "");
    assert!(b.call("copyTodos", json!({"revision":old})).is_err());
    let latest = b.state["todos"]["revision"].clone();
    b.call("prepareReview", json!({"revision":latest})).unwrap();
    b.until("updated review", |h| h.state["review"].is_object());
    assert_eq!(b.state["review"]["entries"][0]["note"], "updated");
    let reviewed = b.state["review"]["revision"].clone();
    a.call("removeTodo", json!({"key":first})).unwrap();
    a.call("savePreferences", json!({})).unwrap();
    assert!(
        b.call("freezeReview", json!({"revision":reviewed}))
            .is_err()
    );
    assert!(b.state["review"].is_null());
    assert_eq!(b.state["todos"]["selected"], 0);
    assert_eq!(b.state["todos"]["items"][0]["note"], "unselected");
    assert_eq!(a.state["chat"]["draft"], "private");
}

#[test]
fn handwritten_orders_and_selected_modules_follow_locations_but_approvals_stay_frozen() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut doc: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    // A step and a module share the same code without sharing an identity.
    doc["modules"] = json!([{"id":"api","name":"service","code":["src/a.py:a"]}]);
    fs::write(&map, doc.to_string()).unwrap();
    let mut h = Host::start(&root);
    h.call("openProject", json!({"map":map})).unwrap();
    let original = h.state["project"]["revision"].clone();
    let key = h.state["chat"]["projectKey"].clone();
    h.call(
        "addBaskets",
        json!({"items":[
            {"ids":["A1","A2","api"],"note":"keep both","action":"optimize"},
            {"ids":["A1"],"note":"also A1"},
            {"ids":["A1"],"difference":{"id":"A1"},"approval":"event"},
            {"ids":["api"],"note":"only the API"}
        ],"projectKey":key,"revision":original}),
    )
    .unwrap();
    h.call("chatContext", json!({"addStep":"api"})).unwrap();
    h.call("savePreferences", json!({})).unwrap();
    let first = h.state["todos"]["items"][0].clone();
    assert!(first["noteKey"].is_string());
    assert_ne!(first["noteKey"], h.state["todos"]["items"][1]["noteKey"]);
    assert!(h.state["todos"]["items"][2]["noteKey"].is_null());
    doc["stages"][0]["nodes"][0]["id"] = json!("A2");
    doc["stages"][0]["nodes"][1]["id"] = json!("A1");
    doc["modules"][0]["id"] = json!("http");
    publish_edit(&map, doc.to_string());
    for _ in 0..2 {
        h.call("openProject", json!({"map":map})).unwrap();
        let rows = &h.state["todos"]["items"];
        assert_eq!(rows[0]["step"], "A2");
        assert_eq!(rows[0]["targets"], json!(["A2", "A1", "http"]));
        assert_eq!(rows[0]["basket"]["ids"], rows[0]["targets"]);
        assert_eq!(rows[0]["note"], "keep both");
        assert_eq!(rows[1]["step"], "A2");
        assert!(rows[1]["targetProblem"].is_null());
        assert_eq!(rows[2]["targets"], json!(["A1"]));
        assert_eq!(rows[3]["targets"], json!(["http"]));
        assert_eq!(rows[3]["title"], "service");
        assert_eq!(h.state["chat"]["steps"], json!(["http"]));
    }
    for (project_key, revision) in [
        (key, original),
        (json!("elsewhere"), h.state["project"]["revision"].clone()),
    ] {
        let late = json!({
            "projectKey": project_key, "revision": revision,
            "items": [{"ids":["A1"],"note":"late"}]
        });
        assert!(h.call("addBaskets", late).is_err());
    }
    assert_eq!(h.state["todos"]["items"].as_array().unwrap().len(), 4);
    let updated = h.state["todos"]["items"][0].clone();
    assert_ne!(first["key"], updated["key"]);
    assert_eq!(first["noteKey"], updated["noteKey"]);
    for key in [&first["key"], &first["noteKey"]] {
        assert!(h.call("removeTodo", json!({"key":key})).is_err());
    }
    h.call(
        "editTodo",
        json!({"key":first["noteKey"],"note":"typed during reload"}),
    )
    .unwrap();
    assert_eq!(h.state["todos"]["items"][0]["note"], "typed during reload");
    assert_eq!(h.state["todos"]["items"][1]["note"], "also A1");
    h.call("removeTodo", json!({"key":updated["key"]})).unwrap();
    assert!(
        h.call("editTodo", json!({"key":first["noteKey"],"note":"late"}))
            .is_err()
    );
}

#[test]
fn unresolved_order_locations_cannot_silently_use_a_recycled_step() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut h = Host::start(&root);
    h.call("openProject", json!({"map":map})).unwrap();
    h.call(
        "addBaskets",
        json!({"items":[{"ids":["A1"],"note":"for the original function"}]}),
    )
    .unwrap();
    h.call("chatContext", json!({"addStep":"A1"})).unwrap();
    h.call("savePreferences", json!({})).unwrap();
    let mut doc: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    doc["stages"][0]["nodes"][0]["code"] = json!(["other.py:unrelated"]);
    publish_edit(&map, doc.to_string());
    h.call("openProject", json!({"map":map})).unwrap();
    let item = h.state["todos"]["items"][0].clone();
    assert!(item["targetProblem"].as_str().unwrap().contains("A1"));
    assert_eq!(item["note"], "for the original function");
    assert_eq!(item["targetProblem"], h.state["chat"]["context"]["problem"]);
    assert!(h.call("copyTodos", json!({})).is_err());
    h.call("chatDraft", json!({"text":"check old step","flush":true}))
        .unwrap();
    doc["stages"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"A3","title":"back","what":"same code","code":["src/a.py:a"]}));
    publish_edit(&map, doc.to_string());
    h.call("openProject", json!({"map":map})).unwrap();
    assert!(h.state["todos"]["items"][0]["targetProblem"].is_null());
    assert_eq!(h.state["todos"]["items"][0]["targets"], json!(["A3"]));
    assert_eq!(h.state["chat"]["steps"], json!(["A3"]));
    assert_eq!(h.state["chat"]["draft"], "check old step");
    assert!(h.state["chat"]["context"]["problem"].is_null());
    h.call("copyTodos", json!({})).unwrap();
}

#[test]
fn preparing_a_question_is_atomic_and_never_sends_or_replaces_a_draft() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut a = Host::start(&root);
    a.call("openProject", json!({"map":map})).unwrap();
    let key = a.state["chat"]["projectKey"].clone();
    let revision = a.state["project"]["revision"].clone();
    a.call("setChat", json!({"mode":"Plan"})).unwrap();
    a.call("chatContext", json!({"addStep":"A1"})).unwrap();
    a.call("savePreferences", json!({})).unwrap();
    let request = json!({"projectKey":key,"revision":revision,"mode":"Ask",
        "steps":["A2","A2"],"file":"src/b.py","text":"Explain this function"});
    let before = a.state["chat"].clone();
    for (field, bad) in [
        ("file", json!("gone.py")),
        ("steps", json!(["A2", "X"])),
        ("revision", json!("stale")),
        ("projectKey", json!("elsewhere")),
    ] {
        let mut wrong = request.clone();
        wrong[field] = bad;
        assert!(a.call("askAbout", wrong).is_err(), "{field}");
        assert_eq!(a.state["chat"], before);
    }
    let mut b = Host::start(&root);
    b.call("openProject", json!({"map":map})).unwrap();
    a.call("askAbout", request.clone()).unwrap();
    let prepared = a.state["chat"].clone();
    assert_eq!(prepared["mode"], "Ask");
    assert_eq!(prepared["steps"], json!(["A2"]));
    assert_eq!(prepared["files"], json!(["src/b.py"]));
    assert_eq!(prepared["draft"], "Explain this function");
    assert!(prepared["live"].is_null());
    assert_eq!(prepared["turns"], json!([]));
    let mut replacement = request;
    replacement["text"] = json!("Do not replace");
    assert!(a.call("askAbout", replacement.clone()).is_err());
    assert_eq!(a.state["chat"], prepared);
    // B's on-screen draft is empty, but another window already saved a
    // different question. Roll back B's selection, text, page and mode too.
    let previous = b.state["chat"].clone();
    assert!(b.call("askAbout", replacement).is_err());
    assert_eq!(b.state["chat"], previous);
    b.call("openProject", json!({"map":map})).unwrap();
    assert_eq!(b.state["chat"]["draft"], prepared["draft"]);
    assert_eq!(b.state["chat"]["files"], prepared["files"]);
}

#[test]
fn orders_on_one_step_keep_their_keys_through_moves_removals_and_reopening() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut h = Host::start(&root);
    h.call("openProject", json!({"map":map})).unwrap();
    h.call(
        "addBaskets",
        json!({"items":[
            {"ids":["A1"],"note":"first"},{"ids":["A1"],"note":"second"}
        ]}),
    )
    .unwrap();
    let first = h.state["todos"]["items"][0]["key"].clone();
    let second = h.state["todos"]["items"][1]["key"].clone();
    h.call("moveTodo", json!({"key":first,"up":false})).unwrap();
    h.call("editTodo", json!({"key":first,"note":"after move"}))
        .unwrap();
    let items = &h.state["todos"]["items"];
    assert_eq!(items[0]["key"], second);
    assert_eq!(items[0]["note"], "second");
    assert_eq!(items[1]["key"], first);
    assert_eq!(items[1]["basket"]["note"], "after move");
    h.call("removeTodo", json!({"key":second})).unwrap();
    h.call("savePreferences", json!({})).unwrap();
    h.call("openProject", json!({"map":map})).unwrap();
    assert!(
        h.call("editTodo", json!({"key":second,"note":"wrong"}))
            .is_err()
    );
    assert_eq!(h.state["todos"]["items"][0]["key"], first);
    assert_eq!(h.state["todos"]["items"][0]["note"], "after move");
}

#[test]
fn late_chat_writes_cannot_cross_bindings_and_flush_acknowledges_the_actual_file() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let other = root.join("second");
    fs::create_dir_all(&other).unwrap();
    let mut h = Host::start(&root);
    h.call("openProject", json!({"map":map})).unwrap();
    let original = h.state["chat"]["projectKey"].clone();
    assert!(original.is_string());
    h.call("openProject", json!({"map":map,"repo":other}))
        .unwrap();
    let key = h.state["chat"]["projectKey"].clone();
    assert_ne!(key, original);
    let mut mismatch = None;
    for method in ["chatDraft", "sendChat"] {
        // Empty text is also rejected by the sender; compare with the stale
        // draft error without ever invoking a model.
        let text = if method == "sendChat" {
            ""
        } else {
            "stale text"
        };
        let error = h
            .call(
                method,
                json!({"projectKey":original,"mode":"Ask","text":text}),
            )
            .unwrap_err();
        assert_eq!(mismatch.get_or_insert_with(|| error.clone()), &error);
        assert_eq!(h.state["chat"]["draft"], "");
    }
    h.call(
        "chatDraft",
        json!({"text":"bound","projectKey":key,"flush":true}),
    )
    .unwrap();
    let file = root.join("state/workspace.json");
    let on_disk: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    assert_eq!(on_disk[key.as_str().unwrap()]["chat"]["draft"], "bound");
    h.call("openProject", json!({"map":map})).unwrap();
    assert_eq!(h.state["chat"]["projectKey"], original);
    assert_eq!(h.state["chat"]["draft"], "");
}

#[test]
fn an_explicit_save_confirms_durability_and_keeps_conflicting_edits_in_the_window() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let path = root.join("state/workspace.json");
    let mut first = Host::start(&root);
    let mut second = Host::start(&root);
    for h in [&mut first, &mut second] {
        h.call("openProject", json!({"map":map})).unwrap();
    }
    first.call("chatDraft", json!({"text":"saved"})).unwrap();
    first.call("savePreferences", json!({})).unwrap();
    let before = fs::read(&path).unwrap();
    let data: Value = serde_json::from_slice(&before).unwrap();
    assert_eq!(
        data.as_object().unwrap().values().next().unwrap()["chat"]["draft"],
        "saved"
    );
    second.call("chatDraft", json!({"text":"pending"})).unwrap();
    for _ in 0..2 {
        assert!(second.call("savePreferences", json!({})).is_err());
        assert_eq!(second.state["chat"]["draft"], "pending");
        assert_eq!(fs::read(&path).unwrap(), before);
    }
    // Saving before close is not permission to reload and forget this draft.
    assert!(second.call("openProject", json!({"map":map})).is_err());
    assert_eq!(second.state["chat"]["draft"], "pending");
    second.call("chatDraft", json!({"text":"saved"})).unwrap();
    second.call("addTodos", json!({"steps":["A1"]})).unwrap();
    second.call("savePreferences", json!({})).unwrap();
    let after: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        after.as_object().unwrap().values().next().unwrap()["todos"][0]["step"],
        "A1"
    );
}

#[test]
fn a_draft_conflict_cannot_silently_replace_the_open_project() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut first = Host::start(&root);
    let mut second = Host::start(&root);
    let open = |host: &mut Host| host.call("openProject", json!({"map":map}));
    open(&mut first).unwrap();
    open(&mut second).unwrap();
    first
        .call("chatDraft", json!({"text":"first window"}))
        .unwrap();
    open(&mut first).unwrap();
    second
        .call("chatDraft", json!({"text":"second window"}))
        .unwrap();
    assert!(open(&mut second).is_err());
    assert_eq!(second.state["chat"]["draft"], "second window");
    let other = map.with_file_name("other.json");
    fs::copy(&map, &other).unwrap();
    // Another switch is not an explicit reload of the conflicting map.
    assert!(second.call("openProject", json!({"map":other})).is_err());
    assert_eq!(second.state["chat"]["draft"], "second window");
    second
        .call("chatDraft", json!({"text":"revised draft"}))
        .unwrap();
    assert!(open(&mut second).is_err());
    assert_eq!(second.state["chat"]["draft"], "revised draft");
    open(&mut first).unwrap();
    assert_eq!(first.state["chat"]["draft"], "first window");
}

#[test]
fn a_late_todo_edit_cannot_land_on_the_same_id_in_another_map() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let other = map.with_file_name("other.json");
    fs::copy(&map, &other).unwrap();
    let mut h = Host::start(&root);
    let setup = |host: &mut Host, map: &std::path::Path| {
        host.call("openProject", json!({"map":map})).unwrap();
        host.call("addTodos", json!({"steps":["A1"]})).unwrap();
        host.state["todos"]["items"][0]["key"].clone()
    };
    let old = setup(&mut h, &map);
    let new = setup(&mut h, &other);
    assert!(
        h.call("editTodo", json!({"key":old,"note":"wrong map"}))
            .is_err()
    );
    assert_eq!(h.state["todos"]["items"][0]["note"], "");
    h.call("editTodo", json!({"key":new,"note":"this map"}))
        .unwrap();
}

#[test]
fn losing_a_primary_location_while_moving_does_not_retarget_the_draft() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map})).unwrap();
    let mut body: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    body["stages"][0]["nodes"][0]["code"] = json!(["src/a.py", "src/a.py:a"]);
    fs::write(&map, body.to_string()).unwrap();
    let mut h = Host::start(&root);
    open(&mut h);
    h.call("chatContext", json!({"addStep":"A1"})).unwrap();
    h.call("addTodos", json!({"steps":["A1"]})).unwrap();
    open(&mut h);
    let rows = &mut body["stages"][0]["nodes"];
    rows[0]["code"] = json!(["src/a.py:a"]);
    rows[0]["id"] = json!("A2");
    rows[1]["id"] = json!("A1");
    publish_edit(&map, body.to_string());
    open(&mut h);
    assert_eq!(h.state["chat"]["steps"], json!(["A2"]));
    assert_eq!(h.state["todos"]["items"][0]["step"], "A2");
}

#[test]
fn pending_targets_follow_the_step_when_its_id_is_reused() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut host = Host::start(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map})).unwrap();
    open(&mut host);
    host.call("addTodos", json!({"steps":["A1","A2"]})).unwrap();
    host.call("chatContext", json!({"addStep":"A1"})).unwrap();
    host.call("chatDraft", json!({"text":"creation"})).unwrap();
    open(&mut host);
    let old_key = host.state["todos"]["items"][0]["key"].clone();
    let mut next: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    let nodes = next["stages"][0]["nodes"].as_array_mut().unwrap();
    nodes.swap(0, 1);
    nodes[0]["id"] = json!("A1");
    nodes[1]["id"] = json!("A2");
    fs::write(map.with_file_name("arch-map.update.json"), next.to_string()).unwrap();
    host.until("renumbering", |h| {
        h.state
            .get("mapUpdate")
            .is_some_and(|v| v["items"].is_array())
    });
    let revision = host.state["mapUpdate"]["revision"].clone();
    host.call(
        "takeUpdate",
        json!({"keys":["arrangement"],"revision":revision}),
    )
    .unwrap();
    assert!(
        host.call("editTodo", json!({"key":old_key,"note":"obsolete"}))
            .is_err()
    );
    for _ in 0..2 {
        assert_eq!(host.state["todos"]["items"][0]["step"], "A2");
        assert_eq!(host.state["todos"]["items"][0]["title"], "创建");
        assert_eq!(host.state["todos"]["items"][1]["step"], "A1");
        assert_eq!(host.state["chat"]["steps"], json!(["A2"]));
        assert_eq!(host.state["chat"]["draft"], "creation");
        open(&mut host);
    }
    let current_key = host.state["todos"]["items"][0]["key"].clone();
    host.call(
        "editTodo",
        json!({"key":current_key,"note":"keep on creation"}),
    )
    .unwrap();
    open(&mut host);
    assert_eq!(host.state["todos"]["items"][0]["note"], "keep on creation");
    assert_eq!(host.state["todos"]["items"][0]["title"], "创建");
}

#[test]
fn pending_targets_survive_offline_renumbering_and_an_unrelated_save() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map})).unwrap();
    {
        let mut h = Host::start(&root);
        open(&mut h);
        h.call("addTodos", json!({"steps":["A2"]})).unwrap();
        h.call("chatContext", json!({"addStep":"A2"})).unwrap();
        open(&mut h);
    }
    let mut next: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    let nodes = next["stages"][0]["nodes"].as_array_mut().unwrap();
    nodes[0]["id"] = json!("A2");
    nodes[1]["id"] = json!("A1");
    fs::write(&map, next.to_string()).unwrap();
    let mut h = Host::start(&root);
    open(&mut h);
    assert_eq!(h.state["chat"]["steps"], json!(["A1"]));
    assert_eq!(h.state["todos"]["items"][0]["title"], "核对");
    h.call("chatDraft", json!({"text":"must stay on check"}))
        .unwrap();
    open(&mut h);
    assert_eq!(h.state["chat"]["steps"], json!(["A1"]));
    assert_eq!(h.state["todos"]["items"][0]["step"], "A1");
}

#[test]
fn a_todo_merged_from_disk_keeps_its_location_on_the_next_live_reload() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map})).unwrap();
    let settings = root.join("state/workspace.json");
    let other_window = {
        let mut first = Host::start(&root);
        open(&mut first);
        first.call("addTodos", json!({"steps":["A1"]})).unwrap();
        open(&mut first);
        fs::read(&settings).unwrap()
    };
    // Replay a saved edit from another window after opening the interim map.
    fs::write(&settings, "{}").unwrap();
    let mut next: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    next["stages"][0]["nodes"][0]["code"] = json!(["src/a.py"]);
    publish_edit(&map, next.to_string());
    let mut h = Host::start(&root);
    open(&mut h);
    fs::write(&settings, other_window).unwrap();
    h.call("addTodos", json!({"steps":["A2"]})).unwrap();
    h.until("both todos after save", |h| {
        h.state["todos"]["items"].as_array().unwrap().len() == 2
    });
    let revision = h.state["project"]["revision"].clone();
    next["stages"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"A3","title":"restored","what":"original action","code":["src/a.py:a"]}));
    publish_edit(&map, next.to_string());
    h.until("renumbered map", |h| {
        h.state["project"]["revision"] != revision
    });
    h.call("recent", json!({})).unwrap();
    let ids = |h: &Host| {
        h.state["todos"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["step"].clone())
            .collect::<Vec<_>>()
    };
    let live = ids(&h);
    open(&mut h);
    assert_eq!(ids(&h), [json!("A3"), json!("A2")]);
    assert_eq!(live, ids(&h));
}

fn reselect_reused_id(todo: bool) {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map})).unwrap();
    let select = |h: &mut Host| {
        if todo {
            h.call("addTodos", json!({"steps":["A1"]})).unwrap();
        } else {
            h.call("chatContext", json!({"addStep":"A1"})).unwrap();
        }
    };
    let mut h = Host::start(&root);
    open(&mut h);
    select(&mut h);
    open(&mut h);
    let mut next: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    next["stages"][0]["nodes"][0]["code"] = json!(["src/a.py"]);
    publish_edit(&map, next.to_string());
    open(&mut h);
    if todo {
        let key = h.state["todos"]["items"][0]["key"].clone();
        h.call("removeTodo", json!({"key":key})).unwrap();
    } else {
        h.call("chatContext", json!({"removeStep":"A1"})).unwrap();
    }
    // Cancel and reselect before the deferred preferences write.
    select(&mut h);
    open(&mut h);
    drop(h);
    next["stages"][0]["nodes"][1]["code"] = json!(["src/a.py:a"]);
    publish_edit(&map, next.to_string());
    let mut h = Host::start(&root);
    open(&mut h);
    if todo {
        assert_eq!(h.state["todos"]["items"][0]["step"], "A1");
    } else {
        assert_eq!(h.state["chat"]["steps"], json!(["A1"]));
    }
}

#[test]
fn reselecting_a_reused_id_in_chat_replaces_the_old_target() {
    reselect_reused_id(false);
}

#[test]
fn reselecting_a_reused_id_in_todos_replaces_the_old_target() {
    reselect_reused_id(true);
}

#[test]
fn an_intermediate_map_retains_the_next_location_even_without_a_manual_edit() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map})).unwrap();
    {
        let mut h = Host::start(&root);
        open(&mut h);
        h.call("addTodos", json!({"steps":["A1"]})).unwrap();
        h.call("chatContext", json!({"addStep":"A1"})).unwrap();
        open(&mut h);
    }
    let mut next: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    next["stages"][0]["nodes"][0]["code"] = json!(["src/a.py:a", "src/a.py"]);
    publish_edit(&map, next.to_string());
    {
        let mut h = Host::start(&root);
        open(&mut h);
        open(&mut h);
    }
    let nodes = &mut next["stages"][0]["nodes"];
    nodes[0]["code"] = json!(["src/a.py"]);
    nodes[0]["id"] = json!("A2");
    nodes[1]["id"] = json!("A1");
    publish_edit(&map, next.to_string());
    let mut h = Host::start(&root);
    open(&mut h);
    assert_eq!(h.state["chat"]["steps"], json!(["A2"]));
    assert_eq!(h.state["todos"]["items"][0]["title"], "创建");
}

#[test]
fn a_rejected_send_does_not_switch_the_open_conversation_mode() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut h = Host::start(&root);
    h.call("openProject", json!({"map": map})).unwrap();
    h.call("setChat", json!({"mode":"Plan"})).unwrap();
    h.call("chatDraft", json!({"text":"keep"})).unwrap();
    assert!(
        h.call("sendChat", json!({"mode":"Ask","text":"  "}))
            .is_err()
    );
    h.call("recent", json!({})).unwrap();
    assert_eq!(h.state["chat"]["mode"], "Plan");
    assert_eq!(h.state["chat"]["draft"], "keep");
}

#[test]
fn a_draft_and_its_context_cannot_be_spliced_across_windows() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut first = Host::start(&root);
    let mut second = Host::start(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map}));
    open(&mut first).unwrap();
    open(&mut second).unwrap();
    first.call("chatContext", json!({"addStep":"A1"})).unwrap();
    open(&mut first).unwrap();
    let settings = root.join("state/workspace.json");
    let saved = fs::read(&settings).unwrap();
    second
        .call("chatDraft", json!({"text":"unrelated question"}))
        .unwrap();
    assert!(open(&mut second).is_err());
    assert_eq!(second.state["chat"]["draft"], "unrelated question");
    assert_eq!(second.state["chat"]["steps"], json!([]));
    assert_eq!(fs::read(&settings).unwrap(), saved);
    open(&mut second).unwrap();
    assert_eq!(second.state["chat"]["steps"], json!(["A1"]));
    assert_eq!(second.state["chat"]["draft"], "");
}

#[test]
fn a_new_chat_does_not_inherit_another_windows_pending_prompt() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut a = Host::start(&root);
    let mut b = Host::start(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map}));
    open(&mut a).unwrap();
    open(&mut b).unwrap();
    a.call("chatDraft", json!({"text":"old thread"})).unwrap();
    open(&mut a).unwrap();
    b.call("newChat", json!({})).unwrap();
    assert!(open(&mut b).is_err());
    assert_eq!(b.state["chat"]["draft"], "");
    open(&mut a).unwrap();
    assert_eq!(a.state["chat"]["draft"], "old thread");
}

#[test]
fn a_rejected_chat_request_has_no_partial_effects() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut host = Host::start(&root);
    let open = |h: &mut Host| h.call("openProject", json!({"map":map})).unwrap();
    open(&mut host);
    host.call("chatContext", json!({"addStep":"A2"})).unwrap();
    let before = host.state["chat"].clone();
    assert!(
        host.call(
            "chatContext",
            json!({"removeStep":"A2","addStep":"A1","addFile":"absent.file"})
        )
        .is_err()
    );
    assert_eq!(host.state["chat"]["steps"], before["steps"]);
    assert!(
        host.call(
            "setChat",
            json!({"mode":"Business","provider":"unavailable"})
        )
        .is_err()
    );
    assert_eq!(host.state["chat"]["mode"], before["mode"]);
    host.call("chatDraft", json!({"text":"still here"}))
        .unwrap();
    open(&mut host);
    assert_eq!(host.state["chat"]["steps"], json!(["A2"]));
}

#[test]
fn a_temporarily_unreadable_settings_file_retries_the_pending_save_before_switching() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut host = Host::start(&root);
    let open = |host: &mut Host| host.call("openProject", json!({"map":map}));
    open(&mut host).unwrap();
    let settings = root.join("state/workspace.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(&settings, b"temporarily invalid").unwrap();
    host.call("chatDraft", json!({"text":"keep after repair"}))
        .unwrap();
    assert!(open(&mut host).is_err());
    assert_eq!(fs::read(&settings).unwrap(), b"temporarily invalid");
    fs::write(&settings, b"{}").unwrap();
    open(&mut host).unwrap();
    assert_eq!(host.state["chat"]["draft"], "keep after repair");
    assert!(
        fs::read_to_string(settings)
            .unwrap()
            .contains("keep after repair")
    );
}

#[test]
fn a_failed_map_todo_cannot_authorize_discarding_an_unrelated_draft() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut first = Host::start(&root);
    let mut second = Host::start(&root);
    let open = |host: &mut Host| host.call("openProject", json!({"map":map}));
    open(&mut first).unwrap();
    open(&mut second).unwrap();
    first
        .call("chatDraft", json!({"text":"other edit"}))
        .unwrap();
    open(&mut first).unwrap();
    second.call("chatDraft", json!({"text":"my edit"})).unwrap();
    assert!(second.call("draftMap", json!({})).is_err());
    assert!(second.call("draftMap", json!({})).is_err());
    assert!(open(&mut second).is_err());
    assert_eq!(second.state["chat"]["draft"], "my edit");
    open(&mut second).unwrap();
    assert_eq!(second.state["chat"]["draft"], "other edit");
    assert!(
        second.state["todos"]["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn adding_the_same_step_in_two_windows_cannot_duplicate_the_task() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut first = Host::start(&root);
    let mut second = Host::start(&root);
    let open = |host: &mut Host| {
        host.call("openProject", json!({"map":map})).unwrap();
    };
    open(&mut first);
    open(&mut second);
    first.call("addTodos", json!({"steps":["A1"]})).unwrap();
    let key = first.state["todos"]["items"][0]["key"].clone();
    first
        .call("editTodo", json!({"key":key,"note":"verify order"}))
        .unwrap();
    open(&mut first);
    second.call("addTodos", json!({"steps":["A1"]})).unwrap();
    open(&mut second);
    let items = second.state["todos"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["note"], "verify order");
}

#[test]
fn simultaneous_todo_additions_are_both_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut first = Host::start(&root);
    let mut second = Host::start(&root);
    let open = |host: &mut Host| {
        host.call("openProject", json!({"map":map})).unwrap();
    };
    open(&mut first);
    open(&mut second);
    first.call("addTodos", json!({"steps":["A1"]})).unwrap();
    open(&mut first);
    second.call("addTodos", json!({"steps":["A2"]})).unwrap();
    open(&mut second);
    let items = second.state["todos"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_ne!(items[0]["key"], items[1]["key"]);
}

#[test]
fn a_trial_uses_the_visible_selection_without_replacing_a_pending_review() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map})).unwrap();
    host.call("addTodos", json!({"steps":["A2"]})).unwrap();
    let saved = host.state["todos"]["items"].clone();
    let p = &host.state["project"];
    let request = json!({"map":p["map"],"repo":p["repo"],"revision":p["revision"],
        "groups":["stage:A"],"files":["src/a.py","src/b.py"],"note":"Check the order count"});
    host.call("prepareTrial", request.clone()).unwrap();
    host.until("trial review", |h| h.state["review"].is_object());
    let review = host.state["review"].clone();
    assert_eq!(review["trial"], true);
    assert_eq!(review["trialGroups"], json!(["stage:A"]));
    assert_eq!(review["entries"][0]["note"], "Check the order count");
    assert_eq!(review["roles"][0]["files"], request["files"]);
    assert!(
        review["roles"][0]["prompt"]
            .as_str()
            .unwrap()
            .contains("其他文件全部锁定")
    );
    assert!(host.call("prepareTrial", request.clone()).is_err());
    assert_eq!(host.state["review"]["revision"], review["revision"]);
    let role = &review["roles"][0];
    host.call(
        "setRole",
        json!({"role":role["id"],"field":"model","value":"trial-only"}),
    )
    .unwrap();
    assert_eq!(
        host.state["review"]["roles"][0]["setting"]["model"],
        "trial-only"
    );
    host.call("closeReview", json!({})).unwrap();
    assert_eq!(host.state["todos"]["items"], saved);
    host.call("prepareTrial", request).unwrap();
    host.until("next trial review", |h| h.state["review"].is_object());
    assert_eq!(host.state["review"]["roles"][0]["setting"], role["setting"]);
    host.call("closeReview", json!({})).unwrap();
}

#[test]
fn beginner_guide_trial_is_opt_in_and_reset_by_a_watched_map_change() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let baseline = project(&root);
    let repo = baseline.parent().unwrap().parent().unwrap();
    let page = "src/checkout page.tsx";
    let api = "src/order processing.py";
    let evidence = "src/refunds.py";
    fs::write(
        repo.join(page),
        "function Checkout(){return fetch('/orders',{method:'POST'})}\n",
    )
    .unwrap();
    fs::write(repo.join(api), "@app.post('/orders')\ndef order(): pass\n").unwrap();
    fs::write(
        repo.join(evidence),
        "@app.post('/refunds')\ndef refund(): pass\n",
    )
    .unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "-qm", "web fixture"]);
    let head = git(repo, &["rev-parse", "HEAD"]);
    let trees = git(repo, &["worktree", "list", "--porcelain"]);
    let map = root.join("business map.json");
    let mut body = json!({"schema": 2, "project": "Shop", "repo": repo, "root":"src",
    "draft":{"by":"code","unreviewed":["A"]},
    "stages":[{"id":"A","main":true,"name":"Shop","nodes":[
        {"id":"A1","title":"Checkout","what":"Submit order","code":["checkout page.tsx:Checkout","order processing.py:order"]},
        {"id":"A2","title":"Other","what":"Unrelated","code":["b.py:b"]}
    ]}]});
    let raw = serde_json::to_vec(&body).unwrap();
    fs::write(&map, &raw).unwrap();
    let doc = serde_json::from_slice(&raw).unwrap();
    let binding = archmap_infra::Workspace::bind(&map, &doc, Some(repo)).unwrap();
    let guide = archmap_infra::guide::for_map(&doc, &binding, &map, &raw).unwrap();
    let groups = guide["groups"].as_array().unwrap();
    let group_index = |id: &str| groups.iter().position(|g| g["id"] == id).unwrap();
    let orders = &groups[group_index("file:order processing.py")];
    let caller = group_index("file:checkout page.tsx");
    assert!(
        orders["affected"]
            .as_array()
            .unwrap()
            .contains(&json!(caller))
    );
    let discovered = &groups[group_index("file:refunds.py")];
    assert_eq!(discovered["readOnlyFile"], evidence);
    assert_eq!(discovered["files"], json!([]));

    let mut host = Host::start_with(&root, &[("ARCHMAP_EXTENSIONS", Path::new(""))]);
    let open = json!({"map":map,"repo":repo});
    host.call("openProject", open).unwrap();
    assert_eq!(host.state["extensions"]["strict"], false);
    assert_eq!(host.state["project"]["revision"], guide["revision"]);
    assert!(host.state["review"].is_null());
    let project = &host.state["project"];
    let mut request = json!({"map":project["map"],"repo":project["repo"],"revision":guide["revision"],
        "groups":[orders["id"]],"files":orders["files"],"note":"Show a receipt"});
    assert!(host.call("prepareTrial", request.clone()).is_err());
    assert_eq!(fs::read(&map).unwrap(), raw);
    host.call("setExtension", json!({"name":"strict","on":true}))
        .unwrap();

    // Refusal can arrive as an asynchronous host message rather than as the RPC reply.
    let reject = |host: &mut Host, request: Value| {
        let before = host.events.len();
        if host.call("prepareTrial", request).is_ok() {
            host.until("trial preview or rejection", |h| {
                h.state["review"].is_object()
                    || h.events[before..]
                        .iter()
                        .any(|e| e["event"] == "message" && e["tone"] == "danger")
            });
        }
        assert!(host.state["review"].is_null());
    };
    for (chosen, files) in [
        (json!([]), json!([])),
        (json!([orders["id"], orders["id"]]), json!([api])),
        (json!([orders["id"]]), json!([api, page])),
        (json!([discovered["id"]]), json!([evidence])),
    ] {
        let mut invalid = request.clone();
        invalid["groups"] = chosen;
        invalid["files"] = files;
        reject(&mut host, invalid);
    }

    host.call("prepareTrial", request.clone()).unwrap();
    host.until("one-file trial", |h| h.state["review"].is_object());
    let review = host.state["review"].clone();
    assert_eq!(review["mapRevision"], guide["revision"]);
    assert_eq!(review["trialGroups"], request["groups"]);
    assert_eq!(review["roles"][0]["files"], json!([api]));
    let scope = json!({"role":review["roles"][0]["id"],"file":page,"on":true});
    assert!(host.call("setScope", scope).is_err());
    assert_ne!(review["revision"], guide["revision"]);
    assert!(
        host.call("freezeReview", json!({"revision":guide["revision"]}))
            .is_err()
    );

    // A watched edit resets the beginner preview even with the same repository and map path.
    body["project"] = json!("Updated shop");
    let updated = serde_json::to_vec(&body).unwrap();
    publish_edit(&map, &updated);
    host.until("map watcher observed the new revision", |h| {
        h.state["project"]["revision"] != guide["revision"]
    });
    // The project state is published before the review state in the same update.
    host.call("refreshTasks", json!({})).unwrap();
    let current = host.state["project"]["revision"].clone();
    assert!(host.state["review"].is_null());
    reject(&mut host, request.clone());
    request["revision"] = current.clone();
    let mut locked = request.clone();
    locked["groups"] = json!([]);
    locked["files"] = json!([]);
    reject(&mut host, locked);

    // An explicit new choice can proceed, but still does not start an agent or create a worktree.
    host.call("prepareTrial", request).unwrap();
    host.until("newly selected trial", |h| h.state["review"].is_object());
    assert_eq!(host.state["review"]["mapRevision"], current);
    assert_eq!(host.state["review"]["roles"][0]["files"], json!([api]));
    assert_eq!(host.state["todos"]["items"], json!([]));
    assert_eq!(host.state["tasks"]["cards"], json!([]));
    assert_eq!(host.state["running"]["tasks"], json!([]));
    assert_eq!(fs::read(&map).unwrap(), updated);
    assert_eq!(git(repo, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(repo, &["worktree", "list", "--porcelain"]), trees);
    assert!(git(repo, &["status", "--porcelain"]).is_empty());
}

#[test]
fn window_protocol_keeps_every_decision_bound_to_what_the_user_saw() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = map.parent().unwrap().parent().unwrap().to_owned();
    let head = git(&repo, &["rev-parse", "HEAD"]);
    let mut host = Host::start(&root);

    // Malformed and unknown requests answer instead of hanging or ending the process.
    assert!(host.raw("not json")["error"].is_string());
    let unknown = host.raw(r#"{"id": 900, "method": "deleteEverything", "params": {}}"#);
    assert_eq!(unknown["id"], 900);
    assert!(unknown["error"].is_string());
    assert!(host.call("copyTodos", json!({})).is_ok());
    assert!(host.call("prepareReview", json!({})).is_err());

    host.call("openProject", json!({"map": map})).unwrap();
    assert_eq!(host.state["project"]["name"], "协议测试");
    assert_eq!(
        host.state["project"]["activityRoot"]
            .as_str()
            .map(Path::new),
        Some(root.join("activity").as_path()),
        "the window must watch the folder agents write to"
    );
    host.until("repository check", |h| {
        h.state["repo"]["text"]
            .as_str()
            .is_some_and(|text| text.starts_with("工作区干净"))
    });

    // A to-do is addressed by identity, so reordering cannot redirect an edit.
    host.call("addTodos", json!({"steps": ["A1", "A2", "missing"]}))
        .unwrap();
    let keys: Vec<String> = host.state["todos"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["key"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(keys.len(), 2);
    host.call("moveTodo", json!({"key": keys[0], "up": false}))
        .unwrap();
    host.call("editTodo", json!({"key": keys[0], "note": "改 A1"}))
        .unwrap();
    let items = &host.state["todos"]["items"];
    assert_eq!(
        (&items[1]["step"], &items[1]["note"]),
        (&json!("A1"), &json!("改 A1"))
    );
    assert!(
        host.call("removeTodo", json!({"key": "gone-1"})).is_err(),
        "an entry that no longer exists must not resolve to another one"
    );
    host.call("checkTodo", json!({"key": keys[1], "on": false}))
        .unwrap();

    host.call("prepareReview", json!({"proposal": null}))
        .unwrap();
    host.until("review", |h| h.state["review"].is_object());
    let review = host.state["review"].clone();
    let entries = review["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1, "only checked entries are reviewed");
    assert_eq!(entries[0]["step"], "A1");
    // Each agent's known models come with the form, so a model is picked rather than typed.
    for (agent, model) in [("codex", "gpt-6.2-astra"), ("gemini", "gemini-4-neon")] {
        assert!(
            review["models"][agent]
                .as_array()
                .is_some_and(|models| models.contains(&json!(model))),
            "{agent}: {}",
            review["models"]
        );
    }
    let role = review["roles"][0]["id"].as_str().unwrap().to_owned();

    // Freezing without a passed check is refused, as is confirming an outdated review.
    let revision = review["revision"].clone();
    assert!(review.get("limits").is_none());
    host.call(
        "setLimits",
        json!({"actions":40,"minutes":30,"revision":revision}),
    )
    .unwrap();
    assert_eq!(
        host.state["review"]["limits"],
        json!({"actions":40,"minutes":30})
    );
    assert!(
        host.call("freezeReview", json!({"revision":revision}))
            .unwrap_err()
            .contains("变化")
    );
    let limited = host.state["review"].clone();
    assert!(
        host.call("setLimits", json!({"revision":revision}))
            .unwrap_err()
            .contains("变化"),
        "a delayed clear must not replace the limits that are now displayed"
    );
    assert_eq!(host.state["review"], limited);
    assert!(host.call("setLimits", json!({"actions":0})).is_err());
    assert!(
        host.call("setLimits", json!({"minutes":-1}))
            .unwrap_err()
            .contains("上限请填写")
    );
    assert_eq!(host.state["review"]["limits"]["actions"], 40);
    host.call("setLimits", json!({"minutes":1})).unwrap();
    assert_eq!(host.state["review"]["limits"], json!({"minutes":1}));
    host.call("setLimits", json!({})).unwrap();
    assert!(host.state["review"].get("limits").is_none());
    assert_eq!(host.state["review"]["revision"], revision);
    assert!(
        host.call("freezeReview", json!({"revision": revision}))
            .is_err()
    );
    host.call(
        "requireTest",
        json!({"role": role, "name": "billing-check"}),
    )
    .unwrap();
    assert_ne!(host.state["review"]["revision"], revision);
    let stale = host
        .call("freezeReview", json!({"revision": revision}))
        .unwrap_err();
    assert!(stale.contains("变化"), "{stale}");

    // An editor cannot change role, scope, dependency or required tests from a stale review.
    let before_edit = host.state["review"].clone();
    let file = before_edit["roles"][0]["files"][0]
        .as_str()
        .unwrap()
        .to_owned();
    for (method, params) in [
        (
            "setRole",
            json!({"role": role, "field":"provider", "value":"claude", "revision": revision}),
        ),
        (
            "setScope",
            json!({"role": role, "file":file, "on":false, "revision": revision}),
        ),
        (
            "setDependency",
            json!({"role": role, "stage":role, "on":true, "revision": revision}),
        ),
        (
            "requireTest",
            json!({"role": role, "name":"stale-test", "revision": revision}),
        ),
    ] {
        let error = host.call(method, params).unwrap_err();
        assert!(error.contains("变化"), "{method}: {error}");
        assert_eq!(host.state["review"], before_edit);
    }
    let current = before_edit["revision"].clone();
    host.call(
        "setScope",
        json!({"role": role,"file":file,"on":false,"revision":current}),
    )
    .unwrap();
    assert!(
        !host.state["review"]["roles"][0]["files"]
            .as_array()
            .unwrap()
            .contains(&json!(file))
    );
    assert_ne!(host.state["review"]["revision"], current);
    assert_eq!(host.state["review"]["passed"], false);

    // Choosing an agent that cannot be contained here explains itself at once.
    let current = host.state["review"]["revision"].clone();
    host.call(
        "setRole",
        json!({"role": role, "field": "provider", "value": "claude", "revision":current}),
    )
    .unwrap();
    assert!(
        host.state["review"]["roles"][0]["limits"]
            .as_array()
            .unwrap()
            .iter()
            .any(|limit| limit["tone"] == "danger")
    );
    let current = host.state["review"]["revision"].clone();
    assert!(
        host.call(
            "setScope",
            json!({"role": role, "file": "../outside.py", "on": true, "revision":current})
        )
        .is_err()
    );

    // Task actions need an open task of the same round.
    let refused = host
        .call(
            "runTask",
            json!({"seen": {"task": "run-none", "attempt": 1}, "run": {"action": "accept"}}),
        )
        .unwrap_err();
    assert!(refused.contains("变化"), "{refused}");
    assert!(host.call("stopTask", json!({"task": "run-none"})).is_err());

    // Nothing above touched the repository or created a task.
    assert_eq!(git(&repo, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&repo, &["status", "--porcelain"]), "");
    let tasks = fs::read_dir(root.join("tasks")).map_or(0, |rows| rows.count());
    assert_eq!(tasks, 0);

    // A dirty checkout is reported after a refresh, never as clean.
    fs::write(repo.join("src/a.py"), "def a():\n    return 2\n").unwrap();
    host.call("refreshRepo", json!({})).unwrap();
    host.until("dirty checkout", |h| h.state["repo"]["tone"] == "warn");

    // An outside edit reloads the map and tells the window.
    let revision = host.state["project"]["revision"].clone();
    let edited = fs::read_to_string(&map).unwrap().replace("创建", "新建");
    publish_edit(&map, edited);
    host.until("map reload", |h| h.state["project"]["revision"] != revision);

    // Repeated chat-only requests must still let the preference-save deadline fire.
    host.call("chatDraft", json!({"text": "save while paging"}))
        .unwrap();
    assert_eq!(host.state["chat"]["draft"], "save while paging");
    let deadline = Instant::now() + Duration::from_secs(10);
    let settings = root.join("state/workspace.json");
    loop {
        host.call("chatPage", json!({"page": 0})).unwrap();
        if fs::read_to_string(&settings).is_ok_and(|data| data.contains("save while paging")) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "draft was not saved while paging"
        );
        std::thread::sleep(Duration::from_millis(10));
    }

    // Closing the window ends the process promptly and keeps the user's work.
    drop(host.stdin.take());
    let started = Instant::now();
    while host.child.try_wait().unwrap().is_none() {
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "host kept running"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(host.child.wait().unwrap().success());
    let mut again = Host::start(&root);
    again.call("openProject", json!({"map": map})).unwrap();
    let items = &again.state["todos"]["items"];
    assert_eq!(
        (&items[1]["note"], &items[0]["checked"]),
        (&json!("改 A1"), &json!(false))
    );
}

/// Windows temp paths can arrive in their short form, which would not match Git's answer.
fn dunce(path: &Path) -> std::path::PathBuf {
    let full = fs::canonicalize(path).unwrap();
    let text = full.to_string_lossy();
    text.strip_prefix(r"\\?\")
        .map_or_else(|| full.clone(), Into::into)
}

#[test]
fn overview_opens_without_a_reader_and_only_resolves_listed_children() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let repo = root.join("kernel-tree");
    for folder in ["init", "include/linux", "kernel", "drivers"] {
        fs::create_dir_all(repo.join(folder)).unwrap();
    }
    for (path, contents) in [
        ("Kbuild", "obj-y += init/\n"),
        ("Makefile", "VERSION = 6\nPATCHLEVEL = 12\n"),
        ("init/main.c", "void start_kernel(void) {}\n"),
        ("include/linux/kernel.h", "void start_kernel(void);\n"),
        ("kernel/work.c", "void work(void) {}\n"),
        ("drivers/io.c", "void io(void) {}\n"),
    ] {
        fs::write(repo.join(path), contents).unwrap();
    }
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "tree"]);
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &root.join("missing-reader"))]);
    host.call("setLanguage", json!({"code": "fr"})).unwrap();
    host.call("createMap", json!({"repo": repo})).unwrap();
    host.call("setLanguage", json!({"code": "en"})).unwrap();
    host.until("overview completed", |h| {
        h.state
            .get("creating")
            .is_some_and(|c| c["state"] != "reading")
    });
    assert_eq!(host.state["creating"]["state"], "done");
    assert_eq!(host.state["creating"]["summary"]["overview"], true);
    let project = &host.state["project"];
    let map = project["map"].clone();
    let doc: Value = serde_json::from_slice(&fs::read(map.as_str().unwrap()).unwrap()).unwrap();
    assert_eq!(doc["version"], "Ébauche");
    let revision = project["revision"].clone();
    let folders = project["mapState"]["overview"].as_object().unwrap();
    let id = folders
        .iter()
        .find(|(_, paths)| paths.as_array().unwrap().contains(&json!("init")))
        .unwrap()
        .0
        .clone();
    let mut params = json!({"id": id, "folder": "init", "repo": repo, "revision": revision});
    let child = host.call("overviewFolder", params.clone()).unwrap();
    assert_eq!(child["source"], json!(repo.join("init")));
    fs::create_dir(repo.join("unlisted")).unwrap();
    params["folder"] = "unlisted".into();
    assert!(host.call("overviewFolder", params.clone()).is_err());
    params["folder"] = "..".into();
    assert!(host.call("overviewFolder", params).is_err());
    host.call("openProject", json!({"map": map, "repo": repo}))
        .unwrap();
    host.call("drill", json!({"path": [{"kind": "step", "id": id}]}))
        .unwrap();
    assert_eq!(host.state["drill"]["state"], "unavailable");
    assert_eq!(
        host.state["workspace"]["problem"],
        host.state["drill"]["problem"]
    );
    assert!(host.state["workspace"]["problem"].is_string());
}

#[test]
fn overview_rejects_escaping_paths_even_when_the_map_lists_them() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let repo = root.join("repo");
    let mut body: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    body["overview"] = json!({"kind": "source_tree"});
    body["stages"][0]["nodes"][0]["folders"] = json!([
        ".",
        "..",
        "../repo/src",
        "src/../docs",
        "src/a.py",
        "escape",
        root
    ]);
    fs::write(&map, body.to_string()).unwrap();
    let outside = root.join("outside");
    fs::create_dir(&outside).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, repo.join("escape")).unwrap();
    #[cfg(windows)]
    let _ = std::os::windows::fs::symlink_dir(&outside, repo.join("escape"));
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map": map, "repo": repo}))
        .unwrap();
    let revision = host.state["project"]["revision"].clone();
    for folder in body["stages"][0]["nodes"][0]["folders"].as_array().unwrap() {
        let params = json!({"id": "A1", "folder": folder, "repo": repo, "revision": revision});
        assert!(host.call("overviewFolder", params).is_err(), "{folder}");
    }
}

#[test]
fn create_map_opens_an_external_draft_and_keeps_existing_files() {
    use sha2::{Digest, Sha256};
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let repo = root.join("仓库");
    fs::create_dir(&repo).unwrap();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &root.join("missing-reader"))]);
    let params = json!({"repo":repo});
    assert!(
        host.call("createMap", json!({"repo":repo.join("missing")}))
            .unwrap_err()
            .contains("目录")
    );
    // A malformed configuration and no code leave an open, usable map with no steps yet, made in the background.
    fs::write(repo.join("package.json"), b"{").unwrap();
    assert_eq!(
        host.call("createMap", params.clone()).unwrap(),
        json!({"asked": 1})
    );
    host.until("the map with no steps and the notice", |h| {
        h.state
            .get("creating")
            .is_some_and(|c| c["asked"] == 1 && c["state"] != "reading")
            && h.events
                .iter()
                .any(|m| m["text"] == "没能从项目配置里读出接口模块，Agent 画地图时会补")
    });
    assert_eq!(host.state["creating"]["state"], "empty");
    assert!(
        !host.state["creating"]["problem"]
            .as_str()
            .unwrap()
            .is_empty()
    );
    let hash = format!("{:x}", Sha256::digest(repo.to_str().unwrap().as_bytes()));
    let path = root
        .join("state/maps")
        .join(format!("仓库-{}", &hash[..8]))
        .join("arch-map.json");
    assert_eq!(
        dunce(Path::new(host.state["project"]["map"].as_str().unwrap())),
        path
    );
    // An external map with no steps can be drafted from its code.
    assert_eq!(
        host.state["project"]["mapState"],
        json!({"steps":0,"empty":true,"problems":1,"fromCode":true})
    );
    let raw = fs::read(&path).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&raw).unwrap(),
        json!({"schema":2,"project":"仓库","repo":repo,"root":".","modules":[],"stages":[],"history":[]})
    );
    assert_eq!(
        host.call("openProject", json!({"repo":repo, "map":path}))
            .unwrap(),
        Value::Null
    );
    // Picking the folder again gets its map back, not an error: a map with no steps yet is read from the code again,
    // and stays as it was while the code still gives nothing to draw.
    assert_eq!(
        host.call("createMap", params.clone()).unwrap(),
        json!({"asked": 2})
    );
    host.until("the second reading", |h| {
        h.state["creating"]["asked"] == 2
            && !matches!(
                h.state["creating"]["state"].as_str(),
                Some("reading" | "stopping")
            )
    });
    assert_eq!(host.state["creating"]["state"], "failed");
    assert_eq!(host.state["creating"]["opened"], true);
    assert_eq!(
        host.state["creating"]["retry"], false,
        "reading again won't help"
    );
    assert_eq!(fs::read(&path).unwrap(), raw);
    let mut second = Host::start(&root);
    second
        .call("openProject", json!({"repo":repo, "map":path}))
        .unwrap();
    host.call("draftMap", json!({})).unwrap();
    assert_eq!(
        second.call("draftMap", json!({})).unwrap_err(),
        "已经有一项画地图的工作"
    );
    assert_eq!(
        host.state["todos"]["items"][0]["map"],
        json!({"kind":"draft","title":"画架构地图","steps":[]})
    );
    assert_eq!(host.state["project"]["mapState"]["pending"], "draft");
    assert_eq!(
        host.call("draftMap", json!({})).unwrap_err(),
        "已经有一项画地图的工作"
    );
    assert!(
        host.call("fixMap", json!({}))
            .unwrap_err()
            .contains("没有对应的步骤")
    );
    let key = host.state["todos"]["items"][0]["key"].clone();
    host.call("removeTodo", json!({"key":key})).unwrap();
    assert!(host.state["project"]["mapState"].get("pending").is_none());
    host.call("openProject", json!({"repo":repo,"map":path}))
        .unwrap();
    second.call("draftMap", json!({})).unwrap();
    assert_eq!(second.state["todos"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(fs::read_dir(&repo).unwrap().count(), 1);
    fs::write(
        repo.join("manifest.json"),
        r#"{"manifest_version":3,"permissions":["storage","storage"]}"#,
    )
    .unwrap();
    let custom = root.join("state/chosen/custom.json");
    host.call("createMap", json!({"repo":repo, "map":custom}))
        .unwrap();
    host.until("the second map", |h| {
        h.state["creating"]["asked"] == 3 && h.state["creating"]["state"] != "reading"
    });
    let imported: Value = serde_json::from_slice(&fs::read(custom).unwrap()).unwrap();
    assert_eq!(imported["modules"].as_array().unwrap().len(), 1);
    assert_eq!(imported["modules"][0]["id"], "perm-storage");
    fs::create_dir(repo.join("docs")).unwrap();
    fs::write(repo.join("docs/arch-map.json"), b"original").unwrap();
    assert_eq!(
        host.call("createMap", params).unwrap_err(),
        "这个仓库已经有地图，请直接打开它"
    );
    assert_eq!(
        fs::read(repo.join("docs/arch-map.json")).unwrap(),
        b"original"
    );
}

#[test]
fn git_subfolder_background_empty_draft_can_be_reopened_and_redrawn() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let first = project(&root);
    let repo = root.join("repo");
    let source = repo.join("net").join("ipv4");
    fs::create_dir_all(&source).unwrap();
    let kept = fixture_kept_map(&root, &source);
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &root.join("missing-reader"))]);
    host.call("openProject", json!({"map": first})).unwrap();
    let current = host.state["project"]["map"].clone();
    let reply = host
        .call("createMap", json!({"repo":source, "aside":true}))
        .unwrap();
    assert_eq!(reply, json!({"asked":1, "repo":repo}));
    host.until("empty draft saved", |h| {
        h.state["creating"]["state"] == "empty"
    });
    let c = &host.state["creating"];
    assert_eq!(c["aside"], true);
    assert_eq!(c["opened"], false);
    assert_eq!(c["name"], "ipv4");
    assert_eq!(c["repo"], json!(repo));
    assert_eq!(c["source"], json!(source));
    assert_eq!(dunce(Path::new(c["map"].as_str().unwrap())), kept);
    let raw = fs::read(&kept).unwrap();
    let draft: Value = serde_json::from_slice(&raw).unwrap();
    assert_eq!(draft["repo"], json!(repo));
    assert_eq!(draft["root"], "net/ipv4");
    assert_eq!(host.state["project"]["map"], current);
    host.call("openProject", json!({"map":kept, "repo":repo}))
        .unwrap();
    assert_eq!(
        dunce(Path::new(host.state["project"]["map"].as_str().unwrap())),
        kept
    );
    assert_eq!(host.state["project"]["repo"], json!(repo));
    let reply = host.call("draftFromCode", json!({})).unwrap();
    assert_eq!(reply, json!({"asked":2, "repo":repo}));
    host.until("redraw finished without a reader", |h| {
        h.state["creating"]["asked"] == 2 && h.state["creating"]["state"] == "failed"
    });
    assert_eq!(host.state["creating"]["source"], json!(source));
    assert_eq!(fs::read(kept).unwrap(), raw);
    assert_eq!(git(&repo, &["status", "--porcelain"]), "");
}

// An installed desktop does not name a settings file. Maps then go to the platform's maps folder, apart from the settings.
#[cfg(unix)]
#[test]
fn a_first_map_is_kept_in_the_platform_folder_when_no_settings_file_is_named() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    project(&root);
    let repo = root.join("repo");
    git(&repo, &["rm", "-q", "docs/arch-map.json"]);
    git(&repo, &["commit", "-qm", "no map"]);
    let home = root.join("home");
    fs::create_dir(&home).unwrap();
    let mut host = Host::start_with(
        &root,
        &[
            ("ARCHMAP_DESKTOP_STATE", Path::new("")),
            // Exercise platform defaults even when the developer normally
            // keeps Coevon's files under an explicit location.
            ("COEVON_HOME", Path::new("")),
            ("COEVON_MAPS", Path::new("")),
            ("HOME", &home),
            ("XDG_STATE_HOME", &home.join("state")),
            ("XDG_DATA_HOME", &home.join("share")),
            ("XDG_CACHE_HOME", &home.join("cache")),
            ("COEVON_CBM", &root.join("missing-reader")),
        ],
    );
    host.call("createMap", json!({"repo":repo, "aside":true}))
        .unwrap();
    host.until("empty draft saved", |h| {
        h.state["creating"]["state"] == "empty"
    });
    let map = dunce(Path::new(host.state["creating"]["map"].as_str().unwrap()));
    assert!(map.starts_with(&home) && map.is_file(), "{}", map.display());
    assert_eq!(git(&repo, &["status", "--porcelain"]), "");
}

// On Unix, present-but-not-executable is unavailable, not an integrity failure.
// Keep the deliberately corrupt fixture executable so the real pin check rejects it.
fn write_damaged_reader(path: &Path) {
    fs::write(path, b"damaged component").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

#[test]
fn background_picked_empty_leaves_the_file_and_current_project_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let first = project(&root);
    let repo = root.join("controller");
    fs::create_dir(&repo).unwrap();
    let kept = fixture_kept_map(&root, &repo);
    fs::create_dir_all(kept.parent().unwrap()).unwrap();
    let original = br#"{"schema":2, "project":"Controller", "stages":[]}"#;
    fs::write(&kept, original).unwrap();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &root.join("missing-reader"))]);
    host.call("openProject", json!({"map": first})).unwrap();
    let current = host.state["project"]["map"].clone();
    host.call("createMap", json!({"repo":repo, "aside":true}))
        .unwrap();
    host.until("background redraw finished", |h| {
        h.state["creating"]["state"] == "failed"
    });
    let c = &host.state["creating"];
    assert_eq!(c["aside"], true);
    assert_eq!(c["retry"], false);
    assert_eq!(c["opened"], false);
    assert_eq!(host.state["project"]["map"], current);
    assert_eq!(fs::read(kept).unwrap(), original);

    let custom = root.join("state/older-map.json");
    fs::create_dir(repo.join("src")).unwrap();
    let original = br#"{"schema":2, "project":"Controller", "root":"src", "stages":[]}"#;
    fs::write(&custom, original).unwrap();
    let reader = root.join("broken-reader");
    write_damaged_reader(&reader);
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &reader)]);
    host.call("openProject", json!({"map":custom,"repo":repo}))
        .unwrap();
    let request = host.call("draftFromCode", json!({"aside":true})).unwrap();
    host.until("retryable redraw", |h| h.state["creating"]["retry"] == true);
    host.call("openProject", json!({"map":first})).unwrap();
    assert!(host.call("draftFromCode", json!({"retry":99})).is_err());
    host.call("draftFromCode", json!({"retry":request["asked"]}))
        .unwrap();
    host.until("same redraw retried", |h| {
        h.state["creating"]["asked"] == 2 && h.state["creating"]["retry"] == true
    });
    assert_eq!(
        dunce(Path::new(host.state["creating"]["map"].as_str().unwrap())),
        custom
    );
    assert_eq!(host.state["project"]["map"], current);
    assert_eq!(fs::read(custom).unwrap(), original);
}

#[test]
fn setting_aside_after_completion_leaves_the_result_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let repo = root.join("controller");
    fs::create_dir(&repo).unwrap();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &root.join("missing-reader"))]);
    let request = host.call("createMap", json!({"repo":repo})).unwrap();
    host.until("foreground completion", |h| {
        h.state["creating"]["state"] == "empty"
    });
    assert_eq!(host.state["creating"]["aside"], false);
    assert_eq!(host.state["creating"]["opened"], true);
    let before = host.state["creating"].clone();
    for asked in [json!(99), request["asked"].clone()] {
        host.call("createMapAside", json!({"asked":asked,"aside":true}))
            .unwrap();
        assert_eq!(host.state["creating"], before);
    }
}

#[test]
fn picking_a_project_reuses_its_map_and_failed_reads_keep_the_current_project() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let first = project(&root);
    let repo = root.join("controller");
    fs::create_dir(&repo).unwrap();
    let kept = fixture_kept_map(&root, &repo);
    let reader = root.join("broken-reader");
    write_damaged_reader(&reader);
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &reader)]);
    host.call("openProject", json!({"map":first})).unwrap();
    let original = host.state["project"]["map"].clone();
    let params = json!({"repo":repo});
    for asked in 1..=2 {
        let reply = host.call("createMap", params.clone()).unwrap();
        assert_eq!(reply, json!({"asked":asked}));
        host.until("retryable failure", |h| {
            h.state["creating"]["asked"] == asked && h.state["creating"]["state"] == "failed"
        });
        assert_eq!(host.state["creating"]["retry"], true);
        assert_eq!(host.state["project"]["map"], original);
        if asked == 1 {
            assert!(!kept.exists());
            fs::create_dir_all(kept.parent().unwrap()).unwrap();
            fs::write(&kept, r#"{"schema":2,"project":"Controller","stages":[]}"#).unwrap();
        } else {
            assert_eq!(
                fs::read_to_string(&kept).unwrap(),
                r#"{"schema":2,"project":"Controller","stages":[]}"#
            );
        }
    }
    // With the reader missing, a saved empty map can still be opened from another project.
    fs::remove_file(&reader).unwrap();
    assert_eq!(
        host.call("createMap", params.clone()).unwrap(),
        json!({"asked":3})
    );
    host.until("saved empty map opened", |h| {
        h.state["creating"]["asked"] == 3 && h.state["creating"]["opened"] == true
    });
    assert_eq!(host.state["creating"]["retry"], false);
    assert_eq!(
        dunce(Path::new(host.state["project"]["map"].as_str().unwrap())),
        kept
    );
    host.call("openProject", json!({"map":first})).unwrap();
    fs::copy(&first, &kept).unwrap();
    let before = host.state["creating"].clone();
    assert_eq!(
        host.call("createMap", params).unwrap(),
        json!({"opened":true})
    );
    assert_eq!(host.state["creating"], before, "no draft was started");
    assert_eq!(
        dunce(Path::new(host.state["project"]["map"].as_str().unwrap())),
        kept
    );
    assert_eq!(host.state["project"]["mapState"]["steps"], 2);
}

#[test]
fn missing_reader_does_not_create_a_map_repair_task() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut doc: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    for (i, name) in ["a", "b"].iter().enumerate() {
        doc["stages"][0]["nodes"][i]["anchors"] = json!([{
            "id":"a1","file":format!("src/{name}.py"),"kind":"symbol","symbol":name
        }]);
    }
    fs::write(&map, doc.to_string()).unwrap();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &root.join("absent.exe"))]);
    host.call("openProject", json!({"map":map})).unwrap();
    let state = &host.state["project"]["mapState"];
    assert_eq!(state["checkIncomplete"], true);
    assert_eq!(state["problems"], 0);
    let before = host.state["todos"].clone();
    assert!(
        host.call("fixMap", json!({}))
            .unwrap_err()
            .contains("未能完成地图核对")
    );
    assert_eq!(host.state["todos"], before);
}

#[test]
fn fix_map_uses_current_code_and_keeps_its_step_scope_across_reopen() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let map = project(&root);
    let mut host = Host::start(&root);
    let params = json!({"map":map});
    host.call("openProject", params.clone()).unwrap();
    assert_eq!(host.state["project"]["mapState"]["problems"], 0);
    assert_eq!(
        host.call("fixMap", json!({})).unwrap_err(),
        "地图和代码是一致的，没有要补的"
    );
    fs::write(root.join("repo/src/b.py"), "def renamed(): pass").unwrap();
    host.call("fixMap", json!({})).unwrap();
    assert_eq!(
        host.state["project"]["mapState"],
        json!({"steps":2,"empty":false,"problems":1,"pending":"fix"})
    );
    host.call("openProject", params).unwrap();
    let item = &host.state["todos"]["items"][0];
    assert_eq!(
        item["map"],
        json!({"kind":"fix","title":"更新地图：1 步和代码对不上","steps":["A2"]})
    );
    assert_eq!(item["targets"], json!(["A2"]));
    assert_eq!(item["roles"], json!(["总设计、前端"]));
    assert_eq!(
        host.call("fixMap", json!({})).unwrap_err(),
        "已经有一项补地图的工作"
    );
}

#[test]
fn usage_and_limit_decision_survive_log_paging_restart_and_retry() {
    use archmap_infra::{map_edit, worktree::Worktree};
    use archmap_runtime::{
        journal::{Event, Journal, Source},
        run_host::TaskHost,
    };
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let tasks = root.join("tasks");
    fs::create_dir(&tasks).unwrap();
    let work = Worktree::create(&root.join("repo"), &map, &tasks).unwrap();
    let folder = work.repo.parent().unwrap();
    let id = folder.file_name().unwrap().to_str().unwrap();
    let assignment = |step, file| json!({"role":"backend","provider":"codex","model":"offline","effort":"","steps":[step],"files":[file],"depends_on":[],"reviewer":"audit","required_tests":[]});
    let input = json!({"prompt":"测试","reviewer":{"provider":"manual","model":"","effort":""},"limits":{"actions":40}});
    TaskHost::initialize(work.clone(), serde_json::from_value(json!({"task":id,"map_revision":map_edit::revision(&map,&fs::read(&map).unwrap()).unwrap(),"base":work.base,"branch":work.target,
        "assignments":{"first":assignment("A1","src/a.py"),"second":assignment("A2","src/b.py")}})).unwrap(),
        serde_json::from_value(json!({"first":input,"second":input})).unwrap()).unwrap();
    let mut journal = Journal::open(&folder.join("v31.sqlite")).unwrap();
    let (mut seq, mut state) = journal.load(id).unwrap().unwrap();
    state.stop();
    let mut log = |stage: &str, source, kind: &str, payload: Value| {
        seq = journal
            .save(
                seq,
                &state,
                &Event {
                    stage_id: stage.into(),
                    role_id: "backend".into(),
                    agent: "fixture".into(),
                    steps: vec![],
                    source,
                    kind: kind.into(),
                    payload,
                },
            )
            .unwrap();
    };
    log(
        "first",
        Source::Runner,
        "usage",
        json!({"stage":"first","attempt":1,"actions":1,"seconds":2,"calls":1,"input_tokens":20000,"output_tokens":400}),
    );
    log(
        "second",
        Source::SelfReport,
        "usage",
        json!({"actions":9000,"seconds":9000}),
    );
    for _ in 0..24 {
        log(
            "second",
            Source::Runner,
            "cli_activity",
            json!({"kind":"command_execution"}),
        );
    }
    log(
        "second",
        Source::Runner,
        "usage",
        json!({"stage":"second","attempt":1,"actions":40,"seconds":190,"calls":11,"input_tokens":100000,"output_tokens":3000}),
    );
    log(
        "second",
        Source::Runner,
        "limit_reached",
        json!({"stage":"second","attempt":1,"kind":"actions","limit":40}),
    );
    log(
        "second",
        Source::Runner,
        "stopped",
        json!({"reason":"用到了你设的上限：40 个动作"}),
    );
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map})).unwrap();
    host.call("openTask", json!({"id":id})).unwrap();
    let usage = json!({"actions":41,"seconds":192,"calls":12,"inputTokens":120000,"outputTokens":3400,
        "text":"用时 3 分 12 秒 · 41 个动作 · 12 次调用 · 输入 12 万 token · 输出 3,400 token",
        "short":"3 分钟 · 41 个动作 · 约 12 万 token"});
    assert_eq!(host.state["task"]["usage"], usage);
    assert_eq!(host.state["task"]["stages"][0]["usage"]["actions"], 1);
    assert_eq!(host.state["task"]["stages"][1]["usage"]["actions"], 40);
    assert_eq!(
        host.state["task"]["stages"][1]["limits"],
        json!({"actions":40})
    );
    assert_eq!(host.state["task"]["next"], "rework");
    assert_eq!(host.state["task"]["suggested"], "second");
    let decisions = host.state["decisions"]["items"].clone();
    assert_eq!(decisions.as_array().unwrap().len(), 1);
    assert_eq!(decisions[0]["kind"], "limit");
    assert_eq!(decisions[0]["title"], "创建、核对");
    assert_eq!(decisions[0]["why"], "用到了你设的上限：40 个动作");
    assert_eq!(
        decisions[0]["target"],
        json!({"page":"tasks","task":id,"stage":"second"})
    );
    // A page says which it is of how many: the latest is the first page, the earliest the last.
    let pages = host.state["task"]["log"]["pages"].as_u64().unwrap();
    assert!(pages >= 1);
    assert_eq!(host.state["task"]["log"]["page"], 1);
    host.call("taskLog", json!({"page":"earliest"})).unwrap();
    assert_eq!(host.state["task"]["log"]["page"], pages);
    assert_eq!(host.state["task"]["usage"], usage);
    drop(host);
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map})).unwrap();
    assert_eq!(host.state["decisions"]["items"], decisions);
    host.call("openTask", json!({"id":id})).unwrap();
    host.call("runTask",json!({"seen":{"task":id,"attempt":1},"run":{"action":"retry","reason":"提高上限","limits":{"actions":50}}})).unwrap();
    host.until("retry ready to start", |h| {
        h.state["task"]["attempt"] == 2 && h.state["task"]["next"] == "start"
    });
    assert_eq!(host.state["task"]["usage"], usage);
    assert_eq!(host.state["task"]["next"], "start");
    assert_eq!(
        host.state["task"]["stages"][1]["limits"],
        json!({"actions":50})
    );
    assert!(
        host.state["decisions"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["kind"] != "limit")
    );
    let reopened = TaskHost::open(folder).unwrap();
    for stage in ["first", "second"] {
        assert_eq!(
            json!(reopened.frozen_stage(stage).unwrap().limits),
            json!({"actions":50})
        );
    }
}

#[test]
fn recover_and_rework_keep_other_worktrees_and_refuse_the_previous_round() {
    use archmap_infra::{map_edit, worktree::Worktree};
    use archmap_runtime::{
        Delivery,
        journal::{Event, Journal, Source},
        run_host::TaskHost,
    };

    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = root.join("repo");
    let tasks = root.join("tasks");
    let target = git(&repo, &["rev-parse", "HEAD"]);
    let original_map = fs::read(&map).unwrap();
    fs::create_dir(&tasks).unwrap();
    let seed = |step: &str, symbol: &str, returned: bool| {
        let file = format!("src/{symbol}.py");
        let work = Worktree::create(&repo, &map, &tasks).unwrap();
        let folder = work.repo.parent().unwrap();
        let id = folder.file_name().unwrap().to_str().unwrap().to_owned();
        let task = TaskHost::initialize(
            work.clone(),
            serde_json::from_value(json!({"task":id,"map_revision":map_edit::revision(&map,&original_map).unwrap(),
                "base":work.base,"branch":work.target,"assignments":{"build":{"role":"backend","provider":"codex",
                    "model":"offline-fixture","effort":"","steps":[step],"files":[file],"depends_on":[],
                    "reviewer":"audit","required_tests":[]}}})).unwrap(),
            serde_json::from_value(json!({"build":{"prompt":"Offline lifecycle fixture",
                "reviewer":{"provider":"manual","model":"","effort":""}}})).unwrap(),
        ).unwrap();
        fs::write(
            work.repo.join(&file),
            format!("def {symbol}():\n    return 2\n"),
        )
        .unwrap();
        let mut journal = Journal::open(&folder.join("v31.sqlite")).unwrap();
        let (seq, mut state) = journal.load(&id).unwrap().unwrap();
        state.start("build").unwrap();
        if returned {
            state
                .deliver(
                    "build",
                    Delivery {
                        diff: None,
                        scope_hash: None,
                        content: work.snapshot().unwrap(),
                        files: [file].into_iter().collect(),
                        note: "Synthetic delivery for independent review".into(),
                    },
                )
                .unwrap();
        }
        journal
            .save(
                seq,
                &state,
                &Event {
                    stage_id: "build".into(),
                    role_id: "backend".into(),
                    agent: "fixture".into(),
                    steps: vec![step.into()],
                    source: Source::Manual,
                    kind: if returned {
                        "fixture_delivered"
                    } else {
                        "fixture_started"
                    }
                    .into(),
                    payload: Value::Null,
                },
            )
            .unwrap();
        drop(journal);
        if returned {
            task.manual_review(
                "build",
                &task.review_snapshot().unwrap(),
                "Synthetic return",
                false,
                &[],
            )
            .unwrap();
        }
        (work, id)
    };
    let (returned, returned_id) = seed("A2", "b", true);
    let (orphan, orphan_id) = seed("A1", "a", false);
    let inspect = |work: &Worktree, id: &str| {
        let journal = work.repo.parent().unwrap().join("v31.sqlite");
        (
            Journal::open_readonly(&journal)
                .unwrap()
                .load(id)
                .unwrap()
                .unwrap()
                .0,
            git(&work.repo, &["rev-parse", "HEAD"]),
            work.snapshot().unwrap(),
        )
    };
    let returned_before = inspect(&returned, &returned_id);
    let orphan_before = inspect(&orphan, &orphan_id);
    let action = |h: &mut Host, task: &str, attempt: u64, run: Value| {
        h.call(
            "runTask",
            json!({"seen":{"task":task,"attempt":attempt},"run":run}),
        )
    };
    let recover = json!({"action":"recover"});
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map})).unwrap();
    host.call("openTask", json!({"id":orphan_id})).unwrap();
    assert_eq!(host.state["task"]["next"], "recover");
    assert!(host.state["task"]["running"].is_null());
    assert!(action(&mut host, &returned_id, 1, recover.clone()).is_err());

    // Simulate a different *live* process, without starting any provider. Its
    // open descriptor owns the real writer lease until the test releases it.
    let lease = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(orphan.repo.parent().unwrap().join("v31-writer.lock"))
        .unwrap();
    lease.try_lock().unwrap();
    let notices = host.events.len();
    action(&mut host, &orphan_id, 1, recover.clone()).unwrap();
    host.until(
        "recovery refused while another process owns the lease",
        |h| {
            h.events[notices..].iter().any(|event| {
                event["event"] == "message"
                    && event["text"]
                        .as_str()
                        .is_some_and(|text| text.contains("Task worktree is leased"))
            })
        },
    );
    assert_eq!(host.state["task"]["next"], "recover");
    assert_eq!(inspect(&orphan, &orphan_id), orphan_before);
    lease.unlock().unwrap();

    action(&mut host, &orphan_id, 1, recover.clone()).unwrap();
    host.until("orphan is stopped without advancing the round", |h| {
        h.state["task"]["next"] == "rework" && h.state["task"]["running"].is_null()
    });
    assert_eq!(host.state["task"]["attempt"], 1);
    let orphan_recovered = inspect(&orphan, &orphan_id);
    assert!(
        orphan_recovered.0 > orphan_before.0,
        "recovery must be journaled"
    );
    assert_eq!(orphan_recovered.1, orphan_before.1);
    assert_eq!(orphan_recovered.2, orphan_before.2);
    assert_eq!(inspect(&returned, &returned_id), returned_before);

    host.call("openTask", json!({"id":returned_id})).unwrap();
    assert_eq!(host.state["task"]["next"], "rework");
    host.call("taskDiff", json!({})).unwrap();
    let old_stamp = host.state["task"]["stamp"].clone();
    assert!(old_stamp.is_string());
    #[cfg(not(windows))]
    let old_proof = host.state["task"]["acceptance"]["proof"].clone();
    let retry = json!({"action":"retry","reason":"Rework independently returned delivery"});
    assert!(action(&mut host, &orphan_id, 1, retry.clone()).is_err());
    assert!(action(&mut host, &returned_id, 2, retry.clone()).is_err());
    action(&mut host, &returned_id, 1, retry).unwrap();
    host.until("new round waiting for fresh delivery", |h| {
        h.state["task"]["attempt"] == 2
            && h.state["task"]["next"] == "start"
            && h.state["task"]["running"].is_null()
    });
    assert!(action(&mut host, &returned_id, 1, json!({
        "action":"manual","stage":"build","reason":"obsolete review","stamp":old_stamp,"passed":true
    })).is_err());

    // A reworked task can contain the exact same bytes; that is not permission
    // to use evidence from the previous journal revision.
    #[cfg(not(windows))]
    {
        host.call("taskDiff", json!({})).unwrap();
        let current = &host.state["task"]["acceptance"]["proof"];
        assert_eq!(current["snapshot"], old_proof["snapshot"]);
        assert_ne!(current["revision"], old_proof["revision"]);
        assert!(
            action(
                &mut host,
                &returned_id,
                2,
                json!({
                    "action":"accept","proof":old_proof,"prepare":true
                })
            )
            .is_err()
        );
    }
    let returned_state = TaskHost::open(returned.repo.parent().unwrap())
        .unwrap()
        .state()
        .unwrap();
    assert!(returned_state.reviews().is_empty() && returned_state.receipt().is_none());
    assert!(host.state["task"]["merge"].is_null());
    let returned_reworked = inspect(&returned, &returned_id);
    assert_eq!(returned_reworked.1, returned_before.1);
    assert_eq!(returned_reworked.2, returned_before.2);
    assert_eq!(inspect(&orphan, &orphan_id), orphan_recovered);
    assert_eq!(git(&repo, &["rev-parse", "HEAD"]), target);
    assert_eq!(fs::read(&map).unwrap(), original_map);
}

#[test]
fn task_cards_and_step_rows_follow_the_open_project_and_incremental_updates() {
    use archmap_runtime::{
        Coordinator,
        journal::{Event, Journal, Source},
    };

    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let other_map = project(&root.join("other"));
    let repo = root.join("repo");
    let base = git(&repo, &["rev-parse", "HEAD"]);
    let write_task = |id: &str, modern: bool| {
        let folder = root.join("tasks").join(id);
        let work = folder.join("work");
        fs::create_dir_all(&work).unwrap();
        let metadata = json!({"main":repo,"original_map":map,"repo":work,"map":work.join("map.json"),
            "base":base,"branch":"fixture","target":"work"});
        let file = if modern {
            "v31-worktree.json"
        } else {
            "task.json"
        };
        fs::write(folder.join(file), metadata.to_string()).unwrap();
        folder
    };
    let assignment = |steps: &[&str]| {
        json!({"role":"backend","provider":"codex","model":"fixture","effort":"",
            "steps":steps,"files":[],"depends_on":[],"reviewer":"design","required_tests":[]})
    };
    let state = |id: &str, assignments: Value| {
        Coordinator::new(
            serde_json::from_value(json!({"task":id,"map_revision":"fixture","base":base,
                "branch":"fixture","assignments":assignments}))
            .unwrap(),
        )
        .unwrap()
    };
    let event = |kind: &str| Event {
        stage_id: "one".into(),
        role_id: "backend".into(),
        agent: String::new(),
        steps: Vec::new(),
        source: Source::Git,
        kind: kind.into(),
        payload: Value::Null,
    };
    let current = write_task("run-current", true);
    fs::write(
        current.join("v31-host.json"),
        json!({"requirements":[
            {"requirement":"feature","version":1,"goal":"测试派工","items":[]}
        ]})
        .to_string(),
    )
    .unwrap();
    let mut journal = Journal::open(&current.join("v31.sqlite")).unwrap();
    let start = state(
        "run-current",
        json!({
            "one":assignment(&["A2","A1","MISSING"]),"two":assignment(&["A1"])
        }),
    );
    let revision = journal.save(0, &start, &event("created")).unwrap();
    let closed = write_task("run-closed", true);
    Journal::open(&closed.join("v31.sqlite"))
        .unwrap()
        .save(
            0,
            &state("run-closed", json!({"one":assignment(&["A2"])})),
            &event("merged"),
        )
        .unwrap();
    write_task("run-legacy", false);

    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map})).unwrap();
    let cards = host.state["tasks"]["cards"].as_array().unwrap();
    let listed = cards
        .iter()
        .map(|card| json!([card["id"], card["title"], card["group"]]))
        .collect::<Vec<_>>();
    assert_eq!(
        json!(listed),
        json!([
            ["run-current", "创建、核对", "waiting"],
            ["run-closed", "核对", "closed"],
            ["run-legacy", null, "legacy"]
        ])
    );
    let row = |id: &str, state: &str, tone: &str| json!({"task":id,"state":state,"tone":tone});
    assert_eq!(
        host.state["tasks"]["steps"]["A1"],
        json!([row("run-current", "已指派", "neutral")])
    );
    assert_eq!(
        host.state["tasks"]["steps"]["A2"],
        json!([
            row("run-closed", "已合入", "success"),
            row("run-current", "已指派", "neutral")
        ])
    );
    assert_eq!(
        host.state["requirements"]["items"][0]["steps"],
        json!(["A1", "A2", "MISSING"])
    );

    let mut updated = state("run-current", json!({"one":assignment(&["A2"])}));
    updated.stop();
    journal.save(revision, &updated, &event("stopped")).unwrap();
    host.call("openTask", json!({"id":"run-current"})).unwrap();
    assert_eq!(host.state["tasks"]["cards"][0]["title"], "核对");
    assert_eq!(host.state["tasks"]["cards"][0]["group"], "waiting");
    assert_eq!(
        host.state["tasks"]["steps"],
        json!({"A2":[
            row("run-closed","已合入","success"), row("run-current","已停止","warn")
        ]})
    );
    assert_eq!(
        host.state["requirements"]["items"][0]["steps"],
        json!(["A2"])
    );
    let tasks = host.state["tasks"].clone();
    host.call("refreshTasks", json!({})).unwrap();
    assert_eq!(host.state["tasks"], tasks);

    let raw = fs::read_to_string(&map).unwrap().replace("核对", "复核");
    fs::write(&map, raw).unwrap();
    host.until("updated task title", |h| {
        h.state["tasks"]["cards"][0]["title"] == "复核"
    });
    host.call("openProject", json!({"map":other_map})).unwrap();
    assert_eq!(
        host.state["tasks"],
        json!({"cards":[],"steps":{},"warnings":[]})
    );
    assert_eq!(host.state["requirements"], json!({"items":[]}));
    assert_eq!(host.state["decisions"], json!({"items":[]}));
}

#[cfg(not(windows))]
#[test]
fn native_task_diff_rechecks_the_same_attempt_without_mixing_snapshots_or_revisions() {
    use archmap_infra::{map_edit, worktree::Worktree};
    use archmap_runtime::{
        Delivery,
        journal::{Event, Journal, Source},
        run_host::TaskHost,
    };

    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = root.join("repo");
    let tasks = root.join("tasks");
    fs::create_dir(&tasks).unwrap();
    let work = Worktree::create(&repo, &map, &tasks).unwrap();
    let folder = work.repo.parent().unwrap();
    let id = folder.file_name().unwrap().to_str().unwrap();
    let revision = map_edit::revision(&map, &fs::read(&map).unwrap()).unwrap();
    let task = TaskHost::initialize(
        work.clone(),
        serde_json::from_value(json!({
            "task": id, "map_revision": revision, "base": work.base, "branch": work.target,
            "assignments": {"build": {"role": "backend", "reviewer": "design", "provider": "codex",
                "model": "offline", "effort": "", "steps": ["A1"], "files": ["src/a.py"],
                "depends_on": [], "required_tests": []}}
        }))
        .unwrap(),
        serde_json::from_value(json!({
            "build": {"prompt": "Offline fixture", "reviewer": {"provider": "manual", "model": "", "effort": ""},
                "acceptance": [{"key": "1", "text": "The change is verified"}]}
        }))
        .unwrap(),
    )
    .unwrap();
    let file = work.repo.join("src/a.py");
    let original = fs::read(repo.join("src/a.py")).unwrap();
    let reviewed_bytes = b"def a():\n    return 2\n";
    let edited_bytes = b"def a():\n    return 3\n";
    fs::write(&file, reviewed_bytes).unwrap();
    let reviewed = task.review_snapshot().unwrap();
    let journal_path = folder.join("v31.sqlite");
    let mut journal = Journal::open(&journal_path).unwrap();
    let (seq, mut state) = journal.load(id).unwrap().unwrap();
    state.start("build").unwrap();
    state
        .deliver(
            "build",
            Delivery {
                diff: None,
                scope_hash: None,
                content: reviewed.clone(),
                files: ["src/a.py".into()].into(),
                note: "Synthetic offline delivery".into(),
            },
        )
        .unwrap();
    journal
        .save(
            seq,
            &state,
            &Event {
                stage_id: "build".into(),
                role_id: "backend".into(),
                agent: "fixture".into(),
                steps: vec!["A1".into()],
                source: Source::Runner,
                kind: "delivered".into(),
                payload: Value::Null,
            },
        )
        .unwrap();
    drop(journal);
    let record = |verdict, passed| {
        task.manual_review_items(
            "build",
            &reviewed,
            "Offline fixture review",
            passed,
            &[],
            &serde_json::from_value::<Vec<_>>(json!([
                {"key": "1", "verdict": verdict, "reason": "Offline review evidence"}
            ]))
            .unwrap(),
        )
        .unwrap();
    };
    let state_revision = || {
        let (seq, state) = Journal::open_readonly(&journal_path)
            .unwrap()
            .load(id)
            .unwrap()
            .unwrap();
        assert_eq!(state.attempt(), 1);
        assert!(state.receipt().is_none());
        seq
    };
    record("passed", true);
    let initial_revision = state_revision();
    let target = git(&repo, &["rev-parse", "HEAD"]);
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map": map})).unwrap();
    host.call("openTask", json!({"id": id})).unwrap();
    let report = |host: &Host, status: &str| {
        host.state["task"]["redlines"]["state"] == "ready"
            && host.state["task"]["acceptance"]["evidenceState"] == "ready"
            && host.state["task"]["acceptance"]["rows"][0]["status"] == status
    };
    let pending = |host: &Host, state: &str| {
        let acceptance = &host.state["task"]["acceptance"];
        assert_eq!(acceptance["evidenceState"], state);
        assert_eq!(acceptance["rows"][0]["status"], "open");
        assert_eq!(acceptance["rows"][0]["stages"], json!([]));
    };
    host.until("initial review matches the candidate", |h| {
        report(h, "passed")
    });
    // The initial redline pass can predate this window's very first diff.
    assert!(host.state["task"]["stamp"].is_null());

    fs::write(&file, edited_bytes).unwrap();
    let edited = task.review_snapshot().unwrap();
    assert_ne!(edited, reviewed);
    assert_eq!(host.call("taskDiff", json!({})).unwrap(), Value::Null);
    assert_eq!(host.state["task"]["id"], id);
    assert_eq!(host.state["task"]["attempt"], 1);
    assert_eq!(host.state["task"]["stamp"], edited);
    assert!(
        host.state["task"]["changes"]["diff"]
            .as_str()
            .is_some_and(|diff| diff.contains("+    return 3"))
    );
    pending(&host, "checking");
    assert_eq!(
        host.state["task"]["acceptance"]["proof"]["snapshot"],
        edited
    );
    host.until("same round, stale review", |h| report(h, "open"));
    let redlines = host.state["task"]["redlines"]["rows"].as_array().unwrap();
    assert!(redlines.iter().any(|row| row["result"] == "stale"));
    assert_eq!(fs::read(&file).unwrap(), edited_bytes.as_slice());
    assert_eq!(state_revision(), initial_revision);

    fs::write(&file, reviewed_bytes).unwrap();
    host.call("taskDiff", json!({})).unwrap();
    host.until(
        "review applies again after restoring the exact bytes",
        |h| report(h, "passed"),
    );
    assert_eq!(host.state["task"]["stamp"], reviewed);
    let proof = host.state["task"]["acceptance"]["proof"].clone();

    // A second writer can record a different verdict without changing the bytes
    // or the round. Do not combine the new checks with this window's old rows.
    record("failed", false);
    let new_revision = state_revision();
    assert!(new_revision > initial_revision);
    host.call("taskDiff", json!({})).unwrap();
    pending(&host, "checking");
    host.until("journal/version mismatch is not a ready report", |h| {
        h.state["task"]["redlines"]["state"] == "error"
    });
    pending(&host, "error");
    assert_eq!(host.state["task"]["acceptance"]["proof"], proof);
    host.call("openTask", json!({"id": id})).unwrap();
    host.until("same round with refreshed journal", |h| report(h, "failed"));
    assert_eq!(host.state["task"]["attempt"], 1);
    assert!(host.state["task"]["running"].is_null());
    assert!(host.state["task"]["merge"].is_null());
    assert_eq!(state_revision(), new_revision);
    assert_eq!(fs::read(&file).unwrap(), reviewed_bytes.as_slice());
    assert_eq!(git(&repo, &["rev-parse", "HEAD"]), target);
    assert_eq!(fs::read(repo.join("src/a.py")).unwrap(), original);
}

#[test]
fn window_compares_same_file_steps_and_signs_with_a_manual_reason() {
    use archmap_infra::{map_edit, worktree::Worktree};
    use archmap_runtime::{
        Delivery,
        journal::{Event, Journal, Source},
        run_host::TaskHost,
    };

    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = root.join("repo");
    let both = |a, b| format!("def a():\n    return {a}\n\ndef b():\n    return {b}\n");
    git(&repo, &["config", "core.autocrlf", "false"]);
    git(&repo, &["config", "user.name", "Fixture"]);
    git(&repo, &["config", "user.email", "fixture@example.invalid"]);
    let raw = fs::read_to_string(&map)
        .unwrap()
        .replace("src/b.py:b", "src/a.py:b");
    fs::write(&map, &raw).unwrap();
    fs::write(repo.join("src/a.py"), both(1, 1)).unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "shared source"]);
    let tasks = root.join("tasks");
    fs::create_dir(&tasks).unwrap();
    let work = Worktree::create(&repo, &map, &tasks).unwrap();
    let folder = work.repo.parent().unwrap();
    let id = folder.file_name().unwrap().to_str().unwrap();
    let seen = json!({"task":id,"attempt":1});
    let criteria = json!([{"key":"1","text":"可核对交付状态"}]);
    let h = TaskHost::initialize(work.clone(), serde_json::from_value(json!({
        "task":id, "map_revision":map_edit::revision(&map,raw.as_bytes()).unwrap(), "base":work.base, "branch":work.target,
        "assignments":{"backend":{"role":"backend","reviewer":"design","provider":"codex","model":"offline","effort":"high",
        "steps":["A1"],"files":["src/a.py"],"depends_on":[],"required_tests":[]}}
    })).unwrap(), serde_json::from_value(json!({"backend":{"prompt":"核对交付","acceptance":criteria,
        "reviewer":{"provider":"manual","model":"","effort":""}}})).unwrap()).unwrap();

    fs::write(work.repo.join("src/a.py"), both(2, 1)).unwrap();
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map})).unwrap();
    host.call("openTask", json!({"id":id})).unwrap();
    let empty_item = json!({"key":"1","text":"可核对交付状态","verdict":null,"reason":null});
    assert_eq!(
        host.state["task"]["stages"][0]["acceptance"],
        json!([empty_item])
    );
    assert_eq!(
        host.state["task"]["acceptance"]["rows"][0]["status"],
        "open"
    );
    assert_eq!(host.state["task"]["compare"]["pending"], true);
    host.until("baseline comparison", |h| {
        h.state["task"]["compare"]["pending"] == false
    });
    assert_eq!(
        host.state["task"]["compare"],
        json!({"pending":false,"planned":["A1"],"touched":["A1"],"extra":[]})
    );
    fs::write(work.repo.join("src/a.py"), both(2, 2)).unwrap();

    // Seed a host-observed delivery into this disposable task; the window runs its real review and acceptance actions.
    let mut journal = Journal::open(&folder.join("v31.sqlite")).unwrap();
    let (seq, mut state) = journal.load(id).unwrap().unwrap();
    state.start("backend").unwrap();
    state
        .deliver(
            "backend",
            Delivery {
                diff: None,
                scope_hash: None,
                content: h.review_snapshot().unwrap(),
                files: ["src/a.py".into()].into(),
                note: "已交付".into(),
            },
        )
        .unwrap();
    journal
        .save(
            seq,
            &state,
            &Event {
                stage_id: "backend".into(),
                role_id: "backend".into(),
                agent: "fixture".into(),
                steps: vec!["A1".into()],
                source: Source::Runner,
                kind: "delivered".into(),
                payload: json!({}),
            },
        )
        .unwrap();
    host.call("refreshTasks", json!({})).unwrap();
    host.until("updated comparison", |h| {
        h.state["task"]["compare"]["extra"] == json!(["A2"])
    });
    assert_eq!(
        host.state["task"]["compare"]["touched"],
        json!(["A1", "A2"])
    );
    host.call("taskDiff", json!({})).unwrap();
    let stamp = host.state["task"]["stamp"].clone();
    let before_review = git(&repo, &["rev-parse", "HEAD"]);
    let wrong_round = json!({"task":id,"attempt":2});
    for (binding, snapshot) in [(&seen, json!("stale-stamp")), (&wrong_round, stamp.clone())] {
        assert!(host.call("runTask", json!({"seen":binding,"run":{
            "action":"manual","stage":"backend","reason":"Wrong review","passed":true,"stamp":snapshot,
            "items":[{"key":"1","verdict":"passed","reason":"Wrong evidence"}]
        }})).is_err());
    }
    assert!(
        host.call(
            "stopTask",
            json!({"task":id,"seen":{
                "attempt":2,"stage":"backend","startedAt":0
            }})
        )
        .is_err()
    );
    assert_eq!(git(&repo, &["rev-parse", "HEAD"]), before_review);
    assert!(host.state["task"]["running"].is_null());
    assert!(
        host.state["task"]["acceptance"]["rows"][0]["stages"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        host.call("exportTaskDiff", json!({"seen":{"task":id,"attempt":2}}))
            .is_err()
    );
    let saved = host.call("exportTaskDiff", json!({"seen":seen})).unwrap();
    let file = Path::new(saved["file"].as_str().unwrap());
    assert_eq!(file.parent(), Some(folder));
    assert_eq!(fs::read(file).unwrap(), work.diff(1024 * 1024).unwrap().0);
    host.call("runTask", json!({"seen":seen,"run":{"action":"manual","stage":"backend","reason":"已核对交付",
        "passed":true,"stamp":stamp,"items":[{"key":"1","verdict":"unverifiable","reason":"需现场确认"}]}})).unwrap();
    host.until("stage verdict", |h| {
        h.state["task"]["acceptance"]["rows"][0]["status"] == "needs_reason"
    });
    assert_eq!(
        host.state["task"]["acceptance"]["rows"][0]["stages"],
        json!([{"stage":"backend","role":"后端",
        "verdict":"unverifiable","reason":"需现场确认"}])
    );
    let accept = |host: &mut Host, proof: Value| {
        host.call(
            "runTask",
            json!({"seen":seen,"run":{"action":"accept","prepare":true,
              "waivers":[{"key":"1","reason":"已现场复核"}],"proof":proof}}),
        )
    };
    #[cfg(not(windows))]
    let proof = {
        // A final confirmation must have seen the current diff, not merely the
        // same task and round. Use the real host-facing request both times.
        assert!(accept(&mut host, Value::Null).is_err());
        host.call("taskDiff", json!({})).unwrap();
        let old = host.state["task"]["acceptance"]["proof"].clone();
        assert!(old["revision"].is_string());
        assert_eq!(old["snapshot"], host.state["task"]["stamp"]);
        assert!(old["snapshot"].is_string());
        assert!(
            accept(
                &mut host,
                json!({"revision":old["revision"],"snapshot":"not-the-reviewed-tree"})
            )
            .is_err()
        );

        let refusal = |host: &mut Host| {
            let events_before = host.events.len();
            // The cached dialog still matches what this window last saw. The
            // worker must refuse the obsolete proof after opening the task.
            accept(host, old.clone()).unwrap();
            host.until("obsolete acceptance proof refused", |h| {
                h.events[events_before..].iter().any(|event| {
                    event["event"] == "message"
                        && event["text"].as_str().is_some_and(|s| s.contains("proof"))
                })
            });
            assert_eq!(host.state["task"]["receipt"], false);
            assert!(host.state["task"]["merge"].is_null());
            assert_eq!(git(&repo, &["rev-parse", "HEAD"]), before_review);
        };

        // External Git change without a new journal entry.
        fs::write(work.repo.join("src/a.py"), both(2, 3)).unwrap();
        refusal(&mut host);
        fs::write(work.repo.join("src/a.py"), both(2, 2)).unwrap();
        host.call("taskDiff", json!({})).unwrap();
        assert_eq!(host.state["task"]["acceptance"]["proof"], old);

        // Independent host re-review, same attempt and byte-identical tree.
        h.manual_review_items(
            "backend",
            old["snapshot"].as_str().unwrap(),
            "从另一窗口重新核对",
            true,
            &[],
            &serde_json::from_value::<Vec<_>>(json!([
                {"key":"1","verdict":"unverifiable","reason":"另一窗口更新核对依据"}
            ]))
            .unwrap(),
        )
        .unwrap();
        refusal(&mut host);
        host.call("taskDiff", json!({})).unwrap();
        let current = host.state["task"]["acceptance"]["proof"].clone();
        assert_eq!(current["snapshot"], old["snapshot"]);
        assert_ne!(current["revision"], old["revision"]);
        current
    };
    #[cfg(windows)]
    let proof = Value::Null;
    // One request verifies the receipt and prepares the merge form, so the second step never meets the first still running.
    accept(&mut host, proof).unwrap();
    host.until("waived, accepted and the merge form ready", |h| {
        h.state["task"]["receipt"] == true
            && h.state["task"]["merge"].is_object()
            && h.state["task"]["acceptance"]["rows"][0]["status"] == "waived"
    });
    assert_eq!(
        host.state["task"]["acceptance"]["rows"][0]["status"],
        "waived"
    );
    // Discarded, stale-snapshot, stale-round and empty-message requests cannot write.
    let before = git(&repo, &["rev-parse", "HEAD"]);
    let original_source = fs::read(repo.join("src/a.py")).unwrap();
    let original_map = fs::read(&map).unwrap();
    let discarded = host.state["task"]["merge"]["snapshot"].clone();
    let refuse = |host: &mut Host, selected: &Value, snapshot: Value, message: &str| {
        assert!(
            host.call(
                "runTask",
                json!({"seen":selected,"run":{"action":"merge","snapshot":snapshot,
                "message":message,"external":false}}),
            )
            .is_err()
        );
        assert_eq!(git(&repo, &["rev-parse", "HEAD"]), before);
        assert_eq!(fs::read(repo.join("src/a.py")).unwrap(), original_source);
        assert_eq!(fs::read(&map).unwrap(), original_map);
    };
    refuse(&mut host, &seen, discarded.clone(), "   ");
    refuse(
        &mut host,
        &seen,
        json!("not-the-reviewed-snapshot"),
        "Reviewed",
    );
    refuse(
        &mut host,
        &json!({"task":id,"attempt":2}),
        discarded.clone(),
        "Wrong round",
    );
    host.call("cancelMerge", json!({})).unwrap();
    host.until("merge form closed", |h| {
        h.state["task"].get("merge").is_none_or(|m| m.is_null())
    });
    refuse(&mut host, &seen, discarded, "Discarded snapshot");
    host.call(
        "runTask",
        json!({"seen":seen,"run":{"action":"prepareMerge"}}),
    )
    .unwrap();
    host.until("merge form", |h| h.state["task"]["merge"].is_object());
    let snapshot = host.state["task"]["merge"]["snapshot"].clone();
    host.call(
        "runTask",
        json!({"seen":seen,"run":{"action":"merge","snapshot":snapshot,
        "message":"Reviewed source","external":false}}),
    )
    .unwrap();
    host.until("merged", |h| h.state["task"]["outcome"]["kind"] == "merged");
    assert_eq!(host.state["task"]["canPrepareRevert"], true);
    let merged = git(&repo, &["rev-parse", "HEAD"]);
    let trees = git(&repo, &["worktree", "list", "--porcelain"]);
    let wrong = json!({"task":id,"attempt":2});
    for run in [
        json!({"action":"prepareRevert"}),
        json!({"action":"cancelRevert"}),
        json!({"action":"revert","form":"wrong","message":"撤回"}),
    ] {
        assert!(
            host.call("runTask", json!({"seen":wrong,"run":run}))
                .is_err()
        );
    }
    assert!(host.state["task"].get("revert").is_none());
    let prepare = json!({"seen":seen,"run":{"action":"prepareRevert"}});
    host.call("runTask", prepare.clone()).unwrap();
    host.until("revert form", |h| {
        h.state["task"]["revert"]["ready"] == true
    });
    let preview = &host.state["task"]["revert"];
    assert_eq!(preview["message"], "撤回「创建」");
    assert_eq!(preview["target"], "work");
    assert_eq!(preview["files"], json!(["src/a.py"]));
    assert_eq!(preview["external"], false);
    assert_eq!(preview["conflicts"], json!([]));
    assert_eq!(preview["why"], "");
    let cancelled = preview["form"].clone();
    host.call(
        "runTask",
        json!({"seen":seen,"run":{"action":"cancelRevert"}}),
    )
    .unwrap();
    host.until("form closed", |h| h.state["task"].get("revert").is_none());
    assert_eq!(git(&repo, &["worktree", "list", "--porcelain"]), trees);
    host.call(
        "runTask",
        json!({"seen":seen,"run":{"action":"revert","form":cancelled,"message":"撤回"}}),
    )
    .unwrap();
    host.until("cancelled form refused", |h| {
        h.state["task"]["log"]["rows"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|r| r["kind"] == "revert_refused"))
    });
    assert_eq!(git(&repo, &["rev-parse", "HEAD"]), merged);

    host.call("runTask", prepare).unwrap();
    host.until("fresh revert form", |h| {
        h.state["task"]["revert"]["ready"] == true
    });
    let preview = &host.state["task"]["revert"];
    let form = preview["form"].clone();
    let prepared_message = preview["message"].as_str().unwrap().to_owned();
    host.call(
        "runTask",
        json!({"seen":seen,"run":{"action":"revert","form":form,"message":"撤回已确认内容"}}),
    )
    .unwrap();
    // The task, the task list and 待你决定 are published separately; the list can lag the task under load.
    host.until("reverted everywhere", |h| {
        h.state["task"]["outcome"]["kind"] == "merge_reverted"
            && h.state["tasks"]["cards"][0]["phase"] == "已撤回"
            && h.state["task"]["next"] == "done"
            && h.state["decisions"] == json!({"items":[]})
    });
    assert_eq!(git(&repo, &["rev-parse", "HEAD^"]), merged);
    let committed_message = git(&repo, &["log", "-1", "--format=%B"]);
    assert_eq!(committed_message, prepared_message);
    assert!(!committed_message.contains(&merged));
    assert_eq!(
        fs::read_to_string(repo.join("src/a.py")).unwrap(),
        both(1, 1)
    );
    for scope in ["task", "tasks"] {
        let task = if scope == "task" {
            &host.state[scope]
        } else {
            &host.state[scope]["cards"][0]
        };
        assert_eq!(task["phase"], "已撤回");
    }
    let task = &host.state["task"];
    assert_eq!(task["next"], "done");
    assert!(task.get("canPrepareRevert").is_none());
    assert_eq!(task["stages"][0]["state"], "已撤回");
    // The state is said once, beside the task; the guidance says what is left to do.
    assert_eq!(task["stages"][0]["guidance"]["title"], "没有要你做的事了");
    assert!(task.get("revert").is_none());
    assert_eq!(host.state["decisions"], json!({"items":[]}));
}

#[test]
fn pending_question_and_chat_manifest_are_available_before_opening_their_pages() {
    use archmap_infra::activity::{Assignment, Journal};
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = map.parent().unwrap().parent().unwrap();
    let journal = Journal::open(&map, repo, Some(&root.join("activity"))).unwrap();
    let row = journal
        .tool(
            &Assignment::external("fixture"),
            "question",
            &json!({"steps":["A1"],"question":"内部原文"}),
            false,
        )
        .unwrap();
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map":map})).unwrap();
    let item = &host.state["decisions"]["items"][0];
    assert_eq!(
        item["target"],
        json!({"page":"activity","question":row["id"]})
    );
    assert!(!item.to_string().contains("内部原文"));
    let binding = host.state["project"].clone();
    let mut snapshot = json!({"questions":journal.events(0).unwrap(),"proposals":[],"tasks":[]});
    let update = |host: &mut Host, snapshot: &Value| {
        host.call(
            "setDecisionEvidence",
            json!({"revision":binding["revision"],"repo":binding["repo"],"overlay":snapshot}),
        )
    };
    update(&mut host, &snapshot).unwrap();
    assert_eq!(
        host.state["decisions"]["items"].as_array().unwrap().len(),
        1
    );
    snapshot["questions"] = Value::Null;
    assert!(update(&mut host, &snapshot).is_err());
    assert_eq!(
        host.state["decisions"]["items"].as_array().unwrap().len(),
        1
    );
    host.call("openActivity", json!({"task":false})).unwrap();
    host.until("pending question", |h| {
        h.state["activity"]["questions"][0]["id"] == row["id"]
    });
    host.call(
        "actOnActivity",
        json!({"action":{"kind":"answer","id":row["id"],"text":"按原方式处理"}}),
    )
    .unwrap();
    host.until("answered question disappears", |h| {
        h.state["decisions"]["items"] == json!([])
    });
    host.until("map history reloaded", |h| {
        h.state["project"]["revision"] != binding["revision"]
    });
    assert!(
        host.call(
            "setDecisionEvidence",
            json!({"revision":binding["revision"],"repo":binding["repo"],"overlay":{}})
        )
        .is_err()
    );

    host.call("chatContext", json!({"addStep":"A1"})).unwrap();
    let preview = &host.state["chat"]["context"];
    assert_eq!(preview["access"], "repo");
    assert_eq!(preview["limit"], 65536);
    assert!(
        preview["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["kind"] == "decision")
    );
    for provider in ["claude", "gemini"] {
        host.call("setChat", json!({"provider":provider})).unwrap();
        assert_eq!(host.state["chat"]["context"]["access"], "material");
    }
    host.call("chatDraft", json!({"text":"@missing.txt"}))
        .unwrap();
    assert!(
        host.state["chat"]["context"]["problem"]
            .as_str()
            .unwrap()
            .contains("missing.txt")
    );
    fs::write(repo.join("notes.txt"), "api_key=synthetic-only").unwrap();
    host.call("chatDraft", json!({"text":"@notes.txt"}))
        .unwrap();
    let preview = &host.state["chat"]["context"];
    assert!(preview["problem"].is_null());
    assert!(
        preview["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["label"] == "notes.txt" && i["secret"] == true)
    );
    for permission in [json!({}), json!({"allowSecrets":false})] {
        let mut params = permission;
        params["mode"] = "Ask".into();
        params["text"] = "@notes.txt".into();
        assert!(
            host.call("sendChat", params)
                .unwrap_err()
                .contains("疑似密钥")
        );
    }
}

#[test]
fn going_below_the_map_names_the_path_and_says_plainly_when_code_cannot_be_read() {
    let temp = tempfile::tempdir().unwrap();
    let map = project(temp.path());
    // No code engine here, so reading the code fails; the path is still named and nothing else breaks.
    let missing = temp.path().join("no-engine.exe");
    let mut host = Host::start_with(temp.path(), &[("COEVON_CBM", &missing)]);
    host.call("openProject", json!({"map": map})).unwrap();
    assert_eq!(host.state["drill"], Value::Null);
    // In light mode the changes page says so too, instead of waiting for code that cannot be read.
    host.until("the workspace says the code cannot be read", |h| {
        h.state.get("workspace").is_some_and(|w| {
            w["problem"]
                .as_str()
                .is_some_and(|p| p.contains("重新安装"))
        })
    });
    host.call(
        "drill",
        json!({"path": [{"kind": "step", "id": "A1"}, {"kind": "function", "file": "src/a.py", "name": "a", "line": 1}]}),
    )
    .unwrap();
    host.until("the drill state", |h| h.state["drill"]["state"] == "failed");
    let drill = &host.state["drill"];
    assert_eq!(
        drill["path"],
        json!([{"kind": "step", "label": "A1 创建"}, {"kind": "function", "label": "a"}])
    );
    assert!(drill["problem"].as_str().unwrap().contains("重新安装"));
    assert!(drill.get("layer").is_none());
    // Back on the map there is nothing below it, and asking to read again starts over.
    host.call("drillRetry", json!({})).unwrap();
    host.call("drill", json!({"path": []})).unwrap();
    assert_eq!(host.state["drill"], Value::Null);
    let too_long: Vec<_> = (0..65)
        .map(|_| json!({"kind": "step", "id": "A1"}))
        .collect();
    assert!(host.call("drill", json!({"path": too_long})).is_err());
}

/// The code engine that ships with the program, when this machine has it: the one the build verified, or ARCHMAP_CBM.
/// With `COEVON_REQUIRE_CBM=1` a missing engine fails the test instead of skipping it, so a broken lookup can't pass.
fn engine() -> Option<std::path::PathBuf> {
    let found = std::env::var_os("COEVON_CBM")
        .filter(|p| !p.is_empty())
        .or_else(|| std::env::var_os("ARCHMAP_CBM").filter(|p| !p.is_empty()))
        .map(Into::into)
        .or_else(|| {
            Some(
                "D:/ProgramData/ArchMap/data/build/rust-v31-toolchain/verified-inputs/cbm-0.9.0/codebase-memory-mcp.exe"
                    .into(),
            )
        })
        .filter(|p: &std::path::PathBuf| p.is_file());
    if found.is_none() && std::env::var_os("COEVON_REQUIRE_CBM").is_some_and(|v| v == "1") {
        panic!(
            "COEVON_REQUIRE_CBM=1, but there is no code engine: set ARCHMAP_CBM to the pinned reader"
        );
    }
    found
}

#[test]
fn git_subfolder_first_map_reuses_the_scoped_index_and_keeps_its_own_map() {
    let Some(engine) = engine() else { return };
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let first = project(&root);
    let repo = root.join("repo");
    let source = repo.join("net").join("ipv4");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("ip.c"), "int main(void) { return 0; }\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "network"]);

    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    let reply = host.call("createMap", json!({"repo":source})).unwrap();
    assert_eq!(reply, json!({"asked":1, "repo":repo}));
    host.until("subfolder draft", |h| {
        h.state["creating"]["state"] != "reading"
    });
    assert_eq!(
        host.state["creating"]["state"], "done",
        "{}",
        host.state["creating"]
    );
    let path = dunce(Path::new(host.state["creating"]["map"].as_str().unwrap()));
    let draft: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(draft["repo"], json!(repo));
    assert_eq!(draft["root"], "net/ipv4");
    assert_eq!(draft["stages"][0]["nodes"][0]["code"], json!(["ip.c:main"]));
    assert_eq!(host.state["project"]["mapState"]["problems"], 0);
    host.call("drill", json!({"path":[{"kind":"step","id":"A1"}]}))
        .unwrap();
    assert_eq!(host.state["drill"]["state"], "ready");
    assert_eq!(
        host.state["drill"]["layer"]["functions"][0]["file"],
        "net/ipv4/ip.c"
    );

    host.call("openProject", json!({"map":first})).unwrap();
    let reply = host
        .call("createMap", json!({"repo":source, "reuseOnly":true}))
        .unwrap();
    assert_eq!(reply, json!({"opened":true, "repo":repo}));
    assert_eq!(
        dunce(Path::new(host.state["project"]["map"].as_str().unwrap())),
        path
    );
    assert_eq!(host.state["project"]["repo"], json!(repo));
    // The saved scope might predate Git being initialized one directory higher.
    // It must not silently become a map of the whole checkout.
    let mut stale = draft;
    stale["root"] = json!(".");
    fs::write(&path, serde_json::to_vec(&stale).unwrap()).unwrap();
    assert!(host.call("createMap", json!({"repo":source})).is_err());
    assert_eq!(git(&repo, &["status", "--porcelain"]), "");
}

#[test]
fn the_selected_map_language_survives_approval_and_an_interface_language_change() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no code engine on this machine");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let repo = root.join("shop");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("app.py"), "def main():\n    return 1\n").unwrap();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    host.call("setLanguage", json!({"code": "en"})).unwrap();
    host.call("createMap", json!({"repo": repo, "mapLanguage": "ru"}))
        .unwrap();
    host.call("setLanguage", json!({"code": "zh-CN"})).unwrap();
    host.until("draft project", |h| {
        h.state
            .get("project")
            .is_some_and(|p| p["mapState"]["steps"].as_u64().is_some_and(|s| s > 0))
    });
    let path = host.state["project"]["map"].as_str().unwrap().to_owned();
    let read = || serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap();
    let map = read();
    assert_eq!(
        map["summary"],
        "Черновик по коду: 1 раздел, 1 шаг. Пока никто его не проверял."
    );
    assert_eq!(map["version"], "Черновик");
    assert_eq!(map["lanes"][0]["label"], "Основная программа");
    host.call("reviewDraft", json!({})).unwrap();
    host.until("all reviewed", |h| {
        h.state["project"]["mapState"].get("draft").is_none()
    });
    let map = read();
    assert_eq!(
        map["summary"],
        "Карта по коду: 1 раздел, 1 шаг. Проверка завершена."
    );
    assert_eq!(map["version"], "1");
}

#[test]
fn a_repository_gets_a_first_map_from_its_code_and_the_person_marks_what_they_have_looked_at() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no code engine on this machine");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let repo = root.join("shop");
    let files = [
        (
            "app.py",
            "from api.routes import handle\n\n\ndef main():\n    handle()\n",
        ),
        (
            "api/routes.py",
            "from core.orders import process\n\n\ndef handle():\n    parse()\n    process()\n\n\ndef parse():\n    return 1\n",
        ),
        (
            "core/orders.py",
            "from db.store import save\n\n\ndef process():\n    total()\n    save()\n\n\ndef total():\n    return 2\n",
        ),
        (
            "db/store.py",
            "def save():\n    connect()\n\n\ndef connect():\n    return 3\n",
        ),
    ];
    for (name, body) in files {
        let path = repo.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&repo)
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args(args)
                .output()
                .unwrap()
                .status
                .success()
        );
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "base"]);
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    host.call("setLanguage", json!({"code": "zh-CN"})).unwrap();
    // Stopping another reading than this one does nothing; stopping this one is confirmed once it has stopped, nothing
    // is saved or opened, and another map can be asked for then.
    host.call("createMap", json!({"repo": repo})).unwrap();
    host.until("reading code", |h| {
        h.state["creating"]["state"] == "reading" && h.state["creating"]["stage"] == "reading"
    });
    assert!(
        host.call("createMap", json!({"repo":repo}))
            .unwrap_err()
            .contains("正在")
    );
    assert!(host.call("cancelCreateMap", json!({})).is_err());
    host.call("createMapAside", json!({"asked":99,"aside":true}))
        .unwrap();
    assert_eq!(host.state["creating"]["aside"], false);
    assert_eq!(host.state["creating"]["state"], "reading");
    host.call("cancelCreateMap", json!({"asked": 99})).unwrap();
    assert!(
        !matches!(
            host.state["creating"]["state"].as_str(),
            Some("stopping" | "cancelled")
        ),
        "{:?}",
        host.state["creating"]
    );
    host.call("cancelCreateMap", json!({"asked": 1})).unwrap();
    host.until("stopped", |h| h.state["creating"]["state"] == "cancelled");
    std::thread::sleep(Duration::from_secs(3));
    host.call("recent", json!({})).unwrap();
    assert!(
        host.state.get("project").is_none_or(Value::is_null),
        "no project was opened"
    );
    let first = project(&root);
    let other = root.join("other");
    fs::create_dir(&other).unwrap();
    let kept = fixture_kept_map(&root, &other);
    fs::create_dir_all(kept.parent().unwrap()).unwrap();
    fs::copy(first, &kept).unwrap();
    let request = host.call("createMap", json!({"repo": repo})).unwrap();
    host.call(
        "createMapAside",
        json!({"asked":request["asked"],"aside":true}),
    )
    .unwrap();
    assert_eq!(
        host.call("createMap", json!({"repo":other})).unwrap(),
        json!({"opened":true})
    );
    host.until("the first map", |h| {
        h.state["creating"]["asked"] == request["asked"]
            && h.state["creating"]["state"] != "reading"
    });
    assert_eq!(
        dunce(Path::new(host.state["project"]["map"].as_str().unwrap())),
        kept
    );
    let c = &host.state["creating"];
    assert_eq!(c["opened"], false);
    assert_eq!(c["aside"], true);
    let saved = dunce(Path::new(c["map"].as_str().unwrap()));
    let recent = host.call("recent", json!({})).unwrap();
    assert!(
        recent
            .as_array()
            .unwrap()
            .iter()
            .any(|r| dunce(Path::new(r["map"].as_str().unwrap())) == saved)
    );
    host.call("openProject", json!({"map":saved, "repo":repo}))
        .unwrap();
    assert_eq!(
        host.state["creating"]["state"], "done",
        "{:?}",
        host.state["creating"]
    );
    let summary = &host.state["creating"]["summary"];
    assert!(summary["steps"].as_u64().unwrap() >= 3, "{summary}");
    host.until("the project", |h| {
        h.state["project"]["mapState"]["steps"]
            .as_u64()
            .is_some_and(|n| n > 0)
    });
    let state = host.state["project"]["mapState"].clone();
    assert_eq!(
        state["problems"], 0,
        "a first map passes the check: {state}"
    );
    let unreviewed: Vec<String> = state["draft"]["unreviewed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    assert!(unreviewed.len() >= 2, "{state}");
    // Nothing was written into the repository.
    assert!(!repo.join("docs").exists());
    // Going below the map is ready at once: the index the map was made from is reused.
    host.call("drill", json!({"path": [{"kind": "step", "id": "A1"}]}))
        .unwrap();
    assert_eq!(
        host.state["drill"]["state"], "ready",
        "the saved index is reused immediately"
    );
    // One stage looked at, then all of it.
    host.call("reviewDraft", json!({"stages": [unreviewed[0]]}))
        .unwrap();
    host.until("one stage reviewed", |h| {
        h.state["project"]["mapState"]["draft"]["unreviewed"]
            .as_array()
            .is_some_and(|a| a.len() == unreviewed.len() - 1)
    });
    host.call("reviewDraft", json!({})).unwrap();
    host.until("all reviewed", |h| {
        h.state["project"]["mapState"].get("draft").is_none()
    });
    let map: Value =
        serde_json::from_slice(&fs::read(host.state["project"]["map"].as_str().unwrap()).unwrap())
            .unwrap();
    assert!(
        map["summary"].as_str().unwrap().ends_with("，已经看过。"),
        "{}",
        map["summary"]
    );
    assert_eq!(map["version"], "1");
}

#[cfg(unix)]
#[test]
fn rebuilt_drafts_use_the_external_maps_folder_and_reject_redirects() {
    let Some(engine) = engine() else { return };
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let original = project(&root);
    let repo = root.join("repo");
    let before = fs::read(&original).unwrap();
    let maps = root.join("external");
    let output = maps.join("rebuilt-maps");
    fs::create_dir(&maps).unwrap();
    let mut host = Host::start_with(
        &root,
        &[
            ("ARCHMAP_DESKTOP_STATE", Path::new("")),
            ("COEVON_HOME", &root.join("home")),
            ("COEVON_MAPS", &maps),
            ("COEVON_CBM", &engine),
        ],
    );
    host.call("openProject", json!({"map":original,"repo":repo}))
        .unwrap();
    let params = json!({"copyFrom":{"map":original,"repo":repo},"aside":true});
    let outside = root.join("outside");
    fs::create_dir(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, &output).unwrap();
    assert!(host.call("draftFromCode", params.clone()).is_err());
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    fs::remove_file(&output).unwrap();

    let request = host.call("draftFromCode", params).unwrap();
    host.until("external draft", |h| {
        let c = &h.state["creating"];
        c["asked"] == request["asked"] && c["state"] != "reading"
    });
    let c = &host.state["creating"];
    assert_eq!(c["state"], "done", "{c}");
    assert!(dunce(Path::new(c["map"].as_str().unwrap())).starts_with(output));
    assert!(!root.join("home/state/rebuilt-maps").exists());
    assert_eq!(fs::read(original).unwrap(), before);
}

#[test]
fn rebuilding_a_map_opens_a_separate_draft_and_keeps_the_original() {
    let Some(engine) = engine() else { return };
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let repo = root.join("shop");
    fs::create_dir_all(repo.join("docs")).unwrap();
    fs::write(repo.join("app.py"), "def main():\n    return 1\n").unwrap();
    let original = repo.join("docs/arch-map.json");
    let manual = json!({"schema":2,"project":"Shop","root":".","history":[],"modules":[],
        "stages":[{"id":"A","name":"Handwritten title","nodes":[{"id":"A1","title":"Existing step","what":"Handwritten note","code":["app.py:main"]}]}]});
    fs::write(&original, manual.to_string()).unwrap();
    let bytes = fs::read(&original).unwrap();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    host.call("openProject", json!({"map":original,"repo":repo}))
        .unwrap();
    assert!(
        host.call(
            "draftFromCode",
            json!({"copyFrom":{"map":original,"repo":root}})
        )
        .is_err()
    );
    let request = host
        .call(
            "draftFromCode",
            json!({"copyFrom":{"map":original,"repo":repo},"mapLanguage":"ru"}),
        )
        .unwrap();
    host.until("rebuilt copy", |h| {
        let c = &h.state["creating"];
        c["asked"] == request["asked"] && c["state"] != "reading"
    });
    let c = &host.state["creating"];
    assert_eq!(c["state"], "done", "{c}");
    assert_eq!(c["opened"], true);
    let rebuilt = dunce(Path::new(c["map"].as_str().unwrap()));
    let output = root.join("state/rebuilt-maps");
    assert!(rebuilt.starts_with(output));
    assert_eq!(fs::read(&original).unwrap(), bytes);
    let doc: Value = serde_json::from_slice(&fs::read(&rebuilt).unwrap()).unwrap();
    assert_eq!(doc["version"], "Черновик");
    assert_eq!(doc["stages"][0]["nodes"][0]["title"], "main");
    assert_eq!(host.state["project"]["map"], c["map"]);

    // While a rebuild is in the background, keep showing the selected original.
    host.call("setLanguage", json!({"code": "es"})).unwrap();
    host.call("openProject", json!({"map":original,"repo":repo}))
        .unwrap();
    let request = host
        .call(
            "draftFromCode",
            json!({"copyFrom":{"map":original,"repo":repo},"aside":true,"mapLanguage":"auto"}),
        )
        .unwrap();
    host.until("rebuilt copy in the background", |h| {
        let c = &h.state["creating"];
        c["asked"] == request["asked"] && c["state"] != "reading"
    });
    let c = &host.state["creating"];
    assert_eq!(c["state"], "done", "{c}");
    assert_eq!(c["opened"], false);
    let second = dunce(Path::new(c["map"].as_str().unwrap()));
    assert_ne!(rebuilt.parent(), second.parent());
    assert_eq!(
        dunce(Path::new(host.state["project"]["map"].as_str().unwrap())),
        original
    );
    let doc: Value = serde_json::from_slice(&fs::read(&second).unwrap()).unwrap();
    assert_eq!(doc["version"], "Borrador");
    assert_eq!(fs::read(&original).unwrap(), bytes);
}

#[test]
fn an_edit_to_an_empty_map_while_drawing_keeps_its_bytes_and_todo() {
    let Some(engine) = engine() else { return };
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let repo = root.join("board");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("app.py"), "def main():\n    return 1\n").unwrap();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    let target = root.join("state/empty.json");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    let original = r#"{"schema":2,"project":"board","summary":"first","root":".","stages":[]}"#;
    fs::write(&target, original).unwrap();
    host.call("openProject", json!({"map":target,"repo":repo}))
        .unwrap();
    host.call("draftMap", json!({})).unwrap();
    let request = host.call("draftFromCode", json!({})).unwrap();
    let edited = original.replace("first", "later");
    fs::write(&target, &edited).unwrap();
    host.until("redraw checked against the open map", |h| {
        h.state["creating"]["asked"] == request["asked"]
            && h.state["creating"]["state"] != "reading"
    });
    assert_eq!(fs::read_to_string(&target).unwrap(), edited);
    assert_eq!(host.state["creating"]["state"], "failed");
    assert_eq!(host.state["todos"]["items"][0]["map"]["kind"], "draft");
}

#[test]
fn background_redraw_clears_only_its_own_todo_and_preserves_draft_bytes() {
    let Some(engine) = engine() else { return };
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce(tmp.path());
    let repo = root.join("board");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("app.py"), "def main():\n    return 1\n").unwrap();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    host.call("createMap", json!({"repo": repo})).unwrap();
    host.until("foreground draft", |h| {
        h.state["creating"]["state"] != "reading"
    });
    assert_eq!(
        host.state["creating"]["state"], "done",
        "{}",
        host.state["creating"]
    );
    let foreground = fs::read(host.state["creating"]["map"].as_str().unwrap()).unwrap();

    let target = root.join("state/old-board.json");
    let other = root.join("state/other.json");
    for path in [&other, &target] {
        // Old maps may not name their checkout. Opening them with repo uses a distinct settings key.
        fs::write(
            path,
            r#"{"schema":2,"project":"board","root":".","stages":[]}"#,
        )
        .unwrap();
        host.call("openProject", json!({"map":path, "repo":repo}))
            .unwrap();
        host.call("draftMap", json!({})).unwrap();
    }
    let request = host.call("draftFromCode", json!({"aside":true})).unwrap();
    host.call("openProject", json!({"map":other, "repo":repo}))
        .unwrap();
    host.until("background redraw", |h| {
        h.state["creating"]["asked"] == request["asked"]
            && h.state["creating"]["state"] != "reading"
    });
    assert_eq!(
        host.state["creating"]["state"], "done",
        "{}",
        host.state["creating"]
    );
    assert_eq!(host.state["creating"]["opened"], false);
    assert_eq!(
        dunce(Path::new(host.state["project"]["map"].as_str().unwrap())),
        other
    );
    assert_eq!(host.state["todos"]["items"][0]["map"]["kind"], "draft");
    assert_eq!(
        foreground,
        fs::read(&target).unwrap(),
        "foreground and background draft bytes"
    );
    host.call("openProject", json!({"map":target,"repo":repo}))
        .unwrap();
    let settings: Value =
        serde_json::from_slice(&fs::read(root.join("state/workspace.json")).unwrap()).unwrap();
    let with_draft: Vec<_> = settings
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, p)| {
            p["todos"]
                .as_array()
                .is_some_and(|todos| todos.iter().any(|t| t["map"]["kind"] == "draft"))
        })
        .map(|(key, _)| key)
        .collect();
    assert_eq!(with_draft.len(), 1);
    assert!(Path::new(with_draft[0]).starts_with(other.canonicalize().unwrap()));
    assert_eq!(host.state["todos"]["items"], json!([]));
}

#[test]
fn an_agents_map_update_is_taken_item_by_item_and_a_bad_one_is_refused_whole() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = map.parent().unwrap().parent().unwrap().to_owned();
    let update_file = map.with_file_name("arch-map.update.json");
    let mut host = Host::start(&root);
    host.call("openProject", json!({"map": map, "repo": repo}))
        .unwrap();
    // The order names the map, where the update goes, and the check to run.
    let order = host.call("improveOrder", json!({})).unwrap();
    let order = order.as_str().unwrap();
    assert!(
        order.contains("arch-map.update.json") && order.contains("check"),
        "{order}"
    );
    assert!(order.contains("保留每一步原来的第一个代码位置"));
    assert!(order.contains("段和步骤起中文名"));
    host.call("setLanguage", json!({"code": "en"})).unwrap();
    let english = host.call("improveOrder", json!({})).unwrap();
    let (body, reply) = english
        .as_str()
        .unwrap()
        .split_once("\n\n【回复语言】")
        .unwrap();
    assert_eq!(body, order.replace("段和步骤起中文名", "段和步骤起名"));
    assert!(reply.contains("英语（English）"));
    host.call("setLanguage", json!({"code": "zh-CN"})).unwrap();
    // The agent's first move: copy the map. Nothing to decide yet, and the copy stays for it to change.
    fs::copy(&map, &update_file).unwrap();
    host.until("the copy is seen", |h| {
        h.state
            .get("mapUpdate")
            .is_some_and(|u| u["items"] == json!([]) && u["problem"].is_null())
    });
    for _ in 0..4 {
        std::thread::sleep(Duration::from_millis(700));
        host.call("recent", json!({})).unwrap();
    }
    assert!(
        update_file.exists(),
        "a fresh copy is the agent's to change"
    );
    // An update that does not pass the check is refused whole and says why.
    let bad = json!({"schema": 2, "project": "协议测试", "stages": [
        {"id": "A", "main": true, "name": "下单", "nodes": [
            {"id": "A1", "title": "创建订单", "what": "校验后保存。", "code": ["src/a.py:a"]},
            {"id": "A2", "title": "核对", "what": "核对订单", "code": ["src/b.py:nope"]},
        ]},
    ]});
    publish_edit(&update_file, bad.to_string());
    host.until("the refusal", |h| {
        h.state.get("mapUpdate").is_some_and(|u| {
            u["problem"]
                .as_str()
                .is_some_and(|p| p.contains("没有通过核对"))
        })
    });
    assert_eq!(host.state["mapUpdate"]["items"], json!([]));
    // A good one: A renamed, A1 described better, A2 moved into a new stage B.
    let good = json!({"schema": 2, "project": "协议测试", "stages": [
        {"id": "A", "main": true, "name": "下单", "nodes": [
            {"id": "A1", "title": "创建订单", "what": "校验后保存。", "code": ["src/a.py:a"]},
        ]},
        {"id": "B", "main": true, "name": "核对", "nodes": [
            {"id": "B1", "title": "核对", "what": "核对订单", "code": ["src/b.py:b"]},
        ]},
    ]});
    // A different length, so the change is seen even within the same second.
    publish_edit(&update_file, format!("{good}\n\n"));
    host.until("the items", |h| {
        h.state["mapUpdate"]["items"]
            .as_array()
            .is_some_and(|a| a.len() == 3)
    });
    let keys: Vec<&str> = host.state["mapUpdate"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["arrangement", "stage:A", "step:src/a.py:a"]);
    let before = fs::read(&map).unwrap();
    for method in ["takeUpdate", "leaveUpdate"] {
        assert!(
            host.call(method, json!({"keys":["stage:A"], "revision":"obsolete"}))
                .is_err()
        );
        assert_eq!(fs::read(&map).unwrap(), before);
        assert!(update_file.exists());
    }
    // Take the stage's words, leave the step's, then take what is left.
    let revision = host.state["mapUpdate"]["revision"]
        .as_str()
        .unwrap()
        .to_owned();
    host.call(
        "takeUpdate",
        json!({"keys": ["stage:A"], "revision":revision}),
    )
    .unwrap();
    host.until("two items", |h| {
        h.state["mapUpdate"]["items"]
            .as_array()
            .is_some_and(|a| a.len() == 2)
    });
    assert!(
        host.call("leaveUpdate", json!({"revision":revision}))
            .is_err()
    );
    assert!(update_file.exists());
    host.call("leaveUpdate", json!({"keys": ["step:src/a.py:a"]}))
        .unwrap();
    host.call("takeUpdate", json!({})).unwrap();
    host.until("the update is done with", |h| {
        h.state.get("mapUpdate").is_some_and(Value::is_null)
    });
    assert!(!update_file.exists());
    let taken: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    assert_eq!(taken["stages"][0]["name"], "下单");
    assert_eq!(taken["stages"][1]["nodes"][0]["code"][0], "src/b.py:b");
    assert_eq!(
        taken["stages"][0]["nodes"][0]["title"], "创建",
        "the words left out stay as they were"
    );
}

#[test]
fn package_watches_index_only_changes_in_main_and_linked_worktrees() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no code engine on this machine");
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let main = root.join("repo");
    let linked = root.join("linked");
    let package = main.join("packages/cart");
    fs::create_dir_all(package.join("docs")).unwrap();
    fs::write(package.join("docs/arch-map.json"), json!({
        "schema":2, "project":"cart","root":".","stages":[
            {"id":"A","main":true,"name":"Shop","nodes":[{"id":"A1","title":"Pay","code":["pay.py:pay"]}]}
        ]
    }).to_string()).unwrap();
    let original = "def pay():\n    return 1\n";
    fs::write(package.join("pay.py"), original).unwrap();
    fs::write(main.join("pay.py"), "def pay():\n    return 2\n").unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-qm", "fixture"]);
    git(
        &main,
        &[
            "worktree",
            "add",
            "--detach",
            "--",
            linked.to_str().unwrap(),
            "HEAD",
        ],
    );
    for tree in [&main, &linked] {
        let repo = tree.join("packages/cart");
        // Each checkout can have different line endings under core.autocrlf.
        let before = fs::read(repo.join("pay.py")).unwrap();
        let other = git(tree, &["rev-parse", "HEAD:pay.py"]);
        git(tree, &["add", "--chmod=+x", "pay.py"]);
        let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
        host.call(
            "openProject",
            json!({"map":repo.join("docs/arch-map.json"),"repo":repo}),
        )
        .unwrap();
        let count = |host: &mut Host, n| {
            host.until("index-only change in the selected package", |h| {
                let Some(w) = h.state.get("workspace") else {
                    return false;
                };
                assert!(w["problem"].is_null(), "{w}");
                w["files"].as_u64() == Some(n)
            });
        };
        count(&mut host, 0);
        git(
            tree,
            &[
                "update-index",
                "--cacheinfo",
                &format!("100644,{other},packages/cart/pay.py"),
            ],
        );
        count(&mut host, 1);
        git(tree, &["restore", "--staged", "--", "packages/cart/pay.py"]);
        count(&mut host, 0);
        assert_eq!(fs::read(repo.join("pay.py")).unwrap(), before);
    }
}

#[test]
fn code_that_changes_while_it_is_read_is_read_again() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no code engine on this machine");
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = root.join("repo");
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    host.call("openProject", json!({"map": map})).unwrap();
    // An agent adds a file and keeps changing it while the code is first being read. Reading notices and reads again
    // once it settles; the page never gives up on it.
    let started = Instant::now();
    let mut at = 0;
    while started.elapsed() < Duration::from_secs(6) {
        at += 1;
        std::thread::sleep(Duration::from_millis(200));
        fs::write(
            repo.join("src/extra.py"),
            format!("def extra():\n    return {at}\n"),
        )
        .unwrap();
    }
    host.until("the change is on the map", |h| {
        assert!(
            h.state["workspace"]["problem"].is_null(),
            "{}",
            h.state["workspace"]
        );
        h.state["workspace"]["files"] == 1
    });
    assert_eq!(
        host.state["workspace"]["outside"],
        json!([{"file": "src/extra.py", "inScope": null}])
    );
}

#[test]
fn the_core_puts_any_agents_changes_on_the_map_and_the_strict_workflow_is_an_extension() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no code engine on this machine");
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = root.join("repo");
    let none = Path::new("");
    let mut host = Host::start_with(
        &root,
        &[("COEVON_CBM", &engine), ("ARCHMAP_EXTENSIONS", none)],
    );
    host.call("openProject", json!({"map": map})).unwrap();
    // The strict workflow is an extension, off until the person turns it on; the code is read at once.
    assert_eq!(host.state["extensions"]["strict"], false);
    host.until("the code is read", |h| {
        h.state.get("workspace").is_some_and(|w| w["files"] == 0)
    });
    // Someone (any agent, or the person) changes A2's function and adds a file no step owns; nobody asks the host.
    fs::write(repo.join("src/b.py"), "def b():\n    return 2\n").unwrap();
    fs::write(repo.join("src/c.py"), "def c():\n    return 3\n").unwrap();
    host.until("the changes are on the map", |h| {
        h.state["workspace"]["files"] == 2
    });
    let workspace = host.state["workspace"].clone();
    assert_eq!(workspace["steps"]["A2"][0]["name"], "b", "{workspace}");
    assert!(workspace["steps"].get("A1").is_none());
    assert_eq!(
        workspace["outside"],
        json!([{"file": "src/c.py", "inScope": null}])
    );
    assert_eq!(workspace["scope"], Value::Null);
    // An order for A1 was copied: both changes are outside what it covers.
    host.call(
        "orderScope",
        json!({"files": [r"src\a.py"], "label": "A1 创建"}),
    )
    .unwrap();
    host.until("the order's scope", |h| {
        h.state["workspace"]["outOfScope"] == 2
    });
    let workspace = host.state["workspace"].clone();
    assert_eq!(workspace["scope"]["label"], "A1 创建");
    assert_eq!(workspace["steps"]["A2"][0]["inScope"], false);
    // While it is off, its work cannot be started; turning it on adds to the core and takes nothing away.
    assert!(
        host.call("prepareReview", json!({"proposal": null}))
            .unwrap_err()
            .contains("严格流程没有打开")
    );
    // The window's language is the host's too: the same words, from the same files.
    assert_eq!(
        host.call("setLanguage", json!({"code": "en"})).unwrap()["language"],
        "en"
    );
    assert!(
        host.call("prepareReview", json!({"proposal": null}))
            .unwrap_err()
            .starts_with("The strict workflow is off.")
    );
    assert!(host.call("setLanguage", json!({"code": "xx"})).is_err());
    host.call("setLanguage", json!({"code": "zh-CN"})).unwrap();
    assert!(
        host.call("setExtension", json!({"name": "plugins", "on": true}))
            .is_err()
    );
    host.call("setExtension", json!({"name": "strict", "on": true}))
        .unwrap();
    host.until("the extension", |h| h.state["extensions"]["strict"] == true);
    assert_eq!(host.state["workspace"]["files"], 2);
    // The choice is the program's, kept after closing.
    drop(host.stdin.take());
    let started = Instant::now();
    while host.child.try_wait().unwrap().is_none() {
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "host kept running"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(host);
    let mut host = Host::start_with(
        &root,
        &[("COEVON_CBM", &engine), ("ARCHMAP_EXTENSIONS", none)],
    );
    host.call("openProject", json!({"map": map})).unwrap();
    assert_eq!(host.state["extensions"]["strict"], true);
}

#[test]
fn a_repo_group_adds_clones_checks_and_pulls_only_what_is_safe() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let fresh = |dir: &Path, file: &str| {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(file), "def a():\n    return 1\n").unwrap();
        git(dir, &["init", "-q", "-b", "main"]);
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-qm", "base"]);
    };
    // A folder holding two repositories, one with a map of its own; and a remote to clone from.
    let group = root.join("system");
    fresh(&group.join("service"), "app.py");
    fs::create_dir_all(group.join("service/docs")).unwrap();
    fs::write(
        group.join("service/docs/arch-map.json"),
        json!({"schema": 2, "project": "service", "stages": []}).to_string(),
    )
    .unwrap();
    fresh(&group.join("web"), "page.py");
    let origin = root.join("origin-remote");
    fresh(&origin, "tool.py");
    let mut host = Host::start(&root);

    let added = host.call("addRepos", json!({"folders": [group]})).unwrap();
    assert_eq!(added["added"], json!(["service", "web"]));
    let repo = |h: &Host, name: &str| -> Value {
        h.state["repoGroup"]["repos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == name)
            .cloned()
            .unwrap_or(Value::Null)
    };
    host.call("checkUpdates", json!({})).unwrap();
    host.until("the two repositories", |h| {
        repo(h, "web")["here"] == true && repo(h, "web")["busy"].is_null()
    });
    assert!(repo(&host, "service")["map"].is_string());
    assert!(repo(&host, "web")["map"].is_null());
    assert_ne!(repo(&host, "service")["short"], repo(&host, "web")["short"]);

    // Cloning happens in the background with the person's own Git.
    let clones = root.join("clones");
    fs::create_dir_all(&clones).unwrap();
    let name = host
        .call("cloneRepo", json!({"url": origin, "folder": clones}))
        .unwrap()["name"]
        .as_str()
        .unwrap()
        .to_owned();
    host.until("the clone", |h| {
        repo(h, &name)["here"] == true && repo(h, &name)["busy"].is_null()
    });

    // The remote moves on: checking sees it, pulling fast-forwards and says what came in.
    fs::write(origin.join("tool.py"), "def a():\n    return 2\n").unwrap();
    git(&origin, &["commit", "-qam", "two"]);
    host.call("checkUpdates", json!({})).unwrap();
    host.until("one behind", |h| repo(h, &name)["behind"] == 1);
    host.call("pullRepos", json!({"names": [name]})).unwrap();
    host.until("pulled", |h| {
        repo(h, &name)["pulled"].is_object() && repo(h, &name)["behind"] == 0
    });

    // Uncommitted work is never pulled over.
    fs::write(origin.join("tool.py"), "def a():\n    return 3\n").unwrap();
    git(&origin, &["commit", "-qam", "three"]);
    let clone = clones.join("origin-remote");
    fs::write(clone.join("tool.py"), "mine = 1\n").unwrap();
    host.call("checkUpdates", json!({})).unwrap();
    host.until("checked", |h| repo(h, &name)["behind"] == 1);
    host.call("pullRepos", json!({})).unwrap();
    host.until("refused", |h| {
        repo(h, &name)["problem"]
            .as_str()
            .is_some_and(|p| p.contains("先提交"))
    });
    assert_eq!(
        fs::read_to_string(clone.join("tool.py")).unwrap(),
        "mine = 1\n"
    );

    // Taking a repository out of the group leaves its folder.
    host.call("removeRepo", json!({"name": "web"})).unwrap();
    host.until("removed", |h| repo(h, "web").is_null());
    assert!(group.join("web/page.py").exists());
}

#[test]
fn what_a_pull_brought_is_marked_on_the_map_until_the_person_has_seen_it() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no code engine on this machine");
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let origin_map = project(&root);
    let origin = origin_map.parent().unwrap().parent().unwrap().to_owned();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    let clones = root.join("clones");
    fs::create_dir_all(&clones).unwrap();
    let name = host
        .call("cloneRepo", json!({"url": origin, "folder": clones}))
        .unwrap()["name"]
        .as_str()
        .unwrap()
        .to_owned();
    let repo = |h: &Host| -> Value {
        h.state["repoGroup"]["repos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == name)
            .cloned()
            .unwrap_or(Value::Null)
    };
    host.until("the clone", |h| {
        repo(h)["here"] == true && repo(h)["busy"].is_null()
    });
    let map = repo(&host)["map"].as_str().unwrap().to_owned();
    host.call("openProject", json!({"map": map})).unwrap();
    host.until("the code is read", |h| {
        h.state.get("workspace").is_some_and(|w| w["files"] == 0)
    });
    assert!(host.state["workspace"]["pulled"].is_null());

    // Someone else changes A2's function upstream; the pull brings it in, and the map says where it landed.
    fs::write(
        origin.join("src/b.py"),
        "def b():
    return 2
",
    )
    .unwrap();
    git(&origin, &["commit", "-qam", "two"]);
    host.call("checkUpdates", json!({})).unwrap();
    host.until("one behind", |h| repo(h)["behind"] == 1);
    host.call("pullRepos", json!({"names": [name]})).unwrap();
    host.until("what came in is on the map", |h| {
        h.state["workspace"]["pulled"]["steps"]["A2"].is_array()
    });
    let pulled = host.state["workspace"]["pulled"].clone();
    assert_eq!(pulled["steps"]["A2"][0]["name"], "b", "{pulled}");
    assert!(pulled["steps"].get("A1").is_none());
    assert_eq!(pulled["files"], 1);
    assert_eq!(pulled["to"].as_str().unwrap().len(), 7);
    assert_eq!(
        host.state["workspace"]["files"], 0,
        "a pull is not uncommitted work"
    );

    // Once seen, the marks go.
    host.call("seenPulled", json!({})).unwrap();
    host.until("seen", |h| h.state["workspace"]["pulled"].is_null());
}

#[test]
fn the_hourly_check_asks_the_remotes_by_itself_and_stays_the_persons_own() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let origin = project(&root)
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    // An hour is a second here.
    let mut host = Host::start_with(&root, &[("ARCHMAP_REPO_CHECK_SECS", Path::new("1"))]);
    let clones = root.join("clones");
    fs::create_dir_all(&clones).unwrap();
    let name = host
        .call("cloneRepo", json!({"url": origin, "folder": clones}))
        .unwrap()["name"]
        .as_str()
        .unwrap()
        .to_owned();
    let repo = |h: &Host| -> Value {
        h.state["repoGroup"]["repos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == name)
            .cloned()
            .unwrap_or(Value::Null)
    };
    host.until("the clone", |h| {
        repo(h)["here"] == true && repo(h)["busy"].is_null()
    });
    assert_eq!(host.state["repoGroup"]["checkHourly"], false);
    host.call("setHourlyCheck", json!({"on": true})).unwrap();
    host.until("on", |h| h.state["repoGroup"]["checkHourly"] == true);

    // Upstream moves on; nobody asks, and the group finds out.
    fs::write(
        origin.join("src/a.py"),
        "def a():
    return 2
",
    )
    .unwrap();
    git(&origin, &["commit", "-qam", "two"]);
    host.until("found by itself", |h| repo(h)["behind"] == 1);

    // A shared group file does not carry the choice.
    let shared = root.join("team.json");
    host.call("exportGroup", json!({"path": shared})).unwrap();
    assert!(
        !fs::read_to_string(&shared)
            .unwrap()
            .contains("check_hourly")
    );
    host.call("setHourlyCheck", json!({"on": false})).unwrap();
    host.until("off", |h| h.state["repoGroup"]["checkHourly"] == false);

    // Two steps of the group side by side (the same map twice here): sizes and where they come from.
    let compared = host
        .call(
            "compareSteps",
            json!({"items": [{"repo": name, "step": "A1"}, {"repo": name, "step": "A2"}]}),
        )
        .unwrap();
    assert_eq!(compared["items"][0]["title"], "创建");
    assert_eq!(compared["items"][1]["files"], 1);
    assert_eq!(compared["items"][1]["dependsOn"], json!(["A1 创建"]));
    assert_eq!(
        compared["items"][0]["license"],
        Value::Null,
        "no license file"
    );
    assert!(
        host.call(
            "compareSteps",
            json!({"items": [{"repo": name, "step": "A1"}]})
        )
        .unwrap_err()
        .contains("两到四")
    );
}

#[test]
fn a_very_large_repository_can_show_its_map_without_its_code_being_read() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no code engine on this machine");
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = map.parent().unwrap().parent().unwrap().to_owned();
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    host.call("addRepos", json!({"folders": [repo]})).unwrap();
    host.call("setMapOnly", json!({"name": "repo", "on": true}))
        .unwrap();
    host.until("map only", |h| {
        h.state["repoGroup"]["repos"][0]["mapOnly"] == true
    });
    host.call("openProject", json!({"map": map})).unwrap();
    // The map is there; the pages that need the code say why they are empty.
    assert_eq!(host.state["project"]["mapState"]["steps"], 2);
    host.until("the changes page says why", |h| {
        h.state["workspace"]["problem"]
            .as_str()
            .is_some_and(|p| p.contains("只看地图"))
    });
    host.call("drill", json!({"path": [{"kind": "step", "id": "A1"}]}))
        .unwrap();
    host.until("going below says why", |h| {
        h.state["drill"]["problem"]
            .as_str()
            .is_some_and(|p| p.contains("只看地图"))
    });
    assert!(host.state["drill"].get("layer").is_none());
    // Read again when the person wants it.
    host.call("setMapOnly", json!({"name": "repo", "on": false}))
        .unwrap();
    host.until("the code is read", |h| h.state["workspace"]["files"] == 0);
}

#[test]
fn a_repo_group_file_is_shared_without_paths_and_what_is_missing_is_cloned() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let origin = root.join("tools");
    fs::create_dir_all(&origin).unwrap();
    fs::write(origin.join("t.py"), "x = 1\n").unwrap();
    git(&origin, &["init", "-q", "-b", "main"]);
    git(&origin, &["add", "-A"]);
    git(&origin, &["commit", "-qm", "base"]);
    // One person's group, with a repository cloned from a remote; saved as a file.
    let mine = root.join("mine");
    let mut host = Host::start_with(
        &root,
        &[("ARCHMAP_DESKTOP_STATE", &mine.join("state.json"))],
    );
    let clones = root.join("clones");
    fs::create_dir_all(&clones).unwrap();
    host.call("cloneRepo", json!({"url": origin, "folder": clones}))
        .unwrap();
    let here = |h: &Host| h.state["repoGroup"]["repos"][0]["here"] == true;
    host.until("cloned", here);
    let shared = root.join("team.json");
    host.call("exportGroup", json!({"path": shared})).unwrap();
    let text = fs::read_to_string(&shared).unwrap();
    assert!(text.contains("tools") && !text.contains("clones"), "{text}");
    drop(host);
    // A colleague opens it: the repository is named but not here, and is cloned from its address.
    let theirs = root.join("theirs");
    let mut host = Host::start_with(
        &root,
        &[("ARCHMAP_DESKTOP_STATE", &theirs.join("state.json"))],
    );
    let reply = host.call("importGroup", json!({"path": shared})).unwrap();
    assert_eq!(reply["missing"], json!(["tools"]));
    let elsewhere = root.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    host.call(
        "cloneMissing",
        json!({"name": "tools", "folder": elsewhere}),
    )
    .unwrap();
    host.until("cloned there", here);
    assert!(elsewhere.join("tools/t.py").exists());
}

#[test]
fn the_system_map_joins_the_group_maps_where_their_code_connects() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let make = |name: &str, file: &str, code: &str, title: &str| {
        let repo = root.join("system").join(name);
        fs::create_dir_all(repo.join("docs")).unwrap();
        fs::write(repo.join(file), code).unwrap();
        fs::write(
            repo.join("docs/arch-map.json"),
            json!({"schema": 2, "project": name, "stages": [{"id": "A", "name": name, "main": true, "nodes": [
                {"id": "A1", "title": title, "what": title, "code": [file]},
            ]}]})
            .to_string(),
        )
        .unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-qm", "base"]);
    };
    make(
        "service",
        "api.py",
        "@app.get(\"/refunds/{refund_id}\")\ndef refund(refund_id):\n    return {}\n",
        "退款接口",
    );
    make(
        "web",
        "page.js",
        "export async function show(id) {\n  return fetch(`/refunds/${id}`);\n}\n",
        "退款页",
    );
    let mut host = Host::start(&root);
    host.call("addRepos", json!({"folders": [root.join("system")]}))
        .unwrap();
    host.call("systemMap", json!({})).unwrap();
    host.until("the system map", |h| {
        h.state["systemMap"]["state"] == "ready" || h.state["systemMap"]["state"] == "failed"
    });
    let made = host.state["systemMap"].clone();
    assert_eq!(made["state"], "ready", "{made}");
    assert_eq!(made["links"], 1);
    let path = made["map"].as_str().unwrap().to_owned();
    let map: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(map["systems"].as_array().unwrap().len(), 2);
    let link = &map["links"][0];
    assert_eq!(link["label"], "网络接口 /refunds/{}");
    assert!(
        link["from"].as_str().unwrap().ends_with("-A1")
            && link["to"].as_str().unwrap().ends_with("-A1")
    );
    assert_ne!(link["from"], link["to"]);
    // The module library finds a step of either repository by its words, with the map to open it in.
    let found = host
        .call("searchLibrary", json!({"query": "退款页"}))
        .unwrap();
    assert_eq!(found["results"][0]["title"], "退款页", "{found}");
    assert_eq!(found["results"][0]["repo"], "web");
    assert!(found["results"][0]["map"].is_string());
    // It opens like any map.
    host.call("openProject", json!({"map": path})).unwrap();
    assert_eq!(host.state["project"]["mapState"]["steps"], 2);
}

#[test]
fn assembly_history_preserves_external_edits_and_retries_the_same_step() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let mut host = Host::start(&root);
    let map = root.join("board.json");
    let original = br#"{"stages":[{"nodes":[{"id":"A1","from":{"step":"B1"}}]}]}"#;
    fs::write(&map, original).unwrap();
    host.call("setPlan", json!({"map":map, "step":"A1","how":"reference"}))
        .unwrap();
    let edited = fs::read(&map).unwrap();
    let external = br#"{"project":"someone else","stages":[]}"#;
    for (method, expected, restored) in [
        ("assemblyUndo", edited.as_slice(), original.as_slice()),
        ("assemblyRedo", original.as_slice(), edited.as_slice()),
    ] {
        fs::write(&map, external).unwrap();
        let result = host.call(method, json!({"map":map}));
        assert_eq!(fs::read(&map).unwrap(), external, "{result:?}");
        assert!(result.is_err());
        fs::write(&map, expected).unwrap();
        host.call(method, json!({"map":map})).unwrap();
        assert_eq!(fs::read(&map).unwrap(), restored);
    }
}

#[test]
fn assembly_history_rejects_a_different_target_and_keeps_redo_on_error() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let mut host = Host::start(&root);
    let map = root.join("board.json");
    let other = root.join("other.json");
    for path in [&map, &other] {
        fs::write(
            path,
            br#"{"stages":[{"nodes":[{"id":"A1","from":{"step":"B1"}}]}]}"#,
        )
        .unwrap();
    }
    host.call("setPlan", json!({"map":map, "step":"A1","how":"rework"}))
        .unwrap();
    let edited = fs::read(&map).unwrap();
    assert!(host.call("assemblyUndo", json!({"map":other})).is_err());
    assert_eq!(fs::read(&map).unwrap(), edited);
    host.call("assemblyUndo", json!({"map":map})).unwrap();
    assert!(
        host.call(
            "setPlan",
            json!({"map":map, "step":"missing","how":"rework"})
        )
        .is_err()
    );
    host.call("assemblyRedo", json!({"map":map})).unwrap();
    assert_eq!(fs::read(&map).unwrap(), edited);
}

#[test]
fn repeating_an_assembly_plan_does_not_consume_redo() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let mut host = Host::start(&root);
    let map = root.join("board.json");
    fs::write(
        &map,
        br#"{"stages":[{"nodes":[{"id":"A1","from":{"step":"B1"}}]}]}"#,
    )
    .unwrap();
    let plan = |how| json!({"map":map, "step":"A1","how":how});
    host.call("setPlan", plan("reference")).unwrap();
    host.call("setPlan", plan("rework")).unwrap();
    let expected = fs::read(&map).unwrap();
    host.call("assemblyUndo", json!({"map":map})).unwrap();
    host.call("setPlan", plan("reference")).unwrap();
    host.call("assemblyRedo", json!({"map":map})).unwrap();
    assert_eq!(fs::read(&map).unwrap(), expected);
}

#[test]
fn assembly_progress_respects_the_method_owner_and_map_folder() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let mut host = Host::start(&root);
    let board = root.join("board");
    fs::create_dir_all(board.join("docs")).unwrap();
    fs::write(
        board.join("own.py"),
        "class A: pass\nclass B:\n    def pay(self): pass\n",
    )
    .unwrap();
    fs::write(board.join("own.ts"), "class A {} class B { pay() {} }\n").unwrap();
    fs::write(root.join("unrelated.py"), "def pay(): pass\n").unwrap();
    for map in [board.join("docs/arch-map.json"), board.join("plan.json")] {
        for (anchor, expected) in [
            ("own.py:A.pay", 0),
            ("own.py:B.pay", 1),
            ("own.py:pay", 1),
            ("own.ts:A.pay", 0),
            ("own.ts:B.pay", 1),
            ("unrelated.py:pay", 0),
        ] {
            let node = json!({"id":"A1","from":{"step":"B1"},"code":[anchor]});
            fs::write(&map, json!({"stages":[{"nodes":[node]}]}).to_string()).unwrap();
            let progress = host.call("assemblyProgress", json!({"map":map})).unwrap();
            assert_eq!(progress["landed"], expected, "{map:?} {anchor} {progress}");
        }
    }
}

#[test]
fn assembly_scope_rejects_a_late_reply_for_another_map_or_revision() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let mut host = Host::start(&root);
    let map = project(&root);
    host.call("openProject", json!({"map": map})).unwrap();
    let other = root.join("other.json");
    fs::copy(&map, &other).unwrap();
    let scope = |path: &Path| {
        let revision = archmap_infra::map_edit::revision(path, &fs::read(path).unwrap()).unwrap();
        json!({"files":["src/a.py"], "revision":revision})
    };
    assert!(host.call("orderScope", scope(&other)).is_err());
    let current = scope(&map);
    host.call("orderScope", current.clone()).unwrap();
    let mut newer = fs::read(&map).unwrap();
    newer.push(b'\n');
    fs::write(&map, newer).unwrap();
    assert!(host.call("orderScope", current).is_err());
}

#[test]
fn assembly_progress_requires_real_anchors_in_the_new_project() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let mut host = Host::start(&root);
    let board = root.join("board");
    let map = board.join("docs/arch-map.json");
    fs::create_dir_all(map.parent().unwrap()).unwrap();
    fs::write(root.join("outside.py"), "def pay(): pass\n").unwrap();
    fs::write(board.join("own.py"), "def repay(): pass\n").unwrap();
    let nodes: Vec<_> = [
        json!([]),
        json!(["../outside.py:pay"]),
        json!(["own.py:pay"]),
        json!(["own.py:repay"]),
        json!(["own.py"]),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, code)| json!({"id":format!("A{i}"),"from":{"step":"B1"},"code":code}))
    .collect();
    fs::write(&map, json!({"stages":[{"nodes":nodes}]}).to_string()).unwrap();
    let progress = host.call("assemblyProgress", json!({"map":map})).unwrap();
    assert_eq!(progress["steps"], 5);
    assert_eq!(progress["landed"], 2, "{progress}");
    assert_eq!(progress["next"], "A0");
}

#[test]
fn a_new_project_takes_a_module_with_what_it_needs_and_lands_when_its_code_is_in() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no code engine on this machine");
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    // A source: PID control that clamps its output and reports over a UART owned by another step.
    let motor = root.join("motor");
    fs::create_dir_all(motor.join("src")).unwrap();
    fs::create_dir_all(motor.join("docs")).unwrap();
    fs::write(
        motor.join("src/pid.py"),
        "from uart import send\n\n\ndef pid_update(x):\n    send(x)\n    return clamp(x)\n\n\ndef clamp(x):\n    return max(0, x)\n",
    )
    .unwrap();
    fs::write(motor.join("src/uart.py"), "def send(x):\n    return x\n").unwrap();
    fs::write(
        motor.join("docs/arch-map.json"),
        json!({"schema": 2, "project": "motor", "stages": [{"id": "A", "name": "控制", "main": true, "nodes": [
            {"id": "A1", "title": "PID 控制", "what": "按目标算输出", "code": ["src/pid.py:pid_update"]},
            {"id": "A2", "title": "串口上报", "what": "发出去", "code": ["src/uart.py:send"]},
        ]}]})
        .to_string(),
    )
    .unwrap();
    git(&motor, &["init", "-q", "-b", "main"]);
    git(&motor, &["add", "-A"]);
    git(&motor, &["commit", "-qm", "base"]);
    let mut host = Host::start_with(&root, &[("COEVON_CBM", &engine)]);
    host.call("addRepos", json!({"folders": [motor]})).unwrap();

    // A new project, with the PID step reworked.
    let board = root.join("new-board");
    let map = host
        .call("newProject", json!({"folder": board, "name": "新板子"}))
        .unwrap()["map"]
        .as_str()
        .unwrap()
        .to_owned();
    let id = host
        .call(
            "addToProject",
            json!({"map": map, "repo": "motor", "step": "A1"}),
        )
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    host.call(
        "setPlan",
        json!({"map": map, "step": id, "how": "rework", "add": "加积分限幅"}),
    )
    .unwrap();
    let planned: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    let step = &planned["stages"][0]["nodes"][0];
    assert_eq!(step["from"]["source"], "motor");
    assert_eq!(step["from"]["commit"].as_str().unwrap().len(), 40);
    assert_eq!(planned["sources"][0]["name"], "motor");

    // The order lists only what the module takes, names what it needs, and carries the plan.
    host.call("assemblyOrder", json!({"map": map})).unwrap();
    host.until("the order", |h| {
        matches!(
            h.state["assembly"]["state"].as_str(),
            Some("ready" | "failed")
        )
    });
    let order = host.state["assembly"].clone();
    assert_eq!(
        order["revision"],
        archmap_infra::map_edit::revision(Path::new(&map), &fs::read(&map).unwrap()).unwrap()
    );
    let text = order["text"].as_str().unwrap_or_default();
    assert!(text.contains("src/pid.py  pid_update、clamp"), "{order}");
    assert!(text.contains("【依赖】它调用来源里 A2 的函数"), "{text}");
    assert!(text.contains("【要加的】加积分限幅"), "{text}");
    assert!(!text.contains("uart.py  send"), "{text}");
    // What it covers in the new project, so changes outside it can be told apart.
    assert_eq!(order["files"], json!(["src/pid.py"]));
    assert_eq!(order["sourcesChanged"], json!([]));
    // Nothing should change the source while the new project is put together; if something does, it is said at once.
    fs::write(
        motor.join("src/uart.py"),
        "def send(x):\n    return x + 1\n",
    )
    .unwrap();
    host.until("the source changed", |h| {
        h.state["assembly"]["sourcesChanged"]
            == json!([{"name": "motor", "files": ["src/uart.py"]}])
    });

    // Before adding, what a step takes along can be seen (read in the background for another repository).
    let asked = host
        .call("takePreview", json!({"repo": "motor", "step": "A1"}))
        .unwrap();
    assert_eq!(asked["state"], "reading");
    host.until("the preview", |h| {
        h.state["takePreview"]["key"] == "motor|A1" && h.state["takePreview"]["state"] == "ready"
    });
    let preview = host.state["takePreview"].clone();
    let names: Vec<&str> = preview["functions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["pid_update", "clamp"], "{preview}");
    assert_eq!(preview["needs"], json!(["A2"]));
    // A function can be left out: the order neither lists nor counts it, and says to drop calls to it.
    host.call(
        "setPlan",
        json!({"map": map, "step": id, "how": "rework", "add": "加积分限幅", "drop": ["src/pid.py:clamp"]}),
    )
    .unwrap();
    host.call("assemblyOrder", json!({"map": map})).unwrap();
    host.until("the order without clamp", |h| {
        h.state["assembly"]["text"]
            .as_str()
            .is_some_and(|t| t.contains("【不要的】"))
    });
    let text = host.state["assembly"]["text"].as_str().unwrap().to_owned();
    assert!(text.contains("src/pid.py  pid_update\n"), "{text}");
    assert!(text.contains("【不要的】src/pid.py:clamp"), "{text}");

    // The tray: how far it has come, and every change can be undone and done again.
    let progress = host.call("assemblyProgress", json!({"map": map})).unwrap();
    assert_eq!(progress["steps"], 1);
    assert_eq!(progress["landed"], 0);
    assert_eq!(progress["next"], id);
    assert_eq!(progress["canUndo"], true);
    let undone = host.call("assemblyUndo", json!({})).unwrap();
    assert!(undone["undone"].as_str().unwrap().contains("怎么用"));
    let planned: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    assert!(
        planned["stages"][0]["nodes"][0]["plan"]
            .get("drop")
            .is_none()
    );
    host.call("assemblyRedo", json!({})).unwrap();
    let planned: Value = serde_json::from_slice(&fs::read(&map).unwrap()).unwrap();
    assert_eq!(
        planned["stages"][0]["nodes"][0]["plan"]["drop"],
        json!(["src/pid.py:clamp"])
    );

    // Planned until its code is in the new project; landed after.
    host.call("openProject", json!({"map": map})).unwrap();
    assert!(
        host.state["project"]["mapState"]["problems"]
            .as_u64()
            .unwrap()
            > 0
    );
    fs::create_dir_all(board.join("src")).unwrap();
    fs::copy(motor.join("src/pid.py"), board.join("src/pid.py")).unwrap();
    host.call("openProject", json!({"map": map})).unwrap();
    assert_eq!(host.state["project"]["mapState"]["problems"], 0);
    let progress = host.call("assemblyProgress", json!({"map": map})).unwrap();
    assert_eq!(progress["landed"], 1);
    assert_eq!(progress["next"], Value::Null);

    // Adding a module that brings a file another one brings too is said at once, before any order; undo takes it out.
    let again = host
        .call(
            "addToProject",
            json!({"map": map, "repo": "motor", "step": "A1"}),
        )
        .unwrap();
    assert_eq!(
        again["conflicts"],
        json!([{"file": "src/pid.py", "with": id}])
    );
    assert_eq!(again["language"], Value::Null, "both are Python");
    host.call("assemblyUndo", json!({})).unwrap();
    let progress = host.call("assemblyProgress", json!({"map": map})).unwrap();
    assert_eq!(progress["steps"], 1);
}

#[test]
fn native_window_keeps_two_real_worktrees_bound_to_the_selected_task() {
    use archmap_infra::{map_edit, worktree::Worktree};
    use archmap_runtime::run_host::TaskHost;

    let temp = tempfile::tempdir().unwrap();
    let root = dunce(temp.path());
    let map = project(&root);
    let repo = root.join("repo");
    let tasks = root.join("tasks");
    fs::create_dir(&tasks).unwrap();
    let create = |step: &str, path: &str| {
        let work = Worktree::create(&repo, &map, &tasks).unwrap();
        let task = work
            .repo
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        TaskHost::initialize(
            work.clone(),
            serde_json::from_value(json!({
                "task": task,
                "map_revision": map_edit::revision(&map, &fs::read(&map).unwrap()).unwrap(),
                "base": work.base, "branch": work.target,
                "assignments": {"build": {
                    "role": "backend", "provider": "codex", "model": "offline", "effort": "",
                    "steps": [step], "files": [path], "depends_on": [],
                    "reviewer": "audit", "required_tests": [format!("{step}-check")]
                }}
            }))
            .unwrap(),
            serde_json::from_value(json!({"build": {
                "prompt": "Do not invoke a provider in this fixture",
                "reviewer": {"provider": "manual", "model": "", "effort": ""}
            }}))
            .unwrap(),
        )
        .unwrap();
        (task, work.repo)
    };
    let (first, left) = create("A1", "src/a.py");
    let (second, right) = create("A2", "src/b.py");
    assert_ne!(left, right);
    assert_ne!(first, second);
    let head = git(&repo, &["rev-parse", "HEAD"]);
    let trees = git(&repo, &["worktree", "list", "--porcelain"]);
    assert_eq!(
        trees.lines().filter(|l| l.starts_with("worktree ")).count(),
        3
    );
    // The original fixture is written directly, while Git can check a linked worktree
    // out with CRLF. Compare each untouched path to its own on-disk bytes.
    let source_file = repo.join("src/a.py");
    let right_file = right.join("src/a.py");
    let source_before = fs::read(&source_file).unwrap();
    let right_before = fs::read(&right_file).unwrap();
    let left_file = left.join("src/a.py");
    let changed = b"def a():\n    return 17\n";
    assert_ne!(fs::read(&left_file).unwrap(), changed.as_slice());
    fs::write(&left_file, changed).unwrap();
    assert_eq!(fs::read(&left_file).unwrap(), changed.as_slice());
    assert_eq!(fs::read(&right_file).unwrap(), right_before);
    assert_eq!(fs::read(&source_file).unwrap(), source_before);

    let mut host = Host::start(&root);
    host.call("openProject", json!({"map": map})).unwrap();
    let cards = host.state["tasks"]["cards"].as_array().unwrap();
    assert_eq!(cards.len(), 2);
    assert!(cards.iter().any(|card| card["id"] == first));
    assert!(cards.iter().any(|card| card["id"] == second));
    host.call("openTask", json!({"id": first})).unwrap();
    assert_eq!(
        dunce(Path::new(host.state["task"]["path"].as_str().unwrap())),
        left
    );
    host.call("openTask", json!({"id": second})).unwrap();
    assert_eq!(
        dunce(Path::new(host.state["task"]["path"].as_str().unwrap())),
        right
    );
    let request = |host: &mut Host, round: u64, stage: &str, action: &str, expected: &str| {
        host.call(
            "runTask",
            json!({"seen":{"task":second,"attempt":round},
            "run":{"action":action,"stage":stage,"expected":expected}}),
        )
    };
    for (round, stage, action, expected) in [
        (2, "build", "implement", "start"),
        (1, "unknown", "implement", "start"),
        (1, "build", "review", "review"),
        (1, "build", "implement", "review"),
        (1, "unknown", "tests", ""),
    ] {
        let error = request(&mut host, round, stage, action, expected).unwrap_err();
        assert!(!error.is_empty());
    }
    // No system is ruled out as a whole. The sandbox is checked when a stage starts.
    assert!(host.state["task"]["executionBlocked"].is_null());
    assert!(host.state["task"]["running"].is_null());
    assert!(
        !host.state["task"]["log"]
            .to_string()
            .contains("launch_requested")
    );
    request(&mut host, 1, "build", "tests", "").unwrap();
    host.until("second worktree only", |h| {
        h.state["task"]["tests"]["build"][0]["name"] == "A2-check"
    });
    assert_eq!(host.state["task"]["tests"]["build"][0]["hasCommand"], false);
    #[cfg(not(windows))]
    {
        // An independent window can change a test's configuration without
        // changing its task ID or attempt. Reopening that same worktree must
        // not keep displaying the other window's superseded evidence.
        let mut other = Host::start(&root);
        other.call("openProject", json!({"map":map})).unwrap();
        other.call("openTask", json!({"id":second})).unwrap();
        other
            .call(
                "runTask",
                json!({
                    "seen":{"task":second,"attempt":1},
                    "run":{"action":"configureTest","stage":"build","name":"A2-check",
                           "command":{"program":std::env::current_exe().unwrap(),
                                      "args":[],"timeout_seconds":60}}
                }),
            )
            .unwrap();
        other.until("saved test without execution", |h| {
            h.state["task"]["tests"]["build"][0]["hasCommand"] == true
        });
        assert!(other.state["task"]["tests"]["build"][0]["exitCode"].is_null());
        host.call("openTask", json!({"id":second})).unwrap();
        assert_eq!(host.state["task"]["attempt"], 1);
        assert_eq!(host.state["task"]["tests"], json!({}));
        request(&mut host, 1, "build", "tests", "").unwrap();
        host.until("same worktree current test configuration", |h| {
            h.state["task"]["tests"]["build"][0]["hasCommand"] == true
        });
        assert!(host.state["task"]["tests"]["build"][0]["exitCode"].is_null());
        // Git edits do not themselves advance the journal. A refresh must
        // also discard the old readback in that case.
        fs::write(right.join("src/b.py"), b"def b():\n    return 42\n").unwrap();
        host.call("refreshTasks", json!({})).unwrap();
        assert_eq!(host.state["task"]["tests"], json!({}));
    }
    host.call("openTask", json!({"id":first})).unwrap();
    assert_eq!(host.state["task"]["tests"], json!({}));
    host.call("openTask", json!({"id":second})).unwrap();
    // A delayed confirmation from the previous task cannot act on this one.
    assert!(
        host.call(
            "runTask",
            json!({
                "seen": {"task": first, "attempt": 1},
                "run": {"action": "accept", "prepare": true}
            })
        )
        .is_err()
    );
    assert_eq!(host.state["task"]["id"], second);
    assert_eq!(host.state["task"]["receipt"], false);
    assert_eq!(fs::read(&right_file).unwrap(), right_before);
    assert_eq!(fs::read(&source_file).unwrap(), source_before);
    assert_eq!(git(&repo, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&repo, &["worktree", "list", "--porcelain"]), trees);
    assert_eq!(git(&repo, &["status", "--porcelain"]), "");
}
