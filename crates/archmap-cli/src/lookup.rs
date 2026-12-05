//! Legacy CLI Markdown view of the semantic map; it never mutates map or repo.
use archmap_core::{lookup::IdIndex, team::Ownership, Fields, MapDocument, Module, Node, Stage};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
    ops::Range,
    path::Path,
};

fn strval(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn field<'a>(v: &'a Fields, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}
fn items<'a>(v: &'a Fields, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}
fn strings<'a>(v: &'a Fields, k: &str) -> impl Iterator<Item = &'a str> {
    items(v, k).iter().map(strval)
}
fn scalar(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        _ => v.to_string(),
    }
}
fn code(map: &MapDocument, refs: &[String]) -> String {
    let root = field(&map.extra, "root").replace('\\', "/");
    let root = root.trim_end_matches('/');
    let prefix = if root.is_empty() || root == "." {
        String::new()
    } else {
        format!("{root}/")
    };
    refs.iter()
        .map(|r| {
            let (p, n) = r.split_once(':').unwrap_or((r, ""));
            let mut s = format!("`{}{}`", prefix, p.trim());
            if !n.trim().is_empty() {
                write!(s, " `{}`", n.trim()).unwrap();
            }
            s
        })
        .collect::<Vec<_>>()
        .join("；")
}
fn quoted<'a>(v: impl Iterator<Item = &'a str>) -> String {
    v.map(|x| format!("`{x}`")).collect::<Vec<_>>().join("、")
}
fn links<'a>(n: &Node, resolved: &'a Value) -> impl Iterator<Item = (&'a str, &'a str, bool)> {
    resolved[&n.id]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(id, v)| {
            (
                id.as_str(),
                v["how"].as_str().unwrap_or("用"),
                v["auto"] == true,
            )
        })
}
fn pair_lines(lines: &mut Vec<String>, label: &str, v: String) {
    if !v.is_empty() {
        lines.push(format!("- {label}：{v}"));
    }
}
pub(super) fn module(map: &MapDocument, m: &Module, resolved: &Value) -> String {
    let used_by = map.nodes().filter_map(|n| {
        links(n, resolved)
            .find(|(id, _, _)| *id == m.id)
            .map(|(_, how, _)| (n, how))
    });
    render_module(map, m, used_by)
}
fn render_module<'a>(
    map: &MapDocument,
    m: &Module,
    used_by: impl Iterator<Item = (&'a Node, &'a str)>,
) -> String {
    let data = &m.extra;
    let mut lines = vec![
        format!("## {}（`{}`，{}）", m.name, m.id, field(data, "kind")),
        String::new(),
    ];
    if !field(data, "what").is_empty() {
        lines.extend([field(data, "what").into(), String::new()]);
    }
    if let Some(config) = data.get("config").and_then(Value::as_object) {
        pair_lines(
            &mut lines,
            "配置",
            config
                .iter()
                .take(24)
                .map(|(k, v)| format!("{k} = {}", scalar(v)))
                .collect::<Vec<_>>()
                .join("；"),
        );
    }
    pair_lines(
        &mut lines,
        "引脚",
        items(data, "pins")
            .iter()
            .map(|p| {
                let label = strval(&p["label"]);
                format!(
                    "{} {}{}",
                    scalar(&p["pin"]),
                    strval(&p["signal"]),
                    if label.is_empty() {
                        String::new()
                    } else {
                        format!(" {label}")
                    }
                )
            })
            .collect::<Vec<_>>()
            .join("、"),
    );
    pair_lines(
        &mut lines,
        "中断",
        items(data, "irq")
            .iter()
            .map(|p| {
                format!(
                    "{}（优先级 {}）",
                    strval(&p["name"]),
                    p.get("priority").map(scalar).unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("、"),
    );
    pair_lines(
        &mut lines,
        "DMA",
        items(data, "dma")
            .iter()
            .filter_map(Value::as_object)
            .map(|d| d.values().map(scalar).collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("、"),
    );
    pair_lines(&mut lines, "经由", quoted(m.via.iter().map(String::as_str)));
    pair_lines(&mut lines, "代码", code(map, &m.code));
    pair_lines(
        &mut lines,
        "用到它的步骤",
        used_by
            .map(|(n, how)| format!("{} {}（{how}）", n.id, n.title))
            .collect::<Vec<_>>()
            .join("、"),
    );
    pair_lines(
        &mut lines,
        "认它的名字",
        quoted(strings(data, "match").take(12)),
    );
    lines.push(String::new());
    lines.join("\n") + "\n"
}
pub(super) fn role_labels(map: &MapDocument) -> Result<HashMap<String, String>, String> {
    let base: Value = serde_json::from_str(include_str!("../../../assets/team.json"))
        .map_err(|e| e.to_string())?;
    let mut label = HashMap::new();
    for r in base["roles"].as_array().into_iter().flatten().chain(
        map.extra
            .get("team")
            .and_then(|t| t["roles"].as_array())
            .into_iter()
            .flatten(),
    ) {
        let id = strval(&r["id"]).to_owned();
        let (name, agent) = label
            .entry(id.clone())
            .or_insert_with(|| (id, String::new()));
        if let Some(k) = r["label"].as_str() {
            *name = k.into();
        }
        if let Some(k) = r["agent"].as_str() {
            *agent = match k {
                "codex" => "Codex",
                "claude" => "Claude Code",
                "gemini" => "Gemini",
                other => other,
            }
            .into();
        }
    }
    Ok(label
        .into_iter()
        .map(|(k, (name, a))| (k, format!("{name}（{a}）")))
        .collect())
}
pub(super) fn node(
    map: &MapDocument,
    s: &Stage,
    n: &Node,
    owners: &Value,
    labels: &HashMap<String, String>,
    resolved: &Value,
) -> String {
    let view = NodeView {
        map,
        owners,
        labels,
        resolved,
        ids: None,
    };
    render_node(&view, s, n, neighbors(map, s, &n.id))
}

type Neighbors<'a> = (Option<&'a Node>, Option<&'a Node>);

fn neighbors<'a>(map: &'a MapDocument, stage: &Stage, id: &str) -> Neighbors<'a> {
    let mut path = map
        .stages
        .iter()
        .filter(|s| if stage.main { s.main } else { s.id == stage.id })
        .flat_map(|s| &s.nodes);
    let mut before = None;
    while let Some(n) = path.next() {
        if n.id == id {
            return (before, path.next());
        }
        before = Some(n);
    }
    unreachable!("node must be present on its stage path")
}

struct NodeView<'a> {
    map: &'a MapDocument,
    owners: &'a Value,
    labels: &'a HashMap<String, String>,
    resolved: &'a Value,
    ids: Option<&'a IdIndex<'a>>,
}

fn render_node(view: &NodeView<'_>, s: &Stage, n: &Node, (before, after): Neighbors<'_>) -> String {
    let NodeView {
        map,
        owners,
        labels,
        resolved,
        ids,
    } = view;
    let lane = field(&s.extra, "lane");
    let lane = items(&map.extra, "lanes")
        .iter()
        .find(|l| l["id"] == lane)
        .map(|l| strval(&l["label"]))
        .filter(|l| !l.is_empty())
        .unwrap_or(lane);
    let who = owners[&n.id]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|id| labels.get(strval(id)))
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" + ");
    let mut lines = vec![
        format!("[{} {} · {lane} · 归 {who}]", s.id, s.name),
        format!("## {} {}", n.id, n.title),
        String::new(),
        n.what.clone(),
        String::new(),
        format!("- 代码：{}", code(map, &n.code)),
    ];
    for (k, label) in [("state", "状态"), ("timing", "时序"), ("records", "记录")] {
        pair_lines(&mut lines, label, field(&n.extra, k).into());
    }
    pair_lines(&mut lines, "设置", quoted(strings(&n.extra, "settings")));
    if let Some(c) = n.extra.get("criteria").and_then(Value::as_object) {
        for (k, v) in c {
            let label = match k.as_str() {
                "io" => "输入输出",
                "invariants" => "不变量",
                "budget" => "性能预算",
                "red_lines" => "红线",
                other => other,
            };
            lines.push(format!("- {label}：{}", scalar(v)));
        }
    }
    pair_lines(
        &mut lines,
        "绑定测试",
        strings(&n.extra, "tests").collect::<Vec<_>>().join("、"),
    );
    for h in &map.history {
        if h["kind"] == "decision"
            && h["ids"]
                .as_array()
                .is_some_and(|ids| ids.iter().any(|id| id == &n.id))
        {
            let opts = h["options"]
                .as_array()
                .into_iter()
                .flatten()
                .map(strval)
                .collect::<Vec<_>>()
                .join(" / ");
            lines.push(format!(
                "- 决策（{}）：{}（{}） → {}",
                strval(&h["agent"]),
                strval(&h["question"]),
                opts,
                strval(&h["answer"])
            ));
        }
    }
    pair_lines(
        &mut lines,
        "接口模块",
        links(n, resolved)
            .map(|(id, how, auto)| {
                let name = match ids {
                    Some(index) => index.module(id),
                    None => map.modules.iter().find(|m| m.id == id),
                }
                .map_or(id, |m| &m.name);
                format!(
                    "{name}（`{id}`，{how}{}）",
                    if auto { "，自动" } else { "" }
                )
            })
            .collect::<Vec<_>>()
            .join("、"),
    );
    let title =
        |node: Option<&Node>| node.map_or_else(|| "无".into(), |x| format!("{} {}", x.id, x.title));
    lines.push(format!("- 前后：{} → {}", title(before), title(after)));
    lines.push(String::new());
    lines.join("\n") + "\n"
}
pub fn render(
    map: &MapDocument,
    repo: &Path,
    root: &Path,
    query: &[String],
) -> Result<String, String> {
    let resolved = archmap_infra::module_links::project(
        map,
        &archmap_infra::Workspace {
            repo: repo.to_owned(),
            source: root.to_owned(),
        },
    )?;
    let ownership = Ownership::from_map(map)?;
    let labels = role_labels(map)?;
    let index = IdIndex::new(map);
    let mut expanded_tokens = HashSet::new();
    let mut seen = HashSet::new();
    let mut sections = Vec::new();
    let mut fuzzy_groups = HashMap::new();
    for token in query.iter().map(|q| q.trim()) {
        if let Some(m) = index.module(token) {
            sections.push(Section::Module(m));
            continue;
        }
        if expanded_tokens.contains(token) {
            continue;
        }
        let mut found = index.expand(token);
        if found.is_empty() {
            if let Some(v) = map.extra.get("retired").and_then(|r| r.get(token)) {
                sections.push(Section::Retired(token, v));
                continue;
            }
            let group = fuzzy_groups
                .entry(token.to_lowercase())
                .or_insert_with_key(|q| {
                    found.extend(
                        map.nodes()
                            .filter(|n| matches_node(n, q))
                            .map(|n| n.id.as_str()),
                    );
                    FuzzyGroup {
                        modules: map
                            .modules
                            .iter()
                            .filter(|m| matches_module(m, q))
                            .collect(),
                        has_nodes: !found.is_empty(),
                        rendered_modules: None,
                    }
                });
            if !group.modules.is_empty() {
                sections.push(Section::FuzzyModules(token));
            } else if !group.has_nodes {
                sections.push(Section::Missing(token));
            }
        } else {
            expanded_tokens.insert(token);
        }
        for id in found {
            if !seen.insert(id) {
                continue;
            }
            if let Some((s, n)) = index.node(id) {
                sections.push(Section::Node(s, n));
            }
        }
    }
    let owners = if seen.is_empty() {
        Value::Null
    } else {
        let selected: Vec<_> = seen.iter().map(|id| (*id).to_owned()).collect();
        ownership.owners(map, repo, root, &selected)
    };
    let paths = (seen.len() > 1).then(|| PathNeighbors::new(map, &sections, &seen));
    let view = NodeView {
        map,
        owners: &owners,
        labels: &labels,
        resolved: &resolved,
        ids: Some(&index),
    };
    let modules = sections
        .iter()
        .filter_map(|item| match item {
            Section::Module(m) => Some(*m),
            _ => None,
        })
        .chain(
            fuzzy_groups
                .values()
                .flat_map(|group| group.modules.iter().copied()),
        );
    let uses = module_uses(map, &resolved, modules);
    let format_module = |m: &Module| {
        if let Some(uses) = &uses {
            let rows = uses.get(m.id.as_str()).into_iter().flatten().copied();
            render_module(map, m, rows)
        } else {
            module(map, m, &resolved)
        }
    };
    let mut output = String::new();
    for item in sections {
        match item {
            Section::Node(s, n) => {
                let neighbors = paths
                    .as_ref()
                    .map_or_else(|| neighbors(map, s, &n.id), |paths| paths.get(s, &n.id));
                output.push_str(&render_node(&view, s, n, neighbors));
            }
            Section::Module(m) => output.push_str(&format_module(m)),
            Section::FuzzyModules(token) => {
                let group = fuzzy_groups.get_mut(&token.to_lowercase()).unwrap();
                if let Some(previous) = &group.rendered_modules {
                    output.extend_from_within(previous.clone());
                } else {
                    let begin = output.len();
                    for m in &group.modules {
                        output.push_str(&format_module(m));
                    }
                    group.rendered_modules = Some(begin..output.len());
                }
            }
            Section::Retired(token, v) => {
                writeln!(output, "{token} 已退役：{}\n", scalar(v)).unwrap()
            }
            Section::Missing(token) => writeln!(output, "没有找到 {token}\n").unwrap(),
        }
    }
    Ok(output)
}

