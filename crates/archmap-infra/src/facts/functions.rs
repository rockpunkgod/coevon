//! Functions and the calls between them, for going down from a map step to any function and further. Everything here
//! answers from the index's cached symbols and call graph; whoever holds the index decides when it is fresh.
use super::Index;
use archmap_core::facts::SymbolQuery;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// A function the index knows: what the code calls it and where it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Function {
    /// The index's identity for it, used to ask for its calls.
    pub key: String,
    /// As the code names it, such as `GraphLayout.Place` or `verify_delivery`.
    pub name: String,
    /// Relative to the repository.
    pub file: String,
    pub kind: String,
    pub line: u64,
    pub end_line: u64,
    /// The index has its calls. A definition without a call identity is still a function, but nothing can be said about
    /// what it calls or what calls it.
    pub linked: bool,
}

impl Function {
    pub(super) fn from_row(key: &str, v: &Value) -> Self {
        Self {
            key: key.to_owned(),
            name: v["qualified_name"].as_str().unwrap_or_default().to_owned(),
            file: v["file"].as_str().unwrap_or_default().to_owned(),
            kind: v["kind"].as_str().unwrap_or_default().to_owned(),
            line: v["range"]["start_line"].as_u64().unwrap_or(0),
            end_line: v["range"]["end_line"].as_u64().unwrap_or(0),
            linked: !key.starts_with("unlinked:"),
        }
    }
}

/// The other end of a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    Known(Function),
    /// Several definitions share the identity the index found, so which one is meant is not known.
    Ambiguous(Vec<Function>),
    /// Not defined in this project: a library, a macro, or a call the index could not follow. The text is the name as
    /// the index has it.
    Outside(String),
}

impl Index {
    /// Loads the symbols and the call graph now, so the questions below answer from memory.
    pub fn warm(&self) -> Result<(), String> {
        self.entities()?;
        self.calls()?;
        Ok(())
    }

    /// The functions a map location names: a repository-relative file and a name as the map writes it (`Class.method`,
    /// `module::function` or a bare name). More than one means the name is not unique in that file.
    pub fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String> {
        let query = SymbolQuery {
            symbol: Some(name.to_owned()),
            ..Default::default()
        };
        Ok(self
            .entities()?
            .in_file(file)
            .filter(|(_, v)| query.matches(v))
            .map(|(k, v)| Function::from_row(k, v))
            .collect())
    }

    /// Functions defined in a repository-relative file, in source order.
    pub fn functions_in(&self, file: &str) -> Result<Vec<Function>, String> {
        let mut out: Vec<_> = self
            .entities()?
            .in_file(file)
            .map(|(k, v)| Function::from_row(k, v))
            .collect();
        out.sort_by_key(|f| (f.line, f.name.clone()));
        Ok(out)
    }

    /// What the index knows under a key: one function, several that share it, or nothing in this project.
    pub fn resolve(&self, key: &str) -> Result<End, String> {
        let symbols = self.entities()?;
        Ok(match symbols.by_id.get(key) {
            None => {
                let prefix = format!("{}.", self.name);
                End::Outside(key.strip_prefix(&prefix).unwrap_or(key).to_owned())
            }
            Some(Some(i)) => {
                let (k, v) = &symbols.rows[*i];
                End::Known(Function::from_row(k, v))
            }
            Some(None) => End::Ambiguous(
                symbols
                    .rows
                    .iter()
                    .filter(|(k, _)| k == key)
                    .map(|(k, v)| Function::from_row(k, v))
                    .collect(),
            ),
        })
    }

    /// What calls a function and what it calls, each once, in a stable order. A call to itself counts once, as a callee.
    pub fn calls_of(&self, key: &str) -> Result<(Vec<End>, Vec<End>), String> {
        let graph = self.calls()?;
        let (mut callers, mut callees) = (BTreeSet::new(), BTreeSet::new());
        for &i in graph.incident.get(key).into_iter().flatten() {
            if graph.unverified.contains_key(&i) {
                continue;
            }
            let (a, b) = &graph.edges[i];
            if a == key {
                callees.insert(b.as_str());
            } else if b == key {
                callers.insert(a.as_str());
            }
        }
        let resolve = |keys: BTreeSet<&str>| {
            keys.into_iter()
                .map(|k| self.resolve(k))
                .collect::<Result<Vec<_>, _>>()
        };
        Ok((resolve(callers)?, resolve(callees)?))
    }

    /// Every definition the index knows (functions, methods, classes and the like), in file and line order.
    pub fn definitions(&self) -> Result<Vec<Function>, String> {
        let mut out: Vec<_> = self
            .entities()?
            .rows
            .iter()
            .map(|(k, v)| Function::from_row(k, v))
            .collect();
        out.sort_by(|a, b| {
            (&a.file, a.line, &a.name, &a.key).cmp(&(&b.file, b.line, &b.name, &b.key))
        });
        Ok(out)
    }

    /// Calls eligible for the first map. Omit self calls, outside definitions
    /// and unverified name matches.
    pub fn call_pairs(&self) -> Result<Vec<(String, String)>, String> {
        let symbols = self.entities()?;
        let graph = self.calls()?;
        let pairs: BTreeSet<(&str, &str)> = graph
            .edges
            .iter()
            .enumerate()
            .filter(|(i, (a, b))| {
                a != b
                    && symbols.by_id.contains_key(a)
                    && symbols.by_id.contains_key(b)
                    && !graph.unverified.contains_key(i)
            })
            .map(|(_, (a, b))| (a.as_str(), b.as_str()))
            .collect();
        Ok(pairs
            .into_iter()
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .collect())
    }

    /// How many functions call this one. A function many places call is a shared helper.
    pub fn callers_count(&self, key: &str) -> Result<usize, String> {
        let graph = self.calls()?;
        Ok(graph
            .incident
            .get(key)
            .into_iter()
            .flatten()
            .filter(|&&i| {
                let (a, b) = &graph.edges[i];
                b == key && a != key && !graph.unverified.contains_key(&i)
            })
            .count())
    }
}
