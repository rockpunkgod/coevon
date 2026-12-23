//! What agents have been doing on the map: the engine's activity snapshot, and how it adds up for each step. The person can
//! look at one task alone, preview what a choice reaches, and edit a proposal before deciding on it.

use super::host_types::task_name;
use super::map::{FlowRef, MapData, split_anchor};
use crate::json::{Map, Take, word};
use crate::{records, tr};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

records! {
    StepJudgment { key: String, result: String, reason: String }
    RosterEntry {
        role_id: String, role_label: String, duty: String, agent: String, agent_name: String, model: String, effort: String,
        model_text: String, planned_steps: Vec<String>, stage_kind: String,
    }
    DispatchScope {
        steps: Vec<String>, allowed_steps: Vec<String>, files: Vec<String>, approvals: Vec<String>, approved: Vec<ProposalItem>,
        business_version: Option<String>, role_agents: Option<Map<String>>, roster: Option<Vec<RosterEntry>>,
    }
    ActivityEvent { id: String, at: String, workspace: String, map: String, kind: String, agent: String, self_report: bool, data: Value }
    StepActivity {
        status: Option<String>, claims: Map<String>, progress: String, progress_agent: String, progress_at: String,
        verdict: Option<StepJudgment>, judgments: Map<StepJudgment>,
    }
    AgentActivity {
        role_id: String, role_label: String, duty: String, agent: String, agent_name: String, model: String, effort: String,
        model_text: String, status: String, status_detail: String, current_steps: Vec<String>, planned_steps: Vec<String>,
        last_progress: String, progress_source: String, progress_at: String, updated_at: String,
    }
    TaskActivity {
        id: String, repo: String, map: String, base: String, phase: String, status: String, claims: Vec<String>,
        changed: Vec<String>, plan: Option<DispatchScope>, overlay: Option<ActivitySnapshot>, agents: Option<Vec<AgentActivity>>,
    }
    ActivitySnapshot {
        steps: Map<StepActivity>, tests: Map<String>, module_evidence: Map<Vec<ActivityEvent>>, questions: Vec<ActivityEvent>,
        proposals: Vec<ActivityEvent>, stages: Vec<Value>, judgments: Vec<StepJudgment>, workspace_agents: Vec<AgentActivity>,
        tasks: Vec<TaskActivity>,
    }
    MapDifference {
        anchors: Vec<super::map::AnchorDiagnostic>, touched: Vec<String>, files: Vec<String>, new_functions: Vec<String>,
        out_of_scope: Vec<String>,
    }
}

/// One difference in a map proposal, as the agent wrote it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProposalItem {
    pub key: String,
    pub op: String,
    pub id: Option<String>,
    pub code: Option<Vec<String>>,
    pub fields: serde_json::Map<String, Value>,
}

impl Take for ProposalItem {
    fn take(value: Value) -> Self {
        let Value::Object(mut fields) = value else {
            return Self::default();
        };
        let mut get = |name: &str| fields.shift_remove(name).unwrap_or(Value::Null);
        ProposalItem {
            key: String::take(get("key")),
            op: String::take(get("op")),
            id: Take::take(get("id")),
            code: Take::take(get("code")),
            fields,
        }
    }
}

