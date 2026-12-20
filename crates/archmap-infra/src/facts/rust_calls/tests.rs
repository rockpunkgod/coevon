use super::*;
use serde_json::json;

type File<'a> = (&'a str, &'a str, &'a [(&'a str, u64)]);

fn inspect(files: &[File<'_>], graph: &[Value]) -> Additions {
    let dir = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(dir.path()).unwrap();
    let mut defs = Vec::new();
    for &(file, src, names) in files {
        let path = repo.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, src).unwrap();
        for &(name, line) in names {
            defs.push(Function {
                key: format!("{file}.{name}"),
                name: name.into(),
                file: file.into(),
                kind: if name.contains('.') {
                    "method"
                } else {
                    "function"
                }
                .into(),
                line,
                end_line: line,
                linked: true,
            });
        }
    }
    let mut added = Additions::default();
    collect(&repo, &defs, graph, &AtomicBool::new(false), &mut added).unwrap();
    added
}

const ORDER: &str = "pub struct Order;\nimpl Order {\npub(super) fn new() -> Self {Self}\n}";
const ORDER_FN: &[(&str, u64)] = &[("Order.new", 3)];
const CALLER: &str = "mod order;\nfn layout() { order::Order::new(); }";

#[test]
fn coevon_layout_calls_order_new_but_does_not_clone_a_repository() {
    let layout = include_str!("../../first_map/mod.rs");
    let order = include_str!("../../first_map/order.rs");
    let git = include_str!("../../repo_group/git.rs");
    let line = |source: &str, pattern: &str| {
        source.lines().position(|l| l.contains(pattern)).unwrap() as u64 + 1
    };
    let result = inspect(
        &[
            ("mod.rs", layout, &[("layout", line(layout, "fn layout<"))]),
            (
                "order.rs",
                order,
                &[("Order.new", line(order, "pub fn new("))],
            ),
            ("git.rs", git, &[("clone", line(git, "pub fn clone("))]),
            (
                "layers.rs",
                "impl Side {\nfn json(self) {}\n}",
                &[("Side.json", 2)],
            ),
        ],
        &[
            json!(["mod.rs.layout", "git.rs.clone"]),
            json!(["mod.rs.layout", "layers.rs.Side.json"]),
        ],
    );
    let pair = |target: &str| ("mod.rs.layout".to_owned(), target.to_owned());
    let edge = pair("order.rs.Order.new");
    assert!(result.calls.contains(&edge));
    assert_eq!(
        result.rust_sites[&edge].line,
        line(layout, "order::Order::new")
    );
    assert_eq!(
        result.rust_sites[&pair("git.rs.clone")].reason,
        Some("rust_method")
    );
    assert_eq!(
        result.rust_sites[&pair("layers.rs.Side.json")].reason,
        Some("rust_macro")
    );
}

#[test]
fn qualified_child_calls_keep_the_type_and_earliest_line() {
    let src = r#"mod order; mod steps; mod unused;
fn layout() {
    order::Order::new();
    order::Order::new();
    steps::stage();
    let f = unused::Order::new;
    let _s = "unused::Order::new()";
    // unused::Order::new();
    macro_call!(unused::Order::new());
    fn nested() { unused::Order::new(); }
}"#;
    let files: &[File<'_>] = &[
        ("src/mod.rs", src, &[("layout", 2)]),
        ("src/order.rs", ORDER, ORDER_FN),
        ("src/unused.rs", ORDER, ORDER_FN),
        ("src/steps/mod.rs", "pub fn stage() {}", &[("stage", 1)]),
    ];
    let result = inspect(files, &[]);
    let order = (
        "src/mod.rs.layout".to_string(),
        "src/order.rs.Order.new".to_string(),
    );
    let stage = (
        "src/mod.rs.layout".to_string(),
        "src/steps/mod.rs.stage".to_string(),
    );
    assert_eq!(result.calls.len(), 2);
    assert_eq!(result.rust_sites[&order].line, 3);
    assert_eq!(result.rust_sites[&stage].line, 5);
    let got = inspect(files, &[json!([order.0, order.1])]);
    assert_eq!(got.calls.into_iter().collect::<Vec<_>>(), [stage]);
    assert!(!got.rust_sites.contains_key(&order));
}

#[test]
fn ambiguous_or_redirected_modules_and_shadowed_names_stay_unresolved() {
    for caller in [
        "use other::order;\nfn layout() {order::Order::new();}",
        "#[path=\"alt.rs\"] mod order;\nfn layout() {order::Order::new();}",
        "mod order; #[cfg(test)] mod order;\nfn layout() {order::Order::new();}",
        "mod order;\nfn layout() {order::Order::new(); use other::order;}",
        "mod order;\nfn layout() { #[cfg(test)] order::Order::new(); }",
        "mod order {}\nfn layout() {order::Order::new();}",
        "mod order;\nfn layout() {Order::new();}",
    ] {
        assert!(
            inspect(
                &[
                    ("lib.rs", caller, &[("layout", 2)]),
                    ("order.rs", ORDER, ORDER_FN)
                ],
                &[]
            )
            .calls
            .is_empty(),
            "{caller}"
        );
    }
    let parent = ("a.rs", CALLER, &[("layout", 2)][..]);
    let order = ("a/order.rs", ORDER, ORDER_FN);
    assert_eq!(inspect(&[parent, order], &[]).calls.len(), 1);
    assert!(inspect(&[parent, order, ("a/order/mod.rs", "", &[])], &[])
        .calls
        .is_empty());
    for target in [
        ORDER.replace("pub(super)", ""),
        ORDER.replace("impl Order", "impl Build for Order"),
        ORDER.replace("impl Order", "#[cfg(test)] impl Order"),
        ORDER.replace("impl Order", "impl Different"),
        format!("\n{ORDER}"),
    ] {
        assert!(
            inspect(&[parent, ("a/order.rs", &target, ORDER_FN)], &[])
                .calls
                .is_empty(),
            "{target}"
        );
    }
    assert!(inspect(
        &[
            parent,
            ("a/order.rs", ORDER, &[("Order.new", 3), ("Order.new", 3)])
        ],
        &[]
    )
    .calls
    .is_empty());
}

#[test]
fn methods_and_macros_are_not_free_functions_with_the_same_name() {
    let source = r#"fn layout() {
    let x = a.clone();
    let mut json = json!({}); json["where"] = item; stages.push(json);
}
fn both() { a.clone(); clone(); json!({}); json(); }
fn nested() { x.clone(); print_result!(clone()); }
"#;
    let graph: Vec<_> = ["layout", "both", "nested"]
        .into_iter()
        .flat_map(|from| {
            ["clone", "json"].map(|to| json!([format!("main.rs.{from}"), format!("lib.rs.{to}")]))
        })
        .collect();
    let result = inspect(
        &[
            (
                "main.rs",
                source,
                &[("layout", 1), ("both", 5), ("nested", 6)],
            ),
            (
                "lib.rs",
                "pub fn clone() {}\npub fn json() {}",
                &[("clone", 1), ("json", 2)],
            ),
        ],
        &graph,
    );
    assert!(result.calls.is_empty());
    assert_eq!(result.rust_sites.len(), 2);
    let site = |to: &str| result.rust_sites[&("main.rs.layout".into(), format!("lib.rs.{to}"))];
    assert_eq!(
        (site("clone").line, site("clone").reason),
        (2, Some("rust_method"))
    );
    assert_eq!(
        (site("json").line, site("json").reason),
        (3, Some("rust_macro"))
    );
}
