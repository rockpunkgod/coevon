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
    fn matching<'a>(&'a self, q: &'a SymbolQuery) -> impl Iterator<Item = &'a (String, Value)> {
        let candidates: Box<dyn Iterator<Item = _> + '_> = match &q.file {
            Some(file) => Box::new(self.in_file(file)),
            None => Box::new(self.rows.iter()),
        };
        candidates.filter(move |(_, s)| q.matches(s))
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
    // Indexed with edges. The same decision drives drill-down, counts,
    // first-map reachability and bounded impact queries.
    pub(super) unverified: HashMap<usize, &'static str>,
}
impl CallGraph {
    // A name match is not proof of a language bridge. Keep the direct
    // candidate inspectable, but do not follow it into a different program.
    fn crosses_languages(symbols: &Symbols, edge: &(String, String)) -> bool {
        let family = |key: &str| match symbols.unique(key)?["language"].as_str()? {
            "javascript" | "typescript" | "jsx" | "tsx" | "mjs" | "cjs" | "mts" | "cts" => {
                Some("web")
            }
            "c" | "cpp" | "h" | "hpp" | "cc" | "cxx" => Some("c"),
            "py" | "python" | "pyi" | "pyw" => Some("python"),
            lang @ ("rust" | "csharp" | "go" | "ruby" | "php") => Some(lang),
            _ => None,
        };
        matches!((family(&edge.0), family(&edge.1)), (Some(a), Some(b)) if a != b)
    }

