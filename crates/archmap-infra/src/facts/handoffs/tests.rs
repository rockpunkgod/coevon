use super::*;
use serde_json::json;

struct Fixture {
    dir: tempfile::TempDir,
    defs: Vec<Function>,
}

impl Fixture {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
            defs: vec![],
        }
    }
    fn file(&mut self, file: &str, source: &str, names: &[&str]) {
        let path = self.dir.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, source).unwrap();
        let lines: Vec<_> = source.lines().collect();
        for &name in names {
            let (i, line) = lines
                .iter()
                .enumerate()
                .find(|(_, line)| line.contains(&format!(" {name}(")) && line.contains('{'))
                .unwrap();
            let last = if line.ends_with('}') {
                i
            } else {
                i + lines[i..].iter().position(|l| l.starts_with('}')).unwrap()
            };
            self.defs.push(Function {
                file: file.into(),
                key: format!("{file}.{name}"),
                name: name.into(),
                kind: "function".into(),
                linked: true,
                line: i as u64 + 1,
                end_line: last as u64 + 1,
            });
        }
    }
    fn read(&self, rows: &[Value]) -> Additions {
        collect(
            &dunce::canonicalize(self.dir.path()).unwrap(),
            &self.defs,
            rows,
            &AtomicBool::new(false),
        )
        .unwrap()
    }
}

#[test]
fn calls_in_alternative_bodies_use_the_linked_key_and_suppress_cbm_by_short_name() {
    let mut fx = Fixture::new();
    fx.file("lib.c","void local(void) {}\nvoid public(void) {}\nstatic void hidden(void) {}\nvoid existing(void) {}\nvoid ambiguous(void) {}\n",&["local","public","hidden","existing","ambiguous"]);
    fx.file("more.c", "void ambiguous(void) {}\n", &["ambiguous"]);
    fx.file(
        "port.h",
        r#"static void local(void) {}
void pump(void) {
    ITER(item) { local(); }
    /* public(); */ trace("hidden()");
}
#if ALT
void pump(void) {
    ITER(item) { public(); existing(); hidden(); ambiguous(); }
    slot->existing(); obj.existing(); ns::existing();
    void (*fp)(void);
#define WRAP() \
    existing()
}
#endif
"#,
        &["local", "pump"],
    );
    let mut other = fx.defs.last().unwrap().clone();
    other.linked = false;
    other.key = "unlinked:pump".into();
    other.line = 7;
    other.end_line = 13;
    fx.defs.push(other);
    fx.defs.push(Function {
        name: "void".into(),
        key: "lib.c.void".into(),
        ..fx.defs[0].clone()
    });
    fx.defs.push(Function {
        key: "another.existing".into(),
        name: "Receiver.existing".into(),
        file: "other.rs".into(),
        ..fx.defs[0].clone()
    });
    let result = fx.read(&[json!(["port.h.pump", "another.existing"])]);
    assert_eq!(
        result.calls,
        BTreeSet::from([
            ("port.h.pump".into(), "port.h.local".into()),
            ("port.h.pump".into(), "lib.c.public".into())
        ])
    );
    assert!(result.hands_off.is_empty());
}

#[test]
fn file_scope_callback_objects_do_not_call_unrelated_external_functions() {
    let mut fx = Fixture::new();
    fx.file(
        "lib.c",
        "void hook(void) {}\nvoid notify(void) {}\nvoid flush(void) {}\n",
        &["hook", "notify", "flush"],
    );
    fx.file(
        "app.c",
        "static void actual(void) {}\n\
         static void (*hook)(void) = actual;\n\
         typedef void (*callback)(void);\n\
         static callback notify = actual;\n\
         extern void flush(void);\n\
         void run(void) { hook(); notify(); flush(); }\n",
        &["actual", "run"],
    );
    assert_eq!(
        fx.read(&[]).calls,
        BTreeSet::from([("app.c.run".into(), "lib.c.flush".into())])
    );
}

