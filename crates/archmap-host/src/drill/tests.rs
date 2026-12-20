//! Layers, change marks and change scanning, on a call graph written by hand.
use super::{
    layers::{Ctx, Handoff, MapPart, SIDE, layer, owners},
    marks::mark,
    watch::{Changes, Places, scan},
};
use archmap_core::MapDocument;
use archmap_infra::{
    facts::{End, Function},
    first_map::short,
    map_code::{Graph, Owners},
};
use serde_json::{Value, json};
use std::path::Path;

/// A call graph written by hand: functions by file, and calls by name.
struct Fake {
    functions: Vec<Function>,
    calls: Vec<(&'static str, &'static str)>,
}

fn f(file: &str, name: &str, line: u64, end_line: u64) -> Function {
    Function {
        key: format!("k.{name}"),
        name: name.into(),
        file: file.into(),
        kind: "Function".into(),
        line,
        end_line,
        linked: true,
    }
}

impl Fake {
    fn end(&self, key: &str) -> End {
        self.functions.iter().find(|f| f.key == key).map_or_else(
            || End::Outside(key.trim_start_matches("k.").into()),
            |f| End::Known(f.clone()),
        )
    }
}

impl super::layers::DrillGraph for Fake {
    fn annotations(&self, key: &str) -> Result<Value, String> {
        Ok(if key == "k.create" {
            json!({"total":1,"unverified":1,"entries":[{"reason":"cross_language"}]})
        } else {
            Value::Null
        })
    }

    fn handoffs_of(&self, key: &str) -> Result<(Vec<Handoff>, Vec<Handoff>), String> {
        let functions = |name: &str| {
            self.functions
                .iter()
                .filter(|f| name == "*" || f.name == name)
                .map(|f| Handoff {
                    function: f.clone(),
                    via: ["pipe.send".into()].into(),
                    guess: true,
                })
                .collect()
        };
        Ok(match key {
            "k.fan" => (functions("*"), functions("*")),
            "k.create" => (functions("total"), functions("log")),
            _ => (vec![], vec![]),
        })
    }
}

impl Graph for Fake {
    fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String> {
        Ok(self
            .functions
            .iter()
            .filter(|f| {
                f.file == file && (f.name == name || f.name.rsplit('.').next() == Some(name))
            })
            .cloned()
            .collect())
    }
    fn functions_in(&self, file: &str) -> Result<Vec<Function>, String> {
        Ok(self
            .functions
            .iter()
            .filter(|f| f.file == file)
            .cloned()
            .collect())
    }
    fn calls_of(&self, key: &str) -> Result<(Vec<End>, Vec<End>), String> {
        let name = key.trim_start_matches("k.");
        let callers = self
            .calls
            .iter()
            .filter(|(_, b)| *b == name)
            .map(|(a, _)| self.end(&format!("k.{a}")))
            .collect();
        let callees = self
            .calls
            .iter()
            .filter(|(a, _)| *a == name)
            .map(|(_, b)| self.end(&format!("k.{b}")))
            .collect();
        Ok((callers, callees))
    }
    fn callers_count(&self, key: &str) -> Result<usize, String> {
        let name = key.trim_start_matches("k.");
        Ok(self
            .calls
            .iter()
            .filter(|(a, b)| *b == name && a != b)
            .count())
    }
}

fn doc() -> MapDocument {
    serde_json::from_value(json!({
        "stages": [
            {"id": "A", "name": "下单", "main": true, "nodes": [
                {"id": "A1", "title": "创建订单", "code": ["orders.py:create", "orders.py:missing", "util.py"]},
                {"id": "A2", "title": "计算金额", "code": ["orders.py:total"]},
            ]},
            {"id": "B", "name": "付款", "nodes": [{"id": "B1", "title": "发起支付", "code": ["pay.py:Pay.start"]}]},
        ],
        "modules": [{"id": "db", "name": "订单数据库"}],
    }))
    .unwrap()
}

