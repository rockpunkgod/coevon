//! Where the map meets the code: the code index as the map's tools ask it, files as the map writes them and as the
//! repository has them, and which steps own which functions. Going below the map, the changes page and the agents' MCP
//! tools all use this, so the three say the same thing about the same code.
use crate::{
    facts::{End, Function, Index},
    Workspace,
};
use archmap_core::{anchor_text::split_anchor, MapDocument};
use std::collections::HashMap;

/// What the map's tools need from the code index. The index implements it; tests use a small graph of their own.
pub trait Graph {
    /// The functions a map location names: a file relative to the repository and a name as the map writes it.
    fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String>;
    fn functions_in(&self, file: &str) -> Result<Vec<Function>, String>;
    /// What calls a function and what it calls.
    fn calls_of(&self, key: &str) -> Result<(Vec<End>, Vec<End>), String>;
    fn callers_count(&self, key: &str) -> Result<usize, String>;
}

impl Graph for Index {
    fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String> {
        Index::find(self, file, name)
    }
    fn functions_in(&self, file: &str) -> Result<Vec<Function>, String> {
        Index::functions_in(self, file)
    }
    fn calls_of(&self, key: &str) -> Result<(Vec<End>, Vec<End>), String> {
        Index::calls_of(self, key)
    }
    fn callers_count(&self, key: &str) -> Result<usize, String> {
        Index::callers_count(self, key)
    }
}

/// The map's code root relative to the repository, with forward slashes; empty when it is the repository itself.
pub fn root_of(ws: &Workspace) -> String {
    ws.source
        .strip_prefix(&ws.repo)
        .map(|r| r.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default()
}

/// A file as the map writes it (relative to the code root), relative to the repository like the index's and Git's.
pub fn in_repo(root: &str, file: &str) -> String {
    let file = file.trim().replace('\\', "/");
    if root.is_empty() || root == "." {
        file
    } else {
        format!("{}/{file}", root.trim_end_matches('/'))
    }
}

/// A repository-relative file as the map writes it.
pub fn in_map(root: &str, file: &str) -> String {
    if root.is_empty() || root == "." {
        return file.to_owned();
    }
    file.strip_prefix(root.trim_end_matches('/'))
        .and_then(|rest| rest.strip_prefix('/'))
        .unwrap_or(file)
        .to_owned()
}

/// Which steps own which functions. A step owns the functions its code locations name; a location that names a whole
/// file gives the step every function in it, after the steps that name the function itself. Steps keep the map's order.
#[derive(Clone, Debug, Default)]
pub struct Owners {
    /// By file and name, as the index has them.
    named: HashMap<(String, String), Vec<String>>,
    /// Files a step names whole.
    files: HashMap<String, Vec<String>>,
}

impl Owners {
    /// `root` is the map's code root relative to the repository.
    pub fn of_map(doc: &MapDocument, root: &str, g: &dyn Graph) -> Result<Self, String> {
        let mut out = Self::default();
        for node in doc.nodes() {
            for anchor in &node.code {
                let (file, name) = split_anchor(anchor);
                let file = in_repo(root, file);
                if name.trim().is_empty() {
                    push(out.files.entry(file).or_default(), &node.id);
                } else {
                    for f in g.find(&file, name.trim())? {
                        push(out.named.entry((f.file, f.name)).or_default(), &node.id);
                    }
                }
            }
        }
        Ok(out)
    }

    /// The steps a function belongs to: those naming it, then those naming its file whole.
    pub fn of(&self, f: &Function) -> Vec<String> {
        let mut out = self
            .named
            .get(&(f.file.clone(), f.name.clone()))
            .cloned()
            .unwrap_or_default();
        for step in self.of_file(&f.file) {
            push(&mut out, step);
        }
        out
    }

    /// The steps that name a file whole, relative to the repository.
    pub fn of_file(&self, file: &str) -> &[String] {
        self.files.get(file).map_or(&[], Vec::as_slice)
    }
}

fn push(list: &mut Vec<String>, step: &str) {
    if !list.iter().any(|s| s == step) {
        list.push(step.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(Vec<Function>);
    impl Graph for Fake {
        fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String> {
            Ok(self
                .0
                .iter()
                .filter(|f| f.file == file && f.name == name)
                .cloned()
                .collect())
        }
        fn functions_in(&self, file: &str) -> Result<Vec<Function>, String> {
            Ok(self.0.iter().filter(|f| f.file == file).cloned().collect())
        }
        fn calls_of(&self, _: &str) -> Result<(Vec<End>, Vec<End>), String> {
            Ok((Vec::new(), Vec::new()))
        }
        fn callers_count(&self, _: &str) -> Result<usize, String> {
            Ok(0)
        }
    }

    fn f(name: &str, file: &str) -> Function {
        Function {
            key: format!("{file}:{name}"),
            name: name.into(),
            file: file.into(),
            kind: "function".into(),
            line: 1,
            end_line: 2,
            linked: true,
        }
    }

    #[test]
    fn steps_own_what_they_name_then_what_their_whole_files_hold() {
        let fake = Fake(vec![f("create", "src/orders.py"), f("log", "src/util.py")]);
        let doc: MapDocument = serde_json::from_value(serde_json::json!({
            "stages": [{"id": "A", "nodes": [
                {"id": "A1", "title": "x", "code": ["util.py", "orders.py:create"]},
                {"id": "A2", "title": "y", "code": ["util.py:log"]},
            ]}],
        }))
        .unwrap();
        let owners = Owners::of_map(&doc, "src", &fake).unwrap();
        assert_eq!(owners.of(&f("create", "src/orders.py")), ["A1"]);
        // Named by A2, and in a file A1 names whole.
        assert_eq!(owners.of(&f("log", "src/util.py")), ["A2", "A1"]);
        assert_eq!(owners.of_file("src/util.py"), ["A1"]);
        assert_eq!(in_repo("src", "a\\b.py"), "src/a/b.py");
        assert_eq!(in_map("src", "src/a/b.py"), "a/b.py");
    }
}
