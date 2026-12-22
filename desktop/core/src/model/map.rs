//! The map as the engine exports it, and what the pages look up in it.

use super::activity::{ActivitySnapshot, DispatchScope, ProposalItem};
use super::guide::Guide;
use super::{full, same_path};
use crate::json::{Map, Take, word};
use crate::{records, tr};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

records! {
    MapDoc {
        revision: String, excluded_functions: Vec<String>, activity: ActivitySnapshot, plan: Option<DispatchScope>,
        project: String, summary: String, root: Option<String>, version: String, rules: String, repo: String, tool: String,
        map: String, start: String, spine_note: String, lanes: Vec<Lane>, stages: Vec<Stage>, modules: Vec<Module>,
        loops: Vec<FlowRef>, links: Vec<FlowRef>, exits: Vec<ExitRef>, history: Vec<HistoryEntry>, resolved: Resolved,
        sources: Option<Vec<SourceRef>>,
    }
    SourceRef { name: String, url: Option<String> }
    /// Where a step of a new project comes from: the repository, its step there, and the commit then.
    StepFrom { source: String, step: String, commit: String }
    /// How a step taken from another repository is used, and what to add and take out.
    StepPlan { how: String, add: String, remove: String, drop: Option<Vec<String>> }
    Lane { id: String, label: String, note: String }
    Stage {
        id: String, name: String, lane: String, main: bool, parallel: bool, handoff: String, handoff_note: String,
        tag: String, where_: String, states: String, exit: String, nodes: Vec<Step>,
    }
    Step {
        criteria: Map<String>, tests: Vec<String>, id: String, title: String, what: String, state: String, timing: String,
        records: String, group: String, code: Vec<String>, anchors: Option<Vec<CodeAnchor>>, from: Option<StepFrom>,
        plan: Option<StepPlan>, settings: Vec<String>, modules: Vec<String>,
    }
    Module {
        id: String, name: String, kind: String, group: String, what: String, source: String, code: Vec<String>,
        anchors: Option<Vec<CodeAnchor>>, match_: Vec<String>, via: Vec<String>, pins: Vec<Map<Value>>, irq: Vec<Map<Value>>,
        dma: Vec<Map<Value>>, config: Map<Value>,
    }
    FlowRef {
        from: String, to: String, label: String, evidence: String, certainty: String, source: Option<Value>,
        ref_: Option<Value>, evidence_details: Option<Value>,
    }
    ExitRef { from: String, label: String, note: String }
    HistoryEntry {
        kind: String, agent: String, question: String, answer: String, options: Vec<String>, at: String, ids: Vec<String>,
        note: String, rev: String, by: String,
    }
    CodeAnchor {
        id: String, kind: String, file: String, symbol: Option<String>, language: Option<String>,
        signature_hash: Option<String>, body_hash: Option<String>, hash_version: Option<String>,
        last_verified_commit: Option<String>,
    }
    AnchorDiagnostic {
        owner_id: String, anchor_id: Option<String>, status: String, reason: String, flags: Vec<String>,
        candidate: Option<Value>, snapshot: Option<Value>,
    }
    Resolved {
        check_incomplete: bool, anchors: Vec<AnchorDiagnostic>, links: Map<Map<LinkInfo>>, edges: Vec<Edge>,
        problems: Vec<String>, traces: Map<TracePair>, team: TeamInfo,
    }
    /// Who changes which code: the standing split, or the map's own "team".
    TeamInfo { source: String, note: String, user: String, roles: Vec<Role>, owners: Map<Vec<String>> }
    Role {
        id: String, label: String, source_label: Option<String>, agent: String, agent_name: String, duty: String,
        brief: String, accepts: String, owns: Vec<String>, except: Vec<String>,
    }
    LinkInfo { how: String, auto: bool, at: String }
    Edge {
        source: String, target: String, kind: String, label: String, auto: bool, trace_only: bool, legacy: bool,
        evidence: String, certainty: String, evidence_source: Option<Value>, ref_: Option<Value>,
        evidence_details: Option<Value>,
    }
    TracePair { down: Map<i32>, up: Map<i32> }
}

pub mod agents {
    use crate::tr;

    pub const ALL: [&str; 3] = ["codex", "gemini", "claude"];

