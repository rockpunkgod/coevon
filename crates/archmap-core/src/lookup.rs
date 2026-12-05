use crate::{MapDocument, Module, Node, Stage};
use regex::Regex;
use std::{collections::HashMap, sync::LazyLock};

fn range(token: &str) -> Option<(&str, &str)> {
    static RANGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^([A-Z]{1,2}\d+[a-z]?)\s*(?:-|–|\.\.|~)\s*([A-Z]{1,2}\d+[a-z]?)$").unwrap()
    });
    if !token.contains(['-', '–', '.', '~']) {
        return None;
    }
    let (_, [first, last]) = RANGE.captures(token)?.extract();
    Some((first, last))
}

impl MapDocument {
    pub fn expand<'a>(&'a self, token: &str) -> Vec<&'a str> {
        let ids: Vec<_> = self.nodes().map(|n| n.id.as_str()).collect();
        if let Some((first, last)) = range(token) {
            if let (Some(a), Some(b)) = (
                ids.iter().position(|id| *id == first),
                ids.iter().position(|id| *id == last),
            ) {
                return ids[a.min(b)..=a.max(b)].to_vec();
            }
        }
        ids.into_iter().filter(|id| *id == token).collect()
    }
}

/// Borrowed ID lookups for commands that resolve multiple map entries.
pub struct IdIndex<'a> {
    nodes: Vec<(&'a Stage, &'a Node)>,
    node_positions: HashMap<&'a str, NodePosition>,
    module_order: HashMap<&'a str, usize>,
    modules: &'a [Module],
}

struct NodePosition {
    index: usize,
    count: usize,
}

impl<'a> IdIndex<'a> {
    pub fn new(doc: &'a MapDocument) -> Self {
        let node_count = doc.stages.iter().map(|stage| stage.nodes.len()).sum();
        let mut nodes = Vec::with_capacity(node_count);
        let mut node_positions = HashMap::<_, NodePosition>::with_capacity(node_count);
        for stage in &doc.stages {
            for node in &stage.nodes {
                node_positions
                    .entry(node.id.as_str())
                    .and_modify(|position| position.count += 1)
                    .or_insert(NodePosition {
                        index: nodes.len(),
                        count: 1,
                    });
                nodes.push((stage, node));
            }
        }
        let mut module_order = HashMap::with_capacity(doc.modules.len());
        for (position, module) in doc.modules.iter().enumerate() {
            module_order.entry(module.id.as_str()).or_insert(position);
        }
        Self {
            nodes,
            node_positions,
            module_order,
            modules: &doc.modules,
        }
    }

    pub fn node(&self, id: &str) -> Option<(&'a Stage, &'a Node)> {
        self.node_positions.get(id).map(|p| self.nodes[p.index])
    }

    pub fn module(&self, id: &str) -> Option<&'a Module> {
        self.module_order.get(id).map(|&i| &self.modules[i])
    }

    pub fn order(&self, id: &str) -> Option<usize> {
        self.node_positions
            .get(id)
            .map(|p| p.index)
            .or_else(|| self.module_order.get(id).map(|i| self.nodes.len() + i))
    }

    pub fn expand(&self, token: &str) -> Vec<&'a str> {
        if let Some((first, last)) = range(token) {
            if let (Some(first), Some(last)) = (
                self.node_positions.get(first),
                self.node_positions.get(last),
            ) {
                let (a, b) = (first.index, last.index);
                return self.nodes[a.min(b)..=a.max(b)]
                    .iter()
                    .map(|(_, node)| node.id.as_str())
                    .collect();
            }
        }
        let Some(position) = self.node_positions.get(token) else {
            return Vec::new();
        };
        vec![self.nodes[position.index].1.id.as_str(); position.count]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn expansion_uses_map_order_and_preserves_duplicate_and_literal_ids() {
        let map: MapDocument = serde_json::from_value(json!({
            "stages": [
                {"id": "A", "nodes": [
                    {"id": "A3", "title": "First A3"},
                    {"id": "A1", "title": "A1"}
                ]},
                {"id": "B", "nodes": [
                    {"id": "A3", "title": "Second A3"},
                    {"id": "B2a", "title": "B2a"},
                    {"id": "A3-Z9", "title": "Literal range"}
                ]}
            ],
            "modules": [
                {"id": "A3", "name": "Shared ID"},
                {"id": "sensor", "name": "First sensor"},
                {"id": "sensor", "name": "Second sensor"}
            ]
        }))
        .unwrap();
        let index = IdIndex::new(&map);
        for (token, expected) in [
            ("A3", vec!["A3", "A3"]),
            ("A3-A3", vec!["A3"]),
            ("B2a – A3", vec!["A3", "A1", "A3", "B2a"]),
            ("A3..B2a", vec!["A3", "A1", "A3", "B2a"]),
            ("A3~A1", vec!["A3", "A1"]),
            ("A3-Z9", vec!["A3-Z9"]),
            ("A3-Z8", vec![]),
            ("a3", vec![]),
        ] {
            assert_eq!(map.expand(token), expected, "{token}");
            assert_eq!(index.expand(token), expected, "{token}");
        }
        assert_eq!(index.node("A3").unwrap().1.title, "First A3");
        assert_eq!(index.module("sensor").unwrap().name, "First sensor");
        assert_eq!(index.order("A3"), Some(0));
        assert_eq!(index.order("sensor"), Some(6));
    }
}
