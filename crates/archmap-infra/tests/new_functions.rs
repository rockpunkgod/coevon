use archmap_core::MapDocument;
use archmap_infra::{change_diff, Workspace};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

fn git(repo: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "user.name=Fixture"])
        .args(["-c", "user.email=fixture@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn names(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// The desktop classifies exactly this list. RC2 once showed each function twice because the
/// readable `file: name` report was mixed in; the two lists must stay separate at the source.
#[test]
fn each_new_function_has_one_reference_that_classification_accepts() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    fs::create_dir(repo.join("src")).unwrap();
    let map = repo.join("arch-map.json");
    let raw = json!({"schema":2,"project":"fixture","root":".","stages":[
        {"id":"A","main":true,"name":"Order","nodes":[{"id":"A1","title":"Base","code":["src/ops.py:base"]}]}
    ]});
    fs::write(&map, raw.to_string()).unwrap();
    fs::write(repo.join("src/ops.py"), "def base():\n    return 1\n").unwrap();
    fs::write(repo.join("src/lib.rs"), "pub struct Cart;\n").unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "base"]);

    fs::write(
        repo.join("src/ops.py"),
        "def base():\n    return 1\n\ndef include_order():\n    return 2\n\ndef unrelated():\n    return 3\n",
    )
    .unwrap();
    fs::write(
        repo.join("src/lib.rs"),
        "pub struct Cart;\nimpl Cart {\n    pub fn total(&self) -> u32 {\n        4\n    }\n}\n",
    )
    .unwrap();

    let doc: MapDocument = serde_json::from_value(raw).unwrap();
    let workspace = Workspace {
        repo: repo.clone(),
        source: repo,
    };
    let result = change_diff::difference(&map, &workspace, &doc, Some("HEAD")).unwrap();
    let functions = names(&result["new_functions"]);
    assert_eq!(
        functions,
        [
            "src/lib.rs:Cart.total",
            "src/ops.py:include_order",
            "src/ops.py:unrelated",
        ]
    );
    // The separate readable report keeps its own spelling and never joins the list above.
    let readable = names(&result["unmapped_functions"]);
    assert!(
        readable.iter().any(|row| row.contains(": ")),
        "{readable:?}"
    );
    assert!(functions.iter().all(|row| !readable.contains(row)));
}
#[test]
fn batched_diff_keeps_path_scoped_hunks_and_the_rename_source() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    let repo = dunce::canonicalize(repo).unwrap();
    let map = repo.join("arch-map.json");
    let renamed = if cfg!(windows) {
        "新 [module] name.py"
    } else {
        "新 [module]\t\"line\nname.py"
    };
    let raw = json!({"schema":2,"project":"batch","root":"src","stages":[
        {"id":"A","main":true,"name":"Batch","nodes":[
            {"id":"A1","title":"Renamed","code":[format!("{renamed}:existing")]},
            {"id":"A2","title":"Delete","code":["gone.py"]},
            {"id":"A3","title":"Untouched range","code":["edit.py:first"]},
            {"id":"A4","title":"Changed range","code":["edit.py:last"]},
            {"id":"A5","title":"Binary range","code":["binary.py:existing"]}
        ]}
    ]});
    fs::write(&map, raw.to_string()).unwrap();
    let existing = "def existing():\n    data = [1, 2, 3, 4, 5]\n    return sum(data)\n";
    fs::write(repo.join("src/old.py"), existing).unwrap();
    fs::write(repo.join("src/binary.py"), existing).unwrap();
    fs::write(repo.join("src/gone.py"), "# removed\n").unwrap();
    fs::write(
        repo.join("src/edit.py"),
        "def first():\n    return 1\n\ndef last():\n    return 1\n",
    )
    .unwrap();
    fs::write(repo.join(".gitattributes"), "src/binary.py -diff\n").unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "base"]);
    git(&repo, &["config", "diff.noprefix", "true"]);
    git(&repo, &["config", "diff.mnemonicPrefix", "true"]);
    git(&repo, &["config", "color.ui", "always"]);
    git(&repo, &["config", "diff.suppressBlankEmpty", "true"]);
    let dest = format!("src/{renamed}");
    git(&repo, &["mv", "src/old.py", &dest]);
    fs::write(
        repo.join(&dest),
        format!("{existing}\ndef added():\n    pass\n"),
    )
    .unwrap();
    fs::write(
        repo.join("src/binary.py"),
        format!("{existing}\ndef invisible():\n    pass\n"),
    )
    .unwrap();
    fs::write(
        repo.join("src/edit.py"),
        "def first():\n    return 1\n\ndef last():\n    return 2\n",
    )
    .unwrap();
    fs::remove_file(repo.join("src/gone.py")).unwrap();
    fs::write(repo.join("src/staged.py"), "def staged():\n    pass\n").unwrap();
    git(&repo, &["add", "src/staged.py"]);
    fs::write(
        repo.join("src/untracked.py"),
        "def untracked():\n    pass\n",
    )
    .unwrap();

    let doc: MapDocument = serde_json::from_value(raw).unwrap();
    let ws = Workspace::bind(&map, &doc, Some(&repo)).unwrap();
    let result = change_diff::difference(&map, &ws, &doc, None).unwrap();
    assert_eq!(names(&result["touched"]), ["A1", "A2", "A4"]);
    assert_eq!(
        names(&result["new_functions"]),
        [
            "staged.py:staged".to_string(),
            "untracked.py:untracked".to_string(),
            format!("{renamed}:added"),
        ]
    );
    assert!(!names(&result["files"]).contains(&"src/old.py".to_string()));
    let work = archmap_infra::worktree::Worktree {
        main: repo.clone(),
        original_map: map.clone(),
        repo,
        map,
        base: "HEAD".into(),
        branch: "task".into(),
        target: "main".into(),
    };
    assert_eq!(
        change_diff::touched_steps(&work)
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        names(&result["touched"])
    );
}

