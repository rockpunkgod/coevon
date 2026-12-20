//! Optimistic map writes share the legacy out-of-tree lock, path-bound revision and UTF-8 JSON file format.
use crate::i18n::say;
use chrono::{SecondsFormat, Utc};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug)]
pub enum Edit {
    SetCriteria,
    BindTests,
    Decision,
}

fn normalized(path: &Path) -> Result<String, String> {
    let p = dunce::canonicalize(path).map_err(|e| e.to_string())?;
    let name = p
        .to_str()
        .ok_or_else(|| say("map-edit-path-can-t-be", &[]))?;
    Ok(if cfg!(windows) {
        name.replace('/', "\\").to_lowercase()
    } else {
        name.into()
    })
}
pub fn revision(path: &Path, contents: &[u8]) -> Result<String, String> {
    let mut hash = Sha256::new();
    hash.update(normalized(path)?.as_bytes());
    hash.update([0]);
    hash.update(contents);
    Ok(format!("{:x}", hash.finalize()))
}

#[cfg(windows)]
pub(crate) fn lock_folder() -> Result<PathBuf, String> {
    let base = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }))
        .ok_or_else(|| say("map-edit-user-data-folder-can", &[]))?;
    let base = PathBuf::from(base);
    let config = fs::read(base.join("Programs/ArchMap/engine.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    let data = config
        .as_ref()
        .and_then(|v| v["data_dir"].as_str())
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| base.join("arch-map"));
    Ok(data.join("locks"))
}
/// Locks sit in the state folder; the activity records go beside them (`activity::root`).
#[cfg(not(windows))]
pub(crate) fn lock_folder() -> Result<PathBuf, String> {
    Ok(crate::paths::state_dir()?.join("locks"))
}
pub(crate) fn guard(path: &Path) -> Result<fs::File, String> {
    let folder = lock_folder()?;
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let key = format!("{:x}", Sha256::digest(normalized(path)?.as_bytes()));
    let file = fs::OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(folder.join(key))
        .map_err(|e| e.to_string())?;
    let since = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(fs::TryLockError::WouldBlock) if since.elapsed() < Duration::from_secs(10) => {
                thread::sleep(Duration::from_millis(40))
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}
pub fn check_scope(path: &Path, requested_repo: Option<&Path>) -> Result<(), String> {
    let Some(raw) = env::var_os("ARCHMAP_TASK_REPO").filter(|v| !v.is_empty()) else {
        return Ok(());
    };
    let root = normalized(Path::new(&raw))?;
    if let Some(repo) = requested_repo {
        if normalized(repo)? != root {
            return Err(say("map-edit-workspace-mismatch-task-bound", &[]));
        }
    }
    let target = normalized(path)?;
    if let Some(frozen) = env::var_os("ARCHMAP_TASK_MAP").filter(|v| !v.is_empty()) {
        if normalized(Path::new(&frozen))? != target {
            return Err(say("map-edit-workspace-mismatch-edit-commands", &[]));
        }
    } else if !Path::new(&target).starts_with(&root) {
        return Err(say("map-edit-workspace-mismatch-only-task", &[]));
    }
    Ok(())
}
fn required<'a>(value: Option<&'a Value>, label: &str) -> Result<&'a str, String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| say("map-edit-needs-non-empty-text", &[("label", &label)]))
}
fn strings(value: Option<&Value>, label: &str) -> Result<Vec<String>, String> {
    let a = value
        .and_then(Value::as_array)
        .ok_or_else(|| say("map-edit-needs-list-text", &[("label", &label)]))?;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for v in a {
        let s = required(Some(v), label)?;
        if seen.insert(s) {
            out.push(s.to_owned())
        }
    }
    Ok(out)
}
fn apply(doc: &mut Value, action: Edit, payload: &Value) -> Result<(), String> {
    let stages = doc
        .get_mut("stages")
        .and_then(Value::as_array_mut)
        .ok_or(say("module-edit-stages-missing", &[]))?;
    if let Edit::Decision = action {
        let ids = strings(payload.get("ids"), "ids")?;
        let known: HashSet<_> = stages
            .iter()
            .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
            .filter_map(|n| n["id"].as_str())
            .collect();
        if ids.is_empty() || ids.iter().any(|id| !known.contains(id.as_str())) {
            return Err(say("check-decision-needs-valid-step", &[]));
        }
        for key in ["question", "answer", "agent"] {
            required(payload.get(key), key)?;
        }
        if let Some(options) = payload.get("options") {
            strings(Some(options), "options")?;
        }
        let mut entry = Map::new();
        for k in ["ids", "agent", "question", "answer", "options"] {
            if let Some(v) = payload.get(k) {
                entry.insert(k.into(), v.clone());
            }
        }
        entry.insert("kind".into(), "decision".into());
        entry.insert(
            "at".into(),
            Utc::now()
                .to_rfc3339_opts(SecondsFormat::Micros, false)
                .into(),
        );
        entry.insert(
            "note".into(),
            format!(
                "{} → {}",
                payload["question"].as_str().unwrap(),
                payload["answer"].as_str().unwrap()
            )
            .into(),
        );
        let history = doc
            .as_object_mut()
            .ok_or(say("map-edit-map-needs-object", &[]))?
            .entry("history")
            .or_insert_with(|| Value::Array(vec![]))
            .as_array_mut()
            .ok_or(say("map-edit-history-needs-list", &[]))?;
        if let Some(v) = payload
            .get("question_id")
            .filter(|v| !v.is_null() && v.as_str() != Some("") && **v != Value::Bool(false))
        {
            let question = required(Some(v), "question_id")?;
            if let Some(old) = history.iter().find(|x| x["question_id"] == question) {
                if ["ids", "question", "answer", "options", "agent"]
                    .iter()
                    .all(|k| old.get(*k) == entry.get(*k))
                {
                    return Ok(());
                }
                return Err(say("map-edit-question-already-has-another", &[]));
            }
            entry.insert("question_id".into(), question.into());
        }
        history.push(entry.into());
        return Ok(());
    }
    let step = payload["step"]
        .as_str()
        .ok_or(say("module-edit-step-not-found", &[]))?;
    let node = stages
        .iter_mut()
        .rev()
        .filter_map(|s| s.get_mut("nodes")?.as_array_mut())
        .flat_map(|a| a.iter_mut().rev())
        .find(|n| n["id"] == step)
        .ok_or(say("module-edit-step-not-found", &[]))?;
    match action {
        Edit::SetCriteria => {
            let supplied = payload.get("criteria").ok_or("'criteria'")?;
            let criteria = supplied
                .as_object()
                .filter(|m| {
                    m.keys()
                        .all(|k| ["io", "invariants", "budget", "red_lines"].contains(&k.as_str()))
                })
                .ok_or(say("check-criteria-accepts-only-io", &[]))?;
            let mut cleaned = Map::new();
            for (k, v) in criteria {
                cleaned.insert(k.clone(), required(Some(v), k)?.into());
            }
            node["criteria"] = cleaned.into();
        }
        Edit::BindTests => {
            let value = payload.get("tests").ok_or("'tests'")?;
            node["tests"] = strings(Some(value), "tests")?.into();
        }
        Edit::Decision => unreachable!(),
    }
    Ok(())
}
pub fn write(
    path: &Path,
    requested_repo: Option<&Path>,
    expected: &str,
    action: Edit,
    payload: &Value,
) -> Result<String, String> {
    write_checked(path, requested_repo, expected, action, payload, |_| Ok(()))
}
pub(crate) fn write_checked(
    path: &Path,
    requested_repo: Option<&Path>,
    expected: &str,
    action: Edit,
    payload: &Value,
    before_save: impl FnOnce(&Value) -> Result<(), String>,
) -> Result<String, String> {
    mutate(
        path,
        requested_repo,
        Some(expected),
        |doc| apply(doc, action, payload),
        before_save,
    )
}
pub fn mutate(
    path: &Path,
    requested_repo: Option<&Path>,
    expected: Option<&str>,
    edit: impl FnOnce(&mut Value) -> Result<(), String>,
    before_save: impl FnOnce(&Value) -> Result<(), String>,
) -> Result<String, String> {
    let path = dunce::canonicalize(path).map_err(|e| e.to_string())?;
    check_scope(&path, requested_repo)?;
    let _lock = guard(&path)?;
    let original = fs::read(&path).map_err(|e| e.to_string())?;
    let actual = revision(&path, &original)?;
    if expected.is_some_and(|v| v != actual) {
        return Err(say("map-edit-map-was-switched-or", &[]));
    }
    let mut doc: Value = serde_json::from_slice(&original).map_err(|e| e.to_string())?;
    edit(&mut doc)?;
    let mut bytes = serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    let mut temp =
        tempfile::NamedTempFile::new_in(path.parent().ok_or(say("map-edit-map-path-has-no", &[]))?)
            .map_err(|e| e.to_string())?;
    temp.write_all(&bytes)
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e: io::Error| e.to_string())?;
    let unchanged = || {
        if fs::read(&path).map_err(|e| e.to_string())? != original {
            return Err(say("map-edit-map-changed-while-editing", &[]));
        }
        Ok(())
    };
    unchanged()?;
    before_save(&doc)?;
    replace_checked(temp, &path, unchanged)?;
    revision(&path, &bytes)
}

