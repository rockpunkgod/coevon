use super::super::{code::Code, facts, names};
use super::*;

#[test]
fn startup_contexts_callbacks_and_registration_sites_resolve_to_definitions() {
    let temp = tempfile::tempdir().unwrap();
    let src = "\
static void service(void) {}
static void attach(void) {
    timer_setup(&clock, service, 0);
    INIT_WORK(&item, external);
    uart_callback_set(port, opaque, 0);
    struct driver_ops local = { .read = service };
    live = (struct driver_ops){ .write = &external };
    live->handler = assigned;
    live.handler = &assigned;
    live.handler = make_handler();
    /* live.handler = fake; */
}
static struct driver_ops ports[] __read_mostly = {{
#ifdef BOARD_FEATURE
    .open = &service,
#endif
    .close = external,
}};
module_init(service);
fs_initcall(external);
early_param(\"trace\", ambiguous);
module_exit(assigned);
";
    std::fs::write(temp.path().join("board.c"), src).unwrap();
    let mut input = Input {
        definitions: vec![
            def("local", "service", "board.c", 1, 1),
            def("attach", "attach", "board.c", 2, 12),
            def("other", "service", "alt.c", 2, 2),
            def("external", "external", "alt.c", 4, 4),
            def("assigned", "assigned", "alt.c", 6, 6),
            def("amb1", "ambiguous", "a.c", 3, 3),
            def("amb2", "ambiguous", "b.c", 4, 4),
            def("fake", "fake", "b.c", 10, 10),
        ],
        ..Input::default()
    };
    facts::scanned(temp.path(), &mut input).unwrap();
    let code = Code::new(&input);
    assert_eq!(input.startup.len(), 2);
    assert_eq!(input.startup["local"], "module_init");
    assert_eq!(input.startup["external"], "fs_initcall");
    assert!(code.entries.is_empty());
    assert_eq!(code.contexts[0], BTreeSet::from(["启动", "定时"]));
    assert_eq!(code.contexts[3], BTreeSet::from(["任务/线程", "启动"]));
    assert!(code.contexts[1].is_empty() && code.contexts[2].is_empty());
    assert_eq!(code.scored_contexts(0), 1);
    let regs = &input.registrations;
    assert_eq!(regs.len(), 3);
    let local = &regs["local"];
    assert_eq!(local.len(), 2);
    assert!(
        matches!(&local[0].site,RegistrationSite::Table{ty:Some(t),object:Some(o),owner:Some(f)} if t=="driver_ops" && o=="local" && f=="attach")
    );
    assert_eq!(local[1].field, "open");
    assert_eq!(local[1].line, 15);
    assert!(
        matches!(&local[1].site,RegistrationSite::Table{ty:Some(t),object:Some(o),owner:None} if t=="driver_ops" && o=="ports")
    );
    assert!(
        matches!(&regs["external"][0].site,RegistrationSite::Table{ty:Some(t),owner:Some(f),..} if t=="driver_ops" && f=="attach")
    );
    assert_eq!(regs["assigned"].len(), 2);
    assert!(regs["assigned"].iter().all(|r| r.field == "handler"
        && matches!(&r.site,RegistrationSite::Assignment{owner} if owner=="attach")));
}

#[test]
fn inline_callbacks_and_extension_points_keep_their_enclosing_function() {
    let temp = tempfile::tempdir().unwrap();
    let files=[
        ("plugin.ts", "export function activate(ctx) {\n vscode.commands.registerCommand('board.reset', reset);\n setInterval(() => { refresh(); }, 1);\n}\n"),
        ("service.py", "def start(self):\n    Thread(target=self.work)\ndef work(self):\n    pass\n"),
        ("runner.rs", "fn launch() {\n tokio::spawn(async move { refresh(); });\n}\n"),
        ("board.c", "void setup(void) {\n timer_setup(&timer, ops->tick, 0);\n}\nvoid tick(void) {}\n"),
        ("boot.go","func launch() {\n go func() { work() }()\n}\n"),
    ];
    for (name, text) in files {
        std::fs::write(temp.path().join(name), text).unwrap();
    }
    let mut input = Input {
        definitions: vec![
            def("a", "activate", "plugin.ts", 1, 4),
            def("s", "start", "service.py", 1, 2),
            def("w", "Service.work", "service.py", 3, 4),
            def("r", "launch", "runner.rs", 1, 3),
            def("setup", "setup", "board.c", 1, 3),
            def("tick", "tick", "board.c", 4, 4),
            def("g", "launch", "boot.go", 1, 3),
        ],
        ..Input::default()
    };
    facts::scanned(temp.path(), &mut input).unwrap();
    let code = Code::new(&input);
    assert_eq!(
        code.contexts[0],
        BTreeSet::from(["入口", "定时", "宿主扩展点"])
    );
    assert!(code.contexts[1].is_empty());
    for i in [2, 3, 6] {
        assert!(code.contexts[i].contains("任务/线程"));
    }
    assert!(!code.contexts[4].contains("定时"));
    assert!(code.contexts[5].contains("定时"));
}

#[test]
fn callback_names_require_an_interrupt_caller_unless_the_name_is_specific() {
    let names = [
        "HAL_PortCallback",
        "adc_irq_handler",
        "portIsr",
        "UART_IRQHandler",
        "receive_cb",
        "log_cb",
        "sampleCallback",
    ];
    let mut input = Input::default();
    for (i, n) in names.iter().enumerate() {
        let line = i as u64 + 1;
        input.definitions.push(def(n, n, "irq.c", line, line));
        input.contexts.push((
            if i == 3 { "中断" } else { "中断回调" }.into(),
            "irq.c".into(),
            line,
        ));
    }
    input.calls = vec![
        ("UART_IRQHandler".into(), "receive_cb".into()),
        ("log_cb".into(), "sampleCallback".into()),
    ];
    let code = Code::new(&input);
    for i in [0, 1, 2, 4] {
        assert!(code.contexts[i].contains("中断回调"));
    }
    assert!(code.contexts[3].contains("中断"));
    assert!(code.contexts[5].is_empty() && code.contexts[6].is_empty());
}

#[test]
fn registered_starts_rank_by_reach_then_location_and_skip_refused_anchors() {
    let mut input = Input {
        definitions: vec![
            def("boot", "boot", "init.c", 1, 5),
            def("left", "left", "a.c", 7, 11),
            def("right", "right", "b.c", 1, 4),
            def("leaf", "leaf", "c.c", 1, 5),
            def("deep", "deep", "deep.c", 1, 5),
            def("mid", "mid", "deep.c", 8, 12),
            def("wire", "wire", "driver.c", 1, 4),
        ],
        calls: vec![
            ("left".into(), "leaf".into()),
            ("right".into(), "leaf".into()),
            ("deep".into(), "mid".into()),
            ("mid".into(), "leaf".into()),
            ("leaf".into(), "mid".into()),
        ],
        ..Input::default()
    };
    input.contexts.push(("启动".into(), "init.c".into(), 1));
    input.startup.insert("boot".into(), "core_initcall".into());
    for key in ["right", "leaf", "left", "deep"] {
        input.registrations.insert(
            key.into(),
            vec![Registration {
                file: "driver.c".into(),
                line: 1,
                field: "poll".into(),
                site: RegistrationSite::Assignment {
                    owner: "wire".into(),
                },
            }],
        );
    }
    let start = |map: Value| {
        let first = &map["stages"][0]["nodes"][0];
        assert_eq!(map["start"], first["id"]);
        (
            first["title"].as_str().unwrap().to_owned(),
            first["what"].as_str().unwrap().to_owned(),
        )
    };
    // All three mutually independent roots reach the same two functions. File order breaks the tie.
    let (name, what) = start(compose(&input, "zh-CN", &mut |_| true));
    assert_eq!(name, "left");
    assert!(what.contains("在 wire 里赋给 poll"));
    assert_eq!(
        start(compose(&input, "en", &mut |a| a != "a.c:left")).0,
        "right"
    );
    input.calls.push(("mid".into(), "boot".into()));
    input
        .definitions
        .push(def("more", "more", "deep.c", 17, 21));
    input.calls.push(("deep".into(), "more".into()));
    assert_eq!(start(compose(&input, "zh-CN", &mut |_| true)).0, "deep");
    let (fallback, _) = start(compose(&input, "zh-CN", &mut |anchor| {
        anchor == "init.c:boot"
    }));
    assert_eq!(fallback, "boot");
    input.registrations.clear();
    assert_eq!(start(compose(&input, "zh-CN", &mut |_| true)).0, "boot");
    input.definitions.push(def("main", "main", "app.c", 1, 5));
    assert_eq!(start(compose(&input, "en", &mut |_| true)).0, "main");
}

#[test]
fn kernel_build_programs_do_not_supply_the_subsystems_main() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(tmp.path()).unwrap();
    for dir in ["include/linux", "kernel/sched", "init", "drivers"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    for file in [
        "include/linux/kernel.h",
        "Makefile",
        "Kbuild",
        "init/main.c",
    ] {
        std::fs::write(root.join(file), "").unwrap();
    }
    let source = root.join("kernel/sched");
    for (file, text) in [
        ("Makefile", "hostprogs := genheaders # utility\n"),
        ("genheaders.c", "int main(void) {}"),
        (
            "offsets.c",
            "#define COMPILE_OFFSETS\n#include <linux/kbuild.h>\nint main(void) {}",
        ),
        ("core.c", "void schedule(void) {}"),
    ] {
        std::fs::write(source.join(file), text).unwrap();
    }
    let mut input = Input {
        definitions: vec![
            def("tool", "main", "genheaders.c", 1, 1),
            def("offsets", "main", "offsets.c", 3, 3),
            def("sched", "schedule", "core.c", 1, 1),
        ],
        ..Input::default()
    };
    input.exports.insert("sched".into(), "EXPORT_SYMBOL".into());
    kernel_tree::subsystem(&source, &mut input);
    let code = Code::new(&input);
    assert_eq!(code.len(), 1);
    assert_eq!(code.select_start(&mut |_| true), Some(0));
    assert_eq!(code.select_start(&mut |_| false), None);
}

#[test]
fn a_callback_can_enter_a_shared_stage_without_jumping_to_its_indirect_successors() {
    let input = Input {
        definitions: vec![
            def("rx", "receive", "port.c", 1, 7),
            def("parse", "parse", "input.c", 1, 7),
            def("aux", "helper", "input.c", 9, 14),
        ],
        calls: vec![("rx".into(), "parse".into()), ("rx".into(), "aux".into())],
        ..Input::default()
    };
    let mut code = Code::new(&input);
    code.start = Some(0);
    // Part 1 and part 2 are shared. Part 3 is reachable only through part 2.
    let parts = parts::Parts {
        list: vec![vec![]; 4],
        names: vec![String::new(); 4],
        part_of: vec![0, 1, 1],
        flow: vec![
            vec![0, 2, 1, 0],
            vec![0, 0, 1, 0],
            vec![0, 1, 0, 1],
            vec![0, 1, 1, 0],
        ],
    };
    assert_eq!(order::Order::new(&code, &parts).main, [0, 1]);
    // A call to an auxiliary anchor alone cannot justify a second link to the title.
    let mut taken = steps::Taken::new(3);
    taken.assigned = vec![Some("A1".into()), Some("B1".into()), Some("B1".into())];
    taken.heads = vec![0, 1];
    let between = between::Between::new(&input, &code, &taken, &Words::new("en"));
    assert_eq!(
        between.links,
        [json!({"from":"A1", "to":"B1", "label":"Direct call"})]
    );
}

#[test]
fn a_stage_uses_distinct_calling_members_and_breaks_ties_by_size() {
    let w = Words::new("zh-CN");
    let parts = vec![["plugin", "core", "small", "util"]
        .map(str::to_owned)
        .to_vec()];
    let weights = [
        ("plugin/p.c", 9),
        ("core/c.c", 4),
        ("small/one.c", 1),
        ("small/two.c", 1),
        ("util/u.c", 1),
    ]
    .map(|(f, n)| (f.to_owned(), n))
    .into_iter()
    .collect();
    let mut calls = [
        ("small/one.c", "util/u.c", 40),
        ("small/two.c", "util/u.c", 50),
        ("plugin/p.c", "core/c.c", 1),
    ]
    .map(|(a, b, n)| ((a.to_owned(), b.to_owned()), n))
    .into_iter()
    .collect();
    assert_eq!(
        names::part_names(&parts, &weights, &calls, "x", &w),
        ["core 等"]
    );
    calls.insert(("core/c.c".into(), "util/u.c".into()), 1);
    assert_eq!(
        names::part_names(&parts, &weights, &calls, "x", &w),
        ["plugin 等"]
    );
    calls.insert(("core/c.c".into(), "plugin/p.c".into()), 1);
    assert_eq!(
        names::part_names(&parts, &weights, &calls, "x", &w),
        ["plugin 等"]
    );
}

#[test]
fn startup_and_registration_details_are_localized_in_all_six_languages() {
    let mut input = Input {
        definitions: vec![def("entry", "boot", "board.c", 1, 5)],
        ..Input::default()
    };
    input.contexts.push(("启动".into(), "board.c".into(), 1));
    input.startup.insert("entry".into(), "SYS_INIT".into());
    for (lang, _) in crate::i18n::LANGUAGES {
        let words = Words::new(lang);
        let map = compose(&input, lang, &mut |_| true);
        let what = map["stages"][0]["nodes"][0]["what"].as_str().unwrap();
        assert!(what.contains("SYS_INIT"));
        assert!(!what.contains(&words.say(
            "first-map-step-scanned",
            &[("kinds", words.context("启动").into())]
        )));
        assert!(!what.contains(&words.say("first-map-step-callers-none", &[])));
        for (key, args) in [
            (
                "first-map-step-registered",
                vec![("member", "ops.poll".into())],
            ),
            (
                "first-map-step-assigned",
                vec![("owner", "install".into()), ("field", "poll".into())],
            ),
        ] {
            let text = words.say(key, &args);
            assert!(text.contains("poll") && !text.contains(key));
        }
    }
}

#[test]
fn callback_keys_bind_to_the_definition_or_its_class_and_keep_closures_inline() {
    let temp = tempfile::tempdir().unwrap();
    let mut input = Input::default();
    let frames = "class Player {\nvoid Update() {}\n}\nclass Enemy {\nvoid Update() {}\n}\n";
    std::fs::write(temp.path().join("actors.cs"), frames).unwrap();
    input.definitions = vec![
        def("p", "Player.Update", "actors.cs", 2, 2),
        def("e", "Enemy.Update", "actors.cs", 5, 5),
    ];
    facts::scanned(temp.path(), &mut input).unwrap();
    assert_eq!(
        compose(&input, "en", &mut |_| true)["stages"][0]["lane"],
        "frame"
    );
    assert!(Code::new(&input)
        .contexts
        .iter()
        .all(|c| c.contains("帧循环")));

    let temp = tempfile::tempdir().unwrap();
    let mut input = Input::default();
    let py = "\
class Reader:
    def run(self): pass
    def start(self):
        Thread(target=self.run)
class Writer:
    def run(self): pass
    def start(self):
        Thread(target=self.run)
def launch():
    asyncio.create_task(self.chat(**kw))
    ensure_future(work(x))
    ensure_future(foreign(x))
    executor.submit(make_job(x))
def chat(): pass
def work(): pass
def x(): pass
def make_job(): pass
def closure():
    Thread(target=lambda: x())
def submitted():
    executor.submit(lambda: x())
";
    std::fs::write(temp.path().join("workers.py"), py).unwrap();
    std::fs::write(
        temp.path().join("worker.cpp"),
        "void launch() {\n std::thread t([&]{tick();});\n}\n",
    )
    .unwrap();
    for (name, line, end) in [
        ("Reader.run", 2, 2),
        ("Reader.start", 3, 4),
        ("Writer.run", 6, 6),
        ("Writer.start", 7, 8),
        ("launch", 9, 13),
        ("chat", 14, 14),
        ("work", 15, 15),
        ("x", 16, 16),
        ("make_job", 17, 17),
        ("closure", 18, 19),
        ("submitted", 20, 21),
    ] {
        input
            .definitions
            .push(def(name, name, "workers.py", line, end));
    }
    input
        .definitions
        .push(def("foreign", "foreign", "other.py", 1, 2));
    input
        .definitions
        .push(def("cpp", "launch", "worker.cpp", 1, 3));
    facts::scanned(temp.path(), &mut input).unwrap();
    let code = Code::new(&input);
    let tagged: BTreeSet<_> = code
        .defs
        .iter()
        .zip(&code.contexts)
        .filter(|(_, c)| c.contains("任务/线程"))
        .map(|(f, _)| f.key.as_str())
        .collect();
    assert_eq!(
        tagged,
        BTreeSet::from([
            "Reader.run",
            "Writer.run",
            "chat",
            "work",
            "closure",
            "submitted",
            "foreign",
            "cpp"
        ])
    );
}

#[test]
fn interrupt_callbacks_propagate_through_firmware_chains_only() {
    let mut input = Input::default();
    let names = [
        "button_callback",
        "uart_rx_cb",
        "encoder_cb",
        "control_tick_callback",
        "log_cb",
        "peer_cb",
        "timer_cb",
        "HAL_InputCallback",
        "TIM3_IRQHandler",
        "HAL_TIM_PeriodElapsedCallback",
        "poll_clock",
    ];
    for (i, name) in names.iter().enumerate() {
        let line = i as u64 + 1;
        input
            .definitions
            .push(def(name, name, "board.c", line, line));
        input.contexts.push((
            if i < 8 { "中断回调" } else { "定时" }.into(),
            "board.c".into(),
            line,
        ));
    }
    input.calls = [
        ("HAL_InputCallback", "button_callback"),
        ("button_callback", "uart_rx_cb"),
        ("TIM3_IRQHandler", "encoder_cb"),
        ("HAL_TIM_PeriodElapsedCallback", "control_tick_callback"),
        ("log_cb", "peer_cb"),
        ("peer_cb", "log_cb"),
        ("poll_clock", "timer_cb"),
    ]
    .map(|(a, b)| (a.into(), b.into()))
    .into();
    let code = Code::new(&input);
    let kept: Vec<_> = code
        .defs
        .iter()
        .zip(&code.contexts)
        .filter(|(_, c)| c.contains("中断回调"))
        .map(|(f, _)| f.name.as_str())
        .collect();
    assert_eq!(
        kept,
        [
            "button_callback",
            "uart_rx_cb",
            "encoder_cb",
            "control_tick_callback",
            "HAL_InputCallback"
        ]
    );
}

#[test]
fn setup_descriptions_prefer_external_sites_and_allow_file_scope() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("clock.c"),"void tick(void) {\n timer_setup(&t, tick, 0);\n notify();\n}\nvoid install(void) {\n timer_setup(&t, tick, 0);\n}\nDECLARE_WORK(job, drain);\nvoid drain(void) {\n flush();\n drain_queue();\n}\n").unwrap();
    let mut input = Input {
        definitions: vec![
            def("tick", "tick", "clock.c", 1, 4),
            def("install", "install", "clock.c", 5, 7),
            def("drain", "drain", "clock.c", 9, 12),
        ],
        ..Input::default()
    };
    facts::scanned(temp.path(), &mut input).unwrap();
    assert_eq!(
        input.armed["tick"],
        ("timer_setup".into(), "clock.c".into(), 6)
    );
    let map = compose(&input, "en", &mut |_| true);
    let texts: Vec<_> = map["stages"][0]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["what"].as_str())
        .collect();
    assert!(
        texts
            .iter()
            .any(|t| t.contains("Set up by timer_setup in install")),
        "{texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|t| t.contains("Set up by DECLARE_WORK at file scope")),
        "{texts:?}"
    );
}