    pub fn normalize(agent: &str) -> String {
        match agent.trim().to_lowercase().as_str() {
            "claude" | "claude code" | "claude-code" => "claude".into(),
            "gemini" | "agy" | "antigravity" => "gemini".into(),
            other => other.into(),
        }
    }
    pub fn known(agent: &str) -> bool {
        ALL.contains(&normalize(agent).as_str())
    }
    pub fn display_name(agent: &str, fallback: &str) -> String {
        match normalize(agent).as_str() {
            "claude" => "Claude Code".into(),
            "gemini" => "Gemini".into(),
            "codex" => "Codex".into(),
            _ if !fallback.trim().is_empty() => fallback.into(),
            _ => agent.into(),
        }
    }
    pub fn service_notice(agent: &str, model: &str) -> String {
        let end = if model.trim().is_empty() {
            tr!("group-drawn-end")
        } else {
            tr!("mapdata-model", modelText = model)
        };
        let said = match normalize(agent).as_str() {
            "claude" => tr!("mapdata-claude-code-sends-list"),
            "gemini" => tr!("mapdata-gemini-agy-sends-list"),
            "codex" => tr!("mapdata-codex-sends-list-project"),
            _ => tr!("mapdata-runs-list", displayName = display_name(agent, "")),
        };
        said + &end
    }
    pub fn proposal_notice(agent: &str) -> String {
        match normalize(agent).as_str() {
            "claude" => tr!("mapdata-claude-code-sends-plan"),
            "gemini" => tr!("mapdata-gemini-agy-sends-plan"),
            "codex" => tr!("mapdata-codex-sends-plan-project"),
            _ => tr!(
                "mapdata-carries-out-plan",
                displayName = display_name(agent, "")
            ),
        }
    }
}

impl Role {
    pub fn title(&self) -> String {
        let agent = if self.agent_name.trim().is_empty() {
            agents::display_name(&self.agent, "")
        } else {
            self.agent_name.clone()
        };
        tr!(
            "mapdata-text",
            label = self.label.as_str(),
            agentName = agent
        )
    }
    pub fn with_agent(&self, agent: &str) -> Role {
        let agent = agents::normalize(if agent.trim().is_empty() {
            &self.agent
        } else {
            agent
        });
        Role {
            agent_name: agents::display_name(&agent, &self.agent_name),
            agent,
            ..self.clone()
        }
    }
}

/// A way to change the selection. `label` and `line` are the change order's own words (an order is written for an agent and
/// stays in Chinese); the person sees `action-<key>`.
pub struct ActionKind {
    pub key: &'static str,
    pub line: &'static str,
}
pub const ACTIONS: [ActionKind; 7] = [
    ActionKind {
        key: "optimize",
        line: "优化选中的部分（保持它对外的作用，改进做法）",
    },
    ActionKind {
        key: "change",
        line: "修改选中部分的做法",
    },
    ActionKind {
        key: "before",
        line: "在选中部分之前插入一个新步骤",
    },
    ActionKind {
        key: "after",
        line: "在选中部分之后插入一个新步骤",
    },
    ActionKind {
        key: "config",
        line: "修改选中接口模块的配置或用法（引脚、速率、中断、DMA、权限、参数……）",
    },
    ActionKind {
        key: "remove",
        line: "去掉选中的部分（先说明会影响哪些步骤，再动手）",
    },
    ActionKind {
        key: "ask",
        line: "先解释选中部分现在怎么做、为什么这样做，不改代码",
    },
];
/// Goals are kept, and written into the change order, as the Chinese word.
pub const GOALS: [(&str, &str); 6] = [
    ("更准", "accurate"),
    ("更快", "faster"),
    ("更省钱", "cheaper"),
    ("更稳", "steadier"),
    ("更省资源", "lighter"),
    ("更好维护", "maintainable"),
];

pub fn goal_shown(goal: &str) -> String {
    GOALS
        .iter()
        .find(|g| g.0 == goal)
        .map(|g| tr!(format!("goal-{}", g.1)))
        .unwrap_or_else(|| goal.into())
}

