//! What a module takes along when it moves to a new project: starting from the functions a step names, everything they
//! call inside the repository, a few calls deep at most, until a call reaches a function another step owns: that is a
//! dependency (another module to bring, or to replace), not something to copy. Library calls and calls the index could
//! not follow are listed apart. Answered from the code index through `map_code::Graph`, so it can be tried on a
//! hand-written graph.
use crate::i18n::say;
use crate::{
    facts::{End, Function},
    map_code::{in_repo, Graph, Owners},
};
use archmap_core::{anchor_text::split_anchor, MapDocument};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How many calls deep the code a step takes along is followed.
pub const DEPTH: usize = 6;

/// What a step takes along.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Take {
    /// The functions to carry, by file (relative to the repository), each once, in file and line order.
    pub functions: BTreeMap<String, Vec<Function>>,
    /// Steps whose functions it calls: dependencies to bring as well or to replace.
    pub needs: BTreeSet<String>,
    /// Calls out of the repository (libraries) or the index could not follow, by name.
    pub outside: BTreeSet<String>,
    /// Names the map gives that the code no longer has.
    pub missing: Vec<String>,
}

impl Take {
    pub fn files(&self) -> usize {
        self.functions.len()
    }
    pub fn lines(&self) -> u64 {
        self.functions
            .values()
            .flatten()
            .map(|f| f.end_line.saturating_sub(f.line) + 1)
            .sum()
    }
}

/// What step `id` takes along. `root` is the map's code root relative to the repository.
pub fn take(
    doc: &MapDocument,
    root: &str,
    g: &dyn Graph,
    owners: &Owners,
    id: &str,
) -> Result<Take, String> {
    let node = doc
        .nodes()
        .find(|n| n.id == id)
        .ok_or_else(|| say("assembly-take-isn-t-on-map", &[("id", &id)]))?;
    let mut out = Take::default();
    let mut queue: VecDeque<(Function, usize)> = VecDeque::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for anchor in &node.code {
        let (file, name) = split_anchor(anchor);
        let file = in_repo(root, file);
        let found = if name.trim().is_empty() {
            g.functions_in(&file)?
        } else {
            g.find(&file, name.trim())?
        };
        if found.is_empty() {
            out.missing.push(anchor.clone());
        }
        for f in found {
            if seen.insert(f.key.clone()) {
                queue.push_back((f, 0));
            }
        }
    }
    while let Some((f, depth)) = queue.pop_front() {
        let mine = owners.of(&f);
        // Another step's function, reached by a call: a dependency, not something this step carries.
        if depth > 0 && !mine.is_empty() && !mine.iter().any(|s| s == id) {
            out.needs.extend(mine);
            continue;
        }
        if depth >= DEPTH || !f.linked {
            out.functions.entry(f.file.clone()).or_default().push(f);
            continue;
        }
        let (_, callees) = g.calls_of(&f.key)?;
        out.functions.entry(f.file.clone()).or_default().push(f);
        for end in callees {
            match end {
                End::Known(c) => {
                    if seen.insert(c.key.clone()) {
                        queue.push_back((c, depth + 1));
                    }
                }
                End::Ambiguous(list) => {
                    for c in list {
                        if seen.insert(c.key.clone()) {
                            queue.push_back((c, depth + 1));
                        }
                    }
                }
                End::Outside(name) => {
                    out.outside.insert(name);
                }
            }
        }
    }
    for list in out.functions.values_mut() {
        list.sort_by_key(|f| (f.line, f.end_line));
        list.dedup_by(|a, b| a.key == b.key);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(name: &str, file: &str, line: u64) -> Function {
        Function {
            key: name.into(),
            name: name.into(),
            file: file.into(),
            kind: "function".into(),
            line,
            end_line: line + 4,
            linked: true,
        }
    }

    struct Fake(Vec<Function>, Vec<(&'static str, &'static str)>);
    impl Graph for Fake {
        fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String> {
            Ok(self
                .0
                .iter()
                .filter(|x| x.file == file && x.name == name)
                .cloned()
                .collect())
        }
        fn functions_in(&self, file: &str) -> Result<Vec<Function>, String> {
            Ok(self.0.iter().filter(|x| x.file == file).cloned().collect())
        }
        fn calls_of(&self, key: &str) -> Result<(Vec<End>, Vec<End>), String> {
            let callees = self
                .1
                .iter()
                .filter(|(a, _)| *a == key)
                .map(|(_, b)| match self.0.iter().find(|x| x.key == *b) {
                    Some(x) => End::Known(x.clone()),
                    None => End::Outside((*b).to_owned()),
                })
                .collect();
            Ok((Vec::new(), callees))
        }
        fn callers_count(&self, _: &str) -> Result<usize, String> {
            Ok(0)
        }
    }

    #[test]
    fn a_step_takes_what_it_calls_up_to_other_steps_which_are_dependencies() {
        let g = Fake(
            vec![
                f("start", "src/a.py", 1),
                f("helper", "src/a.py", 10),
                f("deep", "src/b.py", 1),
                f("save", "src/store.py", 1),
            ],
            vec![
                ("start", "helper"),
                ("start", "json.dumps"),
                ("helper", "deep"),
                ("helper", "save"),
            ],
        );
        let doc: MapDocument =
            serde_json::from_value(serde_json::json!({"stages": [{"id": "A", "nodes": [
                {"id": "A1", "title": "开始", "code": ["a.py:start", "a.py:gone"]},
                {"id": "A2", "title": "保存", "code": ["store.py:save"]},
            ]}]}))
            .unwrap();
        let owners = Owners::of_map(&doc, "src", &g).unwrap();
        let took = take(&doc, "src", &g, &owners, "A1").unwrap();
        let carried: Vec<(&str, Vec<&str>)> = took
            .functions
            .iter()
            .map(|(file, list)| {
                (
                    file.as_str(),
                    list.iter().map(|f| f.name.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            carried,
            [
                ("src/a.py", vec!["start", "helper"]),
                ("src/b.py", vec!["deep"])
            ]
        );
        assert_eq!(took.needs, BTreeSet::from(["A2".to_owned()]));
        assert_eq!(took.outside, BTreeSet::from(["json.dumps".to_owned()]));
        assert_eq!(took.missing, ["a.py:gone"]);
        assert_eq!((took.files(), took.lines()), (2, 15));
    }
}
