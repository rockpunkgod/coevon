//! End-to-end contracts. Every managed file, hook and index lives below a
//! disposable directory. No editor, model or external code index is required.
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
};

struct Project {
    tmp: tempfile::TempDir,
    root: PathBuf,
}
impl Project {
    fn new() -> Self {
        // Windows runners can spell TEMP with a short name or different casing.
        // Both the checkout and its private activity directory need the physical path.
        let base = dunce::canonicalize(std::env::temp_dir()).unwrap();
        let tmp = tempfile::tempdir_in(base).unwrap();
        let root = tmp.path().join("示例 shop");
        let p = Self { tmp, root };
        p.set("docs/arch-map.json",&json!({"schema":2,"root":"src","project":"商店","start":"A1","draft":{"by":"code"},
            "stages":[{"id":"A","name":"结账","main":true,"nodes":[
                {"id":"A1","title":"Checkout","code":["app/page.tsx:Checkout","components/Pay.tsx:Pay"]},
                {"id":"A2","title":"订单","code":["api/order.py:order"]}
            ]},{"id":"B","name":"会话","nodes":[{"id":"B1","title":"会话检查","code":["auth.rs"]}]}]}).to_string());
        p.set("src/app/page.tsx","import Pay from '../components/Pay'\nexport default function Checkout() {\n return <Pay />\n}\n");
        p.set(
            "src/components/Pay.tsx",
            "export default function Pay() {\n return fetch('/api/orders', {method:'POST'})\n}\n",
        );
        p.set("src/api/order.py","from fastapi import FastAPI\napp=FastAPI()\n@app.post('/api/orders')\ndef order():\n    return 'ok'\n");
        p.set(
            "src/auth.rs",
            "fn verify() {}\nfn authorize() { verify(); }\n",
        );
        p
    }
    fn set(&self, file: &str, body: &str) {
        let path = self.root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.root.join(file)).unwrap()
    }
    fn json(&self, file: &str) -> Value {
        serde_json::from_str(&self.read(file)).unwrap()
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_coevon"));
        c.args(args)
            .current_dir(&self.root)
            .env("ARCHMAP_ACTIVITY_ROOT", self.tmp.path().join("private"))
            .env_remove("ARCHMAP_TASK_REPO")
            .env_remove("ARCHMAP_TASK_MAP")
            .env("ARCHMAP_LANGUAGE", "zh-CN");
        c
    }
    fn run(&self, args: &[&str], stdin: &str, exit: i32) -> Output {
        let mut c = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let r = c.wait_with_output().unwrap();
        assert_eq!(r.status.code(), Some(exit), "{args:?} {r:?}");
        r
    }
    fn ok(&self, a: &[&str]) -> String {
        String::from_utf8(self.run(a, "", 0).stdout).unwrap()
    }
    fn result(&self, a: &[&str]) -> Value {
        serde_json::from_str(&self.ok(a)).unwrap()
    }
    fn hook(&self, tool: &str, input: Value, allow: bool) {
        let event = json!({"hook_event_name":"PreToolUse","cwd":self.root,"tool_name":tool,"tool_input":input});
        let out = self.run(&["guard"], &event.to_string(), if allow { 0 } else { 2 });
        assert!(out.stdout.is_empty());
        assert_eq!(
            String::from_utf8(out.stderr).unwrap().lines().count(),
            if allow { 0 } else { 2 }
        );
    }
}