enum Section<'a> {
    Node(&'a Stage, &'a Node),
    Module(&'a Module),
    FuzzyModules(&'a str),
    Retired(&'a str, &'a Value),
    Missing(&'a str),
}

struct FuzzyGroup<'a> {
    modules: Vec<&'a Module>,
    has_nodes: bool,
    rendered_modules: Option<Range<usize>>,
}

fn matches_node(n: &Node, query: &str) -> bool {
    [
        n.id.clone(),
        n.title.clone(),
        n.what.clone(),
        n.code.join(" "),
        field(&n.extra, "state").into(),
        field(&n.extra, "timing").into(),
        field(&n.extra, "records").into(),
        strings(&n.extra, "settings").collect::<Vec<_>>().join(" "),
    ]
    .join(" ")
    .to_lowercase()
    .contains(query)
}

fn matches_module(m: &Module, query: &str) -> bool {
    [
        m.id.clone(),
        m.name.clone(),
        field(&m.extra, "kind").into(),
        field(&m.extra, "what").into(),
        strings(&m.extra, "match").collect::<Vec<_>>().join(" "),
    ]
    .join(" ")
    .to_lowercase()
    .contains(query)
}

type StagePath<'a> = Option<&'a str>;

struct PathNeighbors<'a>(HashMap<(StagePath<'a>, &'a str), Neighbors<'a>>);