impl ProposalItem {
    pub fn new(key: &str, op: &str) -> Self {
        ProposalItem {
            key: key.trim().into(),
            op: op.into(),
            ..Default::default()
        }
    }
    pub fn json(&self) -> Value {
        let mut out = serde_json::Map::new();
        out.insert("key".into(), json!(self.key));
        out.insert("op".into(), json!(self.op));
        if let Some(id) = &self.id {
            out.insert("id".into(), json!(id));
        }
        if let Some(code) = &self.code {
            out.insert("code".into(), json!(code));
        }
        out.extend(self.fields.clone());
        Value::Object(out)
    }
    pub fn field(&self, key: &str) -> Option<&str> {
        self.fields.get(key)?.as_str()
    }
    pub fn flag(&self, key: &str) -> bool {
        self.fields.get(key) == Some(&Value::Bool(true))
    }
    pub fn list(&self, key: &str) -> Vec<String> {
        self.fields
            .get(key)
            .and_then(Value::as_array)
            .map(|l| l.iter().map(|v| v.as_str().unwrap_or("").into()).collect())
            .unwrap_or_default()
    }
    fn truthy(&self, key: &str) -> bool {
        match self.fields.get(key) {
            None | Some(Value::Null | Value::Bool(false)) => false,
            Some(Value::Number(n)) => n.as_f64() != Some(0.0),
            Some(Value::String(s)) => !s.is_empty(),
            Some(Value::Array(a)) => !a.is_empty(),
            Some(Value::Object(o)) => !o.is_empty(),
            Some(_) => true,
        }
    }
    /// The words of a list field; None when it is not a list of words.
    fn words(&self, key: &str) -> Option<Vec<String>> {
        match self.fields.get(key) {
            None => Some(Vec::new()),
            Some(Value::Array(list)) => list
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(Into::into)
                })
                .collect(),
            _ => None,
        }
    }

    /// Whether the entry holds something the form has no field for.
    pub fn needs_json(&self) -> bool {
        let Some(allowed) = op_fields(&self.op) else {
            return true;
        };
        if self.id.is_some() && !allowed.contains(&"id")
            || self.code.is_some() && !allowed.contains(&"code")
        {
            return true;
        }
        for (k, v) in &self.fields {
            let k = k.as_str();
            if !allowed.contains(&k) && k != "depends_on" {
                return true;
            }
            let bad = match k {
                "stage" | "title" | "what" | "name" | "kind" | "group" | "destination" | "from"
                | "to" | "label" => !v.is_string(),
                "modules" | "via" | "depends_on" => self.words(k).is_none(),
                "remove" => !v.is_boolean(),
                _ => false,
            };
            if bad {
                return true;
            }
        }
        if self.op != "flow" {
            return false;
        }
        match self.field("group") {
            Some("links" | "loops") => false,
            Some("handoff") => self.fields.contains_key("to") || self.truthy("remove"),
            _ => true,
        }
    }

    pub fn describe(&self) -> String {
        let f = |k| self.field(k).unwrap_or("");
        let id = self.id.as_deref().unwrap_or("");
        match self.op.as_str() {
            "add_step" => tr!(
                "run-new-step-stage",
                id = id,
                field = f("stage"),
                field2 = f("title")
            ),
            "add_module" => tr!("run-new-interface-module", id = id, field = f("name")),
            "retire" => tr!("run-retire-step-moved", id = id, field = f("destination")),
            "flow" if f("group") == "handoff" => tr!(
                "run-stage-s-handoff-becomes",
                field = f("from"),
                field2 = f("label")
            ),
            "flow" => {
                let what = tr!(
                    "run-text-2",
                    flag = tr!(if self.flag("remove") {
                        "run-remove"
                    } else {
                        "run-add"
                    }),
                    field = tr!(if f("group") == "loops" {
                        "run-loop"
                    } else {
                        "run-jump"
                    }),
                    field2 = f("from"),
                    field3 = f("to")
                );
                if f("label").is_empty() {
                    what
                } else {
                    what + &tr!("run-text-3", label = f("label"))
                }
            }
            _ => format!("{} {id}", self.op),
        }
    }

    pub fn detail(&self) -> String {
        let f = |k| self.field(k).unwrap_or("").trim();
        let mut bits = Vec::new();
        if !f("kind").is_empty() {
            bits.push(tr!("run-kind", kind = f("kind")));
        }
        if !f("group").is_empty() && self.op == "add_module" {
            bits.push(tr!("run-group", group = f("group")));
        }
        if !f("what").is_empty() {
            bits.push(f("what").into());
        }
        if let Some(code) = self.code.as_ref().filter(|c| !c.is_empty()) {
            let more = if code.len() > 3 {
                tr!("details-in-all", count = code.len())
            } else {
                String::new()
            };
            bits.push(tr!("run-code") + &crate::tr::joined(code.iter().take(3)) + &more);
        }
        for (key, label) in [
            ("modules", "run-modules"),
            ("via", "run-via"),
            ("depends_on", "run-depends-on"),
        ] {
            let list = self.list(key);
            if !list.is_empty() {
                bits.push(tr!(label) + &crate::tr::joined(list));
            }
        }
        bits.join(" · ")
    }
}

