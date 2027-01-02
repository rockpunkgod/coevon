use archmap_infra::{
    i18n::say,
    scanner::{Scan, GROUPS},
    Workspace,
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};
/// A first map of a repository from its code alone, with how long it took and how much code it reaches on stderr.
pub fn first_map(
    repo: Option<PathBuf>,
    root: Option<PathBuf>,
    out: Option<PathBuf>,
    lang: Option<&str>,
) -> Result<(), String> {
    let lang = archmap_infra::first_map::map_language(lang)?;
    let text = first_map_text(repo, root, lang)?;
    match out {
        Some(out) => super::publishing::scoped_write(&out, true, text.as_bytes()),
        None => {
            println!("{text}");
            Ok(())
        }
    }
}

pub(super) fn first_map_text(
    repo: Option<PathBuf>,
    root: Option<PathBuf>,
    language: &str,
) -> Result<String, String> {
    let task = std::env::var_os("ARCHMAP_TASK_REPO").map(PathBuf::from);
    let base = repo
        .as_deref()
        .or(task.as_deref())
        .unwrap_or(Path::new("."));
    let root = dunce::canonicalize(base.join(root.as_deref().unwrap_or(Path::new("."))))
        .map_err(|e| e.to_string())?;
    for bound in [repo, task].into_iter().flatten() {
        if !root.starts_with(dunce::canonicalize(bound).map_err(|e| e.to_string())?) {
            return Err("WORKSPACE_MISMATCH".into());
        }
    }
    let project = root
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("项目")
        .to_owned();
    let started = std::time::Instant::now();
    // Ctrl-C stops the reader (see `interrupt`).
    let cancel = archmap_infra::cancel::flag();
    let progress = |stage| {
        let elapsed = started.elapsed().as_secs();
        let words = say(&format!("entry-stage-{stage}"), &[]);
        eprintln!("[{}:{:02}] {words}", elapsed / 60, elapsed % 60);
    };
    let (map, _) = archmap_infra::first_map::build(&root, &project, language, cancel, &progress)?;
    let stages = map["stages"].as_array().map_or(0, Vec::len);
    let steps: usize = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| s["nodes"].as_array().map_or(0, Vec::len))
        .sum();
    let coverage = &map["draft"]["coverage"];
    let seconds = format!("{:.1}", started.elapsed().as_secs_f64());
    if let Some(tree) = map.get("overview") {
        eprintln!(
            "{}",
            say(
                "first-map-overviewed",
                &[
                    ("stages", &stages),
                    ("steps", &steps),
                    ("folders", &tree["directories"]),
                    ("files", &tree["files"]),
                    ("seconds", &seconds),
                ]
            )
        );
    } else {
        eprintln!(
            "{}",
            say(
                "first-map-drafted",
                &[
                    ("stages", &stages),
                    ("steps", &steps),
                    ("files", &coverage["files"]),
                    ("covered", &coverage["covered"]),
                    (
                        "without",
                        &coverage["without_functions"].as_array().map_or(0, Vec::len)
                    ),
                    ("seconds", &seconds),
                ]
            )
        );
    }
    serde_json::to_string_pretty(&map).map_err(|e| e.to_string())
}

