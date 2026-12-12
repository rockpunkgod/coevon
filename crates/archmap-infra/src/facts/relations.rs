use super::{handoffs::Additions, Index};
use archmap_core::{
    facts::{FactProvider, SymbolQuery},
    Direction, Snapshot,
};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap, VecDeque};

pub(super) struct Symbols {
    pub(super) rows: Vec<(String, Value)>,
    // Multiple definitions sharing a graph identity must resolve as ambiguous.
    pub(super) by_id: HashMap<String, Option<usize>>,
    // Resolving a map performs hundreds of file-qualified lookups per layer.
    // Keep the original row order, including alternative definitions.
    by_file: HashMap<String, Vec<usize>>,
}
impl Symbols {
    pub(super) fn new(rows: Vec<(String, Value)>) -> Self {
        let mut by_id = HashMap::new();
        let mut by_file = HashMap::<String, Vec<usize>>::new();
        for (i, (key, symbol)) in rows.iter().enumerate() {
            by_id
                .entry(key.clone())
                .and_modify(|n| *n = None)
                .or_insert(Some(i));
            if let Some(file) = symbol["file"].as_str() {
                by_file.entry(file.to_owned()).or_default().push(i);
            }
        }
        Self {
            rows,
            by_id,
            by_file,
        }
    }
    pub(super) fn in_file(&self, file: &str) -> impl Iterator<Item = &(String, Value)> {
        self.by_file
            .get(file)
            .into_iter()
            .flatten()
            .map(|&i| &self.rows[i])
    }
    fn unique(&self, key: &str) -> Option<&Value> {
        let index = self.by_id.get(key).copied().flatten()?;
        Some(&self.rows[index].1)
    }
}

pub(super) struct CallGraph {
    pub(super) edges: Vec<(String, String)>,
    pub(super) additions: Additions,
    pub(super) incident: HashMap<String, Vec<usize>>,
}
impl CallGraph {
    pub(super) fn new(rows: &[Value], additions: Additions) -> Result<Self, String> {
        let mut edges = Vec::with_capacity(rows.len());
        for row in rows {
            let (Some(a), Some(b)) = (row[0].as_str(), row[1].as_str()) else {
                return Err("ENGINE_ERROR: invalid CALLS edge".into());
            };
            edges.push((a.to_owned(), b.to_owned()));
        }
        edges.extend(additions.calls.iter().cloned());
        // The traversal limit makes visiting edges in (from, to) order observable.
        edges.sort_unstable();
        edges.dedup();
        let mut incident: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, (a, b)) in edges.iter().enumerate() {
            incident.entry(a.clone()).or_default().push(i);
            if a != b {
                incident.entry(b.clone()).or_default().push(i);
            }
        }
        Ok(Self {
            edges,
            incident,
            additions,
        })
    }
}
impl Index {
    fn bound(&self, at: &Snapshot) -> Result<(), String> {
        if self.snapshot() != at {
            return Err("INDEX_STALE: snapshot belongs to a different index".into());
        }
        self.ensure_fresh()
    }
    /// The enclosing query must check freshness before returning these rows.
    pub(crate) fn matching_symbols(&self, q: &SymbolQuery) -> Result<Vec<Value>, String> {
        let nodes = self.entities()?;
        let mut out: Vec<_> = nodes
            .rows
            .iter()
            .map(|(_, v)| v)
            .filter(|s| q.matches(s))
            .cloned()
            .collect();
        out.sort_by_cached_key(|v| {
            (
                v["file"].to_string(),
                v["qualified_name"].to_string(),
                v["range"]["start_line"].as_u64(),
            )
        });
        Ok(out)
    }
    /// The caller validates this snapshot before publishing the query or batch result.
    pub(crate) fn impact_in_snapshot(
        &self,
        q: &SymbolQuery,
        dir: Direction,
        depth: usize,
        limit: usize,
    ) -> Result<Value, String> {
        if depth == 0 || limit == 0 || q.symbol.as_ref().is_none_or(|s| s.is_empty()) {
            return Err("INVALID_ARGUMENT".into());
        }
        let symbols = self.entities()?;
        let mut seeds = symbols
            .rows
            .iter()
            .filter(|(_, s)| q.matches(s))
            .map(|(k, _)| k.as_str());
        let seed = match (seeds.next(), seeds.next()) {
            (Some(one), None) if one.starts_with("unlinked:") => {
                return Err("INCOMPLETE_COVERAGE: symbol lacks an indexed CALLS identity".into())
            }
            (Some(one), None) if symbols.unique(one).is_some() => one,
            (None, _) => return Err("INCOMPLETE_COVERAGE".into()),
            _ => return Err("AMBIGUOUS".into()),
        };
        let graph = self.calls()?;
        let mut reached = BTreeSet::from([seed]);
        let mut queue = VecDeque::from([(seed, 0)]);
        let mut edges = BTreeSet::new();
        let mut truncated = false;
        while let Some((n, d)) = queue.pop_front() {
            if d >= depth {
                continue;
            }
            for &i in graph.incident.get(n).into_iter().flatten() {
                let (a, b) = &graph.edges[i];
                let other = if a == n && dir != Direction::Up {
                    b.as_str()
                } else if b == n && dir != Direction::Down {
                    a.as_str()
                } else {
                    continue;
                };
                if !reached.contains(other) {
                    if reached.len() >= limit {
                        truncated = true;
                        continue;
                    }
                    reached.insert(other);
                    if symbols.unique(other).is_some() {
                        queue.push_back((other, d + 1))
                    }
                }
                edges.insert(i);
            }
        }
        let prefix = format!("{}.", self.name);
        let resolve = |k: &str| match symbols.unique(k) {
            Some(s) => s.clone(),
            None => json!({"unresolved":k.strip_prefix(&prefix).unwrap_or(k)}),
        };
        let relations: Vec<_> = edges.into_iter().map(|i| {
            let (a, b) = &graph.edges[i];
            let evidence = if graph.additions.calls.contains(&graph.edges[i]) { "adapter" } else { "graph" };
            json!({"from":resolve(a),"to":resolve(b),"kind":"calls","evidence":evidence,"certainty":"inferred"})
        }).collect();
        let symbols: Vec<_> = reached.into_iter().map(resolve).collect();
        Ok(
            json!({"seeds":[resolve(seed)],"symbols":symbols,"relations":relations,"direction":match dir{Direction::Up=>"up",Direction::Down=>"down",Direction::Both=>"both"},"depth":depth,"truncated":truncated}),
        )
    }
}
impl FactProvider for Index {
    fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }
    fn locate(&self, at: &Snapshot, q: &SymbolQuery) -> Result<Vec<Value>, String> {
        self.bound(at)?;
        let out = self.matching_symbols(q)?;
        self.ensure_fresh()?;
        Ok(out)
    }
    fn impact(
        &self,
        at: &Snapshot,
        q: &SymbolQuery,
        dir: Direction,
        depth: usize,
        limit: usize,
    ) -> Result<Value, String> {
        self.bound(at)?;
        let result = self.impact_in_snapshot(q, dir, depth, limit)?;
        self.ensure_fresh()?;
        Ok(result)
    }
}