#[test]
fn gitlink_replaced_by_source_has_no_baseline_functions() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    let map = repo.join("arch-map.json");
    let raw = json!({"schema":2,"project":"fixture","root":".","stages":[
        {"id":"A","main":true,"name":"Stage","nodes":[
            {"id":"A1","title":"Plugin","code":["plugin.py:mapped"]}
        ]}
    ]});
    fs::write(&map, raw.to_string()).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "seed"]);
    let commit = archmap_infra::git::text(&repo, &["rev-parse", "HEAD"]).unwrap();
    git(
        &repo,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            "160000",
            &commit,
            "plugin.py",
        ],
    );
    git(&repo, &["commit", "-qm", "baseline gitlink"]);
    fs::write(
        repo.join("plugin.py"),
        "def mapped():\n    pass\n\ndef added():\n    pass\n",
    )
    .unwrap();
    git(&repo, &["add", "plugin.py"]);

    let doc: MapDocument = serde_json::from_value(raw).unwrap();
    let ws = Workspace::bind(&map, &doc, Some(&repo)).unwrap();
    let result = change_diff::difference(&map, &ws, &doc, None).unwrap();
    assert_eq!(names(&result["files"]), ["plugin.py"]);
    assert_eq!(names(&result["touched"]), ["A1"]);
    assert_eq!(names(&result["new_functions"]), ["plugin.py:added"]);
}