#[test]
fn c_registrations_reject_shadowing_values_and_foreign_definitions() {
    let temp = tempfile::tempdir().unwrap();
    let src="static void (*cb)(void);\nvoid wire(struct port *p, int (*rx)(int), int on_frame) {\n p->read = rx;\n int target = 0;\n p->write = target;\n p->frame = on_frame;\n}\nstatic struct ops ops = { .read = target, .write = cb, .frame = on_frame };\nmodule_init(on_frame);\nmodule_init(target);\n";
    std::fs::write(temp.path().join("port.c"), src).unwrap();
    std::fs::write(
        temp.path().join("port.h"),
        "class Uart { public:\n int baud();\n void begin(int baud) { cfg.baud = baud; }\n};\n",
    )
    .unwrap();
    let mut input = Input {
        definitions: vec![
            def("wire", "wire", "port.c", 2, 7),
            def("rx", "rx", "lib.c", 1, 4),
            def("target", "target", "lib.c", 5, 8),
            def("cb", "cb", "lib.c", 9, 12),
            def("frame", "on_frame", "app.py", 1, 2),
            def("py", "target", "app.py", 4, 6),
            def("baud", "Uart.baud", "port.h", 2, 2),
            def("begin", "Uart.begin", "port.h", 3, 3),
        ],
        ..Input::default()
    };
    facts::scanned(temp.path(), &mut input).unwrap();
    assert_eq!(input.registrations.len(), 1);
    assert_eq!(input.registrations["target"].len(), 1);
    assert_eq!(input.registrations["target"][0].line, 8);
    assert_eq!(
        input.startup.keys().map(String::as_str).collect::<Vec<_>>(),
        ["target"]
    );
}

