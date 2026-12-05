use archmap_infra::repo_group::{
    links::{End, Link},
    system::{compose, Part},
};
use serde_json::json;
use std::{fs, path::Path, process::Command};

fn repo(dir: &Path, map: serde_json::Value) {
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::write(dir.join("docs/arch-map.json"), map.to_string()).unwrap();
}

/// A change to the service's refund endpoint reaches the web page that calls it, and what follows it there; a step
/// with no connection reaches no other repository, even though it ends the service's main path.
#[test]
fn impact_follows_the_connections_between_a_groups_repositories() {
    let tmp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(tmp.path()).unwrap();
    let service_map = json!({"schema": 2, "project": "service", "root": ".", "stages": [
        {"id": "A", "name": "退款", "main": true, "nodes": [
            {"id": "A1", "title": "退款接口", "what": "收退款请求", "code": ["api.py"]},
            {"id": "A2", "title": "记账", "what": "记一笔", "code": ["ledger.py"]},
        ]}], "modules": [], "history": []});
    let web_map = json!({"schema": 2, "project": "web", "root": ".", "stages": [
        {"id": "B", "name": "页面", "main": true, "nodes": [
            {"id": "B1", "title": "退款页", "what": "发起退款", "code": ["page.ts"]},
            {"id": "B2", "title": "结果页", "what": "显示结果", "code": ["done.ts"]},
        ]}], "modules": [], "history": []});
    let (service, web, alone) = (root.join("service"), root.join("web"), root.join("alone"));
    repo(&service, service_map.clone());
    repo(&web, web_map.clone());
    repo(&alone, service_map.clone());

    // The group, where its repositories are, and its system map (as the window makes it).
    let settings = root.join("app/workspace.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(
        settings.with_file_name("repo-group.json"),
        json!({"name": "店", "repos": [
            {"name": "service", "short": "SVC", "color": "blue"},
            {"name": "web", "short": "WEB", "color": "green"},
        ]})
        .to_string(),
    )
    .unwrap();
    fs::write(
        settings.with_file_name("repo-group-places.json"),
        json!({"service": service, "web": web}).to_string(),
    )
    .unwrap();
    let end = |repo: &str, file: &str| End {
        repo: repo.into(),
        file: file.into(),
        line: 1,
    };
    let link = Link {
        kind: "网络接口",
        key: "/refunds".into(),
        from: end("service", "api.py"),
        to: end("web", "page.ts"),
        sure: true,
    };
    let parts = [
        Part {
            name: "service",
            short: "SVC",
            map: &service_map,
        },
        Part {
            name: "web",
            short: "WEB",
            map: &web_map,
        },
    ];
    let (system, lost) = compose("店", &parts, &[link]);
    assert_eq!(lost, 0);
    fs::create_dir_all(settings.with_file_name("system-map")).unwrap();
    fs::write(
        settings.with_file_name("system-map").join("arch-map.json"),
        system.to_string(),
    )
    .unwrap();

    let impact = |dir: &Path, id: &str| -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_archmap"))
            .env("ARCHMAP_DESKTOP_STATE", &settings)
            .env("ARCHMAP_ACTIVITY_ROOT", root.join("activity"))
            .arg("--map")
            .arg(dir)
            .arg("impact")
            .arg(id)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let refund = impact(&service, "A1");
    assert!(refund.contains("A2 记账"), "{refund}");
    assert!(refund.contains("别的仓库里还会影响到 2 处"), "{refund}");
    assert!(refund.contains("WEB-B1 退款页（仓库 web）"), "{refund}");
    assert!(refund.contains("WEB-B2 结果页（仓库 web）"), "{refund}");
    let ledger = impact(&service, "A2");
    assert!(ledger.contains("没有连到别的仓库"), "{ledger}");
    // A repository outside the group hears nothing about other repositories.
    assert!(!impact(&alone, "A1").contains("别的仓库"));
}