#[test]
fn fallback_keeps_nested_scopes_and_shared_owners() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    let map = repo.join("arch-map.json");
    let raw = json!({"schema":2,"project":"fixture","root":".","stages":[
        {"id":"A","main":true,"name":"Stage","nodes":[
            {"id":"A1","title":"First","code":["main.kt:Engine.run"]},
            {"id":"A2","title":"Second","code":["main.kt:Engine.run"]}
        ]}
    ]});
    fs::write(&map, raw.to_string()).unwrap();
    let source = repo.join("main.kt");
    fs::write(
        &source,
        "class Engine {\n    fun run() {\n    }\n}\nfun existing() {}\n",
    )
    .unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "baseline"]);
    fs::write(&source, "class Engine {\n    fun run() {\n        fun local() {}\n    }\n    fun next() {}\n}\nfun existing() {}\nfun after() {}\n").unwrap();

    let doc: MapDocument = serde_json::from_value(raw).unwrap();
    let ws = Workspace::bind(&map, &doc, Some(&repo)).unwrap();
    let result = change_diff::difference(&map, &ws, &doc, None).unwrap();
    assert_eq!(names(&result["touched"]), ["A1", "A2"]);
    assert_eq!(
        names(&result["new_functions"]),
        [
            "main.kt:Engine.next",
            "main.kt:Engine.run.local",
            "main.kt:after"
        ]
    );
    assert_eq!(
        names(&result["unmapped_functions"]),
        ["main.kt: after", "main.kt: local", "main.kt: next"]
    );
}

#[test]
fn removals_touch_baseline_symbols_without_touching_their_neighbors() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    let map = repo.join("arch-map.json");
    let cpp =
        "int f(int x) {\n    ++x;\n    return x;\n}\nint f(double x) {\n    return (int)x;\n}\n";
    let (overloads, _) =
        archmap_infra::facts::c_family::definitions(cpp.as_bytes(), "cpp").unwrap();
    let raw = json!({"schema":2,"project":"fixture","root":"src","stages":[
        {"id":"A","main":true,"name":"Stage","nodes":[
            {"id":"A1","title":"Neighbor","code":["edit.py:left"]},
            {"id":"A2","title":"Removed","code":["edit.py:gone"]},
            {"id":"A3","title":"Deleted file","code":["deleted.py:removed"]},
            {"id":"A4","title":"Renamed source","code":["old.py:moved"]},
            {"id":"A5","title":"Renamed destination","code":["new.py:moved"]},
            {"id":"A6","title":"Qualified neighbor","code":["edit.py:left"],"anchors":[
                {"id":"a1","kind":"symbol","file":"src/edit.py","symbol":"left"}]},
            {"id":"A7","title":"Qualified removal","code":["edit.py:gone"],"anchors":[
                {"id":"a1","kind":"symbol","file":"src/edit.py","symbol":"gone"}]},
            {"id":"A8","title":"Integer","code":["over.cpp:f"],"anchors":[
                {"id":"a1","kind":"symbol","file":"src/over.cpp","symbol":"f",
                 "hash_version":"token-v1","signature_hash":overloads[0]["signature_hash"]}]},
            {"id":"A9","title":"Double","code":["over.cpp:f"],"anchors":[
                {"id":"a1","kind":"symbol","file":"src/over.cpp","symbol":"f",
                 "hash_version":"token-v1","signature_hash":overloads[1]["signature_hash"]}]}
        ]}
    ]});
    fs::create_dir(repo.join("src")).unwrap();
    fs::write(repo.join("src/over.cpp"), cpp).unwrap();
    fs::write(&map, raw.to_string()).unwrap();
    fs::write(
        repo.join("src/edit.py"),
        "def left():\n    return 1\ndef gone():\n    return 2\n",
    )
    .unwrap();
    fs::write(repo.join("src/deleted.py"), "def removed():\n    pass\n").unwrap();
    fs::write(repo.join("src/old.py"), "def moved():\n    return 42\n").unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "base"]);
    fs::write(repo.join("src/over.cpp"), cpp.replace("    ++x;\n", "")).unwrap();
    fs::write(repo.join("src/edit.py"), "def left():\n    return 1\n").unwrap();
    fs::remove_file(repo.join("src/deleted.py")).unwrap();
    git(&repo, &["mv", "src/old.py", "src/new.py"]);

    let doc: MapDocument = serde_json::from_value(raw).unwrap();
    let ws = Workspace::bind(&map, &doc, Some(&repo)).unwrap();
    let result = change_diff::difference(&map, &ws, &doc, None).unwrap();
    let work = archmap_infra::worktree::Worktree {
        main: repo.clone(),
        original_map: map.clone(),
        repo,
        map,
        base: "HEAD".into(),
        branch: "task".into(),
        target: "main".into(),
    };
    let expected = ["A2", "A3", "A4", "A5", "A7", "A8"];
    assert_eq!(names(&result["touched"]), expected);
    assert_eq!(
        change_diff::touched_steps(&work)
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        expected
    );
    assert!(names(&result["new_functions"]).is_empty());
    assert!(names(&result["unmapped_functions"]).is_empty());
}