fn fake() -> Fake {
    let mut functions = vec![
        f("src/orders.py", "create", 1, 20),
        f("src/orders.py", "total", 22, 40),
        f("src/pay.py", "Pay.start", 1, 30),
        f("src/util.py", "log", 1, 5),
        f("src/util.py", "money", 7, 9),
        f("tests/test_orders.py", "test_create", 1, 10),
    ];
    // Ten places call the logger: it is a shared helper.
    let mut calls = vec![
        ("create", "total"),
        ("create", "log"),
        ("create", "money"),
        ("create", "json_dumps"),
        ("Pay.start", "create"),
        ("test_create", "create"),
        ("create", "create"),
    ];
    for i in 0..9 {
        let name: &'static str = Box::leak(format!("helper{i}").into_boxed_str());
        functions.push(f("src/misc.py", name, 100 + i, 101 + i));
        calls.push((name, "log"));
    }
    Fake { functions, calls }
}

fn map(doc: &MapDocument) -> MapPart<'_> {
    MapPart {
        doc,
        root: "src".into(),
    }
}

#[test]
fn a_step_uses_a_unique_line_hint_but_keeps_the_picker_when_it_goes_stale() {
    let (mut doc, mut g) = (doc(), fake());
    g.functions.push(f("src/orders.py", "create", 50, 59));
    let target = json!({"kind": "step", "id": "A1"});
    assert_eq!(
        layer_for(&map(&doc), &g, target.clone())["entries"][0]["found"],
        "many"
    );
    doc.stages[0].nodes[0]
        .extra
        .insert("code_lines".into(), json!({"orders.py:create":50}));
    let step = layer_for(&map(&doc), &g, target.clone());
    assert_eq!(step["entries"][0]["found"], "one");
    assert_eq!(step["functions"][0]["line"], 50);
    let stage = layer_for(&map(&doc), &g, json!({"kind":"stage","id":"A"}));
    assert_eq!(stage["steps"][0]["count"], 1);
    assert_eq!(stage["functions"][0]["line"], 50);
    assert_eq!(g.find("src/orders.py", "create").unwrap().len(), 2);
    g.functions.last_mut().unwrap().line = 52;
    assert_eq!(
        layer_for(&map(&doc), &g, target)["entries"][0]["found"],
        "many"
    );
}

