//! The system map: the maps of a group's repositories as one read-only map, drawn by the window's usual views. Each
//! repository is a system (a group on the map); its stages and steps keep their names, with ids prefixed by the
//! repository's short name. Code locations are left to each repository's own map, where going below a step happens.
//! The connections between repositories become links between the steps that own the files at either end.
use super::links::Link;
use crate::i18n::say;
use crate::map_code::in_repo;
use archmap_core::anchor_text::split_anchor;
use serde_json::{json, Value};

/// One repository's part of the system map.
pub struct Part<'a> {
    pub name: &'a str,
    pub short: &'a str,
    /// Its map, as written.
    pub map: &'a Value,
}

/// The system map, and how many connections could not be put on any step.
pub fn compose(group: &str, parts: &[Part], links: &[Link]) -> (Value, usize) {
    let mut stages = Vec::new();
    let mut systems = Vec::new();
    for part in parts {
        systems.push(json!({"id": part.short, "label": part.name}));
        for stage in part.map["stages"].as_array().into_iter().flatten() {
            let mut stage = stage.clone();
            let sid = format!(
                "{}-{}",
                part.short,
                stage["id"].as_str().unwrap_or_default()
            );
            stage["id"] = sid.into();
            stage["system"] = part.short.into();
            for node in stage["nodes"].as_array_mut().into_iter().flatten() {
                let id = format!("{}-{}", part.short, node["id"].as_str().unwrap_or_default());
                if let Some(n) = node.as_object_mut() {
                    n.insert("id".into(), id.into());
                    // Code locations, interfaces and states belong to the repository's own map.
                    for key in [
                        "code", "anchors", "modules", "settings", "tests", "criteria",
                    ] {
                        n.remove(key);
                    }
                }
            }
            if let Some(s) = stage.as_object_mut() {
                s.remove("lane");
            }
            stages.push(stage);
        }
    }
    let mut drawn = Vec::new();
    let mut lost = 0;
    for link in links {
        let from = step_for(parts, &link.from.repo, &link.from.file);
        let to = step_for(parts, &link.to.repo, &link.to.file);
        let (Some(from), Some(to)) = (from, to) else {
            lost += 1;
            continue;
        };
        let label = if link.sure {
            format!("{} {}", link.kind, link.key)
        } else {
            say(
                "repo-group-system-maybe",
                &[("kind", &link.kind), ("key", &link.key)],
            )
        };
        let entry = json!({"from": from, "to": to, "label": label});
        if !drawn.contains(&entry) {
            drawn.push(entry);
        }
    }
    let names: Vec<&str> = parts.iter().map(|p| p.name).collect();
    let map = json!({
        "schema": 2,
        "project": if group.is_empty() { say("repo-group-system-system-map", &[]) } else { group.to_owned() },
        "summary": say("repo-group-system-system-map-links-between", &[("parts_count", &parts.len()), ("join", &names.join(&say("list-sep", &[])))]),
        "version": say("repo-group-system-system-map", &[]),
        "root": ".",
        // Each repository keeps its own main path; only the connections join them.
        "main_per_system": true,
        "systems": systems,
        "stages": stages,
        "modules": [],
        "links": drawn,
        "history": [],
    });
    (map, lost)
}

/// The step of a repository that owns a file: the first, in the map's order, whose code locations name it.
fn step_for(parts: &[Part], repo: &str, file: &str) -> Option<String> {
    let part = parts.iter().find(|p| p.name == repo)?;
    let root = part.map["root"].as_str().unwrap_or(".");
    for stage in part.map["stages"].as_array().into_iter().flatten() {
        for node in stage["nodes"].as_array().into_iter().flatten() {
            let names = node["code"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str);
            if names
                .map(|anchor| in_repo(root, split_anchor(anchor).0))
                .any(|f| f == file)
            {
                return Some(format!("{}-{}", part.short, node["id"].as_str()?));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_group::links::End;

    #[test]
    fn repositories_become_systems_and_their_connections_link_steps() {
        let service = json!({"root": ".", "stages": [{"id": "A", "name": "接口", "main": true, "lane": "main", "nodes": [
            {"id": "A1", "title": "退款接口", "what": "收退款请求", "code": ["api.py:refund"]},
        ]}]});
        let web = json!({"root": "src", "stages": [{"id": "A", "name": "页面", "nodes": [
            {"id": "A1", "title": "退款页", "code": ["page.ts"]},
        ]}]});
        let parts = [
            Part {
                name: "service",
                short: "SVC",
                map: &service,
            },
            Part {
                name: "web",
                short: "WEB",
                map: &web,
            },
        ];
        let end = |repo: &str, file: &str| End {
            repo: repo.into(),
            file: file.into(),
            line: 1,
        };
        let links = [
            Link {
                kind: "网络接口",
                key: "/refunds/{}".into(),
                from: end("service", "api.py"),
                to: end("web", "src/page.ts"),
                sure: true,
            },
            Link {
                kind: "消息",
                key: "orders".into(),
                from: end("service", "other.py"),
                to: end("web", "src/page.ts"),
                sure: false,
            },
        ];
        let (map, lost) = compose("小店", &parts, &links);
        assert_eq!(
            map["systems"],
            json!([{"id": "SVC", "label": "service"}, {"id": "WEB", "label": "web"}])
        );
        assert_eq!(map["stages"][1]["id"], "WEB-A");
        assert_eq!(map["stages"][1]["system"], "WEB");
        assert_eq!(map["stages"][0]["nodes"][0]["id"], "SVC-A1");
        assert!(map["stages"][0]["nodes"][0].get("code").is_none());
        assert_eq!(
            map["links"],
            json!([{"from": "SVC-A1", "to": "WEB-A1", "label": "网络接口 /refunds/{}"}])
        );
        assert_eq!(lost, 1, "other.py is on no step");
        let doc: archmap_core::MapDocument = serde_json::from_value(map).unwrap();
        assert_eq!(doc.nodes().count(), 2);
    }
}