pub fn run(
    map: Option<PathBuf>,
    repo: Option<PathBuf>,
    root: Option<PathBuf>,
    all: bool,
    draft: bool,
    out: Option<PathBuf>,
    legacy_output: bool,
) -> Result<(), String> {
    let root = match root {
        Some(p) => dunce::canonicalize(p).map_err(|e| e.to_string())?,
        None => match super::find_map(map) {
            Ok(p) if p.is_file() => {
                let doc = serde_json::from_slice(&std::fs::read(&p).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
                Workspace::bind(&p, &doc, repo.as_deref())?.source
            }
            _ => dunce::canonicalize(repo.as_deref().unwrap_or(Path::new(".")))
                .map_err(|e| e.to_string())?,
        },
    };
    if let Some(bound) = std::env::var_os("ARCHMAP_TASK_REPO") {
        if !root.starts_with(dunce::canonicalize(bound).map_err(|e| e.to_string())?) {
            return Err("WORKSPACE_MISMATCH".into());
        }
    }
    let (scan, order) = if legacy_output {
        let (scan, order) = Scan::run_legacy(&root, all)?;
        (scan, Some(order))
    } else {
        (Scan::run(&root, all)?, None)
    };
    if draft {
        let text = serde_json::to_string_pretty(&scan.draft(&root)).map_err(|e| e.to_string())?;
        if let Some(out) = out {
            super::publishing::scoped_write(&out, true, text.as_bytes())?;
        } else {
            println!("{text}")
        }
        return Ok(());
    }
    let mut skipped = String::new();
    let skipped_dirs = scan.ordered_skipped(order.as_ref());
    if !skipped_dirs.is_empty() {
        skipped = format!(
            "；跳过第三方目录：{}，加 --all 一起扫",
            skipped_dirs
                .into_iter()
                .map(|(k, n)| format!("{k}（{n} 个文件）"))
                .collect::<Vec<_>>()
                .join("、")
        )
    }
    println!(
        "扫描 {}：{} 个代码文件{skipped}。",
        root.display(),
        scan.files
    );
    println!("起草地图用的线索：执行线按执行上下文分，交接物是段与段之间交出去的东西，接口是要画成“接口模块”的东西。以读代码为准。\n");
    for (g, note) in GROUPS {
        if let Some(items) = scan.groups.get(g) {
            println!("{g}（{note}）");
            let mut seen = BTreeSet::new();
            for (f, l, n, r) in items {
                if seen.insert((f, n, r)) && seen.len() <= 40 {
                    println!("  {f}:{l}  {n}  — {r}");
                }
            }
            if seen.len() > 40 {
                println!("  ……还有 {} 处", seen.len() - 40);
            }
            println!();
        }
    }
    let mut ranked = scan.ordered_handoffs(order.as_ref());
    if !ranked.is_empty() {
        println!("交接物（谁建、谁写、谁读）");
        ranked.sort_by_key(|(_, u)| {
            std::cmp::Reverse((
                u.iter().map(|v| &v.0).collect::<BTreeSet<_>>().len(),
                u.len(),
            ))
        });
        for (obj, u) in ranked.iter().take(40) {
            let mut parts = vec![];
            for verb in ["建", "写", "读", "启动", "用"] {
                let places = u
                    .iter()
                    .filter(|x| x.0 == verb)
                    .map(|(_, w, r, l, _)| format!("{w}（{r}:{l}）"))
                    .collect::<BTreeSet<_>>();
                if !places.is_empty() {
                    parts.push(format!("{verb} {}", places_list(places, 4)));
                }
            }
            println!("  {obj}：{}", parts.join("；"));
        }
        if ranked.len() > 40 {
            println!("  ……还有 {} 个", ranked.len() - 40);
        }
        println!();
    }
    let interfaces = scan.ordered_interfaces(order.as_ref());
    if !interfaces.is_empty() {
        println!("接口（画成接口模块：外设、总线、外部服务、数据、进程、窗口、环境变量……）");
        let mut kinds: Vec<(_, Vec<_>)> = Vec::new();
        for ((kind, name), uses) in interfaces {
            if let Some((_, items)) = kinds.iter_mut().find(|(key, _)| *key == kind) {
                items.push((name, uses));
            } else {
                kinds.push((kind, vec![(name, uses)]));
            }
        }
        for (k, mut items) in kinds {
            println!("  {k}");
            items.sort_by_key(|(_, u)| std::cmp::Reverse(u.len()));
            for (n, u) in items.into_iter().take(20) {
                let p = u
                    .iter()
                    .map(|(w, r, l)| format!("{w}（{r}:{l}）"))
                    .collect();
                println!("    {n}：{}", places_list(p, 3));
            }
        }
        println!();
    }
    println!("定义最多的文件");
    for (n, l, p) in scan.sizes.iter().take(12) {
        println!("  {p}  {n} 个函数或类，{l} 行");
    }
    Ok(())
}
fn places_list(places: BTreeSet<String>, limit: usize) -> String {
    let mut text = places
        .iter()
        .take(limit)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("、");
    if places.len() > limit {
        text.push_str(&format!(" 等 {} 处", places.len()))
    }
    text
}
