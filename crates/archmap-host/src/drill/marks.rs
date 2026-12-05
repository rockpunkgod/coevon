//! Which functions on a layer are being changed: a change inside a method on the same layer marks the method, not also
//! the class around it; the class is marked for changes in its own lines. Changes in a task's worktree come first.
use super::watch::Changes;
use serde_json::Value;

/// A function on a layer: its file and its first and last lines.
fn span(map: &serde_json::Map<String, Value>) -> Option<(String, u64, u64)> {
    let file = map.get("file")?.as_str()?;
    let line = map.get("line")?.as_u64()?;
    let end = map.get("endLine")?.as_u64()?;
    Some((file.to_owned(), line, end.max(line)))
}

fn spans(value: &Value, out: &mut Vec<(String, u64, u64)>) {
    match value {
        Value::Array(items) => items.iter().for_each(|v| spans(v, out)),
        Value::Object(map) => {
            out.extend(span(map));
            map.values().for_each(|v| spans(v, out));
        }
        _ => {}
    }
}

/// Marks the functions on a layer that are being changed. A change inside a method on the same layer marks the method,
/// not also the class around it; the class is marked for changes in its own lines.
pub(super) fn mark(value: &mut Value, changes: &Changes) {
    let mut all = Vec::new();
    spans(value, &mut all);
    mark_among(value, changes, &all);
}

fn mark_among(value: &mut Value, changes: &Changes, all: &[(String, u64, u64)]) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(|v| mark_among(v, changes, all)),
        Value::Object(map) => {
            if let Some((file, line, end)) = span(map)
                && let Some(ranges) = changes.get(&file)
            {
                let inner = |a: u64, b: u64| {
                    all.iter().any(|(f, l, e)| {
                        *f == file
                            && line <= *l
                            && *e <= end
                            && (*l, *e) != (line, end)
                            && a <= *e
                            && *l <= b
                    })
                };
                let hit = |kind| {
                    ranges
                        .iter()
                        .any(|&(a, b, k)| k == kind && a <= end && line <= b && !inner(a, b))
                };
                if let Some(kind) = ["task", "work"].into_iter().find(|k| hit(*k)) {
                    map.insert("changed".into(), kind.into());
                }
            }
            map.values_mut().for_each(|v| mark_among(v, changes, all));
        }
        _ => {}
    }
}
