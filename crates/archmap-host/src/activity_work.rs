use crate::{
    Session,
    project::{Project, Todo, legacy::Basket},
    wake::Wake,
};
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
        self.repo.parent().ok_or_else(|| "任务目录缺失".into())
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
                return Err("任务不属于当前项目工作树。".into());
            }
            let project = canonical(&self.origin)?;
            let root = canonical(&self.origin_repo)?;
            let expected = match project.strip_prefix(&root) {
                Ok(relative) => self.repo.join(relative),
                Err(_) => folder
                    .join("map")
                    .join(project.file_name().ok_or("地图没有文件名")?),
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
                return Err("任务地图不在该项目的隔离目录。".into());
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
                return Err("任务 Git 工作树或分支已切换。".into());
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
                ("files", "变动文件"),
                ("touched", "波及位置"),
                ("out_of_scope", "超出范围"),
                ("unverified_symbol_files", "没能确认函数"),
            ] {
                for entry in strings(&diff[key]) {
                    diagnostics.push((format!("{label} · {entry}"), None));
                }
            }
            for anchor in diff["anchors"].as_array().into_iter().flatten() {
                let owner = anchor["owner_id"].as_str().unwrap_or("不在地图上的位置");
                let reason = anchor["reason"].as_str().unwrap_or("需要核对代码位置");
                diagnostics.push((
                    format!("{owner} · {reason}"),
                    Some(serde_json::to_string_pretty(anchor).map_err(|e| e.to_string())?),
                ));
            }
            if self.folder()?.join("v31-host.json").is_file() {
                if TaskHost::open(self.folder()?)?.state()?.receipt().is_some() {
                    read_only = Some("任务已经验收，此页只读。".into());
                }
            } else if legacy_closed(&j)? {
                read_only = Some("原版任务已验收或合入，此页只读。".into());
            }
        }
        if before != self.task.as_ref().map(Worktree::snapshot).transpose()?
            || archmap_infra::map_edit::revision(
                &p.path,
                &fs::read(&p.path).map_err(|e| e.to_string())?,
            )? != p.revision
        {
            return Err("读取期间地图或任务内容已变化，请重新核对。".into());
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
            return Err("地图自展示后已变化，请重新核对。".into());
        }
        let journal = Journal::open(&p.path, &p.repo, None)?;
        let apply = || match action {
            Action::Answer { id, text } => {
                if !reviewed.panel.questions.iter().any(|row| row["id"] == id) {
                    return Err("问题与本次核对不符".into());
                }
                journal.answer(&id, &text, &reviewed.revision)?;
                Ok(("已将回答写入所示地图历史。".into(), None))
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
                    return Err("提案与本次核对不符".into());
                }
                let row=journal.review_bound(&json!({"action":if approve{"approve"}else{"reject"},"expected":expected,"proposal":proposal,"items":items}),Some(&reviewed.revision))?;
                Ok((
                    if approve {
                        "已批准提案并登记差异。"
                    } else {
                        "已驳回提案。"
                    }
                    .into(),
                    approve.then_some(row),
                ))
            }
            Action::Classify { code, step } => {
                let w = self.task.as_ref().ok_or("只能在任务工作树内归类变动函数")?;
                if !reviewed.panel.functions.contains(&code) {
                    return Err("这个函数已经不在待归类的列表里了，请重新核对。".into());
                }
                if reviewed.tree.as_deref() != Some(&w.snapshot()?) {
                    return Err("任务内容已变化，请重新核对。".into());
                }
                module_edit::classify(
                    &p.path,
                    Some(&p.repo),
                    &reviewed.revision,
                    step.as_deref(),
                    &code,
                )?;
                Ok((format!("已在任务地图归类 {code}"), None))
            }
            Action::Refresh => Err("刷新不是写操作".into()),
        };
        if let (Some(w), Some(tree)) = (&self.task, &reviewed.tree) {
            if self.folder()?.join("v31-host.json").is_file() {
                return TaskHost::open(self.folder()?)?.with_reviewed_map(tree, apply);
            }
            if &w.snapshot()? != tree || legacy_closed(&journal)? {
                return Err("旧版任务内容或状态已变化，请重新核对。".into());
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
                    target.apply(&old.ok_or("请先核对当前内容")?, action)?
                };
                Ok((target.load(), note, row))
            })();
            let _ = tx.send(result);
            wake.now();
        });
    }
}
pub(crate) fn open(s: &mut Session, task: bool) -> Result<(), String> {
    let p = s.project.as_ref().ok_or("请先打开地图。")?;
    let work = if task {
        let d = s.opened.as_ref().ok_or("请先选择任务。")?;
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
        return Err("正在核对，请稍候。".into());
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
        return Err("这个窗口已经关闭。".into());
    }
    if s.activity.pending.is_some() {
        return Err("正在核对，请稍候。".into());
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
        .ok_or("找不到这条已批准的提案，请重新核对。")?;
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
        Err(mpsc::TryRecvError::Disconnected) => Err("核对工作线程已结束".into()),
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
                    s.activity.note = format!("{note} 核对当前状态失败：{e}");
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
            step: ids.first().cloned().unwrap_or_else(|| "地图变更".into()),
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
