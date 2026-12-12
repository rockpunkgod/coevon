use super::*;

#[test]
fn local_macro_errors_keep_ranges_and_reader_changes_are_partial() {
    let file = "queues.c";
    let baseline = b"struct job *next_job(void)\n{\n\treturn head;\n}\n";
    let modified = b"struct job *next_job(void)\n{\n\tlist_for_each_entry(p, queue, link) {\n\t\tuse(p);\n\t}\n\treturn head;\n}\n";
    let damaged = b"} }\nstruct job *next_job(void)\n{\n\treturn head;\n}\n";
    let read = |src: &[u8]| {
        file_symbols(
            file,
            src,
            &legacy::Blocks::new(file, std::str::from_utf8(src).unwrap()),
        )
        .unwrap()
    };
    let change = Change {
        old_oid: Some("base".into()),
        renamed_from: None,
        old_lines: None,
        lines: None,
        deleted: false,
    };
    let mut report = FunctionReport {
        mapped: Default::default(),
        fresh: Default::default(),
        partial: Vec::new(),
    };
    report.record(file, file, &change, read(modified), read(baseline));
    assert!(report.fresh.is_empty() && report.partial.is_empty());
    for (current, previous) in [
        (&modified[..], &damaged[..]),
        (damaged, modified),
        (damaged, damaged),
    ] {
        report.record(file, file, &change, read(current), read(previous));
        assert_eq!(report.partial.pop().as_deref(), Some(file));
        assert!(report.fresh.is_empty());
    }
    assert!(parsed_symbols(
        file,
        b"IRQ_VECTOR(QUEUE_READY) { wake(); }\nint broken(void) { return slot( ; }\n"
    )
    .unwrap()
    .is_none());
}

#[test]
fn touched_uses_function_ranges_and_filters_tag_and_loop_blocks_in_fallback() {
    let code = "struct tag {\n\tint field;\n};\nstruct job *next_job(void)\n{\n\tstruct node *p;\n\tlist_for_each_entry(p, queue, link) {\n\t\tuse(p);\n\t}\n\treturn head;\n}\n";
    for trusted in [true, false] {
        let src = format!("{code}{}", if trusted { "" } else { "} }\n" });
        let mut legacy = legacy::Blocks::new("jobs.c", &src);
        let symbols = file_symbols("jobs.c", src.as_bytes(), &legacy)
            .unwrap()
            .unwrap();
        assert_ne!(symbols.c_fallback, trusted);
        touched::trim_blocks(&mut legacy);
        let blocks = touched::ownership_blocks(legacy, Some(&symbols), Some("c"));
        assert_eq!(blocks.len(), 1);
        assert_eq!(
            (&*blocks[0].name, blocks[0].line, blocks[0].end),
            ("next_job", 4, 11)
        );
    }
}

