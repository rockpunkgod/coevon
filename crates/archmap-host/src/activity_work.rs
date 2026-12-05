use crate::{
    Session,
    project::{Project, Todo, legacy::Basket},
    wake::Wake,
};
use archmap_infra::i18n::say;
use archmap_infra::{
    activity::Journal, change_diff, evidence, git, module_edit, worktree::Worktree,
};
use archmap_runtime::run_host::TaskHost;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
};

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum Action {
    Refresh,
    Answer {
        id: String,
        text: String,
    },
    Review {
        proposal: String,
        expected: String,
        items: Value,
        approve: bool,
    },
    /// `step: null` means the function belongs to no step.
    Classify {
        code: String,
        step: Option<String>,
    },
}

struct Snapshot {
    questions: Vec<Value>,
    proposals: Vec<Value>,
    steps: Vec<(String, String)>,
    functions: Vec<String>,
    diagnostics: Vec<(String, Option<String>)>,
    read_only: Option<String>,
}

#[derive(Clone)]
struct Target {
    task_id: Option<String>,
    origin: PathBuf,
    origin_repo: PathBuf,
    map: PathBuf,
    repo: PathBuf,
    task: Option<Worktree>,
}
fn canonical(path: &Path) -> Result<PathBuf, String> {
    fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))
}
fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
struct Seen {
    panel: Snapshot,
    revision: String,
    tree: Option<String>,
}
impl Target {
    fn folder(&self) -> Result<&Path, String> {
        self.repo
            .parent()
            .ok_or_else(|| say("aw-task-folder-missing", &[]))
    }
    fn bound_project(&self) -> Result<Project, String> {
        if let Some(work) = &self.task {
            let folder = canonical(self.folder()?)?;
            let storage = canonical(&crate::dispatch::task_root()?)?;
            if folder.parent() != Some(&storage)
                || canonical(&folder.join("work"))? != canonical(&self.repo)?
                || canonical(&work.original_map)? != canonical(&self.origin)?
                || canonical(&work.main)? != canonical(&self.origin_repo)?
            {
                return Err(say("aw-task-doesn-t-belong", &[]));
            }
            let project = canonical(&self.origin)?;
            let root = canonical(&self.origin_repo)?;
            let expected = match project.strip_prefix(&root) {
                Ok(relative) => self.repo.join(relative),
                Err(_) => folder
                    .join("map")
                    .join(project.file_name().ok_or(say("aw-map-has-no-file", &[]))?),
            };
            let boundary = if project.starts_with(&root) {
                canonical(&self.repo)?
            } else {
                folder.clone()
            };
            let expected = canonical(&expected)?;
            if !expected.starts_with(&boundary)
                || expected != canonical(&self.map)?
                || expected == project
            {
                return Err(say("aw-task-map-isn-t", &[]));
            }
            let common = |repo: &Path| {
                git::text(
                    repo,
                    &["rev-parse", "--path-format=absolute", "--git-common-dir"],
                )
                .and_then(|v| canonical(Path::new(&v)))
            };
            if common(&self.repo)? != common(&root)?
                || git::text(&self.repo, &["branch", "--show-current"])? != work.branch
            {
                return Err(say("aw-task-s-git-worktree", &[]));
            }
            if folder.join("v31-worktree.json").exists() {
                TaskHost::open(&folder)?;
            }
        }
        Project::open_bound(&self.map, Some(&self.repo))
    }
    fn load(&self) -> Result<Seen, String> {
        let p = self.bound_project()?;
        let ws = p.binding();
        let before = self.task.as_ref().map(Worktree::snapshot).transpose()?;
        let j = Journal::open(&p.path, &p.repo, None)?;
        let overlay = evidence::view(&j, &ws, &p.doc)?;
        let mut diagnostics = Vec::new();
        let mut functions = Vec::new();
        let mut read_only = None;
        if let Some(w) = &self.task {
            let diff = change_diff::difference(&p.path, &ws, &p.doc, Some(&w.base))?;
            functions = strings(&diff["new_functions"]);
            for (key, label) in [
                ("files", say("aw-changed-files", &[])),
                ("touched", say("aw-places-reached", &[])),
                ("out_of_scope", say("panels-out-scope", &[])),
                (
                    "unverified_symbol_files",
                    say("aw-functions-not-confirmed", &[]),
                ),
            ] {
                for entry in strings(&diff[key]) {
                    diagnostics.push((format!("{label} · {entry}"), None));
                }
            }
            for anchor in diff["anchors"].as_array().into_iter().flatten() {
                let (not_on_map, check) = (
                    say("aw-place-not-on-map", &[]),
                    say("aw-code-location-needs-checking", &[]),
                );
                let owner = anchor["owner_id"].as_str().unwrap_or(&not_on_map);
                let reason = anchor["reason"].as_str().unwrap_or(&check);
                diagnostics.push((
                    format!("{owner} · {reason}"),
                    Some(serde_json::to_string_pretty(anchor).map_err(|e| e.to_string())?),
                ));
            }
            if self.folder()?.join("v31-host.json").is_file() {
                if TaskHost::open(self.folder()?)?.state()?.receipt().is_some() {
                    read_only = Some(say("aw-task-has-passed-review", &[]));
                }
            } else if legacy_closed(&j)? {
                read_only = Some(say("aw-original-task-has-passed", &[]));
            }
        }
        if before != self.task.as_ref().map(Worktree::snapshot).transpose()?
            || archmap_infra::map_edit::revision(
                &p.path,
                &fs::read(&p.path).map_err(|e| e.to_string())?,
            )? != p.revision
        {
            return Err(say("aw-map-or-task-changed", &[]));
        }
        let rows = |key: &str| {
            overlay[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|row| {
                    row["map"]
                        .as_str()
                        .and_then(|v| fs::canonicalize(v).ok())
                        .as_ref()
                        == Some(&p.path)
                        && row["workspace"]
                            .as_str()
                            .and_then(|v| fs::canonicalize(v).ok())
                            == fs::canonicalize(&p.repo).ok()
                })
                .cloned()
                .collect()
        };
        Ok(Seen {
            revision: p.revision,
            tree: before,
            panel: Snapshot {
                questions: rows("questions"),
                proposals: rows("proposals"),
                functions,
                diagnostics,
                read_only,
                steps: p
                    .doc
                    .nodes()
                    .map(|n| (n.id.clone(), n.title.clone()))
                    .collect(),
            },
        })
    }
    fn apply(&self, reviewed: &Seen, action: Action) -> Result<(String, Option<Value>), String> {
        if let Some(reason) = &reviewed.panel.read_only {
            return Err(reason.clone());
        }
        let p = self.bound_project()?;
        if p.revision != reviewed.revision {
            return Err(say("aw-map-changed-after-was", &[]));
        }
        let journal = Journal::open(&p.path, &p.repo, None)?;
        let apply = || match action {
            Action::Answer { id, text } => {
                if !reviewed.panel.questions.iter().any(|row| row["id"] == id) {
                    return Err(say("aw-question-doesn-t-match", &[]));
                }
                journal.answer(&id, &text, &reviewed.revision)?;
                Ok((say("aw-answer-was-written-into", &[]), None))
            }
            Action::Review {
                proposal,
                expected,
                approve,
                items,
            } => {
                if !reviewed.panel.proposals.iter().any(|row| {
                    row["kind"] == "proposal"
                        && row["id"] == expected
                        && row["data"]["proposal"] == proposal
                }) {
                    return Err(say("aw-proposal-doesn-t-match", &[]));
                }
                let row=journal.review_bound(&json!({"action":if approve{"approve"}else{"reject"},"expected":expected,"proposal":proposal,"items":items}),Some(&reviewed.revision))?;
                Ok((
                    if approve {
                        say("aw-proposal-approved-its-differences", &[])
                    } else {
                        say("aw-proposal-rejected", &[])
                    },
                    approve.then_some(row),
                ))
            }
            Action::Classify { code, step } => {
                let w = self
                    .task
                    .as_ref()
                    .ok_or(say("aw-changed-functions-can-only", &[]))?;
                if !reviewed.panel.functions.contains(&code) {
                    return Err(say("aw-function-no-longer-waiting", &[]));
                }
                if reviewed.tree.as_deref() != Some(&w.snapshot()?) {
                    return Err(say("aw-task-s-content-changed", &[]));
                }
                module_edit::classify(
                    &p.path,
                    Some(&p.repo),
                    &reviewed.revision,
                    step.as_deref(),
                    &code,
                )?;
                Ok((say("aw-placed-in-task-map", &[("code", &code)]), None))
            }
            Action::Refresh => Err(say("aw-refresh-isn-t-write", &[])),
        };
        if let (Some(w), Some(tree)) = (&self.task, &reviewed.tree) {
            if self.folder()?.join("v31-host.json").is_file() {
                return TaskHost::open(self.folder()?)?.with_reviewed_map(tree, apply);
            }
            if &w.snapshot()? != tree || legacy_closed(&journal)? {
                return Err(say("aw-older-task-s-content", &[]));
            }
        }
        apply()
    }
}
fn legacy_closed(j: &Journal) -> Result<bool, String> {
    Ok(j.events(0)?
        .iter()
        .rev()
        .find(|row| row["kind"] == "task_status")
        .and_then(|r| r["data"]["status"].as_str())
        .is_some_and(|s| matches!(s, "accepted" | "merged")))
}
type Reply = Result<(Result<Seen, String>, String, Option<Value>), String>;
#[derive(Default)]
pub(crate) struct Panel {
    target: Option<Target>,
    pending: Option<Receiver<Reply>>,
    seen: Option<Seen>,
    note: String,
    open: bool,
}
impl Panel {
    fn request(&mut self, action: Action, wake: &Wake) {
        let Some(target) = self.target.clone() else {
            return;
        };
        let old = self.seen.take();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let wake = wake.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let (note, row) = if matches!(action, Action::Refresh) {
                    (String::new(), None)
                } else {
                    target.apply(
                        &old.ok_or(say("aw-check-current-content-first", &[]))?,
                        action,
                    )?
                };
                Ok((target.load(), note, row))
            })();
            let _ = tx.send(result);
            wake.now();
        });
    }
}
pub(crate) fn open(s: &mut Session, task: bool) -> Result<(), String> {
    let p = s
        .project
        .as_ref()
        .ok_or(say("panels-open-map-first", &[]))?;
    let work = if task {
        let d = s
            .opened
            .as_ref()
            .ok_or(say("calls-choose-task-first", &[]))?;
        Some(d.card.work.clone())
    } else {
        None
    };
    let target = Target {
        task_id: s
            .opened
            .as_ref()
            .filter(|_| task)
            .map(|d| d.card.id.clone()),
        origin: p.path.clone(),
        origin_repo: p.repo.clone(),
        map: work
            .as_ref()
            .map_or_else(|| p.path.clone(), |w| w.map.clone()),
        repo: work
            .as_ref()
            .map_or_else(|| p.repo.clone(), |w| w.repo.clone()),
        task: work,
    };
    if s.activity.pending.is_some() {
        return Err(say("aw-checking-please-wait", &[]));
    }
    s.activity = Panel {
        target: Some(target),
        open: true,
        ..Default::default()
    };
    s.activity.request(Action::Refresh, &s.wake);
    Ok(())
}

