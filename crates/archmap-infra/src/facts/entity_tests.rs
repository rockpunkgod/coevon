use super::*;
use std::collections::BTreeMap;

#[test]
fn c_branches_and_macro_aliases_choose_one_body_cpp_methods_keep_their_ranges() {
    let c = b"#if LIVE\nint send(void) {\n\treturn 1;\n}\n#else\nint send(void) { return 0; }\n#endif\nint flush(void) { return 1; }\n#define flush() 0\n#if A\nint tick(void) { return 1; }\n#else\nint tick(void) { return 2; }\n#endif\n";
    let cpp = b"int A::run() { return 1; }\nint B::run() {\n\treturn 2;\n}\n";
    let parsed = BTreeMap::from([
        (
            "port.c".into(),
            c_family::definitions_for_index(c, "c").unwrap().0,
        ),
        (
            "bus.cpp".into(),
            c_family::definitions_for_index(cpp, "cpp").unwrap().0,
        ),
    ]);
    let rows = vec![
        json!(["p.port.send", "send", "port.c", 6, 6, "[\"Function\"]"]),
        json!(["p.port.flush", "flush", "port.c", 9, 9, "[\"Macro\"]"]),
        json!(["p.port.tick", "tick", "port.c", 13, 13, "[\"Function\"]"]),
        json!(["p.bus.A.run", "run", "bus.cpp", 1, 1, "[\"Method\"]"]),
        json!(["p.bus.B.run", "run", "bus.cpp", 2, 4, "[\"Method\"]"]),
    ];
    // With two CBM rows for one C name, containment still links each branch separately.
    let mut distinct = rows.clone();
    distinct.push(json!([
        "p.port.send",
        "send",
        "port.c",
        2,
        4,
        "[\"Function\"]"
    ]));
    let both = merge_entities(distinct, parsed.clone(), "", "p", |_| true).unwrap();
    assert_eq!(
        both.rows
            .iter()
            .filter(|(key, _)| key == "p.port.send")
            .map(|(_, s)| s["range"]["start_line"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [6, 2]
    );

    let merged = merge_entities(rows, parsed, "", "p", |_| true).unwrap();
    for (id, name, lo, hi) in [
        ("p.port.send", "send", 2, 4),
        ("p.port.flush", "flush", 8, 8),
        ("p.port.tick", "tick", 11, 11),
        ("p.bus.A.run", "A.run", 1, 1),
        ("p.bus.B.run", "B.run", 2, 4),
    ] {
        let row = &merged.rows[merged.by_id[id].unwrap()].1;
        assert_eq!(row["qualified_name"], name);
        assert_eq!(row["kind"], "function");
        assert_eq!(row["range"], json!({"start_line":lo,"end_line":hi}));
    }
    assert!(merged
        .rows
        .iter()
        .any(|(key, s)| key.starts_with("unlinked:")
            && s["kind"] == "macro"
            && s["qualified_name"] == "flush"));
}

#[test]
fn corrected_ranges_link_only_the_original_node_and_preserve_key_order() {
    for (lang, declaration, qualified, short, kind) in [
        (
            "c",
            "slot_count(void)",
            "slot_count",
            "slot_count",
            "Function",
        ),
        ("cpp", "Bus::count()", "Bus.count", "count", "Method"),
    ] {
        let file = format!("port.{lang}");
        let src = format!(
            "static int slots __attribute__((used));\nint {declaration}\n{{\n return slots;\n}}\n"
        );
        let symbols = c_family::definitions_for_index(src.as_bytes(), lang)
            .unwrap()
            .0;
        let merge = |lo, hi, name: &str| {
            let key = format!("p.port.{name}");
            let rows = vec![json!([key, short, file, lo, hi, format!("[\"{kind}\"]")])];
            merge_entities(
                rows,
                BTreeMap::from([(file.clone(), symbols.clone())]),
                "",
                "p",
                |_| true,
            )
            .unwrap()
        };
        let merged = merge(1, 5, qualified);
        assert_eq!(merged.rows.len(), 1);
        let (key, row) = &merged.rows[0];
        assert_eq!(key, &format!("p.port.{qualified}"));
        assert_eq!(row["evidence"], "adapter");
        assert_eq!(row["range"], json!({"start_line":2,"end_line":5}));
        assert_eq!(
            row.as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            [
                "qualified_name",
                "kind",
                "language",
                "evidence",
                "range",
                "signature_hash",
                "body_hash",
                "hash_version"
            ]
        );
        assert_eq!(merge(1, 6, qualified).rows.len(), 2);
        assert_eq!(merge(1, 5, "Other.count").rows.len(), 2);
    }
}

#[test]
fn only_different_c_branches_prefer_the_longest_definition() {
    let overloads = b"inline double rate(double a) {\n return a + 1;\n}\ninline int rate(int a) { return a; }\n";
    let branches = b"#ifdef FAST\nint read_tick(void) {\n return timer();\n}\n#else\nint read_tick(void) { return 0; }\n#endif\n";
    let mut parsed = BTreeMap::new();
    let mut rows = vec![];
    for (file, key, name, lang, src, line) in [
        ("rates.h", "p.rates.rate", "rate", "c", &overloads[..], 4),
        (
            "clock.h",
            "p.clock.read_tick",
            "read_tick",
            "c",
            &branches[..],
            6,
        ),
        (
            "main.cpp",
            "p.main.read_tick",
            "read_tick",
            "cpp",
            &branches[..],
            6,
        ),
    ] {
        parsed.insert(
            file.into(),
            c_family::definitions_for_index(src, lang).unwrap().0,
        );
        rows.push(json!([key, name, file, line, line, "[\"Function\"]"]));
    }
    let symbols = merge_entities(rows, parsed, "", "p", |_| true).unwrap();
    for (key, lo, hi) in [
        ("p.rates.rate", 4, 4),
        ("p.clock.read_tick", 2, 4),
        ("p.main.read_tick", 6, 6),
    ] {
        assert_eq!(
            symbols.rows[symbols.by_id[key].unwrap()].1["range"],
            json!({"start_line":lo,"end_line":hi})
        );
    }
    assert_eq!(symbols.rows.len(), 6);
    assert!(symbols.rows.iter().all(|(_, s)| s.get("branch").is_none()));
}

/// Replay captured CBM rows through the same merge as Index::entities, without starting CBM.
#[test]
#[ignore]
fn replay_ipv4_drill_ranges_and_calls() {
    let dir = PathBuf::from(std::env::var_os("ARCHMAP_C_REPLAY").unwrap());
    let json_file = |p| serde_json::from_slice::<Value>(&fs::read(dir.join(p)).unwrap()).unwrap();
    let root = PathBuf::from(std::env::var_os("ARCHMAP_C_ROOT").unwrap());
    let files = fs::read_to_string(std::env::var_os("ARCHMAP_C_FILES").unwrap()).unwrap();
    let mut parsed = BTreeMap::new();
    for file in files.lines() {
        let src = fs::read(root.join(file)).unwrap();
        let (mut defs, _) = c_family::definitions_for_index(&src, "c").unwrap();
        for d in &mut defs {
            d["file"] = file.into();
        }
        parsed.insert(file.to_owned(), defs);
    }
    let rows = json_file("cbm/nodes.json")["rows"]
        .take()
        .as_array()
        .unwrap()
        .clone();
    let syms = merge_entities(rows, parsed, "", "linux", |_| true).unwrap();
    for (file, name, lo, hi) in [
        ("igmp", "ip_mc_reset", 1914, 1921),
        ("tcp_output", "bpf_skops_write_hdr_opt", 533, 576),
        ("fou_core", "ip_tunnel_encap_add_fou_ops", 1178, 1196),
        ("esp4", "esp_output_tail_tcp", 188, 201),
        ("fib_semantics", "fib_add_multipath", 1712, 1743),
    ] {
        let key = format!("linux.net.ipv4.{file}.{name}");
        let row = &syms.rows[syms.by_id[&key].unwrap()].1;
        assert_eq!(row["file"], format!("net/ipv4/{file}.c"));
        assert_eq!(row["range"], json!({"start_line":lo,"end_line":hi}));
        assert!(row["body_hash"].is_string());
    }
    let key = "linux.net.ipv4.igmp.igmp_ifc_event";
    assert_eq!(syms.rows[syms.by_id[key].unwrap()].1["kind"], "function");
    let edges = json_file("cbm/calls.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| json!([r[0], r[3]]))
        .collect::<Vec<_>>();
    let graph = relations::CallGraph::new(&edges, Default::default()).unwrap();
    let linked = |other: &str| syms.by_id.get(other).is_some_and(Option::is_some);
    assert_eq!(
        graph
            .edges
            .iter()
            .filter(|(a, b)| b == key && linked(a))
            .count(),
        4
    );
    assert_eq!(
        graph
            .edges
            .iter()
            .filter(|(a, b)| a == key && linked(b))
            .count(),
        3
    );
}