#[test]
fn walk_from_the_entry_to_a_single_source_line_with_bounded_output() {
    let p = Project::new();
    let entry = p.ok(&["entry"]);
    assert!(
        entry.contains("start A1") && entry.contains("coevon blast A1"),
        "{entry}"
    );
    let found = p.ok(&["entry", "A1"]);
    assert!(found.contains("src/app/page.tsx:Checkout"), "{found}");
    assert_eq!(found.matches("A1 Checkout").count(), 1, "{found}");
    assert!(found.contains("next: coevon blast A1"));
    let without = p.ok(&["blast", "Pay"]);
    assert!(without.contains("map only") && !without.contains("[ALLOW]"));
    assert!(!p.tmp.path().join("private").exists());
    let first = p.result(&["index"]);
    assert_eq!(first["parsed"], 4);
    assert_eq!(p.result(&["index"])["reused"], 4);
    let page = p.ok(&["blast", "Checkout"]);
    assert!(
        page.contains("def src/app/page.tsx:2-4") && !page.contains("api/order.py:3 POST"),
        "{page}"
    );
    let pay = p.ok(&["blast", "Pay"]);
    assert!(
        pay.contains("in component src/app/page.tsx:3")
            && pay.contains("out http src/api/order.py:3"),
        "{pay}"
    );
    assert_eq!(pay.matches("src/app/page.tsx:3").count(), 1);
    let rust = p.ok(&["blast", "verify"]);
    assert!(
        rust.contains("def src/auth.rs:1-1") && rust.contains("ref? src/auth.rs:2"),
        "{rust}"
    );
    assert!(p
        .ok(&["slice", "src/auth.rs:2-2"])
        .contains("2 fn authorize"));
    for (cmd, args) in [
        ("entry", "A1"),
        ("blast", "Pay"),
        ("slice", "src/app/page.tsx:1-5"),
    ] {
        for budget in [128, 151, 500] {
            let response = p.ok(&[cmd, args, "--budget", &budget.to_string()]);
            assert!(response.len() <= budget, "{response}");
        }
        for budget in ["0", "127", "8193"] {
            p.run(&[cmd, args, "--budget", budget], "", 1);
        }
    }
}

#[test]
fn c_entry_uses_the_named_anchor_and_recovers_a_split_conditional_body() {
    let p = Project::new();
    let mut doc = p.json("docs/arch-map.json");
    doc["stages"][0]["nodes"][0] =
        json!({"id":"A1","title":"prepare","code":["entry.c:tail","entry.c:prepare"]});
    p.set("docs/arch-map.json", &doc.to_string());
    p.set("src/entry.c", "// front matter\nstatic int __init prepare(void)\n{\n#ifdef FEATURE\n    if (x) {\n#else\n    if (0) {\n#endif\n        act();\n    }\n    return 0;\n}\nstatic void tail(void) { finish(); }\n");
    p.ok(&["index"]);
    let view = p.ok(&["blast", "A1"]);
    assert!(
        view.contains("def src/entry.c:2-12 prepare")
            && view.contains("coevon slice src/entry.c:2-12"),
        "{view}"
    );
    assert!(p.ok(&["blast", "tail"]).contains("def src/entry.c:13-13"));
    p.run(&["blast", "if"], "", 1);
}

#[test]
fn a_copied_map_cannot_redirect_discovery_or_an_explicit_repository() {
    let original = Project::new();
    original.set("src/auth.rs", "fn other_checkout() {}\n");
    let p = Project::new();
    let mut doc = p.json("docs/arch-map.json");
    doc["repo"] = json!(original.root);
    p.set("docs/arch-map.json", &doc.to_string());
    let line = p
        .command(&["slice", "src/auth.rs:1"])
        .current_dir(p.root.join("src"))
        .output()
        .unwrap();
    assert!(line.status.success(), "{line:?}");
    assert!(String::from_utf8(line.stdout)
        .unwrap()
        .contains("fn verify()"));
    let cfg = original.result(&[
        "--repo",
        p.root.to_str().unwrap(),
        "mcp-config",
        "--compact",
    ]);
    let args = cfg["mcpServers"]["coevon"]["args"].as_array().unwrap();
    assert!(
        args.contains(&json!(p.root.join("docs").join("arch-map.json"))),
        "{args:?}"
    );
    assert!(args.contains(&json!(p.root)));
}