fn op_fields(op: &str) -> Option<&'static [&'static str]> {
    Some(match op {
        "add_step" => &["id", "stage", "title", "what", "code", "modules"],
        "add_module" => &["id", "name", "kind", "group", "what", "code", "via"],
        "retire" => &["id", "destination"],
        "flow" => &["group", "from", "to", "label", "remove"],
        _ => return None,
    })
}

pub fn text<'a>(data: &'a Value, key: &str) -> &'a str {
    data.get(key).and_then(Value::as_str).unwrap_or("")
}
pub fn strings(data: &Value, key: &str) -> Vec<String> {
    data.get(key)
        .and_then(Value::as_array)
        .map(|l| l.iter().filter_map(Value::as_str).map(Into::into).collect())
        .unwrap_or_default()
}

impl ActivityEvent {
    pub fn items(&self) -> Vec<ProposalItem> {
        self.data
            .get("items")
            .cloned()
            .map(Vec::take)
            .unwrap_or_default()
    }
    pub fn version(&self) -> i64 {
        self.data
            .get("version")
            .and_then(Value::as_i64)
            .filter(|n| *n > 0)
            .unwrap_or(0)
    }
    pub fn touches(&self, id: &str) -> bool {
        let hit = |items: &[ProposalItem]| {
            items.iter().any(|i| {
                i.id.as_deref() == Some(id)
                    || ["from", "to", "destination"]
                        .iter()
                        .any(|k| i.field(k) == Some(id))
                    || i.list("via").iter().any(|v| v == id)
                    || i.list("modules")
                        .iter()
                        .any(|m| m.split(':').next() == Some(id))
            })
        };
        strings(&self.data, "steps").iter().any(|s| s == id)
            || hit(&self.items())
            || view().drafts.get(&self.id).is_some_and(|d| hit(d))
    }
    pub fn related(&self, items: &[ProposalItem]) -> Vec<String> {
        let mut ids = strings(&self.data, "steps");
        for i in self.items().iter().chain(items) {
            ids.extend(i.id.clone());
            ids.extend(
                ["from", "to", "destination"]
                    .iter()
                    .filter_map(|k| i.field(k).map(Into::into)),
            );
            ids.extend(i.list("via"));
            ids.extend(
                i.list("modules")
                    .iter()
                    .filter_map(|m| m.split(':').next().map(Into::into)),
            );
        }
        let mut seen = HashSet::new();
        ids.retain(|i| !i.trim().is_empty() && seen.insert(i.clone()));
        ids
    }
}

// ---------------------------------------------------------------- what is being looked at

/// The agents working beside any task, straight in the project's folder.
pub const MAIN: &str = "@main";
pub const DONE: &str = "done";
pub const PLANNED: &str = "planned";
pub const EXTRA: &str = "extra";

#[derive(Clone, Default)]
pub struct Looking {
    /// One task alone, `MAIN`, or everything.
    pub filter: Option<String>,
    /// Items a choice on another page reaches; the map shows only these bright.
    pub preview: Option<HashSet<String>>,
    /// Plan against what was touched, by step.
    pub marks: Option<HashMap<String, &'static str>>,
    /// Proposals the person has edited but not decided.
    pub drafts: HashMap<String, Vec<ProposalItem>>,
}

thread_local! {
    static LOOKING: RefCell<Rc<Looking>> = RefCell::default();
    static LISTENERS: RefCell<Vec<Rc<dyn Fn()>>> = RefCell::default();
}

pub fn view() -> Rc<Looking> {
    LOOKING.with(|l| l.borrow().clone())
}
pub fn on_change(act: impl Fn() + 'static) {
    LISTENERS.with(|l| l.borrow_mut().push(Rc::new(act)));
}
fn change(edit: impl FnOnce(&mut Looking)) {
    LOOKING.with(|l| edit(Rc::make_mut(&mut l.borrow_mut())));
    for act in LISTENERS.with(|l| l.borrow().clone()) {
        act();
    }
}
pub fn set_filter(filter: Option<String>) {
    if view().filter != filter {
        change(|l| l.filter = filter);
    }
}
pub fn set_preview(ids: Option<HashSet<String>>) {
    if view().preview != ids || view().marks.is_some() {
        change(|l| {
            l.preview = ids;
            l.marks = None;
        });
    }
}
pub fn set_marks(marks: Option<HashMap<String, &'static str>>) {
    let marks = marks.filter(|m| !m.is_empty());
    if view().marks != marks {
        change(|l| {
            l.preview = marks.as_ref().map(|m| m.keys().cloned().collect());
            l.marks = marks;
        });
    }
}
pub fn set_draft(proposal: &str, items: Option<Vec<ProposalItem>>) {
    change(|l| {
        match items {
            Some(items) => l.drafts.insert(proposal.into(), items),
            None => l.drafts.remove(proposal),
        };
    });
}
pub fn clear_drafts() {
    if !view().drafts.is_empty() {
        change(|l| l.drafts.clear());
    }
}
pub fn proposal_items(p: &ActivityEvent) -> Vec<ProposalItem> {
    view()
        .drafts
        .get(&p.id)
        .cloned()
        .unwrap_or_else(|| p.items())
}