#[test]
fn function_values_require_a_value_slot_and_an_unshadowed_function() {
    let mut fx = Fixture::new();
    let names = [
        "argument",
        "assign",
        "initial",
        "returning",
        "left",
        "right",
        "param",
        "local",
        "global",
        "field",
        "macro_cb",
        "registered",
        "ignored",
    ];
    let library = names
        .iter()
        .map(|name| format!("void {name}(void) {{}}\n"))
        .collect::<String>();
    fx.file("callbacks.c", &library, &names);
    fx.file(
        "pipe.c",
        r#"#define macro_cb 3
int global;
struct device { int field; };
void route(int param) {
    int local;
    use(argument); slot = &assign; handler slots[] = { initial };
    slot = ready ? left : right;
    use(local); use(param); use(global); use(field); use(macro_cb);
    use(obj.field); use(route); use(ignored == slot);
    use(sizeof(ignored)); use(typeof(ignored)); use(container_of(obj, type, ignored));
    use(timer_container_of(obj, nested(ignored))); use(from_timer(obj, ignored));
    use(offsetof(type, ignored)); static_call_update(ignored, ignored);
    DEFINE_STATIC_CALL_FALLBACK(ignored, ignored);
    ops->run = registered; struct device_ops ops2 = { .run = registered };
    return returning;
}
EXPORT_SYMBOL_GPL(route);
"#,
        &["route"],
    );
    let a = fx.read(&[]);
    let values: BTreeSet<_> = a
        .hands_off
        .iter()
        .map(|e| (e.to.rsplit('.').next().unwrap(), e.site))
        .collect();
    assert_eq!(
        values,
        BTreeSet::from([
            ("argument", HandoffSite::Argument),
            ("assign", HandoffSite::Value),
            ("initial", HandoffSite::Value),
            ("left", HandoffSite::Value),
            ("right", HandoffSite::Value),
            ("returning", HandoffSite::Value)
        ])
    );
    let edge = a
        .hands_off
        .iter()
        .find(|e| e.site == HandoffSite::Argument)
        .unwrap();
    assert_eq!((&*edge.via, &*edge.file, edge.line), ("use", "pipe.c", 6));
    assert_eq!(serde_json::to_value(edge).unwrap()["kind"], "hands_off");
    assert_eq!(a.exports["pipe.c.route"], "EXPORT_SYMBOL_GPL");
}

#[test]
fn registrar_positions_are_shared_with_cpp_and_other_arguments_are_ignored() {
    for (api, expected) in [
        ("NF_HOOK", vec![7]),
        ("NF_HOOK_LIST", vec![7]),
        ("NF_HOOK_COND", vec![7]),
        ("nf_hook", vec![7]),
        ("INDIRECT_CALL_1", vec![1]),
        ("INDIRECT_CALL_2", vec![1, 2]),
        ("INDIRECT_CALL_3", vec![1, 2, 3]),
        ("INDIRECT_CALL_4", vec![1, 2, 3, 4]),
        ("INDIRECT_CALL_INET", vec![1, 2]),
        ("INDIRECT_CALL_INET_1", vec![1]),
        ("indirect_call_gro_receive", vec![0, 1]),
        ("indirect_call_gro_receive_inet", vec![1, 2]),
        ("call_gro_receive", vec![0]),
        ("call_rcu", vec![1]),
        ("call_rcu_hurry", vec![1]),
        ("timer_setup", vec![1]),
        ("INIT_WORK", vec![1]),
        ("pthread_create", vec![2]),
        ("xTaskCreate", vec![0]),
        ("osThreadNew", vec![0]),
        ("k_work_init", vec![1]),
    ] {
        assert_eq!(
            crate::scanner::handoff_slots(&format!("{api}(")),
            Some(expected),
            "{api}"
        );
    }
    let mut fx = Fixture::new();
    fx.file("driver.cpp", "void complete() {}\nvoid missed() {}\nvoid run() {\n call_rcu(missed, &complete); other(missed); missed();\n}\n",&["complete","missed","run"]);
    let a = fx.read(&[]);
    assert!(a.calls.is_empty());
    assert_eq!(a.hands_off.len(), 1);
    assert_eq!(a.hands_off[0].site, HandoffSite::Registrar);
    assert_eq!(a.hands_off[0].to, "driver.cpp.complete");
}