impl<'a> PathNeighbors<'a> {
    fn new(map: &'a MapDocument, sections: &[Section<'a>], selected: &HashSet<&str>) -> Self {
        let mut paths: HashMap<StagePath<'a>, Vec<&Node>> = sections
            .iter()
            .filter_map(|section| match section {
                Section::Node(stage, _) => Some((Self::key(stage), Vec::new())),
                _ => None,
            })
            .collect();
        for s in &map.stages {
            if s.main {
                if let Some(path) = paths.get_mut(&None) {
                    path.extend(&s.nodes);
                }
            }
            // A side stage's path includes every stage with the same ID, even in a draft with duplicates.
            if let Some(path) = paths.get_mut(&Some(s.id.as_str())) {
                path.extend(&s.nodes);
            }
        }
        let mut result = HashMap::new();
        for (key, nodes) in paths {
            for (i, n) in nodes.iter().enumerate() {
                if selected.contains(n.id.as_str()) {
                    result.entry((key, n.id.as_str())).or_insert_with(|| {
                        (
                            i.checked_sub(1).map(|j| nodes[j]),
                            nodes.get(i + 1).copied(),
                        )
                    });
                }
            }
        }
        Self(result)
    }

    fn key(s: &Stage) -> StagePath<'_> {
        (!s.main).then_some(s.id.as_str())
    }

    fn get(&self, stage: &Stage, id: &str) -> Neighbors<'a> {
        self.0[&(Self::key(stage), id)]
    }
}