/// Windows can reject an atomic replacement while even a read-only handle
/// is open. Retry only the rename and its precondition, never the edit or the
/// receipt. Keep the original in place on conflicts and persistent failures.
pub fn replace_checked(
    mut temp: tempfile::NamedTempFile,
    path: &Path,
    mut unchanged: impl FnMut() -> Result<(), String>,
) -> Result<(), String> {
    let mut delays = [5, 10, 20, 40, 80, 120, 200].into_iter();
    loop {
        unchanged()?;
        let Err(failure) = temp.persist(path) else {
            return Ok(());
        };
        let busy = cfg!(windows) && matches!(failure.error.raw_os_error(), Some(5 | 32 | 33));
        let Some(ms) = delays.next().filter(|_| busy) else {
            return Err(failure.error.to_string());
        };
        temp = failure.file;
        thread::sleep(Duration::from_millis(ms));
    }
}

#[cfg(all(test, windows))]
#[test]
fn busy_replacement_rechecks_the_original_before_retrying() {
    use std::os::windows::fs::OpenOptionsExt;
    for concurrent_edit in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("map.json");
        fs::write(&path, "original").unwrap();
        let mut pending = tempfile::NamedTempFile::new_in(tmp.path()).unwrap();
        pending.write_all(b"updated").unwrap();
        let mut reader = Some(
            fs::OpenOptions::new()
                .read(true)
                .share_mode(1 | 2)
                .open(&path)
                .unwrap(),
        );
        let mut attempts = 0;
        let result = replace_checked(pending, &path, || {
            attempts += 1;
            if attempts == 2 {
                drop(reader.take());
                if concurrent_edit {
                    fs::write(&path, "theirs").unwrap();
                }
            }
            if fs::read_to_string(&path).unwrap() != "original" {
                return Err("changed".into());
            }
            Ok(())
        });
        assert!(attempts >= 2);
        assert_eq!(result.is_ok(), !concurrent_edit);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            if concurrent_edit { "theirs" } else { "updated" }
        );
    }
}