// ---------------------------------------------------------------- how it adds up

#[derive(Default, Clone)]
pub struct StepRun {
    pub status: Option<String>,
    pub failed: Option<StepJudgment>,
    pub checks: Vec<StepJudgment>,
    pub claims: Vec<String>,
    progresses: Vec<(Option<String>, String, String, String)>,
    pub test: Option<String>,
    pub questions: Vec<(ActivityEvent, Option<TaskActivity>)>,
}

impl StepRun {
    pub fn progress(&self) -> String {
        let many = self.progresses.len() > 1;
        let said: Vec<String> = self
            .progresses
            .iter()
            .map(|(task, agent, at, text)| {
                let mut head = Vec::new();
                if many {
                    head.push(match task {
                        None => tr!("run-workspace"),
                        // A task is named by what it is about, never by its id.
                        Some(id) if &task_name(id) != id => tr!("run-task", named = task_name(id)),
                        Some(_) => tr!("run-task-2"),
                    });
                }
                if !agent.trim().is_empty() {
                    head.push(provider(agent));
                }
                let at = short_time(at);
                if !at.is_empty() {
                    head.push(at);
                }
                if head.is_empty() {
                    text.clone()
                } else {
                    tr!("run-text", join = head.join(" · "), text = text.as_str())
                }
            })
            .collect();
        said.join(&tr!("assembly-warning-sep"))
    }
    pub fn kind(&self) -> Option<&str> {
        match &self.failed {
            None => self.status.as_deref(),
            Some(j) if j.result == "无法判定" => Some("undetermined"),
            Some(_) => Some("failed"),
        }
    }
    pub fn claims_line(&self) -> String {
        let mut seen = HashSet::new();
        crate::tr::joined(self.claims.iter().filter(|c| seen.insert(*c)))
    }
}

pub fn is_open(t: &TaskActivity) -> bool {
    matches!(t.status.as_str(), "running" | "returned")
}

pub fn sources(now: &ActivitySnapshot) -> Vec<(&ActivitySnapshot, Option<&TaskActivity>)> {
    let filter = view().filter.clone();
    let mut out = Vec::new();
    if filter.as_deref().is_none_or(|f| f == MAIN) {
        out.push((now, None));
    }
    if filter.as_deref() != Some(MAIN) {
        for t in &now.tasks {
            if let Some(o) = t
                .overlay
                .as_ref()
                .filter(|_| filter.as_ref().map_or_else(|| is_open(t), |f| f == &t.id))
            {
                out.push((o, Some(t)));
            }
        }
    }
    out
}

