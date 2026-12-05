//! Match the existing compact, sorted, ensure_ascii JSON snapshot contract.
use super::{canonical, fault, Result};
use crate::git::{self, digest_file};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

pub(super) fn digest(v: &Value) -> String {
    let mut text = String::new();
    for ch in v.to_string().chars() {
        if (' '..='\u{7e}').contains(&ch) {
            text.push(ch);
        } else {
            for unit in ch.encode_utf16(&mut [0; 2]) {
                write!(text, "\\u{unit:04x}").unwrap();
            }
        }
    }
    format!("sha256:{:x}", Sha256::digest(text.as_bytes()))
}
fn ignored_dir(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | "__pycache__"
            | ".venv"
            | "node_modules"
            | ".vs"
            | ".codebase-memory"
            | ".pytest_cache"
            | ".mypy_cache"
    )
}
fn ignored_file(path: &str) -> bool {
    if matches!(path, "docs/arch-map.md" | "docs/arch-map.html") || path.split('/').any(ignored_dir)
    {
        return true;
    }
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(
        ext.as_str(),
        "log"
            | "pyc"
            | "o"
            | "obj"
            | "elf"
            | "exe"
            | "dll"
            | "pdb"
            | "zip"
            | "png"
            | "jpg"
            | "jpeg"
            | "ico"
            | "pdf"
            | "a"
            | "so"
            | "lib"
            | "db"
            | "sqlite"
            | "su"
            | "d"
            | "cyclo"
    )
}
fn walk(base: &Path) -> Result<BTreeSet<String>> {
    let mut files = BTreeSet::new();
    let mut queue = vec![base.to_owned()];
    while let Some(dir) = queue.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| fault("ENGINE_ERROR", e))? {
            let entry = entry.map_err(|e| fault("ENGINE_ERROR", e))?;
            let path = entry.path();
            let relative = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                let n = entry.file_name();
                let name = n.to_string_lossy();
                if !ignored_dir(&name)
                    && !matches!(name.as_ref(), "bin" | "obj" | "build")
                    && dunce::canonicalize(&path).ok().as_deref() == Some(&path)
                {
                    queue.push(path);
                }
            } else {
                files.insert(relative);
            }
        }
    }
    Ok(files)
}
#[derive(Eq, PartialEq)]
pub(super) struct State {
    pub repo: PathBuf,
    pub root: String,
    pub commit: Option<String>,
    pub fingerprint: String,
    pub config: String,
    pub gaps: Vec<String>,
}
impl State {
    pub(super) fn capture(scope: &Path, build: &[&Path]) -> Result<Self> {
        let mut paths;
        let (repo, root, commit) = match git::text(scope, &["rev-parse", "--show-toplevel"]) {
            Ok(s) => {
                let repo = canonical(Path::new(&s))?;
                let root = scope
                    .strip_prefix(&repo)
                    .map_err(|_| fault("WORKSPACE_MISMATCH", "Different checkout"))?;
                let root = if root.as_os_str().is_empty() {
                    ".".into()
                } else {
                    root.to_string_lossy().replace('\\', "/")
                };
                let names = git::run(
                    &repo,
                    &[
                        "ls-files",
                        "--cached",
                        "--others",
                        "--exclude-standard",
                        "-z",
                        "--",
                        &root,
                    ],
                )?;
                paths = names
                    .split(|b| *b == 0)
                    .filter(|p| !p.is_empty())
                    .map(|p| {
                        String::from_utf8(p.to_vec())
                            .map_err(|_| fault("UNSUPPORTED", "Non-UTF-8 git path"))
                    })
                    .collect::<Result<BTreeSet<String>>>()?;
                let head = git::text(&repo, &["rev-parse", "--verify", "HEAD"]).ok();
                (repo, root, head)
            }
            Err(_) if scope.ancestors().any(|p| p.join(".git").exists()) => {
                return Err(fault(
                    "WORKSPACE_MISMATCH",
                    "Git checkout cannot be inspected",
                ))
            }
            Err(_) => {
                paths = walk(scope)?;
                (scope.to_owned(), ".".into(), None)
            }
        };
        for ancestor in scope.ancestors().take_while(|p| p.starts_with(&repo)) {
            for name in [".gitignore", ".cbmignore"] {
                let f = ancestor.join(name);
                if f.is_file() {
                    paths.insert(
                        f.strip_prefix(&repo)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
        let mut gaps = vec![];
        let mut manifest = BTreeMap::new();
        for name in paths {
            if ignored_file(&name) {
                continue;
            }
            let file = repo.join(&name);
            if !file.exists() {
                manifest.insert(name, Value::Null);
                continue;
            }
            if dunce::canonicalize(&file).ok().as_deref() != Some(&file) || !file.is_file() {
                gaps.push(name);
                continue;
            }
            match digest_file(&file) {
                Ok(sum) => {
                    manifest.insert(name, sum.into());
                }
                Err(_) => gaps.push(name),
            }
        }
        let extra: Vec<_> = build
            .iter()
            .map(|p| Ok(json!([p, digest_file(p)?])))
            .collect::<Result<_>>()?;
        let config = digest(&json!(extra));
        let fingerprint = digest(&json!([manifest, gaps, config]));
        Ok(State {
            repo,
            root,
            commit,
            fingerprint,
            config,
            gaps,
        })
    }
}