type ModuleUses<'a> = HashMap<&'a str, Vec<(&'a Node, &'a str)>>;

fn module_uses<'a>(
    map: &'a MapDocument,
    resolved: &'a Value,
    mut modules: impl Iterator<Item = &'a Module>,
) -> Option<ModuleUses<'a>> {
    let first = modules.next()?;
    let second = modules.next()?;
    let mut used_by = ModuleUses::new();
    for module in [first, second].into_iter().chain(modules) {
        used_by.entry(module.id.as_str()).or_default();
    }
    for n in map.nodes() {
        for (id, how, _) in links(n, resolved) {
            if let Some(rows) = used_by.get_mut(id) {
                rows.push((n, how));
            }
        }
    }
    Some(used_by)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn repeated_fuzzy_matches_repeat_modules_and_keep_missing_token_spelling() {
        let map = serde_json::from_value(json!({
            "stages": [{ "id": "A", "nodes": [{ "id": "A1", "title": "Sensor input" }] }],
            "modules": [
                { "id": "sensor", "name": "Direct hit" },
                { "id": "m", "name": "Sensor interface" }
            ]
        }))
        .unwrap();
        let repo = std::env::current_dir().unwrap();
        let query = ["SeNsOr", "Missing", "sensor", "SENSOR", "MISSING"].map(str::to_owned);
        let output = render(&map, &repo, &repo, &query).unwrap();
        let headings: Vec<_> = output
            .lines()
            .filter(|line| line.starts_with("## ") || line.starts_with("没有找到 "))
            .collect();
        assert_eq!(
            headings,
            [
                "## Direct hit（`sensor`，）",
                "## Sensor interface（`m`，）",
                "## A1 Sensor input",
                "没有找到 Missing",
                "## Direct hit（`sensor`，）",
                "## Direct hit（`sensor`，）",
                "## Sensor interface（`m`，）",
                "没有找到 MISSING",
            ]
        );
    }
}