/// Acts on exactly what `load` returned. The worker checks the map, task and files again.
pub(crate) fn act(s: &mut Session, action: Action) -> Result<(), String> {
    if s.activity.target.is_none() {
        return Err(say("aw-window-has-closed", &[]));
    }
    if s.activity.pending.is_some() {
        return Err(say("aw-checking-please-wait", &[]));
    }
    s.activity.request(action, &s.wake);
    Ok(())
}
/// Adds an approved proposal to the list again, for example after it was removed by mistake.
pub(crate) fn recover(s: &mut Session, event: &str) -> Result<(), String> {
    let row = s
        .activity
        .seen
        .as_ref()
        .and_then(|seen| {
            seen.panel
                .proposals
                .iter()
                .find(|row| row["kind"] == "approve" && row["id"] == event)
        })
        .cloned()
        .ok_or(say("aw-approved-proposal-can-t", &[]))?;
    append_approval(s, &row);
    Ok(())
}
pub(crate) fn close(s: &mut Session) {
    // A write in progress still finishes and reports. Only its view goes away.
    s.activity.open = false;
    if s.activity.pending.is_none() {
        s.activity = Panel::default();
    }
}

pub(crate) fn poll(s: &mut Session) {
    let Some(rx) = &s.activity.pending else {
        return;
    };
    let reply = match rx.try_recv() {
        Ok(reply) => reply,
        Err(mpsc::TryRecvError::Disconnected) => Err(say("aw-checking-thread-has-ended", &[])),
        Err(mpsc::TryRecvError::Empty) => return,
    };
    s.activity.pending = None;
    let same = s.project.as_ref().is_some_and(|p| {
        s.activity
            .target
            .as_ref()
            .is_some_and(|t| p.path == t.origin && p.repo == t.origin_repo)
    });
    if !same {
        s.activity = Panel::default();
        return;
    }
    match reply {
        Ok((seen, note, row)) => {
            if let Some(row) = row {
                append_approval(s, &row);
            }
            match seen {
                Ok(seen) => {
                    if let Some(target) = &s.activity.target {
                        let task = target.task_id.as_deref();
                        if seen.panel.read_only.is_some() {
                            s.decision_evidence.update(task, &[], &[]);
                        } else {
                            s.decision_evidence.update(
                                task,
                                &seen.panel.questions,
                                &seen.panel.proposals,
                            );
                        }
                    }
                    s.activity.seen = Some(seen);
                    s.activity.note = note;
                }
                Err(e) => {
                    s.activity.seen = None;
                    s.activity.note = say(
                        "aw-checking-current-state-failed",
                        &[("note", &note), ("e", &e)],
                    );
                }
            }
        }
        Err(e) => s.activity.note = e,
    }
    if !s.activity.open {
        if !s.activity.note.is_empty() {
            s.notice = std::mem::take(&mut s.activity.note);
        }
        s.activity = Panel::default();
    }
}

