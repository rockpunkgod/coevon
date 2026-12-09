//! The team scope contains the editable config, validation field paths, runs in
//! newest-first order and the selected run with its sequenced events. Import
//! and export exchange JSON text, so file selection stays in the caller.
use crate::{project::Todo, wake::Wake};
use archmap_runtime::team::{Project, config::Config, machine::Phase};
use serde_json::{Value, json};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
};

pub fn copy_todos(todos: &[Todo]) -> String {
    todos
        .iter()
        .filter(|todo| todo.checked)
        .map(|todo| format!("{}  {}", todo.step, todo.note))
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn todo_brief(project: &crate::project::Project, todos: &[Todo]) -> String {
    let mut body = copy_todos(todos);
    let selected: Vec<_> = todos.iter().filter(|todo| todo.checked).collect();
    let mut ids: Vec<_> = project
        .details
        .keys()
        .filter(|id| selected.iter().any(|todo| todo.includes(id)))
        .collect();
    ids.sort();
    let steps: Vec<_> = ids.iter().map(|id| &project.details[*id]).collect();
    let relations: Vec<_> = project
        .doc
        .edges()
        .into_iter()
        .filter(|e| ids.contains(&&e.source) || ids.contains(&&e.target))
        .map(|e| json!({"from":e.source,"to":e.target,"kind":e.kind}))
        .collect();
    let orders: Vec<_> = selected
        .iter()
        .filter_map(|todo| todo.legacy_item.as_ref())
        .collect();
    if !steps.is_empty() || !orders.is_empty() {
        body.push('\n');
        body.push_str(&json!({"orders":orders,"map":steps,"relations":relations}).to_string());
    }
    body
}
fn code(error: &str) -> &str {
    error.split(':').next().unwrap_or("TEAM_STATE_INVALID")
}
fn issues(text: &str) -> Vec<Value> {
    match Config::parse_checked(text.as_bytes()) {
        Ok(_) => vec![],
        Err(issue) => vec![json!(issue)],
    }
}
fn display_data(value: &mut Value) {
    match value {
        Value::String(s) if archmap_infra::redact::contains_secret(s) => {
            *s = "TEAM_REDACTED".into()
        }
        Value::Object(fields) => fields.values_mut().for_each(display_data),
        Value::Array(items) => items.iter_mut().for_each(display_data),
        _ => {}
    }
}
fn detail_view(project: &Project, id: &str) -> Result<Value, String> {
    let mut detail = project.detail(id)?;
    // Format the cumulative usage for a round, including any correction attempt.
    if let Some(events) = detail["events"].as_array_mut() {
        for event in events.iter_mut().filter(|event| event["kind"] == "usage") {
            let body = &mut event["body"];
            for key in ["usage", "roundUsage"] {
                if let Ok(usage) =
                    serde_json::from_value::<archmap_infra::agents::RunUsage>(body[key].clone())
                {
                    body[key] = crate::usage::view(&usage);
                }
            }
        }
    }
    display_data(&mut detail);
    Ok(detail)
}
fn runs_view(project: &Project) -> Result<Value, String> {
    let mut rows = json!(project.run_summaries()?);
    display_data(&mut rows);
    Ok(rows)
}

struct Finished {
    ready: Arc<AtomicBool>,
    wake: Wake,
}
impl Drop for Finished {
    fn drop(&mut self) {
        self.ready.store(true, Ordering::Release);
        self.wake.now();
    }
}
struct Worker {
    ready: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    handle: JoinHandle<Result<String, String>>,
}

#[derive(Default)]
pub struct Team {
    project: Option<Project>,
    worker: Option<Worker>,
    selected: Option<String>,
    dirty: Arc<AtomicBool>,
    issues: Vec<Value>,
    error: Option<String>,
    pub view: Value,
}

impl Team {
    pub fn open(&mut self, repo: &Path, settings: &Path, wake: &Wake) -> Result<(), String> {
        self.project = None;
        self.selected = None;
        self.view = Value::Null;
        self.issues.clear();
        self.error = None;
        let dirty = self.dirty.clone();
        let wake = wake.clone();
        let project = Project::open(repo, settings)?.on_event(move || {
            if !dirty.swap(true, Ordering::AcqRel) {
                wake.now();
            }
        });
        self.project = Some(project.clone());
        self.refresh();
        for (id, phase) in project.runs()? {
            if matches!(phase, Phase::Ready | Phase::Running | Phase::Merging)
                && let Err(e) = project.recover(&id)
                && code(&e) != "TEAM_BUSY"
            {
                self.error = Some(code(&e).into());
            }
        }
        Ok(())
    }
    pub fn project(&self) -> Result<&Project, String> {
        self.project.as_ref().ok_or("TEAM_PROJECT_REQUIRED".into())
    }
    pub fn config(&self) -> Result<Value, String> {
        match self.project()?.config_checked()? {
            Ok(config) => Ok(json!({"config":config,"issues":self.issues})),
            Err(issue) => Ok(json!({"config":null,"issues":[issue]})),
        }
    }
    pub fn validate(&mut self, text: &str) -> Value {
        self.issues = issues(text);
        self.refresh();
        json!({"issues":self.issues})
    }
    pub fn import(&mut self, text: &str) -> Result<Value, String> {
        self.validate(text);
        self.project()?
            .import(text.as_bytes())
            .map_err(|e| code(&e).to_owned())?;
        self.config()
    }
    pub fn runs(&self) -> Result<Value, String> {
        runs_view(self.project()?)
    }
    pub fn select(&mut self, id: String) -> Result<Value, String> {
        let detail = detail_view(self.project()?, &id)?;
        self.selected = Some(id);
        self.refresh();
        Ok(detail)
    }
    pub fn start(
        &mut self,
        brief: String,
        expected: Option<&Config>,
        wake: &Wake,
    ) -> Result<Value, String> {
        if self.worker.is_some() {
            return Err("TEAM_BUSY".into());
        }
        let submission = self.project()?.submission_checked(brief, expected)?;
        let cancel = Arc::new(AtomicBool::new(false));
        let token = cancel.clone();
        let ready = Arc::new(AtomicBool::new(false));
        let finished = Finished {
            ready: ready.clone(),
            wake: wake.clone(),
        };
        self.selected = None;
        self.error = None;
        let handle = std::thread::Builder::new()
            .name("team-run".into())
            .spawn(move || {
                #[cfg(not(test))]
                let mut adapter = archmap_runtime::team::clients::Clients;
                #[cfg(test)]
                let mut adapter = fixture::Fake;
                let _finished = finished;
                submission.drive(&token, &mut adapter)
            })
            .map_err(|_| "TEAM_IO_ERROR")?;
        self.worker = Some(Worker {
            cancel,
            handle,
            ready,
        });
        self.refresh();
        Ok(json!({"started":true}))
    }
    pub fn refresh(&self) {
        self.dirty.store(true, Ordering::Release);
    }
    pub fn poll(&mut self) {
        if self
            .worker
            .as_ref()
            .is_some_and(|w| w.ready.load(Ordering::Acquire))
        {
            let worker = self.worker.take().expect("finished worker");
            if let Err(e) = worker
                .handle
                .join()
                .unwrap_or_else(|_| Err("TEAM_INTERRUPTED".into()))
            {
                self.error = Some(code(&e).into());
            }
            self.refresh();
        }
        if self.dirty.swap(false, Ordering::AcqRel) && self.project.is_some() {
            self.view = self
                .snapshot()
                .unwrap_or_else(|e| json!({"error":code(&e)}));
        }
    }
    fn snapshot(&self) -> Result<Value, String> {
        let project = self.project()?;
        let rows = runs_view(project)?;
        let id = self.selected.as_deref().or_else(|| rows[0]["id"].as_str());
        let current = id.map(|id| detail_view(project, id)).transpose()?;
        let mut view = self.config()?;
        view["runs"] = rows;
        view["current"] = json!(current);
        view["busy"] = json!(self.worker.is_some());
        view["error"] = json!(self.error);
        Ok(view)
    }
    pub fn shutdown(&mut self) {
        if let Some(w) = self.worker.take() {
            w.cancel.store(true, Ordering::Release);
            let _ = w.handle.join();
        }
    }
}

#[cfg(test)]
#[path = "../tests/team/protocol.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../tests/fixtures/team/launcher.rs"]
mod fixture;