#[test]
fn field_dispatch_uses_both_the_declared_struct_and_the_registered_field() {
    let mut fx = Fixture::new();
    fx.file(
        "tables.c",
        r#"void reader(void) {}
void writer(void) {}
void foreign(void) {}
struct input input_ops = { .run = reader, .stop = writer };
struct output out_ops = { .run = foreign };
"#,
        &["reader", "writer", "foreign"],
    );
    fx.file(
        "io.c",
        r#"void drive(const struct input *p) {
    p->run(); INDIRECT_CALL_1(p->run, reader, 0);
}
void wrong(void *p) {
    p->run();
}
"#,
        &["drive", "wrong"],
    );
    let a = fx.read(&[]);
    assert_eq!(
        a.hands_off
            .iter()
            .map(|e| (&*e.from, &*e.to, e.site))
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            ("io.c.drive", "tables.c.reader", HandoffSite::Registrar),
            ("io.c.drive", "tables.c.reader", HandoffSite::Dispatch)
        ])
    );
}

#[test]
fn two_bodies_sharing_a_line_keep_their_own_transfers() {
    let mut fx = Fixture::new();
    fx.file(
        "compact.c",
        "void cb() {}\nvoid first() { send(cb); } void second() { cb(); }\n",
        &["cb", "first", "second"],
    );
    let a = fx.read(&[]);
    assert_eq!(
        a.calls,
        BTreeSet::from([("compact.c.second".into(), "compact.c.cb".into())])
    );
    assert_eq!(a.hands_off.len(), 1);
    assert_eq!(a.hands_off[0].from, "compact.c.first");
}