#[test]
fn late_callers_remain_reachable_and_do_not_shift_when_their_source_changes() {
    let p = Project::new();
    let mut doc = p.json("docs/arch-map.json");
    let sources: Vec<_> = (0..90).map(|n| format!("user_{n:02}.rs")).collect();
    for file in &sources {
        p.set(&format!("src/{file}"), "fn user() { verify(); }\n");
    }
    doc["guideSources"] = json!({"files": sources});
    p.set("docs/arch-map.json", &doc.to_string());
    p.ok(&["index"]);
    let walk = || {
        let mut offset = "0".to_owned();
        let mut rows = Vec::new();
        loop {
            let page = p.ok(&["blast", "verify", "--budget", "500", "--offset", &offset]);
            assert!(page.len() <= 500, "{page}");
            rows.extend(
                page.lines()
                    .filter(|line| {
                        line.starts_with("ref? src/user_") || line.starts_with("? stale")
                    })
                    .map(str::to_owned),
            );
            let Some((_, tail)) = page.split_once("--offset ") else {
                return rows;
            };
            let next = tail.lines().next().unwrap();
            assert!(next.parse::<usize>().unwrap() > offset.parse::<usize>().unwrap());
            offset = next.into();
        }
    };
    let mut expected: Vec<_> = sources
        .iter()
        .map(|file| format!("ref? src/{file}:1 verify"))
        .collect();
    assert_eq!(walk(), expected);
    p.set("src/user_77.rs", "fn user() {}\n");
    expected[77] = "? stale | coevon index".into();
    assert_eq!(walk(), expected);
    assert!(!p.ok(&["blast", "verify"]).contains("stale"));
}

#[test]
fn a_changed_endpoint_loses_its_indexed_position_and_permission_badge() {
    let p = Project::new();
    p.ok(&[
        "init",
        "--agents",
        "--client",
        "codex",
        "--allow",
        "file:app/page.tsx",
    ]);
    let before = p.ok(&["blast", "Pay"]);
    let locked = before.find("[LOCK] out http").unwrap();
    let allowed = before
        .find("[ALLOW] in component src/app/page.tsx:3")
        .unwrap();
    assert!(locked < allowed, "{before}");
    p.set(
        "src/app/page.tsx",
        "export default function Checkout() { return null; }\n",
    );
    let after = p.ok(&["blast", "Pay"]);
    assert!(
        after.contains("? stale") && after.contains("[LOCK] out http"),
        "{after}"
    );
    assert!(
        !after.contains("src/app/page.tsx:3") && !after.contains("[ALLOW] in component"),
        "{after}"
    );
}

#[test]
fn repeated_definitions_require_a_file_and_can_be_paged() {
    let p = Project::new();
    let mut doc = p.json("docs/arch-map.json");
    let sources: Vec<_> = (0..9).map(|n| format!("worker_{n}.rs")).collect();
    for file in &sources {
        p.set(&format!("src/{file}"), "pub fn verify() {}\n");
    }
    doc["guideSources"] = json!({"files":sources});
    p.set("docs/arch-map.json", &doc.to_string());
    p.ok(&["index"]);
    let mut offset = "0".to_string();
    let mut defs = vec![];
    loop {
        let page = p.ok(&["blast", "verify", "--budget", "128", "--offset", &offset]);
        assert!(
            page.len() <= 128 && page.contains("multiple defs"),
            "{page}"
        );
        defs.extend(
            page.lines()
                .filter(|l| l.starts_with("def "))
                .map(str::to_string),
        );
        let Some((_, tail)) = page.split_once("--offset ") else {
            break;
        };
        let next = tail.lines().next().unwrap();
        assert!(next.parse::<usize>().unwrap() > offset.parse::<usize>().unwrap());
        offset = next.to_owned();
    }
    defs.sort();
    defs.dedup();
    assert_eq!(defs.len(), 10, "{defs:?}");
    let one = p.ok(&["blast", "src/worker_4.rs:verify"]);
    assert!(
        one.contains("def src/worker_4.rs:1-1")
            && !one.contains("multiple defs")
            && !one.contains("ref? src/auth.rs"),
        "{one}"
    );
}

