use archmap_infra::scanner::Scan;

#[test]
fn scan_report_can_still_be_constructed_by_callers() {
    let scan = Scan {
        groups: Default::default(),
        interfaces: Default::default(),
        handoffs: Default::default(),
        sizes: Default::default(),
        skipped: Default::default(),
        files: 0,
    };
    assert!(scan.ordered_interfaces(None).is_empty());
}

#[test]
fn scan_counts_and_locates_source_with_standalone_cr() {
    let temp = tempfile::tempdir().unwrap();
    for source in [
        "tasks = queue.Queue()\rdef send_task():\r    tasks.put(1)\rdef read_task():\r    return tasks.get()\r",
        "tasks = queue.Queue()\r\ndef send_task():\r    tasks.put(1)\ndef read_task():\r    return tasks.get()\r\n",
    ] {
        std::fs::write(temp.path().join("app.py"), source).unwrap();
        let (scan, _) = Scan::run_legacy(temp.path(), false).unwrap();
        assert_eq!(scan.sizes, vec![(2, 5, "app.py".into())]);
        let handoffs: Vec<_> = scan.handoffs["tasks"]
            .iter()
            .map(|(action, _, _, line, _)| (action.as_str(), *line))
            .collect();
        assert_eq!(handoffs, [("建", 1), ("写", 3), ("读", 5)]);
    }
}

#[test]
fn modern_scan_distinguishes_callback_names_from_type_names() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(
        temp.path().join("driver.c"),
        "\
struct sample_callback {
    int value;
};
void record_callback(void)
{
}
ISR(TIMER0_OVF_vect)
{
}
",
    )
    .unwrap();
    std::fs::write(temp.path().join("irq.s"), "USART3_IRQHandler:\n    ret\n").unwrap();
    let scan = Scan::run(temp.path(), false).unwrap();
    assert_eq!(
        scan.groups["中断回调"]
            .iter()
            .map(|h| h.2.as_str())
            .collect::<Vec<_>>(),
        ["record_callback"]
    );
    assert_eq!(
        scan.groups["中断"]
            .iter()
            .map(|h| h.2.as_str())
            .collect::<Vec<_>>(),
        ["TIMER0_OVF_vect", "USART3_IRQHandler"]
    );
    let (legacy, _) = Scan::run_legacy(temp.path(), false).unwrap();
    assert!(legacy.groups["中断回调"]
        .iter()
        .any(|h| h.2 == "sample_callback"));
}

#[test]
fn kernel_rules_capture_the_callback_argument_only_in_modern_scans() {
    let temp = tempfile::tempdir().unwrap();
    let mut source = String::new();
    let registrations = [
        ("定时", "hrtimer_setup", "&clock, tick, 0"),
        ("定时", "DEFINE_TIMER", "clock, tick"),
        ("任务/线程", "INIT_DEFERRABLE_WORK", "&item, tick"),
        ("任务/线程", "INIT_RCU_WORK", "&item, tick"),
        ("任务/线程", "DECLARE_WORK", "item, tick"),
        ("任务/线程", "DECLARE_DELAYED_WORK", "item, tick"),
        ("任务/线程", "DECLARE_DEFERRABLE_WORK", "item, tick"),
        ("任务/线程", "kthread_create_on_node", "tick, 0, 1"),
        ("中断", "uart_callback_set", "uart, tick, 0"),
        ("中断", "uart_irq_callback_set", "uart, tick"),
        ("中断", "uart_irq_callback_user_data_set", "uart, tick, 0"),
    ];
    for (_, call, args) in registrations {
        source.push_str(&format!("{call}({args});\n"));
    }
    source.push_str("core_initcall_sync(&boot);\n__setup(\"port=\", boot);\nmodule_exit(leave);\n__exitcall(leave);\n");
    std::fs::write(temp.path().join("board.c"), source).unwrap();
    let scan = Scan::run(temp.path(), false).unwrap();
    for (i, (kind, _, _)) in registrations.iter().enumerate() {
        assert!(scan.groups[*kind]
            .iter()
            .any(|h| h.1 == i + 1 && h.2 == "tick"));
    }
    assert_eq!(
        scan.groups["入口"]
            .iter()
            .map(|h| h.2.as_str())
            .collect::<Vec<_>>(),
        ["boot", "boot"]
    );
    assert!(Scan::run_legacy(temp.path(), false)
        .unwrap()
        .0
        .groups
        .is_empty());
}

#[test]
fn legacy_scan_preserves_python_struct_returning_irq_output() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("port.c"),
        "static struct job *serial_IRQHandler(void)\n{\n    return active;\n}\n",
    )
    .unwrap();
    let (legacy, _) = Scan::run_legacy(dir.path(), false).unwrap();
    assert!(!legacy.groups.contains_key("中断"));
    let current = Scan::run(dir.path(), false).unwrap();
    assert_eq!(current.groups["中断"][0].2, "serial_IRQHandler");
}