#[test]
fn attributed_and_anonymous_tables_keep_their_object_names() {
    let temp = tempfile::tempdir().unwrap();
    let mut src = String::new();
    for (obj, attr) in [
        ("a", "__attribute__((unused))"),
        ("b", "__aligned(8)"),
        ("c", "__section(\".board\")"),
        ("d", "__attribute__((used, section(\".board\")))"),
        ("__name", ""),
    ] {
        src.push_str(&format!(
            "static struct ops {obj} {attr} = {{ .enter = start }};\n"
        ));
    }
    src.push_str("static struct { void (*fn)(void); } commands[] = {{ .fn = reset }};\n");
    src.push_str("static struct { void (*fn)(void); } __aligned(8) cmds2[] = {{ .fn = again }};\n");
    src.push_str("static union { void (*fn)(void); } __maybe_unused one = { .fn = again };\n");
    std::fs::write(temp.path().join("tables.c"), src).unwrap();
    let mut input = Input {
        definitions: vec![
            def("start", "start", "api.c", 1, 4),
            def("reset", "reset", "api.c", 6, 10),
            def("again", "again", "extra.c", 1, 4),
        ],
        ..Input::default()
    };
    facts::scanned(temp.path(), &mut input).unwrap();
    let objects: Vec<_> = input.registrations["start"]
        .iter()
        .filter_map(|r| match &r.site {
            RegistrationSite::Table { object, .. } => object.as_deref(),
            _ => None,
        })
        .collect();
    assert_eq!(objects, ["a", "b", "c", "d", "__name"]);
    assert!(
        matches!(&input.registrations["reset"][0].site,RegistrationSite::Table{ty:None,object:Some(obj),..} if obj=="commands")
    );
    let map = compose(&input, "zh-CN", &mut |_| true);
    let what = map["stages"][0]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["title"] == "reset")
        .unwrap()["what"]
        .as_str()
        .unwrap();
    assert!(what.contains("commands.fn") && !what.contains(['{', '\n']));
    for (r, expected) in input.registrations["again"].iter().zip(["cmds2", "one"]) {
        assert!(
            matches!(&r.site,RegistrationSite::Table{ty:None,object:Some(obj),..} if obj==expected)
        );
    }
    assert_eq!(input.registrations["again"].len(), 2);
    assert!(map.to_string().contains("cmds2.fn"));
}