pub fn steps(d: &MapData) -> HashMap<String, StepRun> {
    let rank = |s: Option<&str>| match s {
        Some("returned") => 4,
        Some("modified") => 3,
        Some("pending") => 2,
        Some("reading") => 1,
        _ => 0,
    };
    let worse = |j: Option<&StepJudgment>| match j.map(|j| j.result.as_str()) {
        Some("不通过") => 2,
        None | Some("通过") => 0,
        _ => 1,
    };
    // A task's tests describe its own worktree: shown only when the map shows that task alone.
    let task_tests = view().filter.as_deref().is_some_and(|f| f != MAIN);
    let mut out: HashMap<String, StepRun> = HashMap::new();
    let now = d.overlay.borrow().clone();
    for (snapshot, task) in sources(&now) {
        for (id, s) in snapshot.steps.iter().filter(|(id, _)| d.is_step(id)) {
            let r = out.entry(id.clone()).or_default();
            if rank(s.status.as_deref()) > rank(r.status.as_deref()) {
                r.status = s.status.clone();
            }
            for j in s.judgments.values().chain(&s.verdict) {
                if worse(Some(j)) > worse(r.failed.as_ref()) {
                    r.failed = Some(j.clone());
                }
            }
            r.checks.extend(s.judgments.values().cloned());
            let mut claims: Vec<_> = s.claims.iter().collect();
            claims.sort_by(|a, b| b.1.cmp(a.1));
            r.claims
                .extend(claims.into_iter().map(|(agent, _)| match task {
                    None => tr!("run-workspace-2", agent = agent.as_str()),
                    Some(t) => tr!("run-task-3", agent = agent.as_str(), of = task_name(&t.id)),
                }));
            if !s.progress.is_empty() {
                r.progresses.push((
                    task.map(|t| t.id.clone()),
                    s.progress_agent.clone(),
                    s.progress_at.clone(),
                    s.progress.clone(),
                ));
            }
        }
        for q in &snapshot.questions {
            for id in strings(&q.data, "steps")
                .into_iter()
                .filter(|id| d.is_step(id))
            {
                out.entry(id)
                    .or_default()
                    .questions
                    .push((q.clone(), task.cloned()));
            }
        }
        if task.is_some() == task_tests {
            for (id, test) in snapshot
                .tests
                .iter()
                .filter(|(id, t)| d.is_step(id) && matches!(t.as_str(), "green" | "red" | "stale"))
            {
                out.entry(id.clone()).or_default().test = Some(test.clone());
            }
        }
    }
    out
}

pub fn proposals(d: &MapData, all: bool) -> Vec<(ActivityEvent, Option<TaskActivity>)> {
    let now = d.overlay.borrow().clone();
    let of = |s: &ActivitySnapshot, t: Option<&TaskActivity>| -> Vec<_> {
        s.proposals
            .iter()
            .filter(|p| p.kind == "proposal")
            .map(|p| (p.clone(), t.cloned()))
            .collect()
    };
    if all {
        let tasks = now
            .tasks
            .iter()
            .filter_map(|t| Some(of(t.overlay.as_ref()?, Some(t))))
            .flatten();
        return of(&now, None).into_iter().chain(tasks).collect();
    }
    sources(&now)
        .into_iter()
        .flat_map(|(s, t)| of(s, t))
        .collect()
}

fn newest<T>(mut list: Vec<T>, at: impl Fn(&T) -> &str) -> Vec<T> {
    list.reverse();
    list.sort_by_key(|x| std::cmp::Reverse(crate::tr::moment(at(x)).unwrap_or(i64::MIN)));
    list
}

/// Logs, call traces and captures kept on a module, newest first.
pub fn evidence(d: &MapData, module: &str) -> Vec<(ActivityEvent, Option<TaskActivity>)> {
    let now = d.overlay.borrow().clone();
    let list = sources(&now)
        .into_iter()
        .flat_map(|(s, t)| {
            s.module_evidence
                .get(module)
                .into_iter()
                .flatten()
                .map(move |r| (r.clone(), t.cloned()))
        })
        .collect();
    newest(list, |x| &x.0.at)
}

#[derive(Clone, PartialEq, Debug)]
pub struct StepDecision {
    pub agent: String,
    pub question: String,
    pub answer: String,
    pub options: Vec<String>,
    pub ids: Vec<String>,
    pub at: String,
    pub task: Option<String>,
}