#[test]
fn headers_and_tokens_after_the_matching_body_do_not_make_edges() {
    let mut fx = Fixture::new();
    fx.file(
        "library.c",
        "void METHODDEF() {}\nvoid LOCAL() {}\nvoid one() {}\nvoid two() {}\nvoid cookie() {}\n",
        &["METHODDEF", "LOCAL", "one", "two", "cookie"],
    );
    let src = r#"METHODDEF(void) /* { */
start(int c)
{
#ifdef CHOICE
  if (c) {
#else
  if (other) {
#endif
    trace("}"); one();
  }
} void unindexed(void) { two(); relay(cookie); }
void honest(void) { LOCAL(); }
"#;
    fx.file("body.c", src, &["honest"]);
    fx.defs.push(Function {
        key: "body.c.start".into(),
        name: "start".into(),
        file: "body.c".into(),
        line: 1,
        end_line: 12,
        ..fx.defs[0].clone()
    });
    let a = fx.read(&[]);
    assert_eq!(
        a.calls,
        BTreeSet::from([
            ("body.c.start".into(), "library.c.one".into()),
            ("body.c.honest".into(), "library.c.LOCAL".into())
        ])
    );
    assert!(a.hands_off.is_empty());
}

#[test]
fn cpp_headers_keep_registrars_and_c_nested_tags_keep_body_calls() {
    let mut fx = Fixture::new();
    fx.file("lib.c", "void reset() {}\nvoid cb() {}\n", &["reset", "cb"]);
    let widget = "class Widget {\n void reset() { reset(); notify(cb); }\n};\n";
    fx.file("widget.h", widget, &["reset"]);
    let m = fx.defs.last_mut().unwrap();
    m.name = "Widget.reset".into();
    m.kind = "method".into();
    fx.file(
        "generic.h",
        "template <class T>\nvoid update() { reset(); notify(cb); worker_thread.Create(0, cb); }\n",
        &["update"],
    );
    fx.file(
        "ordinary.h",
        "struct outer { struct inner x; };\nstatic inline void visit() { EACH(i) { reset(); } }\n",
        &["visit"],
    );
    fx.defs.push(Function {
        kind: "class".into(),
        name: "outer.inner".into(),
        file: "ordinary.h".into(),
        line: 1,
        end_line: 1,
        ..fx.defs[0].clone()
    });
    let a = fx.read(&[]);
    assert_eq!(
        a.calls,
        BTreeSet::from([("ordinary.h.visit".into(), "lib.c.reset".into())])
    );
    assert_eq!(
        a.hands_off
            .iter()
            .map(|e| (e.site, e.via.as_str()))
            .collect::<Vec<_>>(),
        [(HandoffSite::Registrar, "worker_thread.Create")]
    );
}

#[test]
fn iterator_calls_respect_macros_callback_parameters_and_locals() {
    let mut fx = Fixture::new();
    fx.file(
        "lib.c",
        "void macro_fn() {}\nvoid count() {}\nvoid local() {}\nvoid visit() {}\n",
        &["macro_fn", "count", "local", "visit"],
    );
    fx.file("iter.c","#define macro_fn(c) 0\nvoid iter(int (*count)(int)) {\n int (*local)(int) = 0;\n EACH(x) { count(x); local(x); macro_fn(x); visit(); }\n}\n",&["iter"]);
    assert_eq!(
        fx.read(&[]).calls,
        BTreeSet::from([("iter.c.iter".into(), "lib.c.visit".into())])
    );
}

#[test]
fn tags_members_and_non_identifier_callees_have_distinct_value_semantics() {
    let mut fx = Fixture::new();
    fx.file(
        "local.c",
        r#"void widget_packet_receive(int n) {}
void width() {}
void node() {}
void send_cb() {}
void extract(void *p) {
 use(offsetofend(struct widget_packet_receive, width));
 use(sizeof_field(struct widget_packet_receive, width));
 struct widget_packet_receive *w = list_entry(p, struct widget_packet_receive, node);
 sink(sizeof(struct widget_packet_receive)); sink((enum widget_packet_receive)x);
 b->attach(b, send_cb);
 (*fp)(b, send_cb);
 receive(send_cb);
}
"#,
        &[
            "widget_packet_receive",
            "width",
            "node",
            "send_cb",
            "extract",
        ],
    );
    let a = fx.read(&[]);
    assert_eq!(a.hands_off.len(), 3);
    assert!(a.hands_off.iter().all(|e| e.to == "local.c.send_cb"));
    assert_eq!(
        a.hands_off
            .iter()
            .map(|e| (e.site, e.via.as_str()))
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([(HandoffSite::Argument, "receive"), (HandoffSite::Value, "")])
    );
}

#[test]
fn inline_route_helpers_follow_typed_assignments_as_possible_transfers() {
    let mut fx = Fixture::new();
    fx.file(
        "route.c",
        r#"void deliver() {}
void forward() {}
void send() {}
void unrelated() {}
void register_paths(struct rtable *rt, struct other *different) {
    rt->dst.input = deliver;
    if (remote) rt->dst.input = &forward;
    rt->dst.output = send;
    different->dst.input = unrelated;
    rt->queue.input = unrelated;
    rt->dst.output = choose(unrelated);
    { void (*deliver)() = 0; rt->dst.output = deliver; }
}
"#,
        &["deliver", "forward", "send", "unrelated", "register_paths"],
    );
    fx.file(
        "packet.c",
        r#"void receive(struct sk_buff *packet) {
    dst_input(packet);
}
void transmit(struct sk_buff *p) { dst_output(net, sk, p); }
void wrong_type(struct object *p) { dst_input(p); }
void shadow(struct sk_buff *p, int (*dst_input)(void *)) { dst_input(p); }
void wrong_args(struct sk_buff *p) { dst_output(p); }
"#,
        &["receive", "transmit", "wrong_type", "shadow", "wrong_args"],
    );
    let a = fx.read(&[]);
    let routes: BTreeSet<_> = a
        .hands_off
        .iter()
        .filter(|e| e.site == HandoffSite::Dispatch)
        .map(|e| (e.from.as_str(), e.to.as_str(), e.line, e.via.as_str()))
        .collect();
    assert_eq!(
        routes,
        BTreeSet::from([
            ("packet.c.receive", "route.c.deliver", 2, "rtable.dst.input"),
            ("packet.c.receive", "route.c.forward", 2, "rtable.dst.input"),
            ("packet.c.transmit", "route.c.send", 4, "rtable.dst.output"),
        ])
    );
    assert!(!a
        .calls
        .iter()
        .any(|(from, _)| from.starts_with("packet.c.")));
}

#[test]
fn generic_carriers_do_not_dispatch_to_unrelated_subscribers() {
    let mut fx = Fixture::new();
    fx.file(
        "carrier.c",
        r#"void first() {}
void second() {}
struct notifier_block net = { .notifier_call = first };
struct notifier_block clock = { .notifier_call = second };
struct net_protocol packet = { .handler = first };
void notify(struct notifier_block *nb) { nb->notifier_call(nb,0,0); }
void packet_in(struct net_protocol *p) { p->handler(0); }
"#,
        &["first", "second", "notify", "packet_in"],
    );
    let a = fx.read(&[]);
    assert_eq!(a.hands_off.len(), 1);
    assert_eq!(a.hands_off[0].via, "net_protocol.handler");
    assert_eq!(a.hands_off[0].to, "carrier.c.first");
}

