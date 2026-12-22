//! The map engine's command line (`coevon`): reads maps and makes the edits a person approves.

use crate::json::Take;
use crate::model::activity::{self, ActivityEvent, ProposalItem};
use crate::model::guide::{Guide, GuideDoc};
use crate::model::map::{Basket, MapData, MapDoc};
use crate::model::same_path;
use crate::tr;
use crate::ui::run::aside;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

/// Runs the engine on a map. Dropping the future ends the program.
pub async fn run(map: &str, args: &[String], input: Option<String>) -> Result<String, String> {
    if !Path::new(map).is_file() {
        return Err(tr!("engine-map-file-not-found", mapPath = map));
    }
    let program = crate::host::program("coevon", "ARCHMAP_CLI")
        .ok_or_else(|| tr!("engine-installation-incomplete-archmap-exe"))?;
    let mut order = Command::new(program);
    if let Some(folder) = Path::new(map).parent().filter(|p| p.is_dir()) {
        order.current_dir(folder);
    }
    // The engine says its problems in the interface language.
    order
        .env("ARCHMAP_LANGUAGE", crate::tr::current())
        .env("PATH", crate::host::search_path())
        .args(["--map", map])
        .args(args);
    // Pasted text never belongs on a command line or in a temporary file.
    order
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = order.spawn().map_err(|_| tr!("engine-map-engine-can-t"))?;
    let (to, mut out, mut err) = (
        child.stdin.take(),
        child.stdout.take().expect("piped"),
        child.stderr.take().expect("piped"),
    );
    let child = Arc::new(Mutex::new(child));
    struct Ending(Option<Arc<Mutex<Child>>>);
    impl Drop for Ending {
        fn drop(&mut self) {
            if let Some(Ok(mut child)) = self.0.as_ref().map(|c| c.lock()) {
                let _ = child.kill();
            }
        }
    }
    let mut ending = Ending(Some(child.clone()));
    let done = aside(move || {
        let writes = std::thread::spawn(move || {
            if let (Some(mut to), Some(words)) = (to, input) {
                let _ = to.write_all(words.as_bytes());
            }
        });
        let errors = std::thread::spawn(move || {
            let mut all = Vec::new();
            let _ = err.read_to_end(&mut all);
            all
        });
        let mut all = Vec::new();
        let read = out.read_to_end(&mut all);
        let errors = errors.join().unwrap_or_default();
        let _ = writes.join();
        // Its output has ended, so it ends as well: this does not keep the lock from anyone who would end it.
        let status = loop {
            match child.lock().map(|mut c| c.try_wait()) {
                Ok(Ok(None)) => std::thread::sleep(std::time::Duration::from_millis(4)),
                Ok(Ok(Some(s))) => break s.code(),
                _ => break None,
            }
        };
        read.map(|_| (status, all, errors))
            .map_err(|e| e.to_string())
    })
    .await;
    ending.0 = None;
    let (status, out, err) = done.ok_or_else(|| tr!("engine-map-engine-can-t"))??;
    if status == Some(0) {
        return Ok(String::from_utf8_lossy(&out).into_owned());
    }
    let err = String::from_utf8_lossy(&err).into_owned();
    match err.lines().rev().map(str::trim).find(|l| !l.is_empty()) {
        Some(line) => Err(line.into()),
        None => Err(tr!(
            "engine-map-operation-failed-exit",
            exitCode = status.unwrap_or(-1)
        )),
    }
}

/// Arguments from anything that reads as words.
#[macro_export]
macro_rules! args {
    ($($a:expr),* $(,)?) => { vec![$(String::from($a)),*] };
}

pub async fn query(map: &str, args: &[String]) -> Result<Value, String> {
    let text = run(map, args, None).await?;
    read(text).await
}
/// Large maps can carry thousands of source locations, so their JSON is read off the window's thread.
async fn read(text: String) -> Result<Value, String> {
    aside(move || serde_json::from_str(&text))
        .await
        .ok_or_else(|| tr!("engine-reading-map-failed-engine"))?
        .map_err(|e| e.to_string())
}

