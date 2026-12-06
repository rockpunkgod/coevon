//! A first map composed from facts made by hand: a small shop service, and a few repositories on disk.
use super::*;
use crate::{check, facts::Function};
use serde_json::json;
use std::collections::{BTreeSet, HashSet};

fn def(key: &str, name: &str, file: &str, line: u64, end: u64) -> Function {
    Function {
        key: key.into(),
        name: name.into(),
        file: file.into(),
        kind: "function".into(),
        line,
        end_line: end,
        linked: true,
    }
}

/// A small service: an entry point, an API that hands work to the core, the core that saves through storage, and a
/// helper folder everyone uses. Tests and examples sit beside it.
fn shop() -> Input {
    let mut definitions = vec![
        def("main", "app.main", "app.py", 1, 5),
        def("handle", "api.routes.handle", "src/api/routes.py", 1, 9),
        def("parse", "api.routes.parse", "src/api/routes.py", 11, 15),
        def("reply", "api.views.reply", "src/api/views.py", 1, 6),
        def(
            "process",
            "core.orders.process",
            "src/core/orders.py",
            1,
            20,
        ),
        def("total", "core.orders.total", "src/core/orders.py", 22, 30),
        def(
            "refund",
            "core.refunds.refund",
            "src/core/refunds.py",
            1,
            12,
        ),
        def("save", "db.store.save", "src/db/store.py", 1, 8),
        def("load", "db.store.load", "src/db/store.py", 10, 15),
        def("connect", "db.pool.connect", "src/db/pool.py", 1, 7),
        def("log", "util.log.log", "src/util/log.py", 1, 3),
        def("fmt", "util.text.fmt", "src/util/text.py", 1, 3),
        def(
            "t1",
            "tests.test_orders.test_total",
            "tests/test_orders.py",
            1,
            4,
        ),
        def("ex", "examples.demo.run", "examples/demo.py", 1, 4),
    ];
    definitions.push(Function {
        kind: "class".into(),
        ..def("Order", "core.orders.Order", "src/core/orders.py", 32, 40)
    });
    let calls = [
        ("main", "handle"),
        ("handle", "parse"),
        ("handle", "process"),
        ("handle", "reply"),
        ("process", "total"),
        ("process", "save"),
        ("refund", "save"),
        ("save", "connect"),
        ("load", "connect"),
        ("handle", "log"),
        ("process", "log"),
        ("save", "log"),
        ("reply", "fmt"),
        ("t1", "total"),
        ("ex", "handle"),
    ]
    .iter()
    .map(|(a, b)| ((*a).into(), (*b).into()))
    .collect();
    Input {
        project: "shop".into(),
        repo: "shop".into(),
        others: vec![],
        definitions,
        calls,
        contexts: vec![("入口".into(), "app.py".into(), 2)],
        interfaces: vec![(
            "数据库".into(),
            "sqlite3".into(),
            vec![("src/db/pool.py".into(), 3)],
        )],
        handoffs: vec![(
            "orders_queue".into(),
            vec![
                ("写".into(), "src/api/routes.py".into(), 4),
                ("读".into(), "src/core/orders.py".into(), 2),
            ],
        )],
        imported: Vec::new(),
        tests: HashSet::new(),
    }
}