#[test]
fn c_headers_require_cpp_source_evidence_for_a_qualified_index_row() {
    let mut fx = Fixture::new();
    fx.file("api.c", "void sample() {}\n", &["sample"]);
    fx.file("attr.h", "extern inline int ATTR\nfirst(void) { return 0; }\nvoid walk() { EACH(i) { sample(); } }\n", &["walk"]);
    fx.defs.push(Function {
        file: "attr.h".into(),
        name: "ATTR.first".into(),
        key: "attr.first".into(),
        kind: "method".into(),
        linked: true,
        line: 1,
        end_line: 2,
    });
    fx.file(
        "comment.h",
        "/*\n  class of hardware\n*/\nvoid visit() { log(\"std::x\"); EACH(i) { sample(); } }\n",
        &["visit"],
    );
    fx.defs.push(Function {
        file: "comment.h".into(),
        name: "ATTR.noise".into(),
        key: "fake.row".into(),
        kind: "method".into(),
        linked: false,
        line: 1,
        end_line: 1,
    });
    assert_eq!(
        fx.read(&[]).calls,
        BTreeSet::from([
            ("attr.h.walk".into(), "api.c.sample".into()),
            ("comment.h.visit".into(), "api.c.sample".into())
        ])
    );
    assert!(cxx_header("extern \"C++\" { void run(); }", &[]));
}

#[test]
fn apostrophes_do_not_hide_cpp_header_evidence() {
    let mut fx = Fixture::new();
    fx.file("lib.c", "void on_tick(void) {}\n", &["on_tick"]);
    for (file, prefix, body) in [
        (
            "sep.h",
            "constexpr unsigned ticks = 48'000;",
            "*slot = on_tick; EACH(i) { on_tick(); }",
        ),
        (
            "err.h",
            "#error this header won't build as C \\\n or without a C++ compiler",
            "*slot = on_tick; EACH(i) { on_tick(); }",
        ),
        (
            "cbk.h",
            "constexpr unsigned width = 1'024;",
            "for (fn_t on_tick : table) { *slot = on_tick; } EACH(i) { on_tick(); }",
        ),
    ] {
        let source = format!(
            "{prefix}\nnamespace board {{ int ticks; }}\n// The board's timer.\n\
             typedef void (*fn_t)(void);\nfn_t table[1];\n\
             static inline void arm(fn_t *slot) {{ {body} }}\n"
        );
        assert!(cxx_header(&source, &[]), "{file}");
        fx.file(file, &source, &["arm"]);
    }
    assert!(!cxx_header("char marker = '\\''; // namespace x {\n", &[]));
    let result = fx.read(&[]);
    assert!(result.calls.is_empty(), "{:?}", result.calls);
    assert!(result.hands_off.is_empty(), "{:?}", result.hands_off);
}

#[test]
fn closing_an_open_conditional_keeps_the_rest_of_the_function() {
    let mut fx = Fixture::new();
    let source = "void step() {}\nvoid choose(int n) {\n#ifdef FIRST\n if(n)\n#else\n if (n) {\n#endif\n n++;\n#ifndef FIRST\n }\n#endif\n EACH(i){ step(); }\n}\n";
    fx.file("branch.c", source, &["step", "choose"]);
    let start = source.find("void choose").unwrap();
    assert_eq!(
        body_span(&source[start..], None).unwrap().end,
        source.len() - start
    );
    assert!(fx
        .read(&[])
        .calls
        .contains(&("branch.c.choose".into(), "branch.c.step".into())));
}

#[test]
fn declared_return_types_and_braced_constructor_initializers_precede_the_body() {
    let mut fx = Fixture::new();
    fx.file(
        "types.c",
        "void send() {}\nstruct item { int size; } build(void) { EACH(i) { send(); } }\n",
        &["send", "build"],
    );
    let ctor = "Pump::Pump() : limit_{1}, slots_{2} { worker_thread.Create(this, wake); }";
    fx.file(
        "pump.cpp",
        &format!("void wake() {{}}\n{ctor}\n"),
        &["wake"],
    );
    fx.defs.push(Function {
        file: "pump.cpp".into(),
        name: "Pump.Pump".into(),
        key: "ctor".into(),
        kind: "constructor".into(),
        linked: true,
        line: 2,
        end_line: 2,
    });
    let a = fx.read(&[]);
    assert!(a
        .calls
        .contains(&("types.c.build".into(), "types.c.send".into())));
    assert!(a
        .hands_off
        .iter()
        .any(|e| e.from == "ctor" && e.to == "pump.cpp.wake" && e.site == HandoffSite::Registrar));
    assert_eq!(
        ctor[body_span(ctor, None).unwrap()].trim(),
        "worker_thread.Create(this, wake);"
    );
}