#[test]
fn a_step_shows_its_functions_in_map_order_with_their_calls() {
    let (doc, g) = (doc(), fake());
    let map = map(&doc);
    let owners = owners(&map, &g).unwrap();
    let layer = layer(
        &map,
        &g,
        &Ctx::new(&doc, &owners, Path::new(".")),
        &json!({"kind": "step", "id": "A1"}),
    )
    .unwrap();
    let names: Vec<_> = layer["functions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].clone())
        .collect();
    assert_eq!(names, [json!("create")]);
    assert_eq!(
        layer["entries"][1],
        json!({"found": "none", "name": "missing", "file": "src/orders.py"})
    );
    assert_eq!(
        layer["files"],
        json!([{"file": "src/util.py", "functions": 2}])
    );
    assert_eq!(layer["functions"][0]["steps"], json!(["A1"]));
    // A step that names a whole file owns its functions too.
    let util = layer_for(&map, &g, json!({"kind": "file", "file": "src/util.py"}));
    assert_eq!(util["functions"][0]["steps"], json!(["A1"]));

    let stage = layer_for(&map, &g, json!({"kind": "stage", "id": "A"}));
    assert_eq!(
        stage["steps"],
        json!([{"id": "A1", "title": "创建订单", "from": 0, "count": 1}, {"id": "A2", "title": "计算金额", "from": 1, "count": 1}])
    );
    assert_eq!(stage["calls"], json!([[0, 1]]));
}

fn layer_for(map: &MapPart, g: &Fake, target: Value) -> Value {
    let owners = owners(map, g).unwrap();
    layer(map, g, &Ctx::new(map.doc, &owners, Path::new(".")), &target).unwrap()
}

#[test]
fn a_function_folds_shared_helpers_and_tests_and_groups_callers_by_step() {
    let (doc, g) = (doc(), fake());
    let map = map(&doc);
    let layer = layer_for(
        &map,
        &g,
        json!({"kind": "function", "file": "src/orders.py", "name": "create", "line": 1}),
    );
    assert_eq!(layer["function"]["steps"], json!(["A1"]));
    assert_eq!(
        layer["callEvidence"]["entries"][0]["reason"],
        "cross_language"
    );
    assert_eq!(layer["handedFrom"][0]["name"], "total");
    assert_eq!(layer["handsTo"][0]["name"], "log");
    let callers = &layer["callers"];
    assert_eq!(callers["groups"][0]["title"], "B1 发起支付");
    assert_eq!(callers["groups"][0]["functions"][0]["short"], "Pay.start");
    assert_eq!(callers["tests"][0]["name"], "test_create");
    let callees = &layer["callees"];
    // Its own file first, then elsewhere; the logger ten places use is folded; a library call is only counted; a
    // call to itself is not drawn.
    let drawn: Vec<_> = callees["groups"][0]["functions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].clone())
        .collect();
    assert_eq!(drawn, [json!("total"), json!("money")]);
    assert_eq!(callees["common"][0]["name"], "log");
    assert_eq!(callees["outside"], 1);
}

#[test]
fn drill_folds_test_files_and_marked_helpers_like_the_first_map() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("lib.rs"), "#[cfg(test)] mod checks {\n fn example() {}\n}\n#[test]\nfn ordering() {}\nfn normal() {}\n").unwrap();
    let doc = doc();
    let owners = Owners::default();
    let ctx = Ctx::new(&doc, &owners, repo.path());
    for func in [
        f(
            "src/first_map/tests.rs",
            "a_step_removed_by_the_final_check_cannot_inflate_coverage",
            115,
            122,
        ),
        f("testing/fixtures.py", "fixture", 1, 1),
        f("src/foo_spec.ts", "fixture", 1, 1),
        f("lib.rs", "example", 2, 2),
        f("lib.rs", "ordering", 5, 5),
    ] {
        assert_eq!(ctx.function(&func)["test"], true, "{}", func.name);
    }
    assert_eq!(ctx.function(&f("lib.rs", "normal", 6, 6))["test"], false);
    assert_eq!(
        ctx.function(&f("lib.rs", "gone", 1000, 1000))["test"],
        false
    );
}

#[test]
fn a_function_with_many_callers_shows_a_side_at_a_time() {
    let (doc, mut g) = (doc(), fake());
    for i in 0..30 {
        let name: &'static str = Box::leak(format!("caller{i}").into_boxed_str());
        g.functions.push(f("src/many.py", name, 200 + i, 201 + i));
        g.calls.push((name, "total"));
    }
    let map = map(&doc);
    let layer = layer_for(
        &map,
        &g,
        json!({"kind": "function", "file": "src/orders.py", "name": "total", "line": 22}),
    );
    let drawn: usize = layer["callers"]["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["functions"].as_array().unwrap().len())
        .sum();
    assert_eq!(drawn, SIDE);
    assert_eq!(layer["callers"]["more"], 31 - SIDE);
}

#[test]
fn an_interface_shows_the_function_around_each_place_it_is_used() {
    let (doc, g) = (doc(), fake());
    let map = map(&doc);
    let layer = layer_for(
        &map,
        &g,
        json!({"kind": "module", "id": "db", "uses": [
            {"step": "A2", "how": "写", "at": "orders.py:30"},
            {"step": "A1", "how": "读"},
        ]}),
    );
    assert_eq!(layer["uses"][0]["title"], "A1 创建订单");
    assert_eq!(layer["uses"][0]["functions"][0]["name"], "create");
    assert_eq!(layer["uses"][1]["how"], "写");
    assert_eq!(layer["uses"][1]["functions"][0]["name"], "total");
}

#[test]
fn changes_in_files_named_in_any_language_are_found() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path();
    let git = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok, "git {args:?}");
    };
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(repo.join("src/订单.py"), "def a():\n    return 1\n").unwrap();
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "base"]);
    std::fs::write(repo.join("src/订单.py"), "def a():\n    return 2\n").unwrap();
    std::fs::write(repo.join("src/新的 文件.py"), "x = 1\n").unwrap();
    let found = scan(&Places {
        repo: repo.to_owned(),
        tasks: Vec::new(),
        who: String::new(),
    });
    assert_eq!(found["src/订单.py"], [(2, 2, "work")]);
    assert_eq!(found["src/新的 文件.py"], [(1, u64::MAX, "work")]);
}