#[test]
fn deletion_reports_a_surviving_unmapped_function_only_when_its_own_body_changed() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    let map = repo.join("arch-map.json");
    let raw = json!({"schema":2,"project":"fixture","root":".","stages":[
        {"id":"A","main":true,"name":"Stage","nodes":[
            {"id":"A1","title":"Classes","code":["a.py:One","a.py:Two"]}
        ]}
    ]});
    fs::write(&map, raw.to_string()).unwrap();
    let old = "class One:\n    def equal(self):\n        return 1\n    keep = 0\nclass Two:\n    def equal(self):\n        return 2\ndef edited():\n    value = 1\n    return 3\n";
    fs::write(repo.join("a.py"), old).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "base"]);
    let new = old
        .replace("    def equal(self):\n        return 1\n", "")
        .replace("    value = 1\n", "");
    fs::write(repo.join("a.py"), new).unwrap();
    let doc: MapDocument = serde_json::from_value(raw).unwrap();
    let ws = Workspace::bind(&map, &doc, Some(&repo)).unwrap();
    let result = change_diff::difference(&map, &ws, &doc, None).unwrap();
    assert_eq!(names(&result["unmapped_functions"]), ["a.py: edited"]);
}

#[test]
fn c_family_renames_find_additions_and_deleted_fallback_files_need_no_verification() {
    let temp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(temp.path()).unwrap();
    let map = repo.join("arch-map.json");
    let raw = json!({"schema":2,"project":"fixture","root":".","stages":[
        {"id":"A","name":"Stage","nodes":[{"id":"A1","title":"Configure","code":["old.c:config"]}]}]});
    let doc: MapDocument = serde_json::from_value(raw.clone()).unwrap();
    fs::write(&map, raw.to_string()).unwrap();
    fs::write(
        repo.join("old.c"),
        "struct config {\n\tint depth;\n};\n} }\n",
    )
    .unwrap();
    for (file, name) in [("port.c", "port"), ("bus.h", "bus")] {
        fs::write(
            repo.join(file),
            format!("int {name}_depth(int n)\n{{\n\tint depth = n + 2;\n\treturn depth;\n}}\n"),
        )
        .unwrap();
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "baseline"]);
    fs::remove_file(repo.join("old.c")).unwrap();
    for (old, new) in [("port.c", "port.cpp"), ("bus.h", "bus.hpp")] {
        git(&repo, &["mv", old, new]);
        let path = repo.join(new);
        let mut src = fs::read_to_string(&path).unwrap();
        src.push_str("int added(void) { return 1; }\n");
        fs::write(path, src).unwrap();
    }
    let ws = Workspace::bind(&map, &doc, Some(&repo)).unwrap();
    let result = change_diff::difference(&map, &ws, &doc, Some("HEAD")).unwrap();
    assert_eq!(
        names(&result["new_functions"]),
        ["bus.hpp:added", "port.cpp:added"]
    );
    assert!(result["unverified_symbol_files"].is_null());
    assert_eq!(names(&result["touched"]), ["A1"]);
}