pub fn decisions(d: &MapData, step: &str) -> Vec<StepDecision> {
    let mut list: Vec<StepDecision> = Vec::new();
    let mut add = |row: StepDecision| {
        let same = |x: &StepDecision| {
            (&x.at, &x.agent, &x.question, &x.answer, &x.ids)
                == (&row.at, &row.agent, &row.question, &row.answer, &row.ids)
        };
        if row.ids.iter().any(|i| i == step) && !list.iter().any(same) {
            list.push(row);
        }
    };
    for h in d.doc.history.iter().filter(|h| h.kind == "decision") {
        add(StepDecision {
            agent: h.agent.clone(),
            question: h.question.clone(),
            answer: h.answer.clone(),
            options: h.options.clone(),
            ids: h.ids.clone(),
            at: h.at.clone(),
            task: None,
        });
    }
    let now = d.overlay.borrow().clone();
    for task in sources(&now).into_iter().filter_map(|s| s.1) {
        let Some(map) = std::fs::read(&task.map)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        else {
            continue;
        };
        for e in map
            .get("history")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|e| text(e, "kind") == "decision")
        {
            let word = |k| e.get(k).map(word).unwrap_or_default();
            add(StepDecision {
                agent: word("agent"),
                question: word("question"),
                answer: word("answer"),
                options: strings(e, "options"),
                ids: strings(e, "ids"),
                at: word("at"),
                task: Some(task.id.clone()),
            });
        }
    }
    newest(list, |x| &x.at)
}

// ---------------------------------------------------------------- words, icons and colours

pub fn short_time(at: &str) -> String {
    crate::tr::moment(at)
        .map(crate::tr::when)
        .unwrap_or_else(|| at.trim().into())
}
pub fn provider(id: &str) -> String {
    super::map::agents::display_name(id, "")
}

pub fn label(kind: &str) -> String {
    match kind {
        "reading" => tr!("run-reading"),
        "modified" => tr!("nav-changes"),
        "pending" => tr!("run-waiting-for-review"),
        "returned" => tr!("tasks-sent-back"),
        "failed" => tr!("run-not-passed"),
        "undetermined" => tr!("run-can-t-tell"),
        _ => String::new(),
    }
}
pub fn test_label(test: &str) -> String {
    match test {
        "green" => tr!("run-tests-pass"),
        "red" => tr!("run-tests-fail"),
        "stale" => tr!("run-tests-expired"),
        _ => String::new(),
    }
}
pub fn result_label(result: &str) -> String {
    match result {
        "通过" => tr!("tasks-passed"),
        "不通过" => tr!("run-not-passed"),
        "无法判定" => tr!("run-can-t-tell"),
        other => other.into(),
    }
}
pub fn mark_label(mark: &str) -> String {
    match mark {
        DONE => tr!("run-in-plan-changed"),
        PLANNED => tr!("run-in-plan-not-changed"),
        EXTRA => tr!("run-changed-outside-plan"),
        other => other.into(),
    }
}
pub fn status_text(status: &str) -> String {
    match status {
        "running" => tr!("run-running"),
        "waiting" => tr!("run-waiting"),
        "returned" => tr!("run-sent-back-redo"),
        "accepted" => tr!("run-passed-review"),
        "completed" => tr!("run-done"),
        "finished" => tr!("run-ran-end-no-verdict"),
        "stopped" => tr!("run-stopped"),
        "failed" => tr!("run-failed"),
        "merged" => tr!("run-merged"),
        other => other.into(),
    }
}
pub fn agent_status(status: &str) -> &'static str {
    match status.trim().to_lowercase().as_str() {
        "running" => "running",
        "failed" | "error" | "stopped" | "cancelled" | "canceled" => "failed",
        "completed" | "done" | "accepted" | "passed" | "finished" | "merged" => "completed",
        _ => "waiting",
    }
}
pub fn agent_status_text(status: &str) -> String {
    tr!(match agent_status(status) {
        "running" => "run-running-2",
        "failed" => "run-failed",
        "completed" => "run-done-2",
        _ => "run-waiting-2",
    })
}

pub const CRITERIA: [(&str, &str, &str); 4] = [
    ("io", "run-inputs-outputs", "run-what-takes-in-hands"),
    (
        "invariants",
        "run-invariants",
        "run-conditions-must-hold-at",
    ),
    (
        "budget",
        "run-performance-budget",
        "run-limits-on-time-memory",
    ),
    ("red_lines", "tasks-red-lines", "run-things-must-never-do"),
];
pub fn criterion_label(key: &str) -> String {
    CRITERIA
        .iter()
        .find(|c| c.0 == key)
        .map(|c| tr!(c.1))
        .unwrap_or_else(|| key.into())
}
pub fn check_label(key: &str) -> String {
    if let Some(rest) = key.strip_prefix("diff/") {
        return tr!("run-approved-difference") + rest;
    }
    match key.split_once('/') {
        None => tr!("run-general-delivery-standard", key = key),
        Some((step, which)) => format!("{step} · {}", criterion_label(which)),
    }
}