#[test]
fn changed_lines_mark_the_functions_they_fall_in() {
    let diff = "diff --git a/src/orders.py b/src/orders.py
--- a/src/orders.py
+++ b/src/orders.py
@@ -5,2 +5,3 @@ def create
+x
@@ -30,0 +31 @@
+y
diff --git a/src/gone.py b/src/gone.py
--- a/src/gone.py
+++ /dev/null
@@ -1,3 +0,0 @@
";
    let ranges = archmap_infra::changes::diff_ranges(diff);
    assert_eq!(ranges["src/orders.py"], [(5, 7), (31, 31)]);
    assert!(!ranges.contains_key("src/gone.py"));
    let mut changes = Changes::new();
    changes.insert(
        "src/orders.py".into(),
        vec![(5, 7, "work"), (31, 31, "task")],
    );
    let mut layer = json!({"functions": [
        {"file": "src/orders.py", "line": 1, "endLine": 20},
        {"file": "src/orders.py", "line": 22, "endLine": 40},
        {"file": "src/orders.py", "line": 41, "endLine": 50},
    ], "callers": {"groups": [{"functions": [{"file": "src/pay.py", "line": 1, "endLine": 9}]}]}});
    mark(&mut layer, &changes);
    assert_eq!(layer["functions"][0]["changed"], "work");
    assert_eq!(layer["functions"][1]["changed"], "task");
    assert!(layer["functions"][2].get("changed").is_none());
    assert!(
        layer["callers"]["groups"][0]["functions"][0]
            .get("changed")
            .is_none()
    );
    // A class around a changed method is not marked for it; for a change in its own lines it is.
    changes.insert("src/page.cs".into(), vec![(15, 15, "work")]);
    let mut layer = json!({"functions": [
        {"file": "src/page.cs", "line": 1, "endLine": 100},
        {"file": "src/page.cs", "line": 10, "endLine": 20},
    ]});
    mark(&mut layer, &changes);
    assert!(layer["functions"][0].get("changed").is_none());
    assert_eq!(layer["functions"][1]["changed"], "work");
    changes.insert("src/page.cs".into(), vec![(50, 50, "work")]);
    let mut layer = json!({"functions": [
        {"file": "src/page.cs", "line": 1, "endLine": 100},
        {"file": "src/page.cs", "line": 10, "endLine": 20},
    ]});
    mark(&mut layer, &changes);
    assert_eq!(layer["functions"][0]["changed"], "work");
    assert!(layer["functions"][1].get("changed").is_none());
}

