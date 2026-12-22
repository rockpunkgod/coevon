use super::*;
use crate::git;
use std::fs;

fn sample(files: &[(&str, &str)], q: &str) -> Value {
    let dir = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(dir.path()).unwrap();
    let source = repo.join("shop");
    let mut nodes = Vec::new();
    for (i, (anchor, src)) in files.iter().enumerate() {
        let path = source.join(split_anchor(anchor).0);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, src).unwrap();
        nodes.push(json!({"id":format!("A{i}"),"title":"Step","code":[anchor]}));
    }
    let doc = serde_json::from_value(json!({"stages":[{"id":"A","nodes":nodes}]})).unwrap();
    inspect(&doc, &Workspace { repo, source }, q, None, &[]).unwrap()
}
fn kinds(v: &Value) -> BTreeSet<&str> {
    v["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect()
}
#[test]
fn checkout_button_to_http_to_sql_and_back() {
    let ui="function Buy(){return <button onClick={pay}>立即支付</button>}\nfunction pay(){return fetch('/api/checkout?x=PRIVATE',{method:'POST'})}";
    let api="@app.post('/api/checkout')\ndef checkout(v):\n    return save(v)\ndef save(v):\n    db.execute('INSERT INTO orders VALUES (?)',v)\n";
    let files = [
        ("Shop.tsx:Buy", ui),
        ("Shop.tsx:pay", ui),
        ("api.py:checkout", api),
        ("api.py:save", api),
    ];
    for q in [
        "立即支付",
        "https://example.org/api/checkout?token=PRIVATE",
        "SQL.orders",
    ] {
        let v = sample(&files, q);
        assert_eq!(kinds(&v), BTreeSet::from(["call", "http"]), "{v}");
        let nodes = v["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 4, "{v}");
        for n in nodes {
            assert_eq!(n["steps"].as_array().unwrap().len(), 1)
        }
        assert!(nodes
            .iter()
            .any(|n| n["symbol"] == "save" && n["events"][0]["kind"] == "write"));
        assert!(!v.to_string().contains("PRIVATE"));
        assert_eq!(v["history"]["available"], false);
    }
}
#[test]
fn frames_are_ordered_and_external_code_does_not_light_up() {
    let v=sample(&[("page.ts:go","function go(){\nthrow Error('oops')\n}"),("run.py:f","def f(): pass"),("core.rs:main","fn main(){}"),("vendor/a.ts","go()")],
        "at go (page.ts:2:0)\n at /work/node_modules/framework/lib.js:91:8\nFile \"run.py\", line 1, in f\nthread 'x' panicked at core.rs:1:9:\n vendor/a.ts:1:1\n[error] page.ts:1:2: PRIVATE");
    assert_eq!(v["trace"]["external"], 2);
    assert_eq!(v["trace"]["locations"].as_array().unwrap().len(), 4, "{v}");
    assert_eq!(v["nodes"][0]["frames"], json!([1, 4]));
    assert_eq!(
        v["edges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "frame")
            .count(),
        3
    );
    assert!(!v.to_string().contains("PRIVATE"));
}
#[test]
fn distinct_channels_read_write_and_empty_catch() {
    let code = r#"function a(){bus.emit('paid'); store.total=7; process.env.FLAG='on'}
function b(){bus.on('paid',callback); queue.publish('amount'); return store.total}
function c(){queue.subscribe('amount',callback); try{ fail(); }catch(e){ /* deliberate? */ } return process.env.FLAG}
function d(){bus.on('amount', callback); /* queue.subscribe('paid', cb) */ }
function e(){config.limit += 1}
function f(){ return config.limit }"#;
    let v = sample(&[("ui.js", code)], "");
    let edges = v["edges"].as_array().unwrap();
    assert_eq!(
        edges.iter().filter(|e| e["kind"] == "event").count(),
        1,
        "{v}"
    );
    assert_eq!(edges.iter().filter(|e| e["kind"] == "topic").count(), 1);
    for key in ["store.total", "ENV.FLAG", "config.limit"] {
        assert!(edges.iter().any(|e| e["label"] == key), "{v}");
    }
    assert!(v.to_string().contains("emptyCatch"));
    let v = sample(&[("ui.js", code)], "store.total");
    assert!(v["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|n| n["symbol"] != "d"));
}
#[test]
fn typed_struct_and_resource_evidence_skips_balanced_pair() {
    let v=sample(&[("money.c","void save(struct Order *o){o->total = 0; void *p=malloc(8);}\nint read(struct Order *x){void *p=malloc(8); free(p); return x->total;}")],"Order.total");
    assert!(v.to_string().contains("Order.total"), "{v}");
    assert_eq!(v.to_string().matches("malloc/free").count(), 1);
    assert!(kinds(&v).contains("state"));
}
#[test]
fn high_fan_in_counts_distinct_functions_and_respects_tests() {
    let mut js = String::from("function core(){}");
    for i in 0..20 {
        js.push_str(&format!("\nfunction run{i}(){{core();core();}}"));
    }
    let v = sample(&[("core.js", &js)], "core");
    assert_eq!(v["nodes"][0]["events"][0]["kind"], "untested");
    assert_eq!(v["nodes"][0]["events"][0]["key"], "20");
    let v = sample(
        &[
            ("core.js", &js),
            ("tests/core.test.js", "function test_it(){ core() }"),
        ],
        "core",
    );
    assert!(!v.to_string().contains("untested"));
}
#[test]
fn history_uses_directional_denominator_and_does_not_warn_if_both_changed() {
    let d = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(d.path()).unwrap();
    let source = repo.join("shop");
    fs::create_dir(&source).unwrap();
    git::run(&repo, &["init", "-q"]).unwrap();
    for i in 0..7 {
        if i < 5 {
            fs::write(
                source.join("a file.js"),
                format!("function foo() {{return {i}}}"),
            )
            .unwrap();
        }
        if i != 4 {
            fs::write(source.join("字段.json"), i.to_string()).unwrap();
        }
        git::run(&repo, &["add", "."]).unwrap();
        git::run(
            &repo,
            &[
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                "test",
            ],
        )
        .unwrap();
    }
    fs::write(source.join("a file.js"), "function foo(){}").unwrap();
    let doc=serde_json::from_value(json!({"stages":[{"id":"A","nodes":[{"id":"A1","title":"Foo","code":["a file.js:foo"]},{"id":"A2","title":"Config","code":["字段.json"]}]}]})).unwrap();
    let ws = Workspace { repo, source };
    let v = inspect(&doc, &ws, "", Some(2), &[]).unwrap();
    let h = &v["history"];
    assert_eq!(h["sampled"], 7, "{h}");
    assert_eq!(h["recent"], json!({"shop/字段.json":2}));
    assert_eq!(
        h["warnings"],
        json!([{"changed":"shop/a file.js","missing":"shop/字段.json","together":4,"total":5}])
    );
    assert!(v["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|n| n["steps"] == json!(["A2"]) && n["missing"] == true));
    fs::write(ws.source.join("字段.json"), "new").unwrap();
    git::run(&ws.repo, &["add", "shop/字段.json"]).unwrap();
    assert!(history::read(&ws.source, None).unwrap().warnings.is_empty());
    git::run(&ws.repo, &["restore", "shop/a file.js"]).unwrap();
    assert!(history::read(&ws.source, None).unwrap().warnings.is_empty());
    let v = inspect(&doc, &ws, "", Some(1), &["A1".into()]).unwrap();
    assert_eq!(v["nodes"][0]["symbol"], "foo");
}
#[test]
fn probes_reject_incompatible_code_preserve_strict_mode_and_keep_nested_returns() {
    let code = "function go(n){'use strict'; return n+1;}\nconst double=x=>x*2";
    let out = javascript::instrument(code, "js", &[(0, "go", 1), (1, "double", 2)]).unwrap();
    assert!(out.starts_with("function go(n){'use strict';"));
    assert_eq!(out.matches("__coevonProbe").count(), 2);
    assert!(javascript::instrument("function go({n}){return n}", "js", &[(0, "go", 1)]).is_err());
    assert!(javascript::instrument("function go(n){}", "js", &[(0, "go", 4)]).is_err());
    assert!(javascript::instrument(
        "function go(n:number):number{return n}",
        "ts",
        &[(0, "go", 1)]
    )
    .is_ok());
}

#[test]
fn hot_functions_exclude_untouched_neighbours_and_cross_language_names() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(dir.path()).unwrap();
    let source = repo.join("sub");
    fs::create_dir(&source).unwrap();
    git::run(&repo, &["init", "-q"]).unwrap();
    for i in 1..=2 {
        fs::write(
            source.join("shop.js"),
            format!("function a(){{return {i}}}\nfunction b(){{return a()}}\n"),
        )
        .unwrap();
        fs::write(source.join("app.py"), "def foo():\n    return a()\n").unwrap();
        git::run(&repo, &["add", "."]).unwrap();
        git::run(
            &repo,
            &[
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                "test",
            ],
        )
        .unwrap();
    }
    let ws = Workspace { repo, source };
    let doc=serde_json::from_value(json!({"stages":[{"id":"A","nodes":[{"id":"A1","title":"a","code":["shop.js:a"]},{"id":"A2","title":"b","code":["shop.js:b"]}]}]})).unwrap();
    let v = inspect(&doc, &ws, "a", Some(1), &[]).unwrap();
    assert_eq!(v["nodes"].as_array().unwrap().len(), 2, "{v}");
    assert_eq!(v["nodes"][0]["hot"], true);
    assert_eq!(v["nodes"][1]["hot"], false, "{v}");
    assert_eq!(v["nodes"][1]["recent"], 1);
}

#[test]
fn decorated_and_parameterized_routes_match_a_concrete_url_not_a_prefix() {
    let v=sample(&[
        ("orders.py:get_order","@app.get('/orders/{id}')\ndef get_order(id):\n    return db.execute('SELECT price FROM orders')"),
        ("logs.py:logs","@app.get('/orders/{id}/logs')\ndef logs(id):\n    return 'log'"),
        ("wrong.js","const word = '/orders/42-more'"),
    ],"https://shop.invalid/orders/42?token=PRIVATE");
    assert_eq!(v["nodes"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v["nodes"][0]["symbol"], "get_order");
    assert!(!v.to_string().contains("PRIVATE"));
}
#[test]
fn terminal_colors_webpack_and_namespaced_anchors() {
    let src = "class Cart {\n save(){throw Error('bad')}\n}\nclass User {\n save(){return 1}\n}";
    let v = sample(
        &[
            ("src/view.ts:Cart.save", src),
            ("src/view.ts:User.save", src),
        ],
        "\x1b[31mat run (webpack:///./src/view.ts:2:3)\x1b[0m",
    );
    assert_eq!(v["nodes"][0]["steps"], json!(["A0"]), "{v}");
    assert_eq!(v["trace"]["external"], 0);
}
#[test]
fn environment_readers_are_hints_not_dynamic_keys_or_sql_prose() {
    let v = sample(
        &[
            (
                "app.js",
                "function a(){return process.env.MODE} function b(){return process.env[key]}",
            ),
            ("settings.py", "def read():\n    return os.getenv('MODE')\n"),
            ("prose.py", "msg='A message from Bob'"),
        ],
        "",
    );
    assert_eq!(kinds(&v), BTreeSet::from(["env"]), "{v}");
    assert_eq!(v["nodes"].as_array().unwrap().len(), 2, "{v}");
    assert!(!v.to_string().contains("ENV.key"));
    assert!(!v.to_string().contains("SQL."));
}

#[test]
fn store_updates_and_explicit_lowercase_struct_fields_have_both_ends() {
    let v=sample(&[
        ("store.js","function reset(){store.setState({amount:0})}\nfunction price(){return store.getState().amount}"),
        ("state.c","void clear(struct order *record){record->amount=0;}\nint total(struct order *data){return data->amount;}"),
    ],"amount");
    let links = v["edges"].as_array().unwrap();
    for key in ["store.amount", "order.amount"] {
        assert!(
            links
                .iter()
                .any(|e| e["kind"] == "state" && e["label"] == key),
            "{v}"
        );
    }
}

#[test]
fn literal_error_can_start_a_chain_without_frames() {
    let v = sample(
        &[("app.ts", "function pay(){throw Error('Order declined')}")],
        "Error: Order declined",
    );
    assert_eq!(v["nodes"][0]["symbol"], "pay");
    assert!(!v.to_string().contains("declined"));
}

#[test]
fn terminal_request_respects_the_method_and_discards_query_parameters() {
    let v = sample(
        &[
            (
                "send.ts:send",
                "function send(){ return fetch('/orders',{method:'POST'}) }",
            ),
            ("get.py:get", "@app.get('/orders')\ndef get(): pass"),
            (
                "create.py:create",
                "@app.post('/orders')\ndef create(): pass",
            ),
            ("help.py:help", "def help(): return '/orders'"),
        ],
        "service started\n127.0.0.1 \"POST /orders?token=PRIVATE HTTP/1.1\" 500\nrequest finished",
    );
    assert_eq!(v["nodes"].as_array().unwrap().len(), 2, "{v}");
    assert_eq!(v["edges"][0]["kind"], "http");
    assert!(!v.to_string().contains("PRIVATE"));
}

#[test]
fn terminal_error_survives_colors_and_a_stack_with_only_dependencies() {
    let v = sample(
        &[(
            "app.js:pay",
            "function pay(){ throw Error('Order declined') }",
        )],
        "loading\n\x1b[31m[ERROR] Order declined\x1b[0m\n at run (node_modules/client/app.js:9:3)",
    );
    assert_eq!(v["nodes"][0]["symbol"], "pay", "{v}");
    assert_eq!(v["trace"]["external"], 1);
    assert!(!v.to_string().contains("declined"));
}

#[test]
fn same_type_calls_do_not_attach_an_unrelated_method_with_the_same_name() {
    let src = "class Cart:\n    def pay(self):\n        return self.save()\n    def save(self):\n        return 'order'\nclass Account:\n    def save(self):\n        return 'user'\n";
    let v = sample(
        &[
            ("views.py:Cart.pay", src),
            ("views.py:Cart.save", src),
            ("views.py:Account.save", src),
        ],
        "pay",
    );
    assert_eq!(v["nodes"].as_array().unwrap().len(), 2, "{v}");
    assert_eq!(v["nodes"][1]["steps"], json!(["A1"]));
    assert_eq!(v["edges"][0]["kind"], "call");
}

#[test]
fn early_exits_distinguish_failed_acquisitions_and_finally_cleanup() {
    let v = sample(&[
        ("file.c", "int save(int bad) {\n char *buf = malloc(8);\n if (!buf) return 1;\n if (bad) return 2;\n free(buf);\n return 0;\n}\nint ok(){void *p=malloc(8); if (p==NULL) return 0; free(p); return 1;}"),
        ("guard.py", "def read(ready):\n    handle = open('in')\n    try:\n        if not ready: return None\n    finally:\n        handle.close()\n"),
    ], "");
    assert_eq!(v["nodes"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(
        v["nodes"][0]["events"],
        json!([{"kind":"earlyExit","key":"malloc/free","line":4}])
    );
}

#[test]
fn a_url_finds_the_route_behind_the_prefix_it_is_served_under() {
    let files = [
        (
            "items.py:read_item",
            "@router.get('/items/{id}')\ndef read_item(id):\n    return id",
        ),
        (
            "items2.py:latest",
            "@router.get('/items/latest')\ndef latest():\n    return 1",
        ),
        (
            "any.py:any_one",
            "@router.get('/{name}')\ndef any_one(name):\n    return name",
        ),
        (
            "send.py:send",
            "@router.post('/items/{id}')\ndef send(id):\n    return id",
        ),
    ];
    let found = |q: &str| {
        let v = sample(&files, q);
        let names: Vec<_> = v["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["symbol"].as_str().unwrap().to_owned())
            .collect();
        (names, v["assumed"].clone())
    };
    let (names, assumed) = found("GET /api/v1/items/42?token=PRIVATE HTTP/1.1 500");
    assert_eq!(names, ["read_item"]);
    assert_eq!(assumed, json!({"kind":"mount","prefix":"/api/v1"}));
    // The fixed route is likelier than the open one, whatever the order they are declared in.
    assert_eq!(found("GET /api/items/latest").0, ["latest"]);
    // A route that matches as written leaves no prefix to assume.
    assert_eq!(found("GET /items/42").1, Value::Null);
    // More than the route holds is another address.
    assert!(found("GET /api/v1/items/42/history").0.is_empty());
}

#[test]
fn a_message_with_its_placeholders_filled_in_finds_the_code_that_says_it() {
    for (file, src) in [
        (
            "a.py",
            "def load(i):\n    raise ValueError(f'Item {i} was not found in {store}')",
        ),
        (
            "a.ts",
            "function load(i){ throw new Error(`Item ${i} was not found in ${store}`) }",
        ),
        (
            "a.rs",
            "fn load(i: u8) { panic!(\"Item {i} was not found in {}\", store) }",
        ),
        (
            "a.c",
            "void load(int i) { printf(\"Item %d was not found in %s\", i, store); }",
        ),
    ] {
        let v = sample(
            &[
                (file, src),
                ("b.py", "def other():\n    return 'was not found'"),
            ],
            "Error: Item 42 was not found in the cellar",
        );
        let nodes = v["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 1, "{file}: {v}");
        assert_eq!(nodes[0]["symbol"], "load");
        assert_eq!(v["assumed"]["kind"], "template");
        assert!(!v.to_string().contains("cellar"));
    }
    // One word in common is not the same message.
    let v = sample(
        &[("a.py", "def load(i):\n    return f'{i} found'")],
        "Error: Item 42 was not found",
    );
    assert!(v["nodes"].as_array().unwrap().is_empty(), "{v}");
}

#[test]
fn a_message_kept_in_a_constant_leads_to_the_code_that_uses_it() {
    for (file, declared, user, used) in [
        (
            "errors.rs",
            "pub const NO_REACTOR: &str = \"there is no reactor running\";",
            "park.rs",
            "use crate::errors::NO_REACTOR;\nfn park() { panic!(\"{}\", NO_REACTOR) }",
        ),
        (
            "errors.py",
            "NO_REACTOR = 'there is no reactor running'",
            "park.py",
            "from errors import NO_REACTOR\ndef park():\n    raise RuntimeError(NO_REACTOR)",
        ),
        (
            "errors.ts",
            "export const NO_REACTOR = 'there is no reactor running'",
            "park.ts",
            "import {NO_REACTOR} from './errors'\nfunction park(){ throw new Error(NO_REACTOR) }",
        ),
        (
            "errors.h",
            "#define NO_REACTOR \"there is no reactor running\"\n",
            "park.c",
            "void park(void) { fail(NO_REACTOR); }",
        ),
    ] {
        let v = sample(
            &[(file, declared), (user, used)],
            "there is no reactor running",
        );
        let nodes = v["nodes"].as_array().unwrap();
        assert!(nodes.iter().any(|n| n["symbol"] == "park"), "{file}: {v}");
        assert!(
            !nodes
                .iter()
                .any(|n| n["file"].as_str().unwrap().ends_with(user) && n["symbol"] == ""),
            "{v}"
        );
    }
}

#[test]
fn a_headline_leaves_out_what_a_request_carried() {
    assert_eq!(
        headline("127.0.0.1 \"POST /orders?token=PRIVATE HTTP/1.1\" 500").as_deref(),
        Some("POST /orders")
    );
    assert_eq!(
        headline("https://shop.invalid/a/1?t=PRIVATE").as_deref(),
        Some("/a/1")
    );
    assert_eq!(headline("Not Enough").as_deref(), Some("Not Enough"));
    assert_eq!(
        headline("  File \"a.py\", line 2, in b\nValueError: Order declined").as_deref(),
        Some("ValueError: Order declined")
    );
}
