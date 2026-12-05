//! Read the host's durable SQLite state without creating or migrating a task.
use super::{canonical, read_json};
use crate::i18n::say;
use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct Stage {
    role: String,
    provider: String,
    model: String,
    effort: String,
    steps: BTreeSet<String>,
    files: BTreeSet<String>,
}
#[derive(Deserialize)]
struct Plan {
    task: String,
    assignments: BTreeMap<String, Stage>,
}
#[derive(Deserialize)]
struct State {
    plan: Plan,
    attempt: u64,
    active: Option<String>,
    stopped: bool,
    receipt: Option<Value>,
    deliveries: BTreeMap<String, Value>,
    reviews: BTreeMap<String, Value>,
}

fn local(folder: &Path, name: &str) -> Result<PathBuf, String> {
    let p = canonical(&folder.join(name))?;
    if p.parent() != Some(folder) {
        return Err(say("board-native-task-record-out-bounds", &[]));
    }
    Ok(p)
}
pub(super) fn read(
    folder: &Path,
    root: &Path,
    map: &Path,
    main: Option<&Path>,
) -> Result<Option<Value>, String> {
    if canonical(folder)?.parent() != Some(root) {
        return Err(say("board-task-folder-s-link", &[]));
    }
    let mut info = read_json(&local(folder, "v31-worktree.json")?)?;
    let orig = info["original_map"]
        .as_str()
        .ok_or(say("board-native-original-map-path-missing", &[]))?;
    if !super::matches_checkout(&info, main)
        || canonical(Path::new(orig)).ok().as_deref() != Some(map)
    {
        return Ok(None);
    }
    let repo = canonical(Path::new(
        info["repo"]
            .as_str()
            .ok_or(say("board-native-worktree-path-missing", &[]))?,
    ))?;
    let task_map = canonical(Path::new(
        info["map"]
            .as_str()
            .ok_or(say("board-task-map-missing", &[]))?,
    ))?;
    if repo != folder.join("work") || !task_map.starts_with(folder) {
        return Err(say("board-native-task-worktree-or-map", &[]));
    }
    let db = Connection::open_with_flags(
        local(folder, "v31.sqlite")?,
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(|e| e.to_string())?;
    let id = folder
        .file_name()
        .and_then(|p| p.to_str())
        .ok_or(say("board-native-not-valid-task-number", &[]))?;
    // Both state and latest phase come from the same SQLite read snapshot.
    let (raw,latest,merge):(String,String,Option<String>)=db.query_row(
        "SELECT state,(SELECT json_extract(body,'$.kind') FROM v31_activity a WHERE a.task=t.task AND a.seq<=t.rev
        AND json_extract(body,'$.kind') NOT IN ('external_references','revert_requested','revert_refused','merge_reverted') ORDER BY a.seq DESC LIMIT 1),
        (SELECT json_extract(body,'$.kind') FROM v31_activity a WHERE a.task=t.task AND json_extract(body,'$.source')='git'
        AND json_extract(body,'$.kind') IN ('merged','merged_with_warning','external_map_applied','merge_reverted') ORDER BY seq DESC LIMIT 1)
        FROM v31_tasks t WHERE t.task=?1",[id],|r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|e|e.to_string())?;
    let reverted = merge.as_deref() == Some("merge_reverted");
    let kind = merge.unwrap_or(latest);
    let s: State = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if s.plan.task != id || s.plan.assignments.is_empty() {
        return Err(say("board-native-dispatch-number-or-role", &[]));
    }
    let merged = matches!(
        kind.as_str(),
        "merged" | "merged_with_warning" | "external_map_applied"
    );
    let returned = s.reviews.values().any(|v| v["passed"] == false);
    let phase = if reverted {
        "reverted"
    } else if merged || kind == "committed_only" {
        kind.as_str()
    } else if s.stopped {
        "stopped"
    } else if returned {
        "returned"
    } else if s.receipt.is_some() {
        "accepted"
    } else if s.active.is_some() {
        "unverified"
    } else if s.deliveries.len() == s.plan.assignments.len() {
        "delivered"
    } else {
        "waiting"
    };
    let mut steps = BTreeSet::new();
    let mut files = BTreeSet::new();
    let mut agents = Vec::new();
    for (stage, a) in &s.plan.assignments {
        steps.extend(&a.steps);
        files.extend(&a.files);
        agents.push(json!({"stage_id":stage,"role_id":a.role,"agent":a.provider,"model":a.model,"effort":a.effort,
            "planned_steps":a.steps,"status":if s.active.as_ref()==Some(stage) {"unverified"} else if s.deliveries.contains_key(stage) {"delivered"} else {"waiting"}}));
    }
    let changed: BTreeSet<_> = s
        .deliveries
        .values()
        .flat_map(|d| super::list(&d["files"]))
        .filter_map(Value::as_str)
        .collect();
    info["id"] = id.into();
    info["attempt"] = s.attempt.into();
    info["status"] = phase.into();
    info["phase"] = if reverted {
        "reverted".into()
    } else {
        kind.into()
    };
    info["scope_reserved"] = (!reverted && !merged && !s.stopped && !returned).into();
    info["plan"] = json!({"steps":steps,"files":files,"roster":agents});
    info["agents"] = agents.into();
    info["changed"] = json!(changed);
    Ok(Some(info))
}