#[test]
fn a_c_extension_does_not_choose_a_python_librarys_start() {
    let mut input = Input {
        definitions: vec![
            def("load", "load", "api.py", 1, 5),
            def("read", "read", "io.py", 1, 5),
            def("free", "free", "speedups.c", 1, 5),
        ],
        calls: vec![("load".into(), "read".into())],
        ..Input::default()
    };
    input.registrations.insert(
        "free".into(),
        vec![Registration {
            file: "speedups.c".into(),
            line: 8,
            field: "free".into(),
            site: RegistrationSite::Table {
                ty: None,
                object: None,
                owner: None,
            },
        }],
    );
    assert!(Code::new(&input).select_start(&mut |_| true).is_none());
    assert_eq!(
        compose(&input, "en", &mut |_| true)["stages"][0]["nodes"][0]["title"],
        "load"
    );
}

#[test]
fn a_small_header_does_not_name_a_stage() {
    let members = vec![["device.c", "ops.h", "io.c"].map(String::from).to_vec()];
    let weights = [
        ("device.c".into(), 20),
        ("ops.h".into(), 2),
        ("io.c".into(), 6),
    ]
    .into();
    let calls = [
        (("device.c".into(), "ops.h".into()), 1),
        (("io.c".into(), "ops.h".into()), 1),
    ]
    .into();
    assert_eq!(
        names::part_names(&members, &weights, &calls, "board", &Words::new("en")),
        ["device and more"]
    );
}

