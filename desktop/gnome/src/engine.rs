//! The map engine's command line (`coevon`): reads maps and makes the edits a person approves.

use crate::json::Take;
use crate::model::activity::{self, ActivityEvent, MapDifference, ProposalItem, TaskActivity};
use crate::model::guide::{Guide, GuideDoc};
use crate::model::map::{Basket, MapData, MapDoc};
use crate::model::same_path;
use crate::tr;
use gtk::gio::prelude::*;
use gtk::{gio, glib};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::Path;

/// Runs the engine on a map. Dropping the future ends the program.
pub async fn run(map: &str, args: &[String], input: Option<String>) -> Result<String, String> {
    if !Path::new(map).is_file() {
        return Err(tr!("engine-map-file-not-found", mapPath = map));
    }
    let program = crate::host::program("coevon", "ARCHMAP_CLI").ok_or_else(|| tr!("engine-installation-incomplete-archmap-exe"))?;
    let mut flags = gio::SubprocessFlags::STDOUT_PIPE | gio::SubprocessFlags::STDERR_PIPE;
    if input.is_some() {
        // Pasted text never belongs on a command line or in a temporary file.
        flags |= gio::SubprocessFlags::STDIN_PIPE;
    }
    let launcher = gio::SubprocessLauncher::new(flags);
    if let Some(folder) = Path::new(map).parent().filter(|p| p.is_dir()) {
        launcher.set_cwd(folder);
    }
    // The engine says its problems in the interface language.
    launcher.setenv("ARCHMAP_LANGUAGE", crate::tr::current(), true);
    let argv: Vec<OsString> = [program.into(), "--map".into(), map.into()].into_iter().chain(args.iter().map(Into::into)).collect();
    let argv: Vec<&std::ffi::OsStr> = argv.iter().map(OsString::as_os_str).collect();
    let child = launcher.spawn(&argv).map_err(|_| tr!("engine-map-engine-can-t"))?;
    struct Ending(Option<gio::Subprocess>);
    impl Drop for Ending {
        fn drop(&mut self) {
            if let Some(child) = &self.0 {
                child.force_exit();
            }
        }
    }
    let mut ending = Ending(Some(child.clone()));
    let input = input.map(|t| glib::Bytes::from_owned(t.into_bytes()));
    let (out, err) = child.communicate_future(input.as_ref()).await.map_err(|e| e.to_string())?;
    ending.0 = None;
    let said = |b: Option<glib::Bytes>| b.map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    if child.has_exited() && child.exit_status() == 0 {
        return Ok(said(out));
    }
    let err = said(err);
    match err.lines().rev().map(str::trim).find(|l| !l.is_empty()) {
        Some(line) => Err(line.into()),
        None => Err(tr!("engine-map-operation-failed-exit", exitCode = if child.has_exited() { child.exit_status() } else { -1 })),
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
    gio::spawn_blocking(move || serde_json::from_str(&text)).await.map_err(|_| tr!("engine-reading-map-failed-engine"))?.map_err(|e| e.to_string())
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
    let doc = gio::spawn_blocking(move || serde_json::from_str::<Value>(&text).map(MapDoc::take)).await
        .map_err(|_| tr!("engine-reading-map-failed-engine"))?.map_err(|e| tr!("engine-map-data-can-t", message = e.to_string()))?;
    Ok(MapData::new(doc, map))
}

pub async fn guide(map: &MapData) -> Result<Guide, String> {
    let text = run(&map.path, &args!["--repo", map.repo(), "guide"], None).await?;
    let doc = gio::spawn_blocking(move || serde_json::from_str::<Value>(&text).map(GuideDoc::take)).await
        .map_err(|_| tr!("engine-reading-map-failed-engine"))?.map_err(|e| e.to_string())?;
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
    let mut args = args!["add-module", format!("--id={}", m.id), format!("--name={}", m.name), format!("--kind={}", m.kind),
        format!("--group={}", m.group), format!("--what={}", m.what)];
    args.extend(m.code.iter().map(|c| format!("--code={c}")));
    args.extend(m.steps.iter().map(|s| format!("--step={s}")));
    run(map, &args, None).await.map(|_| ())
}

pub async fn preview(map: &MapData, ids: &[String], approvals: &[String]) -> Result<Value, String> {
    let mut args = args!["--repo", map.repo(), "preview"];
    args.extend(ids.iter().cloned());
    args.extend(approvals.iter().map(|a| format!("--approval={a}")));
    query(&map.path, &args).await
}

fn same_map(opened: &MapData, map: &str) -> bool {
    same_path(&opened.path, map) || same_path(&opened.doc.map, map)
}

/// `set-criteria`, `bind-tests`, `include-function`, `exclude-function` or `decision`.
pub async fn edit(opened: &MapData, map: &str, action: &str, data: Value) -> Result<String, String> {
    if !same_map(opened, map) {
        return Err(tr!("engine-map-switched"));
    }
    run(map, &args!["--repo", opened.repo(), action, "--expected", opened.doc.revision.as_str(), "--data", data.to_string()], None).await
}

pub async fn difference(map: &str, repo: &str, base: &str) -> Result<MapDifference, String> {
    query(map, &args!["--repo", repo, "map-diff", "--since", base]).await.map(MapDifference::take)
}
pub async fn classify(task: &TaskActivity, opened: &MapData, code: &str, step: Option<&str>) -> Result<MapDifference, String> {
    let action = if step.is_none() { "exclude-function" } else { "include-function" };
    edit(opened, &task.map, action, json!({ "step": step, "code": code })).await?;
    difference(&task.map, &task.repo, &task.base).await
}

pub async fn answer(opened: &MapData, question: &ActivityEvent, answer: &str) -> Result<Value, String> {
    if !same_map(opened, &question.map) {
        return Err(tr!("engine-open-map-workspace-question"));
    }
    let args = args!["--repo", opened.repo(), "answer", "--question", question.id.as_str(), "--answer", answer, "--expected",
        opened.doc.revision.as_str()];
    query(&opened.path, &args).await
}

pub async fn review_proposal(opened: &MapData, p: &ActivityEvent, approve: bool, items: &[ProposalItem]) -> Result<Vec<Basket>, String> {
    if !same_map(opened, &p.map) {
        return Err(tr!("engine-open-map-workspace-proposal"));
    }
    let body: Vec<Value> = items.iter().map(ProposalItem::json).collect();
    let data = json!({ "action": if approve { "approve" } else { "reject" }, "expected": p.id,
        "proposal": activity::text(&p.data, "proposal"), "items": body });
    let value = query(&opened.path, &args!["--repo", opened.repo(), "review-proposal", "--data", data.to_string()]).await?;
    if !approve {
        return Ok(Vec::new());
    }
    let mounted = activity::strings(&p.data, "steps");
    Ok(items.iter().map(|i| {
        let mut ids: Vec<String> = Vec::new();
        for id in mounted.iter().chain(&i.id) {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        Basket {
            difference: Some(i.clone()), approval: Some(activity::text(&value, "id").into()), ids, action: "change".into(),
            goals: Vec::new(), note: i.json().to_string(),
        }
    }).collect())
}