pub(crate) fn view(s: &Session) -> Value {
    let panel = &s.activity;
    let Some(target) = panel.target.as_ref().filter(|_| panel.open) else {
        return Value::Null;
    };
    let mut view = json!({
        "task": target.task.is_some(),
        "map": crate::tone::display_path(&target.map),
        "note": crate::task_info::display(&panel.note),
        "busy": panel.pending.is_some(),
    });
    let Some(seen) = &panel.seen else {
        return view;
    };
    let snapshot = &seen.panel;
    let proposals: Vec<_> = snapshot
        .proposals
        .iter()
        .map(|row| {
            let queued = s.prefs.todos.iter().any(|todo| {
                todo.legacy_item
                    .as_ref()
                    .and_then(|item| item.approval.as_deref())
                    .is_some_and(|approval| row["id"] == approval)
            });
            json!({"row": row, "queued": queued})
        })
        .collect();
    let diagnostics: Vec<_> = snapshot
        .diagnostics
        .iter()
        .map(|(text, raw)| {
            json!({
                "text": text,
                "raw": raw.as_ref().map(|raw| crate::task_info::display(raw)),
            })
        })
        .collect();
    view["readOnly"] = json!(snapshot.read_only);
    view["questions"] = json!(snapshot.questions);
    view["proposals"] = json!(proposals);
    view["functions"] = json!(snapshot.functions);
    view["diagnostics"] = json!(diagnostics);
    view["steps"] = snapshot
        .steps
        .iter()
        .map(|(id, title)| json!({"id": id, "title": title}))
        .collect();
    view
}
fn append_approval(s: &mut Session, row: &Value) {
    let Some(event) = row["id"].as_str() else {
        return;
    };
    let mounted = strings(&row["data"]["steps"]);
    for item in row["data"]["items"].as_array().into_iter().flatten() {
        if s.prefs.todos.iter().any(|t| {
            t.legacy_item.as_ref().is_some_and(|b| {
                b.approval.as_deref() == Some(event) && b.difference.as_ref() == Some(item)
            })
        }) {
            continue;
        }
        let mut ids = mounted.clone();
        if let Some(id) = item["id"].as_str()
            && !ids.iter().any(|s| s == id)
        {
            ids.push(id.to_owned());
        }
        let note = item.to_string();
        let basket = Basket {
            ids: ids.clone(),
            action: "change".into(),
            goals: vec![],
            note: note.clone(),
            difference: Some(item.clone()),
            approval: Some(event.into()),
        };
        s.prefs.todos.push(Todo {
            map: None,
            step: ids
                .first()
                .cloned()
                .unwrap_or_else(|| say("aw-map-change", &[])),
            checked: true,
            note,
            legacy_item: Some(basket),
            proposal: None,
            turn: None,
            work: None,
        });
    }
    s.persist();
}
