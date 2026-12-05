use super::{Fields, MapDocument, Stage};
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Both,
}
#[derive(Clone, Debug)]
pub struct Edge {
    pub source: String,
    pub target: String,
    pub kind: String,
    pub label: String,
    pub trace_only: bool,
    pub metadata: Fields,
}
impl Edge {
    fn new(from: &str, to: &str, kind: &str, label: &str) -> Self {
        let mut metadata = Fields::new();
        for (k, v) in [("evidence", "manual"), ("certainty", "resolved")] {
            metadata.insert(k.into(), v.into());
        }
        metadata.insert("legacy".into(), false.into());
        Self {
            source: from.into(),
            target: to.into(),
            kind: kind.into(),
            label: label.into(),
            trace_only: false,
            metadata,
        }
    }
}
impl MapDocument {
    /// Map-declared relations. Inferred code-to-module relations belong to the adapter.
    pub fn edges(&self) -> Vec<Edge> {
        let mut edges = vec![];
        for s in &self.stages {
            if !s.parallel {
                edges.extend(
                    s.nodes
                        .windows(2)
                        .map(|pair| Edge::new(&pair[0].id, &pair[1].id, "seq", "")),
                );
            }
        }
        let main: Vec<_> = self
            .stages
            .iter()
            .filter(|s| s.main && !s.nodes.is_empty())
            .collect();
        fn boundary(stage: &Stage, first: bool) -> &[super::Node] {
            if stage.parallel {
                &stage.nodes
            } else if first {
                &stage.nodes[..1]
            } else {
                &stage.nodes[stage.nodes.len() - 1..]
            }
        }
        // A system map (several repositories on one map) gives each system its own main path: the last main stage of
        // one repository does not hand off to the first of the next, only the connections found in the code join them.
        let per_system = self
            .extra
            .get("main_per_system")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        for pair in main.windows(2) {
            if per_system && pair[0].extra.get("system") != pair[1].extra.get("system") {
                continue;
            }
            for a in boundary(pair[0], false) {
                for b in boundary(pair[1], true) {
                    edges.push(Edge::new(
                        &a.id,
                        &b.id,
                        "handoff",
                        pair[0]
                            .extra
                            .get("handoff")
                            .and_then(Value::as_str)
                            .unwrap_or(""),
                    ));
                }
            }
        }
        let endpoint = |key: &str, first: bool| {
            self.stages
                .iter()
                .find(|s| s.id == key)
                .and_then(|s| {
                    if first {
                        s.nodes.first()
                    } else {
                        s.nodes.last()
                    }
                })
                .map(|n| n.id.clone())
                .unwrap_or_else(|| key.into())
        };
        for (list, kind) in [("loops", "loop"), ("links", "link")] {
            for row in self
                .extra
                .get(list)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let (Some(from), Some(to)) = (row["from"].as_str(), row["to"].as_str()) {
                    let mut e = Edge::new(
                        &endpoint(from, false),
                        &endpoint(to, true),
                        kind,
                        row["label"].as_str().unwrap_or(""),
                    );
                    for key in [
                        "evidence",
                        "certainty",
                        "legacy",
                        "source",
                        "ref",
                        "at",
                        "evidence_details",
                    ] {
                        if let Some(v) = row.get(key) {
                            e.metadata.insert(
                                if key == "source" {
                                    "evidence_source"
                                } else {
                                    key
                                }
                                .into(),
                                v.clone(),
                            );
                        }
                    }
                    edges.push(e);
                }
            }
        }
        for n in self.nodes() {
            let mut mods = serde_json::Map::new();
            for m in &n.modules {
                let (id, how) = m.split_once(':').unwrap_or((m, "用"));
                mods.insert(id.into(), if how.is_empty() { "用" } else { how }.into());
            }
            for (module, how) in mods {
                let how = how.as_str().unwrap_or("用");
                let (a, b) = if matches!(how, "收" | "读" | "中断") {
                    (&module, &n.id)
                } else {
                    (&n.id, &module)
                };
                let mut edge = Edge::new(a, b, "uses", how);
                edge.metadata.insert("auto".into(), false.into());
                edges.push(edge.clone());
                if how == "用" {
                    std::mem::swap(&mut edge.source, &mut edge.target);
                    edge.trace_only = true;
                    edges.push(edge);
                }
            }
        }
        for m in &self.modules {
            edges.extend(m.via.iter().map(|to| Edge::new(&m.id, to, "via", "经由")));
        }
        edges
    }
}
type Adjacency<'a> = HashMap<&'a str, Vec<(&'a str, &'a Edge)>>;
#[derive(Default)]
pub struct BusinessGraph<'a> {
    forward: Adjacency<'a>,
    backward: Adjacency<'a>,
    has_via: bool,
}
impl<'a> BusinessGraph<'a> {
    pub fn new(edges: &'a [Edge]) -> Self {
        let mut graph = Self::default();
        for e in edges.iter().filter(|e| e.kind != "loop") {
            graph
                .forward
                .entry(&e.source)
                .or_default()
                .push((&e.target, e));
            graph
                .backward
                .entry(&e.target)
                .or_default()
                .push((&e.source, e));
            graph.has_via |= e.kind == "via";
        }
        graph
    }
    pub fn trace(&self, start: &str, direction: Direction) -> Vec<(String, usize)> {
        let (primary, opposite) = match direction {
            Direction::Up => (&self.backward, &self.forward),
            Direction::Down | Direction::Both => (&self.forward, &self.backward),
        };
        let both = direction == Direction::Both;
        let mut seen = HashSet::from([start]);
        let mut queue = VecDeque::from([(start, false, 0)]);
        let mut result = vec![];
        while let Some((node, via, depth)) = queue.pop_front() {
            // Via is the only edge followed against a one-way trace, never twice in a row.
            let reverse = if both || (self.has_via && !via) {
                opposite.get(node)
            } else {
                None
            };
            let reverse = reverse
                .into_iter()
                .flatten()
                .filter(|(_, edge)| both || edge.kind == "via");
            for &(dest, e) in primary.get(node).into_iter().flatten().chain(reverse) {
                if (via && e.kind == "via") || (e.trace_only && node != start && !via) {
                    continue;
                }
                if seen.insert(dest) {
                    result.push((dest.to_owned(), depth + 1));
                    queue.push_back((dest, e.kind == "via", depth + 1));
                }
            }
        }
        result
    }
}