#[test]
fn an_enumerator_prevents_cross_file_value_resolution_but_keeps_a_local_function() {
    let mut fx = Fixture::new();
    fx.file("state.h", "typedef enum { idle, running } state;\n", &[]);
    fx.defs.push(Function {
        file: "state.h".into(),
        name: "state".into(),
        key: "state".into(),
        kind: "type".into(),
        linked: false,
        line: 1,
        end_line: 1,
    });
    fx.file(
        "read.c",
        "void read_state() { status = running; report(running); }\n",
        &["read_state"],
    );
    fx.file(
        "engine.c",
        "void running() {}\nvoid register_engine() { callback = running; }\n",
        &["running", "register_engine"],
    );
    let a = fx.read(&[]);
    assert_eq!(a.hands_off.len(), 1);
    assert_eq!(
        (a.hands_off[0].from.as_str(), a.hands_off[0].to.as_str()),
        ("engine.c.register_engine", "engine.c.running")
    );
}

#[test]
fn prototypes_in_the_source_or_a_direct_include_keep_cross_file_function_values() {
    let mut fx = Fixture::new();
    fx.file(
        "fw_a/state.h",
        "typedef enum { idle, running } state;\n",
        &[],
    );
    fx.defs.push(Function {
        file: "fw_a/state.h".into(),
        name: "state".into(),
        key: "state".into(),
        kind: "type".into(),
        linked: false,
        line: 1,
        end_line: 1,
    });
    fx.file(
        "fw_b/fn.c",
        "int running(void) { return 0; }\n",
        &["running"],
    );
    fx.file("fw_b/fn.h", "extern int running(void);\n", &[]);
    fx.file("fw_b/forwarded.h", "#include \"fn.h\"\n", &[]);
    fx.file("fw_b/object.h", "extern int (*running)(void);\n", &[]);
    for (file, prefix) in [
        ("fw_a/use.c", "#include \"state.h\""),
        ("fw_b/use.c", "#include \"fn.h\""),
        ("fw_b/source.c", "int running(void);"),
        ("fw_b/indirect.c", "#include \"forwarded.h\""),
        ("fw_b/object.c", "#include \"object.h\""),
        ("fw_a/missing.c", "#include \"fn.h\""),
    ] {
        fx.file(
            file,
            &format!("{prefix}\nvoid install(void) {{ callback = running; consume(running); }}\n"),
            &["install"],
        );
    }
    let edges = fx.read(&[]).hands_off;
    assert_eq!(
        edges
            .iter()
            .map(|e| (e.file.as_str(), e.site))
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            ("fw_b/source.c", HandoffSite::Value),
            ("fw_b/source.c", HandoffSite::Argument),
            ("fw_b/use.c", HandoffSite::Value),
            ("fw_b/use.c", HandoffSite::Argument),
        ])
    );
    assert!(edges.iter().all(|e| e.to == "fw_b/fn.c.running"));
}

#[test]
fn cpp_enums_do_not_suppress_c_function_values() {
    let mut fx = Fixture::new();
    fx.file(
        "motor.c",
        "void start(void) {}\nvoid stop(void) {}\nvoid fast(void) {}\nvoid slow(void) {}\n",
        &["start", "stop", "fast", "slow"],
    );
    fx.file(
        "panel.cpp",
        "enum class Cmd { start, stop };\nenum Mode { fast };\nvoid panel() {}\n",
        &["panel"],
    );
    fx.file(
        "mode.h",
        "enum class Speed { slow };\nvoid controller() {}\n",
        &["controller"],
    );
    fx.file(
        "app.c",
        "void wire(void) { callback = start; register_cb(stop); callback = fast; callback = slow; }\n",
        &["wire"],
    );
    assert_eq!(
        fx.read(&[])
            .hands_off
            .iter()
            .map(|e| (e.to.as_str(), e.site))
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            ("motor.c.start", HandoffSite::Value),
            ("motor.c.stop", HandoffSite::Argument),
            ("motor.c.fast", HandoffSite::Value),
            ("motor.c.slow", HandoffSite::Value),
        ])
    );
}