#[test]
fn a_function_names_the_interfaces_its_code_uses() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(temp.path().join("src")).unwrap();
    std::fs::write(
        temp.path().join("src/orders.py"),
        "def create():
    # orders_db is mentioned only here
    return 1

def total():
    orders_db.save()
    my_orders_db_copy = 1
",
    )
    .unwrap();
    let doc: MapDocument = serde_json::from_value(json!({
        "stages": [], "modules": [{"id": "db", "name": "订单数据库", "match": ["orders_db", "db"]}],
    }))
    .unwrap();
    let owners = Owners::default();
    let ctx = Ctx::new(&doc, &owners, temp.path());
    assert_eq!(
        ctx.function(&f("src/orders.py", "create", 1, 3))["modules"],
        json!([])
    );
    assert_eq!(
        ctx.function(&f("src/orders.py", "total", 5, 7))["modules"],
        json!(["db"])
    );
    let source = ctx.source(&f("src/orders.py", "total", 5, 7));
    assert_eq!(source["first"], 5);
    assert_eq!(source["lines"][1], "    orders_db.save()");
}

#[test]
fn a_function_that_moved_away_says_so() {
    let (doc, g) = (doc(), fake());
    let map = map(&doc);
    let owners = owners(&map, &g).unwrap();
    let gone = layer(
        &map,
        &g,
        &Ctx::new(&doc, &owners, Path::new(".")),
        &json!({"kind": "function", "file": "src/orders.py", "name": "gone"}),
    );
    assert!(gone.unwrap_err().contains("找不到这个函数"));
    assert_eq!(short("archmap.view.running_view"), "running_view");
    assert_eq!(short("win.Views.GraphLayout.Place"), "GraphLayout.Place");
}

#[test]
fn both_handoff_sides_rank_map_functions_fold_tests_and_count_overflow() {
    let doc = doc();
    let map = map(&doc);
    let mut g = Fake {
        functions: vec![
            f("src/all.c", "fan", 1, 1),
            f("src/orders.py", "total", 5, 5),
            f("tests/port.c", "test_port", 1, 2),
        ],
        calls: vec![],
    };
    for i in 0..SIDE + 3 {
        g.functions.push(f(
            "src/aa.c",
            &format!("port_{i}"),
            i as u64 + 1,
            i as u64 + 1,
        ));
    }
    let data = layer_for(
        &map,
        &g,
        json!({"kind":"function","file":"src/all.c","name":"fan","line":1}),
    );
    for side in ["handedFrom", "handsTo"] {
        assert_eq!(data[side].as_array().unwrap().len(), SIDE);
        assert_eq!(data[side][0]["name"], "total");
        assert_eq!(data[side][0]["via"], json!(["pipe.send"]));
        assert_eq!(data[side][0]["guess"], true);
        assert_eq!(data[format!("{side}Tests")][0]["name"], "test_port");
        assert_eq!(data[format!("{side}More")], 4);
    }
}

#[test]
fn handoff_labels_and_counts_render_in_each_window_language() {
    use archmap_infra::i18n::{LANGUAGES, tr_in};
    for (lang, ftl) in LANGUAGES {
        for id in [
            "drill-no-direct-caller",
            "drill-no-direct-callee",
            "drill-handoff-via",
            "drill-handoff-guess",
            "drill-handoff-lines",
            "drill-direct-lines",
            "drill-type-lines",
            "drill-by-type",
            "drill-brief-function",
            "drill-unreviewed-links",
            "drill-handoff-pointer",
            "drill-handoff-counts",
            "drill-brief-more",
            "drill-brief-outside-calls",
        ] {
            assert!(
                ftl.lines()
                    .any(|line| line.starts_with(&format!("{id} = ")))
            );
            for n in [0, 1, 2, 3, 11] {
                let text = tr_in(
                    lang,
                    id,
                    &[
                        ("via", "net_protocol.handler".into()),
                        ("from", n.into()),
                        ("to", (11 - n).into()),
                        ("more", n.into()),
                        ("outside", n.into()),
                    ],
                );
                assert!(
                    !text.is_empty() && !text.contains(id) && !text.contains('$'),
                    "{lang} {id}: {text}"
                );
                if id == "drill-handoff-via" {
                    assert!(text.contains("net_protocol.handler"));
                }
            }
        }
    }
}