#[test]
fn projected_references_and_unmapped_methods_use_their_own_ranges() {
    let class = "class Counter {\n\tCounter() {}\n\tint load() {\n\t\treturn 1;\n\t}\n\tint reset() {\n\t\treturn 0;\n\t}\n};\n";
    let flagged = format!("{class}}} }}\n");
    for (file, source, symbol, line, mapped, unmapped, fallback) in [
        (
            "q.c",
            "struct config {\n\tint depth;\n};\n} }\n",
            "config",
            2,
            true,
            None,
            true,
        ),
        ("q.h", flagged.as_str(), "Counter.load", 4, true, None, true),
        (
            "q.h",
            flagged.as_str(),
            "Counter.reset",
            4,
            false,
            Some("load"),
            true,
        ),
        (
            "q.cpp",
            flagged.as_str(),
            "Counter.reset",
            4,
            false,
            Some("load"),
            true,
        ),
        ("q.cpp", flagged.as_str(), "load", 4, true, None, true),
        ("q.cpp", class, "Counter", 4, true, Some("load"), false),
        ("q.c", "struct config { int depth; };\nstruct config defaults = {\n    .depth = 8,\n};\n",
         "config", 3, false, None, false),
        ("q.c", "struct config { int depth; };\n/* docs for load */\nint load(void) { return 0; }\n",
         "config", 2, false, None, false),
        ("q.h", "enum phase {\nPH_INIT,\nPH_RUN,\n};\n",
         "phase", 3, true, None, false),
        ("q.cpp", "struct Config {\npublic:\n    int depth;\n};\n",
         "Config", 3, true, None, false),
        // Trusted type definitions have lexer blocks, but no reader function spans.
        ("q.c", "struct link_cfg {\n int mtu;\n long speed;\n};\nint link_mtu(const struct link_cfg *c)\n{\n return c->mtu;\n}\n",
         "link_cfg", 3, true, None, false),
        ("q.c", "struct link_cfg {\n int mtu;\n long speed;\n};\nint link_mtu(const struct link_cfg *c)\n{\n return c->mtu;\n}\n",
         "link_cfg", 7, false, Some("link_mtu"), false),
        ("q.c", "enum phase {\n PH_INIT,\n PH_RUN,\n PH_STOP,\n};\nint running(enum phase p)\n{\n return p == PH_RUN;\n}\n",
         "phase", 4, true, None, false),
        ("q.c", "union frame {\n unsigned char raw[8];\n unsigned long word[2];\n};\nunsigned long first_word(union frame *f)\n{\n return f->word[0];\n}\n",
         "frame", 3, true, None, false),
        // The attributed class head lies outside the reader's function spans.
        ("q.cpp", "class [[nodiscard]] Panel {\npublic:\n Panel() : n(0) {}\n int next()\n {\n  return n + 1;\n }\nprivate:\n int n;\n};\n",
         "Panel", 6, true, Some("next"), false),
        // A class head sharing a member's line must keep the C++ class exception.
        ("q.cpp", "class Point { Point(int v) : x(v) {}\npublic:\n int get()\n {\n  return x + 1;\n }\n int x;\n};\n",
         "Point", 5, true, Some("get"), false),
        // The lexer may extend a one-line function into the following comment.
        ("q.c", "static inline int clamp8(int v) { return v > 255 ? 255 : v; }\n/*\n * Helpers for the following stage.\n */\nint stage(int v)\n{\n return clamp8(v) + 1;\n}\n",
         "clamp8", 3, false, None, false),
        ("q.c", "static inline int clamp8(int v) { return v > 255 ? 255 : v; }\n/*\n * Helpers for the following stage.\n */\nint stage(int v)\n{\n return clamp8(v) + 1;\n}\n",
         "clamp8", 1, true, None, false),
        // A use of the same-named tag is outside the real function range.
        ("q.c", "struct slot { int n; };\nint slot(void) { return 0; }\nint load(void)\n{\n struct slot s;\n return s.n;\n}\n",
         "slot", 5, false, Some("load"), false),
        ("q.cpp", "class Bus {\n int reset() { return 0; }\n void scan() {\n  Q_FOREACH(p, slots) {\n   poll(p);\n  }\n }\n};\n} }\n",
         "Bus.reset", 5, false, Some("scan"), true),
        ("q.cpp", "class Bus { Bus() {}\n void scan() {\n  Q_FOREACH(p, slots) {\n   poll(p);\n  }\n }\n};\n} }\n",
         "other", 4, false, Some("scan"), true),
        ("q.c", "void TRACE_SLOT(int n)\n{\n#if QUEUE_DEBUG\n if (n) {\n  record(n, struct queue, slot);\n }\n#if QUEUE_FAST\n else if (n < 0) { drop(n); }\n#endif\n#endif\n}\n",
         "other", 5, false, Some("TRACE_SLOT"), true),
        ("q.c", "INLINE\nLOCAL(void)\npack_slots(int *p)\n{\n p[0] = pick(p, struct queue, slot);\n}\n",
         "other", 5, false, Some("pack_slots"), true),
    ] {
        let doc: MapDocument = serde_json::from_value(json!({"schema":2,"project":"test","root":".","stages":[
            {"id":"A","name":"Stage","nodes":[{"id":"A1","title":"Step","code":[format!("{file}:{symbol}")]}]}]})).unwrap();
        let mut touched = touched::Touched::default();
        let symbols = touched
            .record(
                &doc,
                &[],
                &Some(vec![(line, line)]),
                true,
                touched::FileView {
                    file,
                    relative: file,
                    bytes: source.as_bytes(),
                    need_symbols: true,
                    revision: touched::Revision::Current,
                },
            )
            .unwrap()
            .unwrap();
        assert_eq!(symbols.c_fallback, fallback, "{file}:{symbol} at {line}\n{source}");
        let mut report = FunctionReport { mapped: Default::default(), fresh: Default::default(), partial: vec![] };
        let change = Change { old_oid: None, renamed_from: None, old_lines: None, lines: None, deleted: false };
        report.record(file, file, &change, Some(symbols), None);
        assert_eq!(report.partial.contains(&file.to_string()), fallback);
        assert_eq!(touched.names.contains_key("A1"), mapped, "{file}:{symbol}");
        assert_eq!(
            touched.unmapped,
            unmapped
                .map(|n| format!("{file}: {n}"))
                .into_iter()
                .collect(),
            "{file}:{symbol}"
        );
    }
}