// ---------------------------------------------------------------- whether a proposal can be approved

fn retired(d: &MapData) -> HashSet<String> {
    std::fs::read(&d.path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|m| Some(m.get("retired")?.as_object()?.keys().cloned().collect()))
        .unwrap_or_default()
}

fn step_id_of(stage: &str, id: &str) -> bool {
    let Some(rest) = id.strip_prefix(stage) else {
        return false;
    };
    let digits = rest.trim_end_matches(|c: char| c.is_ascii_lowercase());
    !digits.is_empty()
        && rest.len() - digits.len() <= 1
        && digits.bytes().all(|b| b.is_ascii_digit())
}
fn module_id(id: &str) -> bool {
    !id.starts_with('-')
        && !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn validate(d: &MapData, items: &[ProposalItem]) -> Vec<String> {
    if items.is_empty() {
        return vec![tr!("run-proposal-needs-at-least")];
    }
    let mut problems: Vec<String> = Vec::new();
    let stages: HashSet<&str> = d.stages().iter().map(|s| s.id.as_str()).collect();
    let steps: HashSet<&str> = d.nodes().map(|n| n.id.as_str()).collect();
    let mut modules: HashSet<&str> = d.modules().iter().map(|m| m.id.as_str()).collect();
    let mut known: HashSet<&str> = stages
        .iter()
        .chain(&steps)
        .chain(&modules)
        .copied()
        .collect();
    let gone = retired(d);
    let mut reserved: HashSet<&str> = known
        .iter()
        .copied()
        .chain(gone.iter().map(String::as_str))
        .collect();
    let (mut keys, mut leaving, mut slots) = (HashSet::new(), HashSet::new(), HashSet::new());
    for i in items {
        let key = i.key.trim();
        let blank = |k: &str| i.field(k).is_none_or(|v| v.trim().is_empty());
        if key.is_empty() {
            problems.push(tr!("run-difference-has-no-key"));
            continue;
        }
        if key != i.key {
            problems.push(tr!("run-difference-key-has-spaces", key = key));
        }
        if !keys.insert(key) {
            problems.push(tr!("run-difference-key-used-twice", key = key));
            continue;
        }
        let Some(allowed) = op_fields(&i.op) else {
            problems.push(tr!(
                "run-operation-in-change-isn",
                key = key,
                op = i.op.as_str()
            ));
            continue;
        };
        let mut unknown: Vec<&str> = i
            .fields
            .keys()
            .map(String::as_str)
            .filter(|k| !allowed.contains(k) && *k != "depends_on")
            .collect();
        if i.id.is_some() && !allowed.contains(&"id") {
            unknown.push("id");
        }
        if i.code.is_some() && !allowed.contains(&"code") {
            unknown.push("code");
        }
        if !unknown.is_empty() {
            problems.push(tr!(
                "run-change-has-content-isn",
                key = key,
                join = crate::tr::joined(unknown)
            ));
            continue;
        }
        let id = i.id.as_deref().unwrap_or("");
        match i.op.as_str() {
            "add_step" | "add_module" => {
                if id.trim().is_empty() {
                    problems.push(tr!("run-difference-has-no-id", key = key));
                    continue;
                }
                if id.trim() != id {
                    problems.push(tr!("run-difference-s-id-has", key = key));
                }
                if reserved.contains(id) {
                    problems.push(tr!("run-difference-in-use-or", key = key, id = id));
                    continue;
                }
                if i.op == "add_step" {
                    if !i
                        .field("stage")
                        .is_some_and(|s| stages.contains(s) && step_id_of(s, id))
                    {
                        problems.push(tr!("run-difference-isn-t-valid", key = key, id = id));
                    }
                    if blank("title") {
                        problems.push(tr!("run-difference-has-no-title", key = key));
                    }
                    if blank("what") {
                        problems.push(tr!("run-difference-has-no-what", key = key));
                    }
                    if i.code.as_ref().is_none_or(Vec::is_empty) {
                        problems.push(tr!("run-difference-new-step-needs", key = key));
                    }
                } else {
                    if !module_id(id) {
                        problems.push(tr!("run-difference-isn-t-valid-2", key = key, id = id));
                    }
                    if blank("name") {
                        problems.push(tr!("run-difference-has-no-name", key = key));
                    }
                    modules.insert(id);
                }
                for reference in i.code.iter().flatten() {
                    if reference.trim().is_empty() {
                        problems.push(tr!("run-difference-code-location-can", key = key));
                        continue;
                    }
                    let file = split_anchor(reference).0.replace('\\', "/");
                    if file.is_empty()
                        || file.starts_with('/')
                        || file.get(1..2) == Some(":")
                        || file.split('/').any(|p| p == "..")
                    {
                        problems.push(tr!(
                            "run-difference-code-location-must",
                            key = key,
                            reference = reference.as_str()
                        ));
                    }
                }
                reserved.insert(id);
                known.insert(id);
            }
            "retire" => {
                if id.trim().is_empty() {
                    problems.push(tr!("run-difference-doesn-t-say", key = key));
                } else if !steps.contains(id) || !leaving.insert(id) {
                    problems.push(tr!("run-difference-step-can-t", key = key, id = id));
                }
            }
            _ => {
                let group = i.field("group").unwrap_or("");
                match group {
                    "handoff" => {
                        if !i.field("from").is_some_and(|f| stages.contains(f))
                            || i.fields.contains_key("to")
                            || i.truthy("remove")
                        {
                            problems.push(tr!("run-difference-handoff-refers-stage", key = key));
                        }
                        if blank("label") {
                            problems.push(tr!("run-difference-has-no-handoff", key = key));
                        }
                    }
                    "links" | "loops" => {
                        if blank("from") || blank("to") {
                            problems.push(tr!("run-difference-needs-both-ends", key = key));
                        }
                        if i.fields.get("remove").is_some_and(|r| !r.is_boolean()) {
                            problems.push(tr!("run-difference-remove-must-be", key = key));
                        }
                    }
                    _ => {
                        problems.push(tr!(
                            "run-difference-unknown-kind-flow",
                            key = key,
                            group = group
                        ));
                        continue;
                    }
                }
                if !slots.insert((group, i.field("from"), i.field("to"))) {
                    problems.push(tr!("run-difference-several-differences-change", key = key));
                }
            }
        }
    }
    let active: HashSet<&str> = known.difference(&leaving).copied().collect();
    for i in items {
        let key = i.key.as_str();
        match i.words("depends_on") {
            None => problems.push(tr!("run-difference-depends-on-must", key = key)),
            Some(deps) if deps.iter().any(|k| !keys.contains(k.as_str())) => {
                problems.push(tr!("run-difference-refers-difference-doesn", key = key))
            }
            _ => {}
        }
        if i.op == "retire" && !i.field("destination").is_some_and(|x| active.contains(x)) {
            problems.push(tr!(
                "run-difference-retirement-destination-doesn",
                key = key
            ));
        }
        let (via, mods) = (i.words("via"), i.words("modules"));
        if via.is_none() {
            problems.push(tr!("run-difference-via-must-be", key = key));
        }
        if mods.is_none() {
            problems.push(tr!("run-difference-modules-must-be", key = key));
        }
        let named = via.iter().flatten().map(String::as_str).chain(
            mods.iter()
                .flatten()
                .map(|m| m.split(':').next().unwrap_or("")),
        );
        if named.into_iter().any(|r| !modules.contains(r)) {
            problems.push(tr!("run-difference-refers-interface-module", key = key));
        }
        if i.op != "flow" {
            continue;
        }
        let removing = i.flag("remove");
        let ends = [i.field("from"), i.field("to")];
        if ends
            .iter()
            .flatten()
            .any(|e| !if removing { &known } else { &active }.contains(e))
        {
            problems.push(tr!("run-difference-flow-refers-something", key = key));
        }
        let edges: &[FlowRef] = match i.field("group") {
            Some("links") => &d.doc.links,
            Some("loops") => &d.doc.loops,
            _ => &[],
        };
        if removing
            && !edges
                .iter()
                .any(|e| Some(e.from.as_str()) == ends[0] && Some(e.to.as_str()) == ends[1])
        {
            problems.push(tr!("run-difference-flow-remove-doesn", key = key));
        }
    }
    let mut seen = HashSet::new();
    problems.retain(|p| seen.insert(p.clone()));
    problems
}
