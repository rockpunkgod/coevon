//! Project-local task directory projection. Reopening a journal does not establish a running lease.
use super::{activity::Journal, overlay};
use crate::i18n::say;
mod native;
use archmap_core::MapDocument;
use serde_json::{json, Map, Value};
use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
};
fn val(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn canonical(p: &Path) -> Result<PathBuf, String> {
    dunce::canonicalize(p).map_err(|e| e.to_string())
}
fn read_json(p: &Path) -> Result<Value, String> {
    let b = fs::read(p).map_err(|e| e.to_string())?;
    serde_json::from_slice(b.strip_prefix(&[239, 187, 191]).unwrap_or(&b))
        .map_err(|e| format!("{}: {e}", p.display()))
}
pub fn task_root() -> Result<PathBuf, String> {
    if let Some(root) = env::var_os("ARCHMAP_TASK_ROOT") {
        let path = PathBuf::from(root);
        if !path.is_absolute() {
            return Err(say("board-archmap-task-root-must", &[]));
        }
        return Ok(path);
    }
    default_task_root()
}
#[cfg(windows)]
fn default_task_root() -> Result<PathBuf, String> {
    let base = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("USERPROFILE"))
        .or_else(|| env::var_os("HOME"))
        .ok_or(say("board-task-folder-can-t", &[]))?;
    Ok(PathBuf::from(base).join("ArchMap/tasks"))
}
#[cfg(not(windows))]
fn default_task_root() -> Result<PathBuf, String> {
    Ok(crate::paths::state_dir()?.join("tasks"))
}
/// Serialize the conflict recheck and registration of new tasks across desktop processes.
pub fn dispatch_lock(storage: &Path, repo: &Path) -> Result<fs::File, String> {
    let root = super::activity::resolved(storage)?;
    if root.starts_with(canonical(repo)?) {
        return Err(say("board-task-folder-must-be", &[]));
    }
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let path = root.join("dispatch.lock");
    if fs::symlink_metadata(&path).is_ok() && canonical(&path)?.parent() != Some(root.as_path()) {
        return Err(say("board-dispatch-lock-path-out", &[]));
    }
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    lock.try_lock()
        .map_err(|e| say("board-another-dispatch-review-being", &[("e", &e)]))?;
    Ok(lock)
}
fn status(raw: &str) -> &str {
    match raw {
        "running" => "unverified",
        "error" | "failed" | "stopped" | "canceled" | "cancelled" => "failed",
        "completed" | "done" | "accepted" | "passed" | "finished" | "merged" => "completed",
        _ => "waiting",
    }
}
fn agents(info: &Value, rows: &[Value], activity: &Value) -> Vec<Value> {
    let mut entries = Map::<String, Value>::new();
    for role in list(&info["plan"]["roster"]) {
        let Some(rid) = role["role_id"].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        let mut e = json!({"role_id":rid,"role_label":rid,"agent":"","agent_name":"","duty":"","model":"","effort":"","model_text":"","status":"waiting","status_detail":say("board-waiting-for-phase-start", &[]),"planned_steps":[],"current_steps":[],"last_progress":"","progress_source":"","progress_at":"","updated_at":""});
        for k in [
            "role_label",
            "agent",
            "agent_name",
            "duty",
            "model",
            "effort",
            "model_text",
            "planned_steps",
        ] {
            if let Some(v) = role.get(k) {
                e[k] = v.clone();
            }
        }
        entries.insert(rid.into(), e);
    }
    for row in rows
        .iter()
        .filter(|r| r["self_report"] != true && r["kind"] == "agent_status")
    {
        let data = &row["data"];
        let Some(id) = data["role_id"].as_str().or_else(|| row["role_id"].as_str()) else {
            continue;
        };
        let e = entries.entry(id).or_insert_with(
            || json!({"role_id":id,"role_label":id,"planned_steps":[],"current_steps":[]}),
        );
        e["status"] = status(val(&data["status"])).into();
        e["updated_at"] = row["at"].clone();
        for k in [
            "model",
            "effort",
            "agent",
            "agent_name",
            "role_label",
            "status_detail",
            "current_steps",
            "progress_at",
            "progress_source",
            "last_progress",
        ] {
            if let Some(v) = data.get(k) {
                e[k] = v.clone();
            }
        }
        if let Some(v) = data.get("steps") {
            e["current_steps"] = v.clone();
        }
        if e["status"] == "unverified" {
            e["status_detail"] = say("board-run-state-recorded-current", &[]).into()
        }
    }
    for external in list(&activity["workspace_agents"]) {
        let rid = val(&external["role_id"]);
        // Legacy records can lack role IDs. They stay separate even for a one-provider team.
        if rid.is_empty() {
            let mut e = external.clone();
            if e["status"] == "running" {
                e["status"] = "unverified".into();
                e["status_detail"] = say("board-self-reported-activity-current", &[]).into()
            }
            entries.insert(format!("external:{}", val(&e["agent"])), e);
        } else {
            let e = entries.entry(rid).or_insert_with(|| external.clone());
            let steps = list(&e["current_steps"])
                .iter()
                .chain(list(&external["current_steps"]))
                .filter_map(Value::as_str)
                .collect::<BTreeSet<_>>();
            e["current_steps"] = json!(steps);
            if val(&external["progress_at"]) > val(&e["progress_at"]) {
                for k in ["last_progress", "progress_source", "progress_at"] {
                    e[k] = external[k].clone();
                }
            }
            if external["status"] == "waiting"
                && matches!(val(&e["status"]), "running" | "unverified" | "waiting")
            {
                e["status"] = "waiting".into();
                e["status_detail"] = external["status_detail"].clone();
            }
        }
    }
    entries.into_values().collect()
}
#[derive(Default)]
pub struct Scan {
    pub tasks: Vec<Value>,
    pub warnings: Vec<String>,
}
/// Complete a validated native board entry with its separate map evidence. No
/// execution journal is needed here, and most maps have no recorded activity.
pub fn include_map_activity(task: &mut Value) -> Result<(), String> {
    let map = Path::new(
        task["map"]
            .as_str()
            .ok_or(say("board-task-map-missing", &[]))?,
    );
    let repo = Path::new(
        task["repo"]
            .as_str()
            .ok_or(say("board-task-workspace-missing", &[]))?,
    );
    let rows = Journal::open(map, repo, None)?.events(0)?;
    if !rows.is_empty() {
        let doc = serde_json::from_value(read_json(map)?).map_err(|e| e.to_string())?;
        let mut projected = overlay::project(&doc, &rows, None);
        task["overlay"] = json!({"questions":projected["questions"].take(), "proposals":projected["proposals"].take()});
    }
    Ok(())
}
/// Collect each task independently so one damaged entry cannot hide the healthy project rows.
pub fn scan(map: &Path, activity_root: Option<&Path>) -> Result<Scan, String> {
    scan_in(map, activity_root, &task_root()?)
}
pub fn scan_in(map: &Path, activity_root: Option<&Path>, requested: &Path) -> Result<Scan, String> {
    read_tasks(map, activity_root, requested, None)
}
pub fn scan_project(
    map: &Path,
    repo: &Path,
    activity_root: Option<&Path>,
    storage: &Path,
) -> Result<Scan, String> {
    let repo = canonical(repo)?;
    read_tasks(map, activity_root, storage, Some(&repo))
}
fn read_tasks(
    map: &Path,
    activity_root: Option<&Path>,
    requested: &Path,
    repo: Option<&Path>,
) -> Result<Scan, String> {
    let selected = canonical(map)?;
    let mut out = Scan::default();
    if let Err(e) = fs::metadata(requested) {
        if e.kind() != std::io::ErrorKind::NotFound {
            out.warnings
                .push(say("board-task-folder-can-t-2", &[("e", &e)]));
        }
        return Ok(out);
    }
    let storage = match canonical(requested) {
        Ok(p) => p,
        Err(e) => {
            out.warnings
                .push(say("board-task-folder-can-t-3", &[("e", &e)]));
            return Ok(out);
        }
    };
    let dirs = match fs::read_dir(&storage) {
        Ok(items) => items,
        Err(e) => {
            out.warnings
                .push(say("board-task-folder-can-t-2", &[("e", &e)]));
            return Ok(out);
        }
    };
    let mut folders = BTreeSet::new();
    for item in dirs {
        match item {
            Ok(e) => {
                folders.insert(e.path());
            }
            Err(e) => out
                .warnings
                .push(say("board-task-entry-can-t", &[("e", &e)])),
        }
    }
    for folder in folders {
        let id = folder.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !id.starts_with("run-") {
            continue;
        }
        let result = if folder.join("v31-worktree.json").exists() {
            native::read(&folder, &storage, &selected, repo)
        } else if folder.join("task.json").exists() {
            load_one(&folder, &storage, &selected, activity_root, repo)
        } else {
            continue;
        };
        match result {
            Ok(Some(task)) => out.tasks.push(task),
            Ok(None) => {}
            Err(e) => out
                .warnings
                .push(say("board-text", &[("id", &id), ("e", &e)])),
        }
    }
    Ok(out)
}
pub fn tasks(map: &Path, activity_root: Option<&Path>) -> Result<Vec<Value>, String> {
    let found = scan(map, activity_root)?;
    if found.warnings.is_empty() {
        Ok(found.tasks)
    } else {
        Err(found.warnings.join(&say("assembly-warning-sep", &[])))
    }
}
fn matches_checkout(info: &Value, repo: Option<&Path>) -> bool {
    repo.is_none_or(|p| {
        info["main"]
            .as_str()
            .and_then(|s| dunce::canonicalize(s).ok())
            .as_deref()
            == Some(p)
    })
}
fn load_one(
    folder: &Path,
    storage: &Path,
    selected: &Path,
    activity_root: Option<&Path>,
    main: Option<&Path>,
) -> Result<Option<Value>, String> {
    if canonical(folder)?.parent() != Some(storage) {
        return Err(say("board-task-folder-s-link", &[]));
    }
    let metadata = canonical(&folder.join("task.json"))?;
    if metadata.parent() != Some(folder) {
        return Err(say("board-task-metadata-out-bounds", &[]));
    }
    let mut info = read_json(&metadata)?;
    if !matches_checkout(&info, main)
        || !info["original_map"]
            .as_str()
            .is_some_and(|p| canonical(Path::new(p)).is_ok_and(|p| p == selected))
    {
        return Ok(None);
    }
    let repo = canonical(Path::new(val(&info["repo"])))?;
    if repo != folder.join("work") {
        return Err("Task path mismatch".into());
    }
    let path = Path::new(val(&info["map"]));
    if !path.is_file() {
        return Ok(None);
    }
    let path = canonical(path)?;
    if !path.starts_with(folder) {
        return Err(say("board-task-map-isn-t", &[]));
    }
    let doc: MapDocument = serde_json::from_value(read_json(&path)?).map_err(|e| e.to_string())?;
    let rows = Journal::open(&path, &repo, activity_root)?.events(0)?;
    let attempt_file = folder.join("attempt.txt");
    let mut attempt = String::new();
    if attempt_file.is_file() {
        if canonical(&attempt_file)?.parent() != Some(folder) {
            return Err(say("board-task-round-file-out", &[]));
        }
        attempt = fs::read_to_string(attempt_file)
            .map_err(|e| e.to_string())?
            .trim_start_matches('\u{feff}')
            .trim()
            .to_owned();
    }
    let active = if attempt.is_empty() {
        rows.iter()
            .rev()
            .filter(|r| r["self_report"] != true)
            .find_map(|r| r["data"]["attempt"].as_str())
            .unwrap_or("")
    } else {
        &attempt
    };
    let current: Vec<_> = rows
        .iter()
        .filter(|row| {
            row.get("attempt_id")
                .or_else(|| row["data"].get("attempt"))
                .is_none_or(|v| v.as_str() == Some(active))
        })
        .cloned()
        .collect();
    let mut state = "unverified";
    let mut phase = "created";
    let mut claims = BTreeSet::new();
    let mut files = BTreeSet::new();
    for row in &current {
        let data = &row["data"];
        match val(&row["kind"]) {
            "claim" => claims.extend(list(&data["steps"]).iter().filter_map(Value::as_str)),
            "files" if row["self_report"] != true => {
                files.clear();
                files.extend(list(&data["files"]).iter().filter_map(Value::as_str));
            }
            "task_status" | "stage" if row["self_report"] != true => {
                state = data["status"].as_str().unwrap_or(state);
                phase = data["phase"].as_str().unwrap_or(phase);
                files.extend(list(&data["changed"]).iter().filter_map(Value::as_str));
            }
            _ => {}
        }
    }
    let overlay = overlay::project(&doc, &current, None);
    info["recorded_status"] = state.into();
    info["status"] = if state == "running" {
        "unverified"
    } else {
        state
    }
    .into();
    info["phase"] = phase.into();
    info["claims"] = json!(claims);
    info["changed"] = json!(files);
    info["agents"] = agents(&info, &current, &overlay).into();
    info["overlay"] = overlay;
    Ok(Some(info))
}