/// Emit the production readers' names, ranges and hashes for offline comparison to a baseline.
/// Paths in ARCHMAP_C_FILES are relative to ARCHMAP_C_ROOT (absolute paths are also accepted).
#[test]
#[ignore]
fn measure_c_readers_on_a_real_tree() {
    use std::io::Write;
    let root = std::path::PathBuf::from(std::env::var_os("ARCHMAP_C_ROOT").unwrap());
    let files = fs::read_to_string(std::env::var_os("ARCHMAP_C_FILES").unwrap()).unwrap();
    let mut out = std::io::BufWriter::new(
        fs::File::create(std::env::var_os("ARCHMAP_C_RESULTS").unwrap()).unwrap(),
    );
    for file in files.lines() {
        let Some(lang) = c_language(file) else {
            continue;
        };
        let bytes = fs::read(root.join(file)).unwrap();
        let (defs, complete) = c_family::definitions(&bytes, lang).unwrap();
        let mut row = json!({"file":file,"defs":defs,"complete":complete});
        if std::env::var_os("ARCHMAP_C_MEASURE_DIFF").is_some() {
            let contents = String::from_utf8_lossy(&bytes);
            let mut blocks = legacy::Blocks::new(file, &contents);
            let symbols = file_symbols(file, &bytes, &blocks).unwrap().unwrap();
            row["trusted"] = (!symbols.c_fallback).into();
            touched::trim_blocks(&mut blocks);
            row["owners"] = touched::ownership_blocks(blocks, Some(&symbols), Some(lang))
                .iter()
                .map(|d| json!([d.name, d.line, d.end]))
                .collect();
            for (key, legacy_output) in [("lexer", false), ("legacy_lexer", true)] {
                row[key] =
                    crate::source_code::definitions_for_scan(&contents, "c_like", legacy_output)
                        .iter()
                        .map(|d| json!([d.name, d.line, d.end, d.block]))
                        .collect();
            }
        }
        serde_json::to_writer(&mut out, &row).unwrap();
        writeln!(out).unwrap();
    }
    out.flush().unwrap();
}

#[test]
#[ignore]
fn replay_loop_insertion() {
    let dir = std::path::PathBuf::from(std::env::var_os("ARCHMAP_C_LOOP_REPLAY").unwrap());
    let file = "devinet.c";
    let read = |revision: &str| {
        let bytes = fs::read(dir.join(revision).join(file)).unwrap();
        let legacy = legacy::Blocks::new(file, std::str::from_utf8(&bytes).unwrap());
        let symbols = file_symbols(file, &bytes, &legacy).unwrap().unwrap();
        assert!(!symbols.c_fallback);
        assert!(symbols.spans.iter().any(|s| s.name == "inet_alloc_ifa"));
        Some(symbols)
    };
    let change = Change {
        old_oid: Some("base".into()),
        renamed_from: None,
        old_lines: None,
        lines: None,
        deleted: false,
    };
    let mut report = FunctionReport {
        mapped: Default::default(),
        fresh: Default::default(),
        partial: vec![],
    };
    report.record(file, file, &change, read("new"), read("old"));
    assert!(report.fresh.is_empty() && report.partial.is_empty());
}