/// How a step relates to a module, strongest first.
pub const HOW: [(&str, &str); 6] = [
    ("收", "receive"),
    ("读", "read"),
    ("写", "write"),
    ("配置", "configure"),
    ("用", "use"),
    ("中断", "interrupt"),
];
pub fn how_rank(how: &str) -> i32 {
    HOW.iter().position(|h| h.0 == how).map_or(-1, |i| i as i32)
}
pub fn inbound(how: &str) -> bool {
    matches!(how, "收" | "读" | "中断")
}
pub fn how_shown(how: &str) -> String {
    HOW.iter()
        .find(|h| h.0 == how)
        .map(|h| tr!(format!("how-{}", h.1)))
        .unwrap_or_else(|| how.into())
}
pub fn flow_link(module: &str, how: &str) -> String {
    let verb = HOW
        .iter()
        .find(|h| h.0 == how)
        .map(|h| tr!(format!("flow-verb-{}", h.1)))
        .unwrap_or_else(|| crate::tr::data(how));
    tr!("flow-module-link", module = module, how = verb)
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Basket {
    pub difference: Option<ProposalItem>,
    pub approval: Option<String>,
    pub ids: Vec<String>,
    pub action: String,
    pub goals: Vec<String>,
    pub note: String,
}
impl Basket {
    pub fn json(&self) -> Value {
        serde_json::json!({ "difference": self.difference.as_ref().map(ProposalItem::json), "approval": self.approval,
            "ids": self.ids, "action": self.action, "goals": self.goals, "note": self.note })
    }
}
impl crate::json::Take for Basket {
    fn take(value: Value) -> Self {
        let Value::Object(mut f) = value else {
            return Self::default();
        };
        let mut get = |name| crate::json::field(&mut f, name);
        Basket {
            difference: Take::take(get("difference")),
            approval: Take::take(get("approval")),
            ids: Vec::take(get("ids")),
            action: String::take(get("action")),
            goals: Vec::take(get("goals")),
            note: String::take(get("note")),
        }
    }
}

pub struct MapData {
    pub doc: MapDoc,
    pub path: String,
    pub project: String,
    pub root: String,
    pub lanes: Vec<Lane>,
    pub features: RefCell<Option<Rc<Guide>>>,
    pub signals: RefCell<Option<Rc<super::signals::SignalOverlay>>>,
    pub overlay: RefCell<Rc<ActivitySnapshot>>,
    step_at: HashMap<String, (usize, usize)>,
    stage_at: HashMap<String, usize>,
    mod_at: HashMap<String, usize>,
    lane_at: HashMap<String, usize>,
    /// module id → (step id, link) for every step that touches it.
    pub users: HashMap<String, Vec<(String, LinkInfo)>>,
    pub rank: HashMap<String, usize>,
    pub recent: HashSet<String>,
    display_roles: RefCell<Map<String>>,
    /// Told apart from another reading of the same file.
    pub serial: usize,
}

thread_local!(static SERIAL: Cell<usize> = const { Cell::new(0) });

impl MapData {
    pub fn new(mut doc: MapDoc, path: &str) -> Self {
        let folder = Path::new(path).parent().and_then(Path::parent);
        let project = if doc.project.trim().is_empty() {
            folder
                .and_then(Path::file_name)
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        } else {
            doc.project.clone()
        };
        let root = doc
            .root
            .as_deref()
            .unwrap_or(".")
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_owned();
        if doc.repo.is_empty() {
            doc.repo = folder
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
        }
        let lanes = if doc.lanes.is_empty() {
            vec![Lane {
                label: tr!("nav-flow"),
                ..Default::default()
            }]
        } else {
            doc.lanes.clone()
        };
        let (mut step_at, mut stage_at, mut mod_at, mut rank) = (
            HashMap::new(),
            HashMap::new(),
            HashMap::new(),
            HashMap::new(),
        );
        for (i, s) in doc.stages.iter().enumerate() {
            stage_at.insert(s.id.clone(), i);
            for (j, n) in s.nodes.iter().enumerate() {
                step_at.insert(n.id.clone(), (i, j));
                rank.insert(n.id.clone(), rank.len());
            }
        }
        let mut users: HashMap<String, Vec<(String, LinkInfo)>> = HashMap::new();
        for (i, m) in doc.modules.iter().enumerate() {
            mod_at.insert(m.id.clone(), i);
            rank.insert(m.id.clone(), rank.len());
            users.insert(m.id.clone(), Vec::new());
        }
        for mods in doc.resolved.links.values_mut() {
            for info in mods.values_mut().filter(|i| i.how.is_empty()) {
                info.how = "用".into();
            }
        }
        for (step, mods) in &doc.resolved.links {
            for (module, info) in mods {
                if let Some(list) = users.get_mut(module) {
                    list.push((step.clone(), info.clone()));
                }
            }
        }
        for role in &mut doc.resolved.team.roles {
            *role = role.with_agent("");
        }
        let recent = doc
            .history
            .iter()
            .rev()
            .take(5)
            .flat_map(|h| h.ids.iter().cloned())
            .collect();
        let overlay = RefCell::new(Rc::new(std::mem::take(&mut doc.activity)));
        let lane_at = lanes
            .iter()
            .enumerate()
            .map(|(i, l)| (l.id.clone(), i))
            .collect();
        let serial = SERIAL.with(|s| {
            s.set(s.get() + 1);
            s.get()
        });
        MapData {
            path: path.into(),
            project,
            root,
            lanes,
            features: Default::default(),
            signals: Default::default(),
            overlay,
            step_at,
            stage_at,
            mod_at,
            lane_at,
            users,
            rank,
            recent,
            display_roles: Default::default(),
            serial,
            doc,
        }
    }

    // ------------------------------------------------------------ lookup

    pub fn stages(&self) -> &[Stage] {
        &self.doc.stages
    }
    pub fn modules(&self) -> &[Module] {
        &self.doc.modules
    }
    pub fn nodes(&self) -> impl Iterator<Item = &Step> {
        self.doc.stages.iter().flat_map(|s| &s.nodes)
    }
    pub fn main_nodes(&self) -> impl Iterator<Item = &Step> {
        self.doc
            .stages
            .iter()
            .filter(|s| s.main)
            .flat_map(|s| &s.nodes)
    }
    pub fn step(&self, id: &str) -> Option<&Step> {
        self.step_at
            .get(id)
            .map(|&(i, j)| &self.doc.stages[i].nodes[j])
    }
    pub fn module(&self, id: &str) -> Option<&Module> {
        self.mod_at.get(id).map(|&i| &self.doc.modules[i])
    }
    pub fn stage(&self, id: &str) -> Option<&Stage> {
        self.stage_at.get(id).map(|&i| &self.doc.stages[i])
    }
    pub fn stage_of(&self, step: &str) -> Option<&Stage> {
        self.step_at.get(step).map(|&(i, _)| &self.doc.stages[i])
    }
    pub fn is_step(&self, id: &str) -> bool {
        self.step_at.contains_key(id)
    }
    pub fn is_mod(&self, id: &str) -> bool {
        self.mod_at.contains_key(id)
    }
    pub fn has(&self, id: &str) -> bool {
        self.is_step(id) || self.is_mod(id)
    }
    pub fn problems(&self) -> &[String] {
        &self.doc.resolved.problems
    }
    pub fn title(&self, id: &str) -> String {
        self.step(id)
            .map(|n| &n.title)
            .or_else(|| self.module(id).map(|m| &m.name))
            .or_else(|| self.stage(id).map(|s| &s.name))
            .cloned()
            .unwrap_or_else(|| id.into())
    }
    pub fn lane_of(&self, id: &str) -> &Lane {
        &self.lanes[self.slot(id)]
    }
    pub fn slot(&self, lane: &str) -> usize {
        self.lane_at.get(lane).copied().unwrap_or(0)
    }
    pub fn rank_of(&self, id: &str) -> usize {
        self.rank.get(id).copied().unwrap_or(usize::MAX)
    }

    /// The names the project gives its roles; true when they changed.
    pub fn set_display_roles(&self, project: Option<&super::host_types::ProjectState>) -> bool {
        let roles = project
            .filter(|p| same_path(&p.map, &self.path))
            .map(|p| p.roles.clone())
            .unwrap_or_default();
        self.display_roles.replace(roles.clone()) != roles
    }
    pub fn display_role(&self, id: &str) -> String {
        self.display_roles
            .borrow()
            .get(id)
            .cloned()
            .or_else(|| self.role(id).map(|r| r.label.clone()))
            .unwrap_or_else(|| id.into())
    }
    /// A lane named after a project role uses the same name as the role card.
    pub fn lane_name(&self, lane: &Lane) -> String {
        self.team()
            .roles
            .iter()
            .find(|r| r.source_label.as_ref().unwrap_or(&r.label) == &lane.label)
            .map(|r| self.display_role(&r.id))
            .unwrap_or_else(|| lane.label.clone())
    }
    pub fn links_of(&self, step: &str) -> impl Iterator<Item = (&String, &LinkInfo)> {
        self.doc.resolved.links.get(step).into_iter().flatten()
    }
    pub fn users_of(&self, module: &str) -> &[(String, LinkInfo)] {
        self.users.get(module).map_or(&[], Vec::as_slice)
    }

    /// The line a step moves along: the whole main path for main stages, its own stage otherwise; modules form one line.
    pub fn line_of(&self, id: &str) -> Vec<String> {
        match self.stage_of(id) {
            Some(s) if s.main => self.main_nodes().map(|n| n.id.clone()).collect(),
            Some(s) => s.nodes.iter().map(|n| n.id.clone()).collect(),
            None => self.doc.modules.iter().map(|m| m.id.clone()).collect(),
        }
    }
    pub fn sort_ids<I: IntoIterator<Item = S>, S: AsRef<str>>(&self, ids: I) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut out: Vec<String> = ids
            .into_iter()
            .map(|i| i.as_ref().to_owned())
            .filter(|i| self.has(i) && seen.insert(i.clone()))
            .collect();
        out.sort_by_key(|i| self.rank_of(i));
        out
    }

    pub fn full_path(&self, file: &str) -> String {
        if self.root.is_empty() || self.root == "." || Path::new(file).is_absolute() {
            file.into()
        } else {
            format!("{}/{file}", self.root)
        }
    }
    /// Where a code file is on disk, for opening it.
    pub fn disk_path(&self, file: &str) -> String {
        let inside = self.full_path(file);
        if Path::new(&inside).is_absolute() {
            return inside;
        }
        full(&Path::new(self.repo()).join(inside).to_string_lossy())
            .to_string_lossy()
            .into_owned()
    }
    pub fn repo(&self) -> &str {
        &self.doc.repo
    }
    pub fn code_of(&self, id: &str) -> &[String] {
        self.step(id)
            .map(|n| &n.code)
            .or_else(|| self.module(id).map(|m| &m.code))
            .map_or(&[], Vec::as_slice)
    }

    // ------------------------------------------------------------ selection

    pub fn contiguous(&self, ids: &[String]) -> bool {
        if ids.is_empty() || !ids.iter().all(|i| self.is_step(i)) {
            return false;
        }
        let line = self.line_of(&ids[0]);
        let at: Option<Vec<usize>> = ids
            .iter()
            .map(|i| line.iter().position(|x| x == i))
            .collect();
        at.is_some_and(|at| at.windows(2).all(|w| w[1] == w[0] + 1))
    }
    pub fn label(&self, ids: &[String]) -> String {
        match ids {
            [] => String::new(),
            [one] => one.clone(),
            _ if self.contiguous(ids) => format!("{}–{}", ids[0], ids[ids.len() - 1]),
            _ => ids.join(&tr!("list-sep")),
        }
    }
    pub fn around(&self, ids: &[String]) -> (Option<&Step>, Option<&Step>) {
        let steps: Vec<&String> = ids.iter().filter(|i| self.is_step(i)).collect();
        let (Some(&a), Some(&b)) = (steps.first(), steps.last()) else {
            return (None, None);
        };
        let (first, last) = (self.line_of(a), self.line_of(b));
        let before = first
            .iter()
            .position(|x| x == a)
            .filter(|&i| i > 0)
            .and_then(|i| self.step(&first[i - 1]));
        let after = last
            .iter()
            .position(|x| x == b)
            .and_then(|i| last.get(i + 1))
            .and_then(|i| self.step(i));
        (before, after)
    }
    /// Everything reachable from the selection, not counting the selection, with the fewest hops.
    pub fn reach(&self, ids: &[String], up: bool) -> HashMap<String, i32> {
        let mut out: HashMap<String, i32> = HashMap::new();
        for i in ids {
            let Some(pair) = self.doc.resolved.traces.get(i) else {
                continue;
            };
            for (t, &d) in if up { &pair.up } else { &pair.down } {
                if !ids.contains(t) {
                    let known = out.entry(t.clone()).or_insert(d);
                    *known = (*known).min(d);
                }
            }
        }
        out
    }
    pub fn code_groups(&self, ids: &[String]) -> Map<Vec<String>> {
        let mut groups: Map<Vec<String>> = Map::new();
        for anchor in ids.iter().flat_map(|i| self.code_of(i)) {
            let (file, name) = split_anchor(anchor);
            let names = groups.entry(file).or_default();
            if !name.is_empty() && !names.contains(&name) {
                names.push(name);
            }
        }
        groups
    }

    pub fn search(&self, query: &str) -> HashSet<String> {
        let query = query.to_lowercase();
        let terms: Vec<&str> = query.split_whitespace().collect();
        let mut found = HashSet::new();
        if terms.is_empty() {
            return found;
        }
        let hit = |parts: Vec<&str>| {
            let hay = parts.join(" ").to_lowercase();
            terms.iter().all(|t| hay.contains(t))
        };
        for s in &self.doc.stages {
            for n in &s.nodes {
                let mut parts: Vec<&str> = vec![
                    &n.id, &n.title, &n.what, &n.state, &n.timing, &n.records, &n.group, &s.name,
                    &s.id,
                ];
                parts.extend(n.settings.iter().chain(&n.code).map(String::as_str));
                if hit(parts) {
                    found.insert(n.id.clone());
                }
            }
        }
        for m in &self.doc.modules {
            let more: Vec<String> = m
                .config
                .iter()
                .map(|(k, v)| format!("{k}={}", word(v)))
                .chain(m.pins.iter().flat_map(|p| p.values().map(word)))
                .collect();
            let mut parts: Vec<&str> = vec![&m.id, &m.name, &m.kind, &m.group, &m.what];
            parts.extend(
                m.code
                    .iter()
                    .chain(&m.match_)
                    .chain(&more)
                    .map(String::as_str),
            );
            if hit(parts) {
                found.insert(m.id.clone());
            }
        }
        found
    }

    // ------------------------------------------------------------ change orders

    pub fn team(&self) -> &TeamInfo {
        &self.doc.resolved.team
    }
    pub fn role(&self, id: &str) -> Option<&Role> {
        self.team().roles.iter().find(|r| r.id == id)
    }
    /// The roles whose files a set of steps and modules touch, most files first.
    pub fn roles_of(&self, ids: &[String]) -> Vec<&Role> {
        let mut count: Vec<(&str, i32)> = Vec::new();
        for owners in ids.iter().filter_map(|i| self.team().owners.get(i)) {
            for (k, role) in owners.iter().enumerate() {
                let more = if k == 0 { 2 } else { 1 };
                match count.iter_mut().find(|c| c.0 == role) {
                    Some(c) => c.1 += more,
                    None => count.push((role, more)),
                }
            }
        }
        count.sort_by_key(|c| -c.1);
        let mut roles: Vec<&Role> = count.iter().filter_map(|c| self.role(c.0)).collect();
        if roles.is_empty() {
            roles.extend(self.team().roles.first());
        }
        roles
    }
    pub fn team_line(&self, ids: &[String]) -> String {
        let roles = self.roles_of(ids);
        let Some(first) = roles.first() else {
            return String::new();
        };
        let head = if roles.len() == 1 {
            format!("归{}", first.title())
        } else {
            let rest: Vec<String> = roles[1..].iter().map(|r| r.title()).collect();
            format!(
                "主要归{}，{}负责其中属于他们的文件",
                first.title(),
                rest.join("、")
            )
        };
        let acceptor = self
            .team()
            .roles
            .iter()
            .find(|r| !r.accepts.is_empty() && roles.iter().any(|x| x.id == r.accepts));
        let accepts = acceptor
            .map(|a| format!("；{}验收", a.title()))
            .unwrap_or_default();
        format!("【分工】{head}{accepts}。只改自己负责的文件，别人的部分写成改动单交过去。")
    }

    pub fn brief(
        &self,
        ids: &[String],
        action: &str,
        goals: &[String],
        note: &str,
        howto: bool,
    ) -> String {
        let ids = self.sort_ids(ids);
        if ids.is_empty() {
            return String::new();
        }
        let line = ACTIONS
            .iter()
            .find(|a| a.key == action)
            .unwrap_or(&ACTIONS[0])
            .line;
        let (prev, next) = self.around(&ids);
        let mut places: Vec<String> = Vec::new();
        for i in &ids {
            let w = match self.stage_of(i) {
                Some(s) => format!("{} {}", s.id, s.name),
                None => format!("接口 · {}", self.module(i).map_or("", |m| &m.group)),
            };
            if !places.contains(&w) {
                places.push(w);
            }
        }
        let mut o = vec![format!(
            "【改动位置】{}（{} 架构地图 · {}）",
            self.label(&ids),
            self.project,
            places.join("、")
        )];
        for i in &ids {
            o.push(match (self.step(i), self.module(i)) {
                (Some(n), _) => format!("  - {i} {}", n.title),
                (_, Some(m)) => format!("  - {i} {}（接口模块，{}）", m.name, m.kind),
                _ => continue,
            });
        }
        o.push(format!("【动作】{line}"));
        let team = self.team_line(&ids);
        if !team.is_empty() {
            o.push(team);
        }
        if !goals.is_empty() {
            o.push(format!("【目标】{}", goals.join("、")));
        }
        o.push(format!(
            "【要改的】{}",
            if note.trim().is_empty() {
                "（见下面我的说明）"
            } else {
                note.trim()
            }
        ));
        o.push("【现在怎么做】".into());
        for i in &ids {
            if let Some(n) = self.step(i) {
                if !n.what.is_empty() {
                    o.push(format!("  - {i}：{}", n.what));
                }
                continue;
            }
            let Some(m) = self.module(i) else { continue };
            if !m.what.is_empty() {
                o.push(format!("  - {i}：{}", m.what));
            }
            let config: Vec<String> = m
                .config
                .iter()
                .take(12)
                .map(|(k, v)| format!("{k}={}", word(v)))
                .collect();
            if !config.is_empty() {
                o.push(format!("  - {i} 配置：{}", config.join("；")));
            }
            if !m.pins.is_empty() {
                let pins: Vec<String> = m
                    .pins
                    .iter()
                    .map(|p| {
                        format!("{} {}", get(p, "pin"), get(p, "signal"))
                            .trim()
                            .to_owned()
                    })
                    .collect();
                o.push(format!("  - {i} 引脚：{}", pins.join("、")));
            }
            if !m.irq.is_empty() {
                let irq: Vec<String> = m
                    .irq
                    .iter()
                    .map(|q| format!("{} 优先级 {}", get(q, "name"), get(q, "priority")))
                    .collect();
                o.push(format!("  - {i} 中断：{}", irq.join("、")));
            }
            if !m.dma.is_empty() {
                let dma: Vec<String> = m
                    .dma
                    .iter()
                    .map(|d| d.values().map(word).collect::<Vec<_>>().join(" "))
                    .collect();
                o.push(format!("  - {i} DMA：{}", dma.join("；")));
            }
            let users = self.users_of(i);
            if !users.is_empty() {
                let by: Vec<String> = users
                    .iter()
                    .map(|(s, l)| format!("{s}（{}）", l.how))
                    .collect();
                o.push(format!("  - 用到 {i} 的步骤：{}", by.join("、")));
            }
        }
        let mut mods: Map<BTreeSet<&str>> = Map::new();
        for i in &ids {
            for (m, info) in self.links_of(i) {
                mods.entry(m.clone()).or_default().insert(&info.how);
            }
        }
        if !mods.is_empty() {
            let used: Vec<String> = mods
                .iter()
                .map(|(m, how)| {
                    format!(
                        "{}（{m}，{}）",
                        self.title(m),
                        how.iter().copied().collect::<Vec<_>>().join("/")
                    )
                })
                .collect();
            o.push(format!("【涉及接口】{}", used.join("、")));
        }
        o.push("【代码】".into());
        for (file, names) in self.code_groups(&ids) {
            let names = if names.is_empty() {
                String::new()
            } else {
                format!("  {}", names.join("、"))
            };
            o.push(format!("  - {}{names}", self.full_path(&file)));
        }
        if prev.is_some() || next.is_some() {
            let named =
                |n: Option<&Step>| n.map_or("无".to_owned(), |n| format!("{} {}", n.id, n.title));
            o.push(format!(
                "【前后】{} → [选中部分] → {}",
                named(prev),
                named(next)
            ));
        }
        let steps: Vec<&Step> = ids.iter().filter_map(|i| self.step(i)).collect();
        let mut states: Vec<&str> = Vec::new();
        for n in &steps {
            if !n.state.is_empty() && !states.contains(&n.state.as_str()) {
                states.push(&n.state);
            }
        }
        let timing: Vec<String> = steps
            .iter()
            .filter(|n| !n.timing.is_empty())
            .map(|n| format!("{} {}", n.id, n.timing))
            .collect();
        let settings: BTreeSet<&str> = steps
            .iter()
            .flat_map(|n| n.settings.iter().map(String::as_str))
            .collect();
        if !states.is_empty() {
            o.push(format!("【状态】{}", states.join("；")));
        }
        if !timing.is_empty() {
            o.push(format!("【时序】{}", timing.join("；")));
        }
        if !settings.is_empty() {
            o.push(format!(
                "【相关设置】{}",
                settings.into_iter().collect::<Vec<_>>().join("、")
            ));
        }
        let down = self.sort_ids(self.reach(&ids, false).into_keys());
        if !down.is_empty() {
            let more = if down.len() > 24 {
                format!(" 等 {} 处", down.len())
            } else {
                String::new()
            };
            o.push(format!(
                "【会波及】{}{more}",
                down[..down.len().min(24)].join("、")
            ));
        }
        if howto {
            o.push(self.howto(&ids) + &crate::tr::reply_line());
        }
        o.join("\n")
    }

    /// The files an order covers, relative to the repository: what its 【代码】 lists.
    pub fn scope_files(&self, ids: &[String]) -> Vec<String> {
        self.code_groups(ids)
            .into_keys()
            .map(|f| self.full_path(&f))
            .filter(|f| !Path::new(f).is_absolute())
            .collect()
    }

    pub fn howto(&self, ids: &[String]) -> String {
        let mut tool = format!(
            "\"{}\"",
            if self.doc.tool.is_empty() {
                "coevon"
            } else {
                &self.doc.tool
            }
        );
        // A map kept outside the code's repository has to be named, or the tool would look for docs/arch-map.json in the repo.
        if !same_path(&format!("{}/docs/arch-map.json", self.repo()), &self.path) {
            tool += &format!(" --map \"{}\"", self.path);
        }
        let label = if ids.is_empty() {
            "<编号>".into()
        } else {
            self.label(ids).replace(&tr!("list-sep"), " ")
        };
        let rules = if self.doc.rules.is_empty() {
            String::new()
        } else {
            format!("{}。", self.doc.rules)
        };
        format!(
            "【范围】只读、只改上面【代码】里列出的文件；要动别的文件，先说明为什么。\n\
             【做法】在 {} 里先运行 {tool} where {label} 看这一段，{tool} impact 看波及范围，再读代码。{rules}\
             改完运行 {tool} touched，回复里列出动到的步骤和模块编号；流程变了就更新 docs/arch-map.json 并 build，再用 record 记下这次改动。",
            self.repo()
        )
    }

    pub fn basket_text(&self, basket: &[Basket]) -> String {
        let mut parts = vec![format!(
            "【改动清单】{} 架构地图，共 {} 条。按顺序做；每条做完说明改了什么、动到哪些编号。",
            self.project,
            basket.len()
        )];
        let team = self.team();
        if !team.roles.is_empty() {
            let duty = |r: &Role| {
                if r.accepts.is_empty() {
                    "做自己负责的部分并写交付单".to_owned()
                } else {
                    format!(
                        "做自己负责的部分，验收{}的交付",
                        self.role(&r.accepts).map_or(&r.accepts, |x| &x.label)
                    )
                }
            };
            let roles: Vec<String> = team
                .roles
                .iter()
                .map(|r| format!("{}：{}", r.title(), duty(r)))
                .collect();
            parts.push(format!("【分工】{}；用户：{}", roles.join("；"), team.user));
        }
        let mut all = Vec::new();
        for (k, b) in basket.iter().enumerate() {
            let ids: Vec<String> = b.ids.iter().filter(|i| self.has(i)).cloned().collect();
            parts.push(String::new());
            parts.push(format!("—— 第 {} 条 ——", k + 1));
            parts.push(match &b.difference {
                Some(d) => format!("【已批准地图差异 {}】\n{}", d.key, b.note),
                None => self.brief(&ids, &b.action, &b.goals, &b.note, false),
            });
            all.extend(ids);
        }
        parts.push(String::new());
        parts.push(self.howto(&self.sort_ids(all)) + &crate::tr::reply_line());
        parts.join("\n")
    }
}

pub fn split_anchor(anchor: &str) -> (String, String) {
    match anchor.split_once(':') {
        Some((file, name)) => (file.trim().into(), name.trim().into()),
        None => (anchor.trim().into(), String::new()),
    }
}

pub fn get(fields: &Map<Value>, key: &str) -> String {
    fields.get(key).map(word).unwrap_or_default()
}