    pub(super) fn new(
        rows: &[Value],
        additions: Additions,
        symbols: &Symbols,
    ) -> Result<Self, String> {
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
        let mut unverified = HashMap::new();
        for (i, edge @ (a, b)) in edges.iter().enumerate() {
            if let Some(reason) = additions.rust_sites.get(edge).and_then(|s| s.reason) {
                unverified.insert(i, reason);
            } else if Self::crosses_languages(symbols, edge) && !additions.calls.contains(edge) {
                unverified.insert(i, "cross_language");
            }
            incident.entry(a.clone()).or_default().push(i);
            if a != b {
                incident.entry(b.clone()).or_default().push(i);
            }
        }
        Ok(Self {
            edges,
            incident,
            unverified,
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
        let mut out: Vec<_> = nodes.matching(q).map(|(_, v)| v).cloned().collect();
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
        let mut seeds = symbols.matching(q).map(|(k, _)| k.as_str());
        let seed = match (seeds.next(), seeds.next()) {
            (Some(one), None) if one.starts_with("unlinked:") => {
                return Err("INCOMPLETE_COVERAGE: symbol lacks an indexed CALLS identity".into())
            }
            (Some(one), None) if symbols.unique(one).is_some() => one,
            (None, _) => return Err("INCOMPLETE_COVERAGE".into()),
            _ => return Err("AMBIGUOUS".into()),
        };
        let graph = self.calls()?;
        Ok(graph.trace(symbols, &self.name, seed, dir, depth, limit))
    }

    /// The same repaired or unverified edges as a facts query, for one drill layer.
    pub fn call_evidence(&self, key: &str, limit: usize) -> Result<Value, String> {
        Ok(self.calls()?.annotations(self.entities()?, key, limit))
    }
}

impl CallGraph {
    fn relation(&self, i: usize, resolve: &impl Fn(&str) -> Value) -> Value {
        let edge @ (a, b) = &self.edges[i];
        let evidence = if self.additions.calls.contains(edge) {
            "adapter"
        } else {
            "graph"
        };
        let mut row = json!({"from":resolve(a), "to":resolve(b), "kind":"calls", "evidence":evidence, "certainty":"inferred"});
        if let Some(site) = self.additions.rust_sites.get(edge) {
            row["file"] = row["from"]["file"].clone();
            row["line"] = site.line.into();
            if site.reason.is_none() {
                row["via"] = "rust_module".into();
            }
        }
        if let Some(&reason) = self.unverified.get(&i) {
            row["certainty"] = "unverified".into();
            row["reason"] = reason.into();
        }
        row
    }

    fn annotations(&self, symbols: &Symbols, key: &str, limit: usize) -> Value {
        let mut rows = Vec::new();
        let mut unverified = 0;
        for &i in self.incident.get(key).into_iter().flatten() {
            let (a, b) = &self.edges[i];
            if symbols.unique(a).is_none() || symbols.unique(b).is_none() {
                continue;
            }
            if self.unverified.contains_key(&i) {
                unverified += 1;
            } else if !self.additions.rust_sites.contains_key(&self.edges[i]) {
                continue;
            }
            rows.push(i);
        }
        if rows.is_empty() {
            return Value::Null;
        }
        let total = rows.len();
        rows.sort_by_key(|i| !self.unverified.contains_key(i));
        let resolve = |k: &str| {
            let v = symbols.unique(k).unwrap_or(&Value::Null);
            json!({"file":v["file"], "name":v["qualified_name"], "line":v["range"]["start_line"]})
        };
        let entries: Vec<_> = rows
            .into_iter()
            .take(limit)
            .map(|i| self.relation(i, &resolve))
            .collect();
        json!({"total":total, "unverified":unverified, "entries":entries})
    }

    fn trace(
        &self,
        symbols: &Symbols,
        project: &str,
        seed: &str,
        dir: Direction,
        depth: usize,
        limit: usize,
    ) -> Value {
        let graph = self;
        let mut reached = BTreeSet::from([seed]);
        let mut unverified = BTreeSet::new();
        let mut pending = Vec::new();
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
                if graph.unverified.contains_key(&i) {
                    pending.push((i, other));
                    continue;
                }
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
        // Tentative matches never take the last slot from a supported call.
        for (i, other) in pending {
            if !reached.contains(other) {
                if reached.len() >= limit {
                    truncated = true;
                    continue;
                }
                reached.insert(other);
                unverified.insert(other);
            }
            edges.insert(i);
        }
        let prefix = format!("{project}.");
        let resolve = |k: &str| match symbols.unique(k) {
            Some(s) => s.clone(),
            None => json!({"unresolved":k.strip_prefix(&prefix).unwrap_or(k)}),
        };
        let relations: Vec<_> = edges
            .into_iter()
            .map(|i| self.relation(i, &resolve))
            .collect();
        let symbols: Vec<_> = reached
            .into_iter()
            .map(|k| {
                let mut symbol = resolve(k);
                if unverified.contains(k) {
                    symbol["certainty"] = "unverified".into();
                }
                symbol
            })
            .collect();
        json!({"seeds":[resolve(seed)],"symbols":symbols,"relations":relations,"direction":match dir{Direction::Up=>"up",Direction::Down=>"down",Direction::Both=>"both"},"depth":depth,"truncated":truncated})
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guess_across_languages_is_visible_but_does_not_expand_the_impact() {
        let symbols = Symbols::new(
            [
                ("A", "csharp"),
                ("Take", "rust"),
                ("C", "rust"),
                ("D", "csharp"),
            ]
            .into_iter()
            .map(|(key, lang)| {
                (
                    key.to_owned(),
                    json!({"qualified_name":key,"language":lang}),
                )
            })
            .collect(),
        );
        let edges = [
            json!(["A", "Take"]),
            json!(["Take", "C"]),
            json!(["A", "D"]),
        ];
        let graph = CallGraph::new(&edges, Additions::default(), &symbols).unwrap();
        let impact = graph.trace(&symbols, "project", "A", Direction::Down, 3, 10);
        assert_eq!(impact["symbols"].as_array().unwrap().len(), 3);
        assert_eq!(impact["symbols"][2]["certainty"], "unverified");
        assert_eq!(impact["relations"][1]["reason"], "cross_language");
        assert_eq!(impact["relations"][0]["certainty"], "inferred");
        let up = graph.trace(&symbols, "project", "C", Direction::Up, 3, 10);
        assert_eq!(up["symbols"].as_array().unwrap().len(), 3);
        assert_eq!(up["symbols"][0]["certainty"], "unverified");
        let mut adapter = Additions::default();
        adapter.calls.insert(("A".into(), "Take".into()));
        let graph = CallGraph::new(&edges, adapter, &symbols).unwrap();
        let impact = graph.trace(&symbols, "project", "A", Direction::Down, 3, 10);
        assert_eq!(impact["symbols"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn uncertain_matches_are_inspectable_without_crowding_out_supported_calls() {
        let symbols = Symbols::new(
            ["entry", "a", "b", "z"].into_iter().map(|name| (name.to_owned(),
                json!({"qualified_name":name,"language":"rust","file":"lib.rs","range":{"start_line":1}})
            )).collect()
        );
        let rows = [json!(["entry", "a"]), json!(["a", "b"])];
        let mut extra = Additions::default();
        extra.calls.insert(("entry".into(), "z".into()));
        for (to, line, reason) in [("a", 7, Some("rust_macro")), ("z", 9, None)] {
            extra.rust_sites.insert(
                ("entry".into(), to.into()),
                super::super::rust_calls::Evidence { line, reason },
            );
        }
        let graph = CallGraph::new(&rows, extra, &symbols).unwrap();
        let limited = graph.trace(&symbols, "project", "entry", Direction::Both, 2, 2);
        assert_eq!(limited["truncated"], true);
        assert_eq!(limited["relations"][0]["to"]["qualified_name"], "z");
        assert_eq!(limited["relations"][0]["line"], 9);
        let full = graph.trace(&symbols, "project", "entry", Direction::Both, 2, 20);
        assert_eq!(full["symbols"].as_array().unwrap().len(), 3);
        let view = graph.annotations(&symbols, "entry", 1);
        assert_eq!(view["total"], 2);
        assert_eq!(view["unverified"], 1);
        assert_eq!(view["entries"].as_array().unwrap().len(), 1);
        assert_eq!(view["entries"][0]["reason"], "rust_macro");
        assert_eq!(view["entries"][0]["line"], 7);
        let origin = graph.annotations(&symbols, "z", 4);
        assert_eq!(origin["entries"][0]["from"]["name"], "entry");
        assert_eq!(origin["entries"][0]["via"], "rust_module");
        assert!(graph.annotations(&symbols, "b", 3).is_null());
    }

    #[test]
    fn file_qualified_queries_match_the_same_rows_as_a_full_scan() {
        let symbols = Symbols::new(
            [
                ("a.ts", "A.run"),
                ("b.ts", "A.run"),
                ("a.ts", "B.run"),
                ("a.ts", "B.run"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (file, name))| {
                (
                    i.to_string(),
                    json!({"qualified_name":name, "file":file, "kind":"method"}),
                )
            })
            .collect(),
        );
        for file in [None, Some("a.ts"), Some("b.ts"), Some("missing.ts")] {
            for name in [None, Some("run"), Some("B::run"), Some("unused")] {
                let q = SymbolQuery {
                    file: file.map(str::to_owned),
                    symbol: name.map(str::to_owned),
                    ..Default::default()
                };
                assert!(symbols
                    .matching(&q)
                    .eq(symbols.rows.iter().filter(|(_, s)| q.matches(s))));
            }
        }
    }
}