#[test]
fn external_caller_prefers_tables_then_local_files_then_source_order() {
    let mut input = Input {
        definitions: vec![def("rx", "rx", "z.c", 1, 4)],
        ..Input::default()
    };
    let table = |file: &str, line, field: &str| Registration {
        file: file.into(),
        line,
        field: field.into(),
        site: RegistrationSite::Table {
            ty: Some("ops".into()),
            object: None,
            owner: None,
        },
    };
    let mut sites = vec![
        table("a.c", 1, "remote"),
        table("z.c", 10, "late"),
        table("z.c", 5, "first"),
        Registration {
            file: "z.c".into(),
            line: 2,
            field: "assignment".into(),
            site: RegistrationSite::Assignment {
                owner: "wire".into(),
            },
        },
    ];
    for _ in 0..2 {
        input.registrations.insert("rx".into(), sites);
        let map = compose(&input, "en", &mut |_| true);
        assert!(map["stages"][0]["nodes"][0]["what"]
            .as_str()
            .unwrap()
            .contains("Registered as ops.first and called through it"));
        sites = input.registrations.remove("rx").unwrap();
        sites.reverse();
    }
}

#[test]
fn startup_text_keeps_other_contexts_and_shows_startup_when_there_is_a_caller() {
    let mut input = Input {
        definitions: vec![
            def("boot", "boot", "board.c", 1, 5),
            def("restart", "restart", "board.c", 8, 12),
        ],
        ..Input::default()
    };
    input.contexts = vec![
        ("启动".into(), "board.c".into(), 1),
        ("定时".into(), "board.c".into(), 1),
    ];
    input.startup.insert("boot".into(), "SYS_INIT".into());
    for called in [false, true] {
        if called {
            input.calls.push(("restart".into(), "boot".into()));
        }
        // Make the callback and its caller distinct accepted steps.
        let map = compose(&input, "zh-CN", &mut |_| true);
        let what = map["stages"][0]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["title"] == "boot")
            .unwrap()["what"]
            .as_str()
            .unwrap();
        assert!(what.contains("定时"));
        assert_eq!(what.contains("SYS_INIT"), !called);
        assert_eq!(what.contains("启动、定时"), called);
    }
}