pub async fn load(map: &str, repo: Option<&str>) -> Result<MapData, String> {
    let mut args = args!["export"];
    if let Some(repo) = repo {
        args.extend(args!["--repo", repo]);
    }
    let text = run(map, &args, None).await?;
    if text.trim().is_empty() {
        return Err(tr!("engine-reading-map-failed-engine"));
    }
    let doc = aside(move || serde_json::from_str::<Value>(&text).map(MapDoc::take))
        .await
        .ok_or_else(|| tr!("engine-reading-map-failed-engine"))?
        .map_err(|e| tr!("engine-map-data-can-t", message = e.to_string()))?;
    Ok(MapData::new(doc, map))
}

pub async fn guide(map: &MapData) -> Result<Guide, String> {
    let text = run(&map.path, &args!["--repo", map.repo(), "guide"], None).await?;
    let doc = aside(move || serde_json::from_str::<Value>(&text).map(GuideDoc::take))
        .await
        .ok_or_else(|| tr!("engine-reading-map-failed-engine"))?
        .map_err(|e| e.to_string())?;
    Ok(Guide::new(doc))
}

pub struct NewModule {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub group: String,
    pub what: String,
    pub code: Vec<String>,
    pub steps: Vec<String>,
}
pub async fn add_module(map: &str, m: &NewModule) -> Result<(), String> {
    // Each option and its value occupy one argument, including free text beginning with '-'.
    let mut args = args![
        "add-module",
        format!("--id={}", m.id),
        format!("--name={}", m.name),
        format!("--kind={}", m.kind),
        format!("--group={}", m.group),
        format!("--what={}", m.what)
    ];
    args.extend(m.code.iter().map(|c| format!("--code={c}")));
    args.extend(m.steps.iter().map(|s| format!("--step={s}")));
    run(map, &args, None).await.map(|_| ())
}

fn same_map(opened: &MapData, map: &str) -> bool {
    same_path(&opened.path, map) || same_path(&opened.doc.map, map)
}

/// `set-criteria`, `bind-tests`, `include-function`, `exclude-function` or `decision`.
pub async fn edit(
    opened: &MapData,
    map: &str,
    action: &str,
    data: Value,
) -> Result<String, String> {
    if !same_map(opened, map) {
        return Err(tr!("engine-map-switched"));
    }
    run(
        map,
        &args![
            "--repo",
            opened.repo(),
            action,
            "--expected",
            opened.doc.revision.as_str(),
            "--data",
            data.to_string()
        ],
        None,
    )
    .await
}

pub async fn answer(
    opened: &MapData,
    question: &ActivityEvent,
    answer: &str,
) -> Result<Value, String> {
    if !same_map(opened, &question.map) {
        return Err(tr!("engine-open-map-workspace-question"));
    }
    let args = args![
        "--repo",
        opened.repo(),
        "answer",
        "--question",
        question.id.as_str(),
        "--answer",
        answer,
        "--expected",
        opened.doc.revision.as_str()
    ];
    query(&opened.path, &args).await
}

pub async fn review_proposal(
    opened: &MapData,
    p: &ActivityEvent,
    approve: bool,
    items: &[ProposalItem],
) -> Result<Vec<Basket>, String> {
    if !same_map(opened, &p.map) {
        return Err(tr!("engine-open-map-workspace-proposal"));
    }
    let body: Vec<Value> = items.iter().map(ProposalItem::json).collect();
    let data = json!({ "action": if approve { "approve" } else { "reject" }, "expected": p.id,
        "proposal": activity::text(&p.data, "proposal"), "items": body });
    let value = query(
        &opened.path,
        &args![
            "--repo",
            opened.repo(),
            "review-proposal",
            "--data",
            data.to_string()
        ],
    )
    .await?;
    if !approve {
        return Ok(Vec::new());
    }
    let mounted = activity::strings(&p.data, "steps");
    Ok(items
        .iter()
        .map(|i| {
            let mut ids: Vec<String> = Vec::new();
            for id in mounted.iter().chain(&i.id) {
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
            Basket {
                difference: Some(i.clone()),
                approval: Some(activity::text(&value, "id").into()),
                ids,
                action: "change".into(),
                goals: Vec::new(),
                note: i.json().to_string(),
            }
        })
        .collect())
}
