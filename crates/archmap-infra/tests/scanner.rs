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