#[test]
fn bare_callbacks_prefer_free_functions_and_test_futures_stay_local() {
    let temp = tempfile::tempdir().unwrap();
    let mut input = Input::default();
    for (file, call, method, free) in [
        ("server.py", "Thread(target=run)", "Server.run", "run"),
        (
            "screen.js",
            "setInterval(tick, 1000)",
            "Screen.tick",
            "tick",
        ),
        (
            "server.rs",
            "tokio::spawn(serve(1))",
            "Server.serve",
            "serve",
        ),
    ] {
        std::fs::write(temp.path().join(file), format!("\n\n\n   {call}\n\n")).unwrap();
        for (name, line, end) in [(method, 1, 1), ("Server.launch", 3, 4), (free, 5, 5)] {
            input
                .definitions
                .push(def(&format!("{file}/{name}"), name, file, line, end));
        }
    }
    std::fs::create_dir(temp.path().join("tests")).unwrap();
    std::fs::write(
        temp.path().join("tests/remote.rs"),
        "tokio::spawn(scope(1));\n",
    )
    .unwrap();
    std::fs::write(
        temp.path().join("agent.py"),
        "asyncio.create_task(self.model.chat(**kw))\n",
    )
    .unwrap();
    input.definitions.extend([
        def("chat", "Model.chat", "model.py", 1, 2),
        def("scope", "Key.scope", "key.rs", 1, 2),
    ]);
    facts::scanned(temp.path(), &mut input).unwrap();
    let names: BTreeSet<_> = input.armed.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        BTreeSet::from(["server.py/run", "screen.js/tick", "server.rs/serve", "chat"])
    );
}