fn stage_names(map: &Value) -> Vec<String> {
    map["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_stages_follow_the_calls_from_the_entry_and_helpers_stand_beside() {
    let map = compose(&shop(), &mut |_| true);
    // The entry file is small, so it goes with the API it calls; the helpers are used from three places.
    assert_eq!(stage_names(&map), ["api 等", "core", "db", "util"]);
    let main: Vec<bool> = map["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["main"].as_bool().unwrap())
        .collect();
    assert_eq!(main, [true, true, true, false]);
    assert_eq!(map["start"], "A1");
    for (i, stage) in map["stages"].as_array().unwrap().iter().enumerate() {
        let letter = ["A", "B", "C", "D"][i];
        assert_eq!(stage["id"], letter);
        let nodes = stage["nodes"].as_array().unwrap();
        assert!((1..=MAX_STEPS).contains(&nodes.len()), "{stage}");
        for (k, node) in nodes.iter().enumerate() {
            assert_eq!(node["id"], format!("{letter}{}", k + 1));
            assert!(!node["title"].as_str().unwrap().is_empty());
            assert!(!node["what"].as_str().unwrap().is_empty());
            assert!(!node["code"].as_array().unwrap().is_empty());
        }
    }
    // Tests and examples are counted, not drawn.
    let all: Vec<&str> = map["stages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["nodes"].as_array().unwrap())
        .flat_map(|n| n["code"].as_array().unwrap())
        .map(|c| c.as_str().unwrap())
        .collect();
    assert!(all
        .iter()
        .all(|c| !c.starts_with("tests/") && !c.starts_with("examples/")));
    assert!(
        !all.iter().any(|c| c.ends_with(":Order")),
        "classes are not steps"
    );
    let aside = &map["draft"]["coverage"]["aside"];
    assert_eq!(
        aside,
        &json!([{"why": "测试", "files": 1}, {"why": "示例", "files": 1}])
    );
    assert_eq!(map["draft"]["unreviewed"], json!(["A", "B", "C", "D"]));
}

#[test]
fn the_api_stage_starts_where_the_entry_comes_in_and_its_steps_say_facts() {
    let map = compose(&shop(), &mut |_| true);
    let api = &map["stages"][0];
    let titles: Vec<&str> = api["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles[0], "main", "the entry comes first");
    assert!(titles.contains(&"handle"));
    let handle = api["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["title"] == "handle")
        .unwrap();
    // What it calls in the stage, that is no other step, goes with it.
    let code: Vec<&str> = handle["code"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(code[0], "src/api/routes.py:handle");
    let what = handle["what"].as_str().unwrap();
    // Only the entry calls it (the example that also does is left out), and the entry is in the same stage.
    assert!(
        what.starts_with("在 routes.py 第 1 行。被 1 处调用；"),
        "{what}"
    );
    assert!(what.contains("调用 "), "{what}");
}

#[test]
fn interfaces_and_handoffs_land_on_the_steps_that_use_them() {
    let map = compose(&shop(), &mut |_| true);
    let modules = map["modules"].as_array().unwrap();
    assert_eq!(modules.len(), 1);
    assert_eq!(modules[0]["id"], "sqlite3");
    assert_eq!(modules[0]["match"], json!(["sqlite3"]));
    let users: Vec<&Value> = map["stages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["nodes"].as_array().unwrap())
        .filter(|n| {
            n["modules"]
                .as_array()
                .is_some_and(|m| m.contains(&json!("sqlite3:用")))
        })
        .collect();
    assert_eq!(users.len(), 1, "the step whose code has connect");
    assert!(users[0]["code"]
        .as_array()
        .unwrap()
        .contains(&json!("src/db/pool.py:connect")));
    assert_eq!(map["links"].as_array().unwrap().len(), 1);
    assert_eq!(map["links"][0]["label"], "orders_queue");
    assert_eq!(map["stages"][0]["handoff"], "orders_queue");
}

#[test]
fn a_location_the_check_would_refuse_never_reaches_the_map() {
    let map = compose(&shop(), &mut |anchor| !anchor.ends_with(":parse"));
    let text = map.to_string();
    assert!(!text.contains("routes.py:parse"));
    assert!(text.contains("routes.py:handle"));
}

#[test]
fn tests_written_inside_source_files_are_found_and_repeated_names_say_their_file() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path();
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(
        repo.join("src/lib.rs"),
        "pub fn run() {}\n\n#[test]\nfn checks_run() {}\n\n#[cfg(test)]\nmod tests {\n    fn helper() {}\n}\n",
    )
    .unwrap();
    let defs = vec![
        def("run", "run", "src/lib.rs", 1, 1),
        def("checks", "checks_run", "src/lib.rs", 4, 4),
        def("helper", "helper", "src/lib.rs", 8, 8),
    ];
    let tests = facts::written_as_tests(repo, &defs);
    assert_eq!(
        tests,
        HashSet::from(["checks".to_owned(), "helper".to_owned()])
    );
    // Two programs' entry points.
    let input = Input {
        project: "two".into(),
        definitions: vec![
            def("a", "main", "cli/main.rs", 1, 9),
            def("b", "main", "server/main.rs", 1, 9),
            def("c", "serve", "server/serve.rs", 1, 9),
            def("d", "parse", "cli/args.rs", 1, 9),
        ],
        calls: vec![("a".into(), "d".into()), ("b".into(), "c".into())],
        ..Input::default()
    };
    let map = compose(&input, &mut |_| true);
    let titles: BTreeSet<String> = map["stages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["nodes"].as_array().unwrap())
        .map(|n| n["title"].as_str().unwrap().to_owned())
        .collect();
    assert!(
        titles.contains("main（cli）") && titles.contains("main（server）"),
        "{titles:?}"
    );
}

#[test]
fn tests_are_read_from_each_source_file_on_disk() {
    let text = "#[cfg(test)]\nmod tests;\n\npub fn real() {}\n\n#[test]\nfn t() {}\npub fn after() {}\n\n#[cfg(test)]\nmod inner {\n    fn helper() {}\n}\n\npub fn last() {}\n";
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(temp.path().join("src")).unwrap();
    std::fs::write(temp.path().join("src/lib.rs"), text).unwrap();
    let defs = vec![
        def("real", "real", "src/lib.rs", 4, 4),
        def("t", "t", "src/lib.rs", 7, 7),
        def("after", "after", "src/lib.rs", 8, 8),
        def("helper", "helper", "src/lib.rs", 12, 12),
        def("last", "last", "src/lib.rs", 15, 15),
    ];
    assert_eq!(
        facts::written_as_tests(temp.path(), &defs),
        HashSet::from(["t".to_owned(), "helper".to_owned()])
    );
}

#[test]
fn stages_whose_steps_run_in_an_interrupt_get_their_own_lane() {
    let mut input = shop();
    // The scanner recognised the storage functions as interrupt handlers.
    input
        .contexts
        .push(("中断".into(), "src/db/store.py".into(), 2));
    input
        .contexts
        .push(("中断".into(), "src/db/store.py".into(), 11));
    let map = compose(&input, &mut |_| true);
    let db = map["stages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == "db")
        .unwrap();
    assert_eq!(db["lane"], "isr");
    let lanes: Vec<&str> = map["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_str().unwrap())
        .collect();
    assert_eq!(lanes, ["main", "isr"]);
}

#[test]
fn a_composed_first_map_passes_the_map_check() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path();
    let files = [
        ("app.py", "def main():\n    handle()\n"),
        (
            "src/api/routes.py",
            "def handle():\n    parse()\n\ndef parse():\n    return 1\n",
        ),
        ("src/api/views.py", "def reply():\n    return fmt()\n"),
        (
            "src/core/orders.py",
            "def process():\n    total()\n\ndef total():\n    return 2\n",
        ),
        ("src/core/refunds.py", "def refund():\n    save()\n"),
        (
            "src/db/store.py",
            "def save():\n    connect()\n\ndef load():\n    connect()\n",
        ),
        ("src/db/pool.py", "def connect():\n    import sqlite3\n"),
        ("src/util/log.py", "def log():\n    pass\n"),
        ("src/util/text.py", "def fmt():\n    pass\n"),
    ];
    for (name, body) in files {
        let path = repo.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    let repo = dunce::canonicalize(repo).unwrap();
    let mut input = shop();
    input.repo = repo.to_string_lossy().into_owned();
    let mut valid = settle::validator(&repo).unwrap();
    let map = settle::settle(compose(&input, &mut valid), &repo).unwrap();
    let doc = serde_json::from_value(map.clone()).unwrap();
    assert!(check::problems(&doc, &repo, &repo).unwrap().is_empty());
    let coverage = &map["draft"]["coverage"];
    assert_eq!(coverage["files"], 9);
    assert!(coverage["covered"].as_u64().unwrap() >= 7, "{coverage}");
}

/// Why files stay out of a first map's reach, on the repository named by ARCHMAP_DIAG_REPO (the code reader from
/// ARCHMAP_CBM): files no step's calls get to, split by whether anything calls their functions at all. Runs only when
/// asked; prints, asserts nothing.
#[test]
#[ignore]
fn diagnose_unreached_files() {
    let repo = dunce::canonicalize(std::env::var("ARCHMAP_DIAG_REPO").unwrap()).unwrap();
    let ws = crate::Workspace {
        repo: repo.clone(),
        source: repo.clone(),
    };
    let index = Index::refresh(&Index::installed(), &ws).unwrap();
    let input = facts::read(&repo, "diag", &index).unwrap();
    let mut valid = settle::validator(&repo).unwrap();
    let map = compose(&input, &mut valid);
    let code = code::Code::new(&input);
    let anchors: HashSet<String> = map["stages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["nodes"].as_array().unwrap().clone())
        .flat_map(|n| n["code"].as_array().unwrap().clone())
        .filter_map(|c| c.as_str().map(str::to_owned))
        .collect();
    let mut reached: HashSet<usize> = (0..code.len())
        .filter(|&i| anchors.contains(&code.anchor(i)))
        .collect();
    let mut queue: Vec<usize> = reached.iter().copied().collect();
    while let Some(i) = queue.pop() {
        for &c in &code.callees[i] {
            if reached.insert(c) {
                queue.push(c);
            }
        }
    }
    let reached_files: BTreeSet<&str> = reached
        .iter()
        .map(|&i| code.defs[i].file.as_str())
        .collect();
    let mut nobody = std::collections::BTreeMap::<String, usize>::new();
    let mut only_unreached = std::collections::BTreeMap::<String, usize>::new();
    let mut samples = Vec::new();
    for file in code.weights.keys() {
        if reached_files.contains(file.as_str()) {
            continue;
        }
        let fns: Vec<usize> = (0..code.len())
            .filter(|&i| &code.defs[i].file == file)
            .collect();
        let called = fns.iter().any(|&i| !code.callers[i].is_empty());
        let dir = file.rsplit_once('/').map_or(".", |(d, _)| d).to_owned();
        if called {
            *only_unreached.entry(dir).or_default() += 1;
        } else {
            *nobody.entry(dir).or_default() += 1;
            if samples.len() < 25 {
                samples.push(format!(
                    "{} :: {}",
                    file,
                    fns.iter()
                        .take(4)
                        .map(|&i| code.defs[i].name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
    }
    let total = code.weights.len();
    eprintln!(
        "files {total}, reached {}, nobody calls {}, called only from unreached {}",
        reached_files.len(),
        nobody.values().sum::<usize>(),
        only_unreached.values().sum::<usize>()
    );
    let top = |m: &std::collections::BTreeMap<String, usize>, label: &str| {
        let mut v: Vec<_> = m.iter().collect();
        v.sort_by_key(|(d, k)| (std::cmp::Reverse(**k), (*d).clone()));
        eprintln!("{label}:");
        for (d, k) in v.into_iter().take(12) {
            eprintln!("  {k:4} {d}");
        }
    };
    top(&nobody, "nobody calls their functions");
    top(
        &only_unreached,
        "called only from code the map doesn't reach",
    );
    for s in samples {
        eprintln!("  · {s}");
    }
}
