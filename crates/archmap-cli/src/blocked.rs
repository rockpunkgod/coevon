//! The edits the guard refused (`coevon guard`), kept on this computer beside the selection they were refused by, so
//! that the person can see what a tool reached for and widen the limit on purpose. A file joined on the map to an
//! allowed one says the limit was probably drawn too tight; one with no direct link, that the tool probably drifted.
//! The tools don't say why they wanted a file, and nothing here guesses.
use super::{guard, guard::Selection, quick::View};
use archmap_infra::{guide, i18n::say};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// How large the record may grow, and how many of its newest lines are kept then.
const MOST: u64 = 256 * 1024;
const KEPT: usize = 500;
/// How many files are listed.
const LISTED: usize = 100;

#[derive(clap::Args)]
pub struct Options {
    /// Let this refused file be edited too. Only one joined on the map to an allowed file. Can be given more than once
    #[arg(long, value_name = "FILE", conflicts_with = "clear")]
    allow: Vec<String>,
    /// Forget the refused edits recorded so far
    #[arg(long)]
    clear: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Edit,
    Create,
    Delete,
    Move,
}

/// One refused attempt on one file.
#[derive(Deserialize, Serialize)]
struct Attempt {
    /// Seconds since 1970.
    at: i64,
    /// Relative to the repository; in full when it is outside.
    file: String,
    op: Op,
    tool: String,
    rule: String,
}

fn location(view: &View) -> Result<PathBuf, String> {
    guide::index::local_file(view.ws, view.path, view.activity_root, "blocked.jsonl")
}

/// `path` without its `.` and `..`, by its spelling alone: it may not exist.
fn plain(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            part => out.push(part),
        }
    }
    out
}

/// The files an event asks to change, and how. Reads what it can: the event was refused already.
fn wanted(event: &Value) -> Vec<(PathBuf, Op)> {
    const FILES: usize = 64;
    let data = &event["tool_input"];
    let path = |key: &str| data[key].as_str().map(PathBuf::from);
    let mut files = match event["tool_name"].as_str() {
        Some("apply_patch") => data["command"]
            .as_str()
            .unwrap_or_default()
            .lines()
            .filter_map(|line| {
                [
                    ("*** Update File: ", Op::Edit),
                    ("*** Add File: ", Op::Create),
                    ("*** Delete File: ", Op::Delete),
                    ("*** Move to: ", Op::Move),
                ]
                .into_iter()
                .find_map(|(head, op)| Some((PathBuf::from(line.strip_prefix(head)?), op)))
            })
            .collect(),
        Some("NotebookEdit") => path("notebook_path")
            .map(|p| (p, Op::Edit))
            .into_iter()
            .collect(),
        Some("Write") => path("file_path")
            .map(|p| (p, Op::Create))
            .into_iter()
            .collect(),
        _ => path("file_path")
            .map(|p| (p, Op::Edit))
            .into_iter()
            .collect::<Vec<_>>(),
    };
    files.truncate(FILES);
    files
}

/// Records what a refused event asked for. The refusal stands whether or not this can be written.
pub fn record(view: &View, selection: &Selection, event: &Value) {
    let _ = try_record(view, selection, event);
}

fn try_record(view: &View, selection: &Selection, event: &Value) -> Result<(), String> {
    let root = &view.ws.repo;
    let cwd = Path::new(event["cwd"].as_str().unwrap_or_default());
    if !cwd.starts_with(root) {
        // Another checkout's work.
        return Ok(());
    }
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let tool = event["tool_name"].as_str().unwrap_or_default();
    let mut lines = String::new();
    for (path, op) in wanted(event) {
        let full = plain(&cwd.join(path));
        let inside = full.strip_prefix(root).ok();
        let Some(file) = inside.unwrap_or(&full).to_str() else {
            continue;
        };
        #[cfg(windows)]
        let file = &*file.replace('\\', "/");
        // Writing a whole file is an edit when the file is there.
        let op = if op == Op::Create && tool == "Write" && full.is_file() {
            Op::Edit
        } else {
            op
        };
        let allowed = op == Op::Edit && inside.is_some() && selection.files.contains(file);
        if allowed || file.is_empty() || file.len() > 1024 {
            // A patch is refused as a whole; only the files that made it so are of interest.
            continue;
        }
        let rule = match (inside, op) {
            (None, _) => "outside",
            (_, Op::Edit) => "locked",
            _ => "only-edit",
        };
        let attempt = Attempt {
            at,
            file: file.to_owned(),
            op,
            tool: tool.to_owned(),
            rule: rule.into(),
        };
        lines += &serde_json::to_string(&attempt).map_err(|e| e.to_string())?;
        lines.push('\n');
    }
    if lines.is_empty() {
        return Ok(());
    }
    let place = location(view)?;
    if fs::metadata(&place).is_ok_and(|m| m.len() > MOST) {
        let old = crate::setup::read_managed(&place)?.unwrap_or_default();
        let from = old.lines().count().saturating_sub(KEPT);
        let kept: String = old.lines().skip(from).flat_map(|l| [l, "\n"]).collect();
        crate::oneshot::write_atomically(&place, kept.as_bytes())?;
    }
    // In one write, so that two tools at work at once don't mix their lines.
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&place)
        .map_err(|e| e.to_string())?;
    file.write_all(lines.as_bytes()).map_err(|e| e.to_string())
}

