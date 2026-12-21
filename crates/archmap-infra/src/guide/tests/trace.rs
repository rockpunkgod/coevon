use super::*;

#[test]
fn stack_frames_keep_their_order_and_never_echo_messages_or_guess_by_filename() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(dir.path()).unwrap();
    let src = repo.join("project");
    fs::create_dir_all(src.join("sub dir")).unwrap();
    fs::write(src.join("sub dir/Home.cs"), "line one\nline two\n").unwrap();
    fs::write(src.join("pages.ts"), "let text = 'private text';\n").unwrap();
    fs::write(src.join("run.py"), "test()\n").unwrap();
    fs::write(src.join("unlisted.py"), "test()\n").unwrap();
    fs::write(repo.join("run.py"), "different file").unwrap();
    let doc = serde_json::from_value(json!({"guideSources":{"files":["run.py"]},
    "stages":[{"id":"A","nodes":[
        {"id":"A1","title":"App","code":["sub dir/Home.cs:Home","pages.ts","missing.rs"]},
        {"id":"A2","title":"Other","code":["pages.ts:go"]}
    ]}]}))
    .unwrap();
    let trace = format!(
        "System.Exception: private text\n at A.Show() in {}:line 2\r\n\
         at Go (project/pages.ts:1:0)\rFile \"run.py\", line 1, in go\r\
         sub dir/Home.cs(1,3): error CS0000\n--> missing.rs:99:1\n\
         thread 'test' panicked at pages.ts:7:1:\n\
         at {}\n{}:1\n../run.py:1\nproject/../run.py:1\n\
         unlisted.py:1\nHome.cs:1\nunknown.js:23:1\npages.ts:0\n\
         at other (/other/pages.ts:1:1)\nhttps://example.org/run.py:1\n\
         at Go (pages.ts:1:8)\nfile.cs:4294967296:3",
        src.join("sub dir/Home.cs").display(),
        format_args!(
            "{}:1:4",
            url::Url::from_file_path(src.join("pages.ts")).unwrap()
        ),
        repo.join("run.py").display()
    );
    let ws = Workspace { repo, source: src };
    let out = locate_error(&doc, &ws, &trace).unwrap();
    let places: Vec<_> = out["locations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| json!([l["file"], l["line"], l["state"]]))
        .collect();
    assert_eq!(
        places,
        vec![
            json!(["project/sub dir/Home.cs", 2, "found"]),
            json!(["project/pages.ts", 1, "found"]),
            json!(["project/run.py", 1, "found"]),
            json!(["project/sub dir/Home.cs", 1, "found"]),
            json!(["project/missing.rs", 99, "unavailable"]),
            json!(["project/pages.ts", 7, "outOfRange"]),
        ]
    );
    assert_eq!(out["locations"][1]["steps"], json!(["A1", "A2"]));
    assert_eq!(out["locations"][2]["steps"], json!([]));
    assert_eq!(out["truncated"], false);
    assert!(!out.to_string().contains("private"));
    assert!(!out.to_string().contains("System.Exception"));
}

#[test]
fn trace_reads_tracked_sources_only_inside_the_bound_folder_and_limits_work() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(dir.path()).unwrap();
    let source = repo.join("shop");
    fs::create_dir(&source).unwrap();
    crate::git::run(&repo, &["init", "-q"]).unwrap();
    fs::write(source.join("file.rs"), "a\n".repeat(70)).unwrap();
    fs::write(source.join("untracked.rs"), "a\n").unwrap();
    fs::write(repo.join("outside.rs"), "b\n").unwrap();
    crate::git::run(&repo, &["add", "shop/file.rs", "outside.rs"]).unwrap();
    let doc = serde_json::from_value(json!({"stages":[]})).unwrap();
    let ws = Workspace { repo, source };
    let mut text = String::from("untracked.rs:1\noutside.rs:1\n./file.rs:1\n");
    for i in 1..=65 {
        text.push_str(&format!("at shop/file.rs:{i}:4\n"));
    }
    let out = locate_error(&doc, &ws, &text).unwrap();
    assert_eq!(out["locations"].as_array().unwrap().len(), 64);
    assert_eq!(out["truncated"], true);
    assert_eq!(out["locations"][63]["line"], 64);
    assert_eq!(out["locations"][0]["file"], "shop/file.rs");
    assert!(locate_error(&doc, &ws, &"a".repeat(TRACE_BYTES + 1)).is_err());
    assert_eq!(
        locate_error(&doc, &ws, "no frames").unwrap()["locations"],
        json!([])
    );
}