#[test]
fn setup_descriptions_omit_self_filtered_owners_and_unknown_api_names() {
    for (owner, call, expected) in [
        ("tick", "timer_setup", "Set up by timer_setup"),
        ("test_clock", "timer_setup", "Set up by timer_setup"),
        ("wire", "", "Registered as a callback"),
    ] {
        let mut input = Input::default();
        input.definitions.push(def("tick", "tick", "clock.c", 1, 6));
        let line = if owner == "tick" {
            3
        } else {
            input.definitions.push(def(owner, owner, "clock.c", 7, 10));
            9
        };
        input
            .armed
            .insert("tick".into(), (call.into(), "clock.c".into(), line));
        let map = compose(&input, "en", &mut |_| true);
        let nodes = map["stages"][0]["nodes"].as_array().unwrap();
        let what = nodes.iter().find(|n| n["title"] == "tick").unwrap()["what"]
            .as_str()
            .unwrap();
        assert!(
            what.contains(expected)
                && !what.contains("at file scope")
                && !what.contains(&format!(" in {owner}")),
            "{what}"
        );
    }
}

#[test]
fn function_typedef_declarations_can_register_callbacks() {
    let temp = tempfile::tempdir().unwrap();
    let source = "\
typedef int handler_fn(int);
typedef int (*pointer_fn)(int);
static handler_fn local;
extern handler_fn remote;
extern header_fn imported;
static pointer_fn variable;
static const struct ops table = { .a = local, .b = remote, .c = imported, .d = variable };
int local(int value) { return value; }
void attach(void) {
    live.read = local;
    live.write = remote;
}
";
    std::fs::write(
        temp.path().join("driver.c"),
        format!("#include \"ops.h\"\n{source}"),
    )
    .unwrap();
    std::fs::write(temp.path().join("ops.h"), "typedef int header_fn(int);\n").unwrap();
    let mut input = Input {
        definitions: vec![
            def("local", "local", "driver.c", 9, 9),
            def("attach", "attach", "driver.c", 10, 13),
            def("remote", "remote", "tx.c", 1, 3),
            def("imported", "imported", "tx.c", 5, 7),
            def("variable", "variable", "unrelated.c", 1, 3),
        ],
        ..Input::default()
    };
    facts::scanned(temp.path(), &mut input).unwrap();
    assert_eq!(input.registrations["local"].len(), 2);
    assert_eq!(input.registrations["remote"].len(), 2);
    assert_eq!(input.registrations["imported"].len(), 1);
    assert!(!input.registrations.contains_key("variable"));
}

#[test]
fn tools_do_not_outvote_driver_code_when_choosing_a_registered_start() {
    let mut input = Input::default();
    input
        .definitions
        .push(def("handle", "handle", "drv/port.c", 1, 4));
    for (i, dir) in ["scripts", "tools", "tool", "tests", "build"]
        .iter()
        .enumerate()
    {
        let file = format!("pkg/{dir}/make.py");
        input
            .definitions
            .push(def(&i.to_string(), "emit", &file, 1, 5));
    }
    input.registrations.insert(
        "handle".into(),
        vec![Registration {
            file: "drv/port.c".into(),
            line: 6,
            field: "rx".into(),
            site: RegistrationSite::Table {
                ty: Some("ops".into()),
                object: None,
                owner: None,
            },
        }],
    );
    let code = Code::new(&input);
    assert_eq!(
        code.defs[code.select_start(&mut |_| true).unwrap()].key,
        "handle"
    );
}

