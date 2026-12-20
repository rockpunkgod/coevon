pub mod activity;
pub mod agents;
pub mod anchors;
pub mod app_state;
pub mod assembly;
pub mod cancel;
pub mod change_diff;
pub mod changes;
pub mod check;
pub mod context;
pub mod evidence;
pub mod facts;
pub mod first_map;
pub mod git;
pub mod guide;
pub mod i18n;
pub mod map_code;
pub mod map_edit;
pub mod map_update;
pub mod module_edit;
pub mod module_links;
pub mod offline_drill;
pub mod overlay;
pub mod parallel;
// Windows keeps its long-standing folders; the pure layout is built for tests everywhere.
#[cfg(any(not(windows), test))]
pub mod paths;
pub mod preview;
pub mod proposal;
pub mod redact;
pub mod repo_group;
pub mod timings;
pub mod tree_watch;
pub mod worktree;
use crate::i18n::say;
use archmap_core::MapDocument;
use serde_json::Value;
use std::path::{Path, PathBuf};
#[derive(Clone)]
pub struct Workspace {
    pub repo: PathBuf,
    pub source: PathBuf,
}
impl Workspace {
    /// Keep Git identity at the checkout root while indexing only the selected folder.
    pub fn for_source(path: &Path) -> Result<Self, String> {
        let source = dunce::canonicalize(path).map_err(|e| e.to_string())?;
        if !source.is_dir() {
            return Err("INVALID_ARGUMENT: expected a source directory".into());
        }
        let repo = git::checkout_root(&source)?;
        if !source.starts_with(&repo) {
            return Err(say("lib-workspace-mismatch-source-folder", &[]));
        }
        Ok(Self { repo, source })
    }

    pub fn bind(path: &Path, doc: &MapDocument, requested: Option<&Path>) -> Result<Self, String> {
        let p = dunce::canonicalize(path).map_err(|e| e.to_string())?;
        let dir = p
            .parent()
            .ok_or_else(|| say("map-edit-map-path-has-no", &[]))?;
        let default = if dir.ends_with("docs") {
            dir.parent().unwrap_or(dir)
        } else {
            dir
        };
        let original = doc.extra.get("repo").and_then(Value::as_str).map(Path::new);
        let task = std::env::var_os("ARCHMAP_TASK_REPO").map(PathBuf::from);
        if let (Some(t), Some(r)) = (&task, requested) {
            if dunce::canonicalize(t).map_err(|e| e.to_string())?
                != dunce::canonicalize(r).map_err(|e| e.to_string())?
            {
                return Err(say("map-edit-workspace-mismatch-task-bound", &[]));
            }
        }
        let binding = task.as_deref().or(requested);
        let repo = dunce::canonicalize(binding.or(original).unwrap_or(default))
            .map_err(|e| e.to_string())?;
        let raw = Path::new(doc.extra.get("root").and_then(Value::as_str).unwrap_or("."));
        let rel = if raw.is_absolute() && binding.is_some() {
            raw.strip_prefix(
                original.ok_or("WORKSPACE_MISMATCH: Cannot rebind absolute legacy root")?,
            )
            .map_err(|_| "WORKSPACE_MISMATCH: Cannot rebind absolute legacy root")?
        } else {
            raw
        };
        let source = dunce::canonicalize(repo.join(rel)).map_err(|e| e.to_string())?;
        if binding.is_some() && !source.starts_with(&repo) {
            return Err(say("lib-workspace-mismatch-source-folder", &[]));
        }
        Ok(Self { repo, source })
    }
}
/// The Python CLI uses json.dumps(ensure_ascii=False), including its separators.
pub fn python_json(v: &Value) -> String {
    use serde::Serialize;
    use serde_json::ser::{Formatter, Serializer};
    use std::io::{self, Write};

    struct Spaced;
    impl Formatter for Spaced {
        fn begin_array_value<W: Write + ?Sized>(
            &mut self,
            out: &mut W,
            first: bool,
        ) -> io::Result<()> {
            if first {
                Ok(())
            } else {
                out.write_all(b", ")
            }
        }
        fn begin_object_key<W: Write + ?Sized>(
            &mut self,
            out: &mut W,
            first: bool,
        ) -> io::Result<()> {
            self.begin_array_value(out, first)
        }
        fn begin_object_value<W: Write + ?Sized>(&mut self, out: &mut W) -> io::Result<()> {
            out.write_all(b": ")
        }
    }
    let mut serializer = Serializer::with_formatter(Vec::new(), Spaced);
    v.serialize(&mut serializer)
        .expect("writing a JSON value to memory");
    String::from_utf8(serializer.into_inner()).expect("serde_json emits UTF-8")
}
pub mod board;

pub mod scanner;
pub mod source_code;

pub mod clangd;
pub mod importer;
pub mod scope;