#[test]
fn precise_web_links_survive_many_unrelated_components_with_the_same_name() {
    let p = Project::new();
    let mut doc = p.json("docs/arch-map.json");
    let mut files = vec![];
    for i in 0..68 {
        let module = format!("other/{i}.tsx");
        p.set(
            &format!("src/{module}"),
            "export function Pay() { return null }\nexport function Page() { return <Pay/> }\n",
        );
        files.push(module);
    }
    doc["guideSources"] = json!({"files":files});
    p.set("docs/arch-map.json", &doc.to_string());
    p.ok(&["index"]);
    let list = p.ok(&["blast", "Pay"]);
    assert!(list.contains("69 indexed"), "{list}");
    let last = p.ok(&["blast", "Pay", "--offset", "68", "--budget", "128"]);
    assert!(
        last.contains("def src/other/9.tsx") && !last.contains("--offset"),
        "{last}"
    );
    p.run(&["blast", "Pay", "--offset", "69"], "", 1);
    p.set("src/other/9.tsx", "export function Removed() {}\n");
    let stale = p.ok(&["blast", "Pay", "--offset", "68"]);
    assert!(
        stale.contains("stale") && !stale.contains("def src/other/9.tsx"),
        "{stale}"
    );
    let view = p.ok(&["blast", "src/components/Pay.tsx:Pay"]);
    assert!(
        view.contains("in component src/app/page.tsx:3")
            && view.contains("out http src/api/order.py:3")
            && !view.contains("src/other/"),
        "{view}"
    );
}