#[test]
fn qualified_receivers_choose_methods_and_go_names_the_setup_statement() {
    let temp = tempfile::tempdir().unwrap();
    let mut input = Input::default();
    for (file, call, method, free) in [
        ("worker.py", "Thread(target=srv.run)", "Server.run", "run"),
        (
            "scene.js",
            "setInterval(game.tick, 20)",
            "Game.tick",
            "tick",
        ),
        (
            "state.rs",
            "tokio::spawn(server.run())",
            "Server.run",
            "run",
        ),
        ("boot.go", "go h.Run(ctx)", "Handler.Run", "Run"),
    ] {
        std::fs::write(temp.path().join(file), format!("\n\n\n   {call}\n\n")).unwrap();
        for (name, line, end) in [(free, 1, 1), ("launch", 3, 4), (method, 5, 5)] {
            input
                .definitions
                .push(def(&format!("{file}/{name}"), name, file, line, end));
        }
    }
    facts::scanned(temp.path(), &mut input).unwrap();
    let keys: BTreeSet<_> = input.armed.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        BTreeSet::from([
            "worker.py/Server.run",
            "scene.js/Game.tick",
            "state.rs/Server.run",
            "boot.go/Handler.Run"
        ])
    );
    assert_eq!(input.armed["boot.go/Handler.Run"].0, "go");
    let replay = compose(&input, "en", &mut |_| true);
    assert!(!replay.to_string().contains("Set up by Run"));
}

#[test]
fn a_transfer_explains_the_target_in_six_languages_without_changing_the_map_layout() {
    let mut input = Input {
        definitions: vec![
            def("sender", "sender", "sender.c", 1, 8),
            def("target", "target", "target.c", 1, 8),
        ],
        ..Default::default()
    };
    let layout = |mut map: serde_json::Value| {
        for stage in map["stages"].as_array_mut().unwrap() {
            for node in stage["nodes"].as_array_mut().unwrap() {
                node.as_object_mut().unwrap().remove("what");
            }
        }
        map
    };
    let before = layout(compose(&input, "en", &mut |_| true));
    input.hands_off.push(serde_json::from_value(json!({
        "kind":"hands_off","from":"sender","to":"target","file":"sender.c","line":3,"evidence":"adapter","site":"registrar","via":"SUBMIT"
    })).unwrap());
    assert_eq!(layout(compose(&input, "en", &mut |_| true)), before);
    let code = Code::new(&input);
    assert!(code.callers.iter().all(Vec::is_empty));
    assert!(code.callees.iter().all(Vec::is_empty));
    assert!(code.file_calls.is_empty());
    for lang in ["zh-CN", "en", "fr", "es", "ar", "ru"] {
        let map = compose(&input, lang, &mut |_| true);
        let target = map["stages"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["nodes"].as_array().unwrap())
            .find(|n| n["title"] == "target")
            .unwrap();
        let text = target["what"].as_str().unwrap();
        assert!(
            text.contains("sender") && text.contains("SUBMIT"),
            "{lang}: {text}"
        );
    }
    let pair = ("sender".into(), "target".into());
    input.calls.push(pair.clone());
    input.adapter_calls.insert(pair);
    let map = compose(&input, "en", &mut |_| true);
    assert_eq!(layout(map.clone()), before);
    assert!(!map.to_string().contains("SUBMIT"));
}

#[test]
fn argument_expression_and_filtered_senders_do_not_leak_into_step_text() {
    let mut input = Input {
        definitions: vec![
            def("target", "target", "target.c", 1, 2),
            def("sender", "wire", "sender.c", 1, 4),
            def("test", "test_setup", "tests/test_sender.c", 1, 4),
        ],
        ..Default::default()
    };
    let edge = |sender: &str, via: &str| {
        serde_json::from_value(json!({"kind":"hands_off","from":sender,"to":"target","file":"sender.c","line":2,"evidence":"adapter","site":"argument","via":via})).unwrap()
    };
    input
        .definitions
        .push(def("vendor", "vendor_setup", "external/setup.c", 1, 4));
    input.others.push("external/".into());
    input.hands_off.push(edge("vendor", "register"));
    input.registrations.insert(
        "target".into(),
        vec![Registration {
            file: "tests/test_sender.c".into(),
            line: 2,
            field: "slot".into(),
            site: RegistrationSite::Assignment {
                owner: "test_setup".into(),
            },
        }],
    );
    input.hands_off.push(edge("test", "register"));
    input.hands_off.push(edge("sender", "b->attach"));
    for lang in ["ar", "en", "es", "fr", "ru", "zh-CN"] {
        let words = Words::new(lang);
        let description = |i: &Input| {
            let map = compose(i, lang, &mut |_| true);
            map["stages"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|s| s["nodes"].as_array().unwrap())
                .find(|n| n["title"] == "target")
                .unwrap()["what"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let what = description(&input);
        assert!(
            what.contains(&words.say("first-map-step-handed-value", &[("owner", "wire".into())]))
        );
        assert!(!what.contains("b->attach") && !what.contains("test_setup"));
        let production = input.hands_off.pop().unwrap();
        let what = description(&input);
        assert!(what.contains(&words.say("first-map-step-callers-none", &[])));
        input.hands_off.push(production);
    }
}