fn attempts(view: &View) -> Vec<Attempt> {
    let text = location(view).and_then(|file| crate::setup::read_managed(&file));
    text.ok()
        .flatten()
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

pub fn forget(view: &View) {
    if let Ok(file) = location(view) {
        let _ = fs::remove_file(file);
    }
}

/// The refused files since a time, the ones joined to what is allowed apart from the others; `None`: there are none, or
/// the limit they were refused by no longer holds. What has been allowed since is left out.
pub fn found(view: &View, since: i64) -> Result<Option<Value>, String> {
    let attempts = attempts(view);
    if attempts.is_empty() {
        return Ok(None);
    }
    let Ok(Some(selection)) = Selection::load(view) else {
        return Ok(None);
    };
    #[derive(Default)]
    struct Seen {
        count: usize,
        at: i64,
        ops: BTreeSet<Op>,
        tools: BTreeSet<String>,
        rule: String,
    }
    let mut files: BTreeMap<String, Seen> = BTreeMap::new();
    for a in attempts {
        if a.at < since || a.op == Op::Edit && selection.files.contains(&a.file) {
            continue;
        }
        let seen = files.entry(a.file).or_default();
        seen.count += 1;
        seen.at = a.at;
        seen.ops.insert(a.op);
        seen.tools.insert(a.tool);
        seen.rule = a.rule;
    }
    if files.is_empty() {
        return Ok(None);
    }
    let names = files.keys().map(String::as_str).collect();
    let mut joined = guide::joined(
        view.doc,
        view.ws,
        &selection.groups,
        &selection.files,
        &names,
    );
    for file in names.iter().filter(|f| !Path::new(f).is_absolute()) {
        if joined.contains_key(*file) {
            continue;
        }
        // A snapshot that no longer fits leaves what the map itself says.
        let near =
            guide::index::neighbors(view.ws, view.path, view.bytes, view.activity_root, file);
        if let Some(by) = near
            .unwrap_or_default()
            .intersection(&selection.files)
            .next()
        {
            joined.insert((*file).to_owned(), by.clone());
        }
    }
    let mut files: Vec<_> = files.into_iter().collect();
    files.sort_by_key(|(_, seen)| Reverse(seen.at));
    let (mut connected, mut other) = (Vec::new(), Vec::new());
    for (file, seen) in files {
        let via = joined.get(&file);
        // Files can only ever be edited under a limit, so nothing else can be offered.
        let can =
            via.is_some() && seen.ops.contains(&Op::Edit) && guard::may_unlock(view, &file).is_ok();
        let row = json!({
            "file": file, "count": seen.count, "at": seen.at, "ops": seen.ops, "tools": seen.tools,
            "rule": seen.rule, "via": via, "canAllow": can,
        });
        let list = if via.is_some() {
            &mut connected
        } else {
            &mut other
        };
        list.push(row);
    }
    let count = connected.len() + other.len();
    connected.truncate(LISTED);
    other.truncate(LISTED);
    Ok(Some(
        json!({"count": count, "connected": connected, "other": other}),
    ))
}

pub fn run(view: &View, options: Options) -> Result<Value, String> {
    if (options.clear || !options.allow.is_empty())
        && std::env::var_os("ARCHMAP_TASK_REPO").is_some()
    {
        return Err(say("setup-not-in-a-task", &[]));
    }
    if options.clear {
        forget(view);
    }
    if !options.allow.is_empty() {
        let found = found(view, 0)?;
        for file in &options.allow {
            let offered = found
                .iter()
                .flat_map(|f| f["connected"].as_array())
                .flatten();
            if !{ offered }.any(|row| row["file"] == file.as_str() && row["canAllow"] == true) {
                return Err(say("blocked-not-offered", &[("file", file)]));
            }
        }
        crate::setup::widen(view, &options.allow)?;
    }
    Ok(json!({"allowed": options.allow, "blocked": found(view, 0)?}))
}

/// The refused edits in plain words, one line for each file, under a heading for each kind.
pub fn told(blocked: &Value) -> Vec<(&'static str, Vec<String>)> {
    let line = |row: &Value| {
        let ops: Vec<_> = row["ops"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|op| say(&format!("viewer-blocked-{op}"), &[]))
            .collect();
        let ops = ops.join(&say("list-sep", &[]));
        let mut said = vec![format!(
            "{ops}  {}",
            row["file"].as_str().unwrap_or_default()
        )];
        said.push(say("viewer-blocked-times", &[("count", &row["count"])]));
        if let Some(via) = row["via"].as_str() {
            said.push(say("viewer-blocked-via", &[("name", &via)]));
        }
        said.join("  · ")
    };
    [
        ("connected", "viewer-blocked-connected"),
        ("other", "viewer-blocked-other"),
    ]
    .into_iter()
    .filter_map(|(key, title)| {
        let rows = blocked[key].as_array().filter(|rows| !rows.is_empty())?;
        Some((title, rows.iter().map(line).collect()))
    })
    .collect()
}