#[test]
fn slice_accepts_literal_tracked_names_missing_from_a_draft() {
    let p = Project::new();
    let file = "src/new[1].rs";
    p.set(file, "fn newly_added() {}\n");
    p.set("src/new1.rs", "fn untracked() {}\n");
    for args in [
        &["init", "-q"][..],
        &["--literal-pathspecs", "add", "--", file],
    ] {
        assert!(Command::new("git")
            .current_dir(&p.root)
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    assert!(p
        .ok(&["slice", "src/new[1].rs:1"])
        .contains("fn newly_added"));
    p.run(&["slice", "src/new1.rs:1"], "", 1);
}

#[test]
fn stale_hints_do_not_serve_old_content_and_only_changed_files_are_reparsed() {
    let p = Project::new();
    p.ok(&["index"]);
    let file = p.root.join("src/auth.rs");
    let time = file.metadata().unwrap().modified().unwrap();
    p.set(
        "src/auth.rs",
        "fn logout() {}\nfn authorize() { logout(); }\n",
    );
    fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(time)
        .unwrap();
    let err = p.run(&["blast", "verify"], "", 1);
    assert!(String::from_utf8(err.stderr)
        .unwrap()
        .contains("coevon index"));
    let update = p.result(&["index"]);
    assert_eq!(update["parsed"], 1);
    assert_eq!(update["reused"], 3);
    assert!(p.ok(&["blast", "logout"]).contains("src/auth.rs:1"));
    fs::remove_file(&file).unwrap();
    assert_eq!(p.result(&["index"])["removed"], 1);
    p.run(&["blast", "logout"], "", 1);
    p.set("docs/arch-map.json", &(p.read("docs/arch-map.json") + "\n"));
    let stale = p.ok(&["blast", "Pay"]);
    assert!(
        stale.contains("stale") && !stale.contains("def "),
        "{stale}"
    );
}

#[test]
fn source_pagination_preserves_long_utf8_and_rejects_paths_outside_the_map() {
    let p = Project::new();
    let line = "行🙂代码".repeat(24);
    p.set("src/auth.rs", &format!("unused\r\n{line}\r\nend\n"));
    let mut cursor = 0;
    let mut seen = String::new();
    for _ in 0..16 {
        let reply = p.ok(&[
            "slice",
            "src/auth.rs:2",
            "--budget",
            "128",
            "--offset",
            &cursor.to_string(),
        ]);
        assert!(reply.len() <= 128, "{reply}");
        seen.push_str(
            reply
                .lines()
                .nth(1)
                .unwrap()
                .split_once(' ')
                .unwrap()
                .1
                .trim_end_matches('…'),
        );
        let Some(tail) = reply.lines().last().unwrap().strip_prefix("--offset ") else {
            break;
        };
        let next = tail.parse::<usize>().unwrap();
        assert!(next > cursor);
        cursor = next;
    }
    assert_eq!(seen, line);
    p.set("src/auth.rs", &"\n".repeat(500));
    let blank = p.ok(&["slice", "src/auth.rs:1-500", "--budget", "128"]);
    assert!(blank.len() <= 128 && blank.contains("--offset"), "{blank}");
    p.set("src/hidden.rs", "not mapped");
    p.set("private.rs", "private");
    for path in [
        "src/auth.rs:0",
        "src/auth.rs:2-1",
        "src/auth.rs:501",
        "src/../private.rs:1",
        "private.rs:1",
        "src/.env:1",
        "src/auth.rs:secret:1",
        "src/hidden.rs:1",
        "../secret.rs:1",
        "C:\\src\\auth.rs:1",
    ] {
        p.run(&["slice", path], "", 1);
    }
    p.set("src/auth.rs", "text\0binary");
    p.run(&["slice", "src/auth.rs:1"], "", 1);
    let _ = fs::remove_file(p.root.join("src/auth.rs"));
    fs::hard_link(p.root.join("private.rs"), p.root.join("src/auth.rs")).unwrap();
    p.run(&["slice", "src/auth.rs:1"], "", 1);
}

const ENABLE: &[&str] = &[
    "init",
    "--agents",
    "--client",
    "codex,claude",
    "--allow",
    "file:components/Pay.tsx",
];

#[test]
fn preview_before_the_first_map_honors_client_choices_and_writes_nothing() {
    let p = Project::new();
    let map = p.root.join("docs/arch-map.json");
    fs::remove_file(&map).unwrap();
    let report = p.result(&[
        "init",
        "--agents",
        "--client",
        "claude",
        "--mcp",
        "claude",
        "--preview",
    ]);
    assert_eq!(report["changed"], false);
    assert_eq!(report["clients"], json!(["claude"]));
    let paths: Vec<PathBuf> = serde_json::from_value(report["paths"].clone()).unwrap();
    assert!(paths.contains(&map));
    assert!(paths.contains(&p.root.join("CLAUDE.md")));
    assert!(paths.contains(&p.root.join(".mcp.json")));
    assert!(!paths.contains(&p.root.join("AGENTS.md")));
    assert!(!paths.iter().any(|path| path.exists()));
    p.run(&["init", "--agents", "--mcp", "windsurf"], "", 1);
    assert!(!map.exists());
    assert!(!p.tmp.path().join("private").exists());
}

#[test]
fn project_setup_is_explicit_reversible_and_preserves_existing_hooks() {
    let p = Project::new();
    let original = "\u{feff}# Local instructions\r\nAlways run tests";
    p.set("AGENTS.md", original);
    let user_hook =
        json!({"matcher":"Read","hooks":[{"type":"command","command":"do-not-run-me"}]});
    p.set(
        ".claude/settings.local.json",
        &json!({"userFlag":"keep","hooks":{"PreToolUse":[user_hook]}}).to_string(),
    );
    let preview = p.result(&[ENABLE, &["--preview"]].concat());
    assert_eq!(preview["changed"], false);
    assert!(!p.root.join("CLAUDE.md").exists());
    assert!(!p.tmp.path().join("private").exists());
    assert_eq!(p.read("AGENTS.md"), original);
    let first = p.result(ENABLE);
    assert_eq!(first["changed"], true);
    assert_eq!(first["allowed"], json!(["src/components/Pay.tsx"]));
    let rule = p.read("AGENTS.md");
    assert!(
        rule.starts_with(original)
            && rule.contains("coevon entry")
            && rule.contains("coevon blast")
            && rule.contains("coevon slice")
    );
    assert!((15..=20).contains(&p.read("CLAUDE.md").lines().count()));
    assert!(!rule.contains(p.root.to_str().unwrap()));
    assert_eq!(
        p.json(".claude/settings.local.json")["hooks"]["PreToolUse"][0],
        user_hook
    );
    assert_eq!(p.result(ENABLE)["changed"], false);
    assert_eq!(p.read("AGENTS.md"), rule);
    let report = p.ok(&["blast", "Pay"]);
    assert!(
        report.contains("[ALLOW] def") && report.contains("[LOCK] in component"),
        "{report}"
    );
    let listing = p.result(&["connect"]);
    assert_eq!(listing["scope"]["files"], first["allowed"]);
    assert_eq!(listing["clients"].as_array().unwrap().len(), 4);
    p.hook(
        "Write",
        json!({"file_path":p.root.join("src/components/Pay.tsx")}),
        true,
    );
    p.hook("Edit", json!({"file_path":"src/app/page.tsx"}), false);
    p.hook(
        "NotebookEdit",
        json!({"notebook_path":"../elsewhere.ipynb"}),
        false,
    );
    p.hook("Bash", json!({}), false);
    let patch = |extra: &str| json!({"command":format!("*** Begin Patch\n*** Update File: src/components/Pay.tsx\n@@\n-a\n+b\n{extra}*** End Patch")});
    p.hook("apply_patch", patch(""), true);
    p.hook("apply_patch", patch("*** End of File\n"), true);
    p.hook(
        "apply_patch",
        patch("*** End of File\n*** Update File: src/auth.rs\n@@\n-a\n+b\n"),
        false,
    );
    p.hook(
        "apply_patch",
        patch("*** Update File: src/auth.rs\n@@\n-a\n+b\n"),
        false,
    );
    p.hook("apply_patch", patch("*** Move to: src/other.tsx\n"), false);
    p.hook(
        "apply_patch",
        patch("*** Delete File: src/other.tsx\n"),
        false,
    );
    p.hook(
        "apply_patch",
        json!({"command":"*** Begin Patch\n*** Update File: src/components/Pay.tsx\n"}),
        false,
    );
    p.hook(
        "Edit",
        json!({"file_path":"src/app/../components/Pay.tsx"}),
        false,
    );
    let bad = p.run(&["guard"], "not json", 2);
    assert!(bad.stdout.is_empty());
    assert_eq!(String::from_utf8(bad.stderr).unwrap().lines().count(), 2);
    p.set("docs/arch-map.json", &(p.read("docs/arch-map.json") + "\n"));
    p.hook("Edit", json!({"file_path":"src/components/Pay.tsx"}), false);
    assert!(!p.ok(&["blast", "Pay"]).contains("[ALLOW]"));
    p.run(
        &[ENABLE, &["--expected", first["revision"].as_str().unwrap()]].concat(),
        "",
        1,
    );
    p.ok(&["init", "--agents", "--unprotect"]);
    assert!(!p.root.join(".codex/hooks.json").exists());
    assert_eq!(
        p.json(".claude/settings.local.json"),
        json!({"userFlag":"keep","hooks":{"PreToolUse":[user_hook]}})
    );
    assert_eq!(p.read("AGENTS.md"), rule);
    p.set("AGENTS.md", &format!("{rule}\r\nMy new instructions"));
    p.ok(&["init", "--agents", "--remove"]);
    assert_eq!(
        p.read("AGENTS.md"),
        format!("{original}\r\nMy new instructions")
    );
    assert!(!p.root.join("CLAUDE.md").exists());
    assert!(!p.root.join(".coevon/local/cli.json").exists());
    assert_eq!(
        p.result(&["init", "--agents", "--remove"])["changed"],
        false
    );
}

#[test]
fn a_new_ambiguous_handler_invalidates_links_without_reparsing_the_caller() {
    let p = Project::new();
    p.ok(&["index"]);
    assert!(p
        .ok(&["blast", "Pay"])
        .contains("out http src/api/order.py:3"));
    p.set(
        "src/api/other.py",
        &p.read("src/api/order.py").replace("order():", "other():"),
    );
    let mut doc = p.json("docs/arch-map.json");
    doc["guideSources"] = json!({"files":["api/other.py"]});
    p.set("docs/arch-map.json", &doc.to_string());
    let stats = p.result(&["index"]);
    assert_eq!(stats["reused"], 4);
    assert_eq!(stats["parsed"], 1);
    let reply = p.ok(&["blast", "Pay"]);
    assert!(!reply.contains("out http"), "{reply}");
    p.set(
        "src/api/other.py",
        &p.read("src/api/other.py")
            .replace("/api/orders", "/api/new"),
    );
    let stats = p.result(&["index"]);
    assert_eq!(stats["reused"], 4);
    assert!(p
        .ok(&["blast", "Pay"])
        .contains("out http src/api/order.py:3"));
}

#[test]
fn config_conflicts_never_write_a_partial_setup() {
    let p = Project::new();
    for wrong in ["[]", "not json", r#"{"hooks":{"PreToolUse":"mine"}}"#] {
        p.set(".codex/hooks.json", wrong);
        p.run(ENABLE, "", 1);
        assert_eq!(p.read(".codex/hooks.json"), wrong);
        assert!(!p.root.join("AGENTS.md").exists());
        assert!(!p.root.join("CLAUDE.md").exists());
        assert!(!p.root.join(".coevon/local/cli.json").exists());
    }
    p.set(".codex/hooks.json", "{}");
    p.set(
        "AGENTS.md",
        "<!-- coevon:begin append --> changed \n<!-- coevon:end -->",
    );
    p.run(ENABLE, "", 1);
    assert_eq!(p.read(".codex/hooks.json"), "{}");
    p.set("AGENTS.md", "ok");
    p.run(
        &[
            "init", "--agents", "--client", "cursor", "--allow", "stage:B",
        ],
        "",
        1,
    );
    assert_eq!(p.read("AGENTS.md"), "ok");
    p.command(ENABLE)
        .env("ARCHMAP_TASK_REPO", &p.root)
        .output()
        .map(|r| assert!(!r.status.success()))
        .unwrap();
    assert_eq!(p.read("AGENTS.md"), "ok");
}

#[test]
fn removing_project_hooks_preserves_a_repurposed_user_file() {
    let p = Project::new();
    p.ok(ENABLE);
    let replacement = "{\r\n  \"hooks\": {\"PreToolUse\": []}\r\n}\r\n";
    p.set(".codex/hooks.json", replacement);
    p.ok(&["init", "--agents", "--remove"]);
    assert_eq!(p.read(".codex/hooks.json"), replacement);
    assert!(!p.root.join(".claude/settings.local.json").exists());
    p.run(&["guard", "--file", "src/components/Pay.tsx"], "", 2);
}

#[test]
fn a_blocked_edit_is_explained_in_the_persons_language() {
    let p = Project::new();
    for (code, heading) in [
        ("zh-CN", "已拦截，未授权此次编辑"),
        ("en", "Blocked. This edit is not allowed."),
    ] {
        let out = p
            .command(&["guard", "--file", "src/components/Pay.tsx"])
            .env("ARCHMAP_LANGUAGE", code)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        let said = String::from_utf8(out.stderr).unwrap();
        assert_eq!(said.lines().next(), Some(heading), "{said}");
    }
}

#[test]
fn guard_and_blast_reject_an_unreadable_or_linked_selection() {
    let p = Project::new();
    let setup = p.result(ENABLE);
    let selection = setup["paths"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .map(PathBuf::from)
        .find(|f| f.ends_with("selection.json"))
        .unwrap();
    let file = "src/components/Pay.tsx";
    let alias = p.tmp.path().join("alias");
    fs::hard_link(&selection, &alias).unwrap();
    p.run(&["guard", "--file", file], "", 2);
    assert!(!p.ok(&["blast", "Pay"]).contains("[ALLOW]"));
    fs::remove_file(alias).unwrap();
    p.run(&["guard", "--file", file], "", 0);
    let mut bytes = fs::read(&selection).unwrap();
    bytes.resize(4 * 1024 * 1024 + 1, b' ');
    fs::write(&selection, bytes).unwrap();
    p.run(&["guard", "--file", file], "", 2);
    assert!(p.ok(&["blast", "Pay"]).contains("scope invalid"));
}

#[test]
fn shared_files_need_every_group_and_hard_links_never_become_editable() {
    let p = Project::new();
    let mut doc = p.json("docs/arch-map.json");
    doc["stages"][0]["nodes"][0]["code"]
        .as_array_mut()
        .unwrap()
        .push(json!("auth.rs"));
    p.set("docs/arch-map.json", &doc.to_string());
    p.run(
        &[
            "init", "--agents", "--client", "codex", "--allow", "stage:B",
        ],
        "",
        1,
    );
    p.ok(&[
        "init", "--agents", "--client", "codex", "--allow", "stage:A", "--allow", "stage:B",
    ]);
    p.hook("apply_patch",json!({"command":"*** Begin Patch\n*** Update File: src/auth.rs\n@@\n-x\n+y\n*** End Patch"}),true);
    fs::hard_link(p.root.join("src/auth.rs"), p.root.join("outside.rs")).unwrap();
    p.run(&["guard", "--file", "src/auth.rs"], "", 2);
    assert!(!p.ok(&["blast", "B1"]).contains("[ALLOW]"));
}

#[test]
fn a_project_mcp_install_preserves_toml_and_never_overwrites_an_existing_server() {
    let p = Project::new();
    let args = [
        "init",
        "--agents",
        "--client",
        "codex",
        "--mcp",
        "codex,claude,cursor",
    ];
    let original = "# user comment\n[other]\ncount=1\n";
    p.set(".codex/config.toml", original);
    let conflict = r#"{"mcpServers":{"coevon":{"command":"different"}}}"#;
    p.set(".cursor/mcp.json", conflict);
    p.run(&args, "", 1);
    assert_eq!(p.read(".codex/config.toml"), original);
    assert_eq!(p.read(".cursor/mcp.json"), conflict);
    assert!(!p.root.join(".mcp.json").exists());
    p.set(".cursor/mcp.json", r#"{"other":1}"#);
    assert_eq!(p.result(&args)["changed"], true);
    assert_eq!(p.result(&args)["changed"], false);
    assert!(p.read(".codex/config.toml").starts_with(original));
    assert!(p.read(".codex/config.toml").contains("--compact"));
    assert_eq!(p.json(".cursor/mcp.json")["other"], 1);
    for name in [".mcp.json", ".cursor/mcp.json"] {
        let doc = p.json(name);
        let args = doc["mcpServers"]["coevon"]["args"].as_array().unwrap();
        assert!(args.contains(&json!("--compact")) && args.contains(&json!("--read-only")));
    }
}

#[test]
fn compact_mcp_only_accepts_the_two_bounded_read_tools() {
    let p = Project::new();
    let messages = [
        ("initialize", json!({})),
        ("tools/list", json!({})),
        (
            "tools/call",
            json!({"name":"coevon_query","arguments":{"op":"entry","budget":128}}),
        ),
        (
            "tools/call",
            json!({"name":"coevon_query","arguments":{"op":"slice","target":"src/auth.rs:2-2"}}),
        ),
        ("tools/call", json!({"name":"coevon_check","arguments":{}})),
        (
            "tools/call",
            json!({"name":"claim","arguments":{"steps":["B1"]}}),
        ),
        (
            "tools/call",
            json!({"name":"where","arguments":{"ids":["A1"]}}),
        ),
        (
            "tools/call",
            json!({"name":"coevon_query","arguments":{"op":"blast","target":"Pay","repo":".."}}),
        ),
        (
            "tools/call",
            json!({"name":"coevon_query","arguments":{"op":"check"}}),
        ),
        (
            "tools/call",
            json!({"name":"coevon_check","arguments":{"target":"B1"}}),
        ),
        (
            "tools/call",
            json!({"name":"coevon_query","arguments":{"op":"entry","budget":999999}}),
        ),
    ];
    let input = messages
        .iter()
        .enumerate()
        .map(|(i, (method, params))| {
            format!(
                "{}\n",
                json!({"jsonrpc":"2.0","id":i,"method":method,"params":params})
            )
        })
        .collect::<String>();
    let out = p.run(&["mcp", "--compact"], &input, 0);
    let lines: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), messages.len());
    let tools = lines[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0]["name"], "coevon_query");
    assert_eq!(tools[1]["name"], "coevon_check");
    let text = |i: usize| lines[i]["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(text(2), p.ok(&["entry", "--budget", "128"]).trim_end());
    assert!(text(3).contains("fn authorize"));
    assert!(text(4).starts_with("# static"));
    for i in [5, 6] {
        assert_eq!(lines[i]["error"]["code"], -32602);
    }
    for row in &lines[7..] {
        assert_eq!(row["result"]["isError"], true);
    }
    assert!(!p.tmp.path().join("private").exists());
    let config = p.result(&["mcp-config", "--compact"]);
    let args = config["mcpServers"]["coevon"]["args"].as_array().unwrap();
    assert!(args.contains(&json!("--compact")) && args.contains(&json!("--read-only")));
}
