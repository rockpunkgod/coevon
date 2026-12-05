//! Impact across a repo group's repositories. The system map holds every repository's steps (ids prefixed with the
//! repository's short name) and the connections the code shows between them (a route served here and called there, a
//! topic written here and read there); tracing on it from a step of this repository finds the steps of the others that
//! a change would reach. Read only: the system map is made in the window, from the repo group.
use archmap_core::{graph::BusinessGraph, lookup::IdIndex, Direction, MapDocument};
use archmap_infra::{
    activity::resolved,
    repo_group::file::{group_files, settings_path, Group, Places},
};
use std::{collections::HashSet, fmt::Write, path::Path};

/// What a change to these steps of this repository reaches in the group's other repositories, said in a few lines;
/// nothing when the repository is in no group of two or more.
pub fn impact_across(
    repo: &Path,
    doc: &MapDocument,
    ids: &[String],
    dir: Direction,
) -> Option<String> {
    let settings = settings_path();
    let (group_file, places_file) = group_files(&settings);
    let group = Group::read(&group_file).ok()?;
    if group.repos.len() < 2 {
        return None;
    }
    let places = Places::read(&places_file).unwrap_or_default();
    let here = resolved(repo).ok()?;
    let me = group.repos.iter().find(|r| {
        places
            .0
            .get(&r.name)
            .and_then(|p| resolved(p).ok())
            .is_some_and(|p| p == here)
    })?;
    let system_file = settings.with_file_name("system-map").join("arch-map.json");
    let Some(system) = std::fs::read(&system_file)
        .ok()
        .and_then(|raw| serde_json::from_slice::<MapDocument>(&raw).ok())
    else {
        return Some(
            "别的仓库：还没有系统图。在仓库组里画一次系统图，就能看到这里的改动会不会影响别的仓库。\n".into(),
        );
    };
    let local = IdIndex::new(doc);
    let prefix = format!("{}-", me.short);
    let starts: Vec<String> = ids
        .iter()
        .flat_map(|token| {
            let mut found: Vec<&str> = local.expand(token);
            if found.is_empty() && local.order(token).is_some() {
                found.push(token);
            }
            found
        })
        .map(|id| format!("{prefix}{id}"))
        .collect();
    let edges = system.edges();
    let graph = BusinessGraph::new(&edges);
    let titles = IdIndex::new(&system);
    let mut seen = HashSet::new();
    let mut reached = Vec::new();
    for start in &starts {
        for (id, _) in graph.trace(start, dir) {
            if !id.starts_with(&prefix) && seen.insert(id.clone()) {
                reached.push(id);
            }
        }
    }
    let words = match dir {
        Direction::Both => "上下游还连到",
        Direction::Down => "还会影响到",
        Direction::Up => "数据和条件还来自",
    };
    let mut out = String::new();
    if reached.is_empty() {
        writeln!(
            out,
            "别的仓库：按系统图上仓库之间的连接，没有连到别的仓库。"
        )
        .ok()?;
        return Some(out);
    }
    reached.sort_by_key(|id| titles.order(id).unwrap_or(usize::MAX));
    writeln!(
        out,
        "别的仓库里{words} {} 处（按系统图上仓库之间的连接）：",
        reached.len()
    )
    .ok()?;
    for id in reached {
        let repo = group
            .repos
            .iter()
            .find(|r| id.starts_with(&format!("{}-", r.short)))
            .map_or("", |r| r.name.as_str());
        let title = titles.node(&id).map_or("", |(_, n)| n.title.as_str());
        writeln!(out, "  {id} {title}（仓库 {repo}）").ok()?;
    }
    Some(out)
}
