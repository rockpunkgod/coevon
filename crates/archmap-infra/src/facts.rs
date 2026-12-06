//! Pinned, one-shot external indexer. No provider DB is opened by ArchMap.
mod functions;
mod manifest;
mod relations;
mod unreadable;
use crate::{evidence::source_identity, git::digest_file, Workspace};
use archmap_core::Snapshot;
pub use functions::{End, Function};
pub use manifest::safe_file;
use process_wrap::std::{ChildWrapper, CommandWrap, KillOnDrop};
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufReader, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tempfile::TempDir;
const CBM_SHA: &str = "sha256:9a205fa5ae759fbc866bfe1554f0c05a303be9ae6e0a00f94d875dc0c25e0680";
/// Inputs identify the selected SDK. CBM never runs the driver or consumes its compile flags.
pub struct BuildContext([PathBuf; 2]);
impl BuildContext {
    pub fn open(database: &Path, driver: &Path) -> Result<Self, String> {
        let resolve = |p: &Path| {
            let path = dunce::canonicalize(p).map_err(|e| format!("INVALID_ARGUMENT: {e}"))?;
            if !path.is_file() || path.to_str().is_none() {
                return Err("INVALID_ARGUMENT: expected a UTF-8 file path".to_owned());
            }
            Ok(path)
        };
        Ok(Self([resolve(database)?, resolve(driver)?]))
    }
    fn fingerprint(&self) -> Result<String, String> {
        use crate::evidence::{digest, packed};
        let mut files = Vec::with_capacity(2);
        for path in &self.0 {
            files.push(json!([path, digest_file(path)?]));
        }
        Ok(digest(&packed(&json!(files))))
    }
}
pub struct Index {
    manifest: std::collections::BTreeSet<String>,
    // Temporary CBM request/result files are shared by calls on this instance.
    executor: std::sync::Mutex<()>,
    entities_cache: std::sync::OnceLock<relations::Symbols>,
    calls_cache: std::sync::OnceLock<relations::CallGraph>,
    binary: PathBuf,
    cache: TempDir,
    name: String,
    repo: PathBuf,
    source: PathBuf,
    build: Option<BuildContext>,
    cancel: Arc<AtomicBool>,
    snapshot: Snapshot,
    /// The private copy the reader read instead of the folder, when it crashed on a file there (see `unreadable`).
    copy: Option<TempDir>,
}
impl Index {
    pub fn installed() -> PathBuf {
        std::env::var_os("ARCHMAP_CBM")
            .map(PathBuf::from)
            .or_else(|| {
                let exe = std::env::current_exe().ok()?;
                let path = exe
                    .parent()?
                    .join("tools/cbm-0.9.0/codebase-memory-mcp.exe");
                path.is_file().then_some(path)
            })
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
                    .join("ArchMap/tools/cbm-0.9.0/codebase-memory-mcp.exe")
            })
    }
    pub fn refresh(binary: &Path, ws: &Workspace) -> Result<Self, String> {
        Self::refresh_with_context(binary, ws, None)
    }
    pub fn refresh_with_context(
        binary: &Path,
        ws: &Workspace,
        build: Option<BuildContext>,
    ) -> Result<Self, String> {
        Self::refresh_controlled(binary, ws, build, Arc::default())
    }
    pub fn refresh_controlled(
        binary: &Path,
        ws: &Workspace,
        build: Option<BuildContext>,
        cancel: Arc<AtomicBool>,
    ) -> Result<Self, String> {
        if cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".into());
        }
        if !binary.is_absolute() || digest_file(binary).as_deref() != Ok(CBM_SHA) {
            return Err("ENGINE_UNAVAILABLE: expected CBM Windows amd64 0.9.0".into());
        }
        if !ws.source.starts_with(&ws.repo) {
            return Err("WORKSPACE_MISMATCH: scope outside repository".into());
        }
        if ws.source.join(".codebase-memory/graph.db.zst").exists() {
            return Err("INDEX_STALE: shared index present".into());
        }
        match crate::git::text(&ws.repo, &["rev-parse", "--show-toplevel"]) {
            Ok(path) if dunce::canonicalize(&path).ok().as_ref() == Some(&ws.repo) => (),
            Ok(_) => return Err("WORKSPACE_MISMATCH: expected Git checkout root".into()),
            Err(_) if ws.repo.ancestors().any(|dir| dir.join(".git").exists()) => {
                return Err("WORKSPACE_MISMATCH: Git checkout cannot be inspected".into())
            }
            Err(_) => (),
        }
        let config = build
            .as_ref()
            .map(BuildContext::fingerprint)
            .transpose()
            .map_err(|e| format!("SOURCE_CHANGED: {e}"))?;
        let contents = source_identity(&ws.repo, &ws.source, config.as_deref())?;
        let cache = private_cache(&ws.repo)?;
        // CBM treats an existing directory passed as a project name as a path.
        let name = format!(
            "index-{}",
            cache.path().file_name().unwrap().to_string_lossy()
        );
        let root = ws
            .source
            .strip_prefix(&ws.repo)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let snapshot = Snapshot {
            repo_path: ws.repo.to_string_lossy().into(),
            root: if root.is_empty() { ".".into() } else { root.clone() },
            commit: contents.commit,
            worktree_fingerprint: contents.workspace_snapshot,
            index_id: name.clone(),
            engine: "cbm".into(),
            engine_version: "0.9.0".into(),
            indexed_at: chrono::Utc::now().to_rfc3339(),
            coverage: "partial".into(),
            build_context_fingerprint: config,
            coverage_details: serde_json::Map::from_iter([
                ("unreadable".into(), json!(contents.gaps)),
                ("file_count".into(), json!(contents.manifest.len())),
                ("scope_policy".into(), json!("tracked + unignored files, including ancestor ignore files; excludes binary/build products, caches and generated map views")),
                ("normalizer_by_language".into(), json!({"python":python::VERSION,"c":"token-v1","cpp":"token-v1"})),
            ]),
        };
        let prefix = if root.is_empty() {
            String::new()
        } else {
            format!("{root}/")
        };
        let files: Vec<unreadable::File> = contents
            .manifest
            .iter()
            .filter_map(|(file, hash)| {
                Some(unreadable::File {
                    relative: file.strip_prefix(&prefix)?.to_owned(),
                    path: ws.repo.join(file),
                    hash: hash.as_str()?.to_owned(),
                })
            })
            .collect();
        let manifest = contents
            .manifest
            .into_iter()
            .filter_map(|(file, hash)| hash.is_string().then_some(file))
            .collect();
        let mut index = Self {
            manifest,
            executor: Default::default(),
            entities_cache: Default::default(),
            calls_cache: Default::default(),
            binary: binary.into(),
            cache,
            name,
            repo: ws.repo.clone(),
            source: ws.source.clone(),
            build,
            cancel,
            snapshot,
            copy: None,
        };
        // A file the reader crashes on is left out, and the rest read from a private copy without it.
        let mut left_out = unreadable::known(&ws.source, &files);
        if !left_out.is_empty() {
            index.copy = Some(unreadable::copy_without(&ws.repo, &files, &left_out)?);
        }
        let summary = loop {
            let target = match &index.copy {
                Some(copy) => dunce::canonicalize(copy.path().join("source"))
                    .map_err(|e| format!("ENGINE_ERROR: {e}"))?,
                None => ws.source.clone(),
            };
            match index.call(
                "index_repository",
                json!({"repo_path":target,"name":index.name,"persistence":false}),
            ) {
                Ok(summary) => break summary,
                Err(e)
                    if unreadable::is_crash(&e) && left_out.len() < unreadable::MOST_LEFT_OUT =>
                {
                    // Read the copy first: the reader may have crashed on something outside the files here.
                    if index.copy.is_some() {
                        match unreadable::find(
                            &index.binary,
                            &ws.repo,
                            &ws.source,
                            &files,
                            &left_out,
                            &index.cancel,
                        )? {
                            Some(file) => left_out.push(file),
                            None => return Err(e),
                        }
                    }
                    index.copy = Some(unreadable::copy_without(&ws.repo, &files, &left_out)?);
                    // A fresh cache, so nothing the crashed run left there is read again.
                    index.cache = private_cache(&ws.repo)?;
                    index.name = format!(
                        "index-{}",
                        index.cache.path().file_name().unwrap().to_string_lossy()
                    );
                    index.snapshot.index_id = index.name.clone();
                }
                Err(e) => return Err(e),
            }
        };
        let read_from = match &index.copy {
            Some(copy) => dunce::canonicalize(copy.path().join("source"))
                .map_err(|e| format!("ENGINE_ERROR: {e}"))?,
            None => ws.source.clone(),
        };
        if !left_out.is_empty() {
            let skipped: Vec<String> = left_out.iter().map(|f| format!("{prefix}{f}")).collect();
            for file in &skipped {
                index.manifest.remove(file);
            }
            index
                .snapshot
                .coverage_details
                .insert("unreadable_by_engine".into(), json!(skipped));
        }
        let state = index.call("index_status", json!({"project":index.name}))?;
        if summary["status"] != "indexed" || state["status"] != "ready" {
            return Err("INDEX_NOT_READY".into());
        }
        if summary["project"] != index.name
            || state["project"] != index.name
            || summary["artifact_present"] == true
            || dunce::canonicalize(state["root_path"].as_str().ok_or("WORKSPACE_MISMATCH")?)
                .map_err(|e| e.to_string())?
                != read_from
        {
            return Err("WORKSPACE_MISMATCH".into());
        }
        for field in ["skipped_count", "excluded"] {
            index
                .snapshot
                .coverage_details
                .insert(field.into(), summary[field].clone());
        }
        index.ensure_fresh()?;
        Ok(index)
    }
    pub fn ensure_fresh(&self) -> Result<(), String> {
        if self.cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".into());
        }
        if let Some(build) = &self.build {
            let current = build
                .fingerprint()
                .map_err(|e| format!("SOURCE_CHANGED: {e}"))?;
            if Some(current.as_str()) != self.snapshot.build_context_fingerprint.as_deref() {
                return Err("SOURCE_CHANGED: build context changed since indexing".into());
            }
        }
        let current = source_identity(
            &self.repo,
            &self.source,
            self.snapshot.build_context_fingerprint.as_deref(),
        )
        .map_err(|e| format!("SOURCE_CHANGED: {e}"))?;
        if current.commit != self.snapshot.commit
            || current.workspace_snapshot != self.snapshot.worktree_fingerprint
        {
            Err("SOURCE_CHANGED".into())
        } else {
            Ok(())
        }
    }
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }
    /// Files the reader crashed on and that were left out, relative to the repository.
    pub fn unreadable(&self) -> Vec<String> {
        self.snapshot
            .coverage_details
            .get("unreadable_by_engine")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|f| f.as_str().map(str::to_owned))
            .collect()
    }
    fn call(&self, op: &str, args: Value) -> Result<Value, String> {
        let _guard = self
            .executor
            .lock()
            .map_err(|_| "ENGINE_ERROR: index request lock poisoned")?;
        if self.cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".into());
        }
        let dir = self.cache.path();
        let input = dir.join("request.json");
        let output = dir.join("result.json");
        fs::write(&input, args.to_string()).map_err(|e| e.to_string())?;
        let parent = dir.parent().ok_or("missing cache parent")?;
        let mut command = Command::new(&self.binary);
        command
            .current_dir(parent)
            .args(["cli", op, "--args-file"])
            .arg(input.strip_prefix(parent).unwrap())
            .args(["--format", "json"])
            .env("CBM_CACHE_DIR", dir)
            .env("CBM_INDEX_SUPERVISOR", "0")
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .stdout(fs::File::create(&output).map_err(|e| e.to_string())?);
        let mut child = spawn_engine(command).map_err(|e| format!("ENGINE_UNAVAILABLE: {e}"))?;
        let stderr = child
            .stderr()
            .take()
            .ok_or("ENGINE_ERROR: missing diagnostic stream")?;
        let diagnostic = std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = stderr.take(64 * 1024).read_to_end(&mut buf);
            let text = String::from_utf8_lossy(&buf).to_ascii_lowercase();
            [
                "permission denied",
                "not found",
                "unknown tool",
                "locked",
                "out of memory",
                "exceeded 100k rows",
            ]
            .into_iter()
            .find(|term| text.contains(term))
            .unwrap_or("invalid or unsuccessful engine response")
        });
        let status = wait_for_engine(child.as_mut(), &self.cancel, Duration::from_secs(120));
        drop(child);
        let category = diagnostic.join().unwrap_or("unavailable diagnostics");
        let status = status?;
        let category = if unreadable::crashed(&status) {
            "crashed"
        } else {
            category
        };
        let failure = || format!("ENGINE_ERROR: {op}: {category} ({status})");
        if !status.success() {
            return Err(failure());
        }
        let stream = fs::File::open(output).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_reader(BufReader::new(stream)).map_err(|_| failure())?;
        if !v.is_object()
            || v.get("error").is_some_and(|v| !v.is_null())
            || v["isError"] == true
            || v["status"] == "error"
        {
            return Err(failure());
        }
        Ok(v)
    }
    /// Every row a query matches. The reader answers at most 100,000 rows at a time, so a larger answer (a project with
    /// its vendor libraries can have several hundred thousand) is asked for folder by folder, as the files are laid
    /// out: the files right in a folder, then each folder in it, split further while one is still too large. `var` is
    /// the node whose file decides the folder.
    fn all_rows(&self, pattern: &str, var: &str, columns: &[&str]) -> Result<Vec<Value>, String> {
        self.rows_under(pattern, var, columns, "")
    }
    fn rows_under(
        &self,
        pattern: &str,
        var: &str,
        columns: &[&str],
        folder: &str,
    ) -> Result<Vec<Value>, String> {
        let asked = if folder.is_empty() {
            pattern.to_owned()
        } else {
            format!(
                "{pattern} WHERE {var}.file_path STARTS WITH '{}'",
                quoted(folder)
            )
        };
        match self.graph_rows(&asked, columns) {
            Err(e) if too_large(&e) => (),
            answer => return answer,
        }
        let (folders, files) = self.layout(folder);
        if folders.is_empty() {
            return Err("INCOMPLETE_COVERAGE".into());
        }
        let mut rows = Vec::new();
        if files {
            let right_here = format!(
                // The reader's =~ matches anywhere in the path, so the pattern is anchored at both ends.
                "{pattern} WHERE {var}.file_path =~ '^{}[^/]*$'",
                quoted(&regex_escaped(folder))
            );
            rows.extend(self.graph_rows(&right_here, columns)?);
        }
        for inner in folders {
            rows.extend(self.rows_under(pattern, var, columns, &format!("{folder}{inner}/"))?);
        }
        Ok(rows)
    }
    /// The folders right in a folder of what was read, and whether files sit right in it, as the reader names paths
    /// (relative to where it read from).
    fn layout(&self, folder: &str) -> (std::collections::BTreeSet<String>, bool) {
        let root = match self.snapshot.root.as_str() {
            "." => String::new(),
            root => format!("{root}/"),
        };
        let mut folders = std::collections::BTreeSet::new();
        let mut files = false;
        for file in &self.manifest {
            let Some(inside) = file
                .strip_prefix(root.as_str())
                .and_then(|f| f.strip_prefix(folder))
            else {
                continue;
            };
            match inside.split_once('/') {
                Some((first, _)) => {
                    folders.insert(first.to_owned());
                }
                None => files = true,
            }
        }
        (folders, files)
    }
    fn graph_rows(&self, pattern: &str, columns: &[&str]) -> Result<Vec<Value>, String> {
        let query = format!("{pattern} RETURN {}", columns.join(","));
        let mut q = self.call(
            "query_graph",
            json!({"project":self.name, "query":query, "max_rows":100000}),
        )?;
        let Some(Value::Array(rows)) = q.get_mut("rows").map(Value::take) else {
            return Err("ENGINE_ERROR: rows".into());
        };
        if q["columns"] != json!(columns)
            || q["total"].as_u64() != Some(rows.len() as u64)
            || rows.len() >= 100000
        {
            return Err("INCOMPLETE_COVERAGE".into());
        }
        if rows
            .iter()
            .any(|r| r.as_array().is_none_or(|v| v.len() != columns.len()))
        {
            return Err("ENGINE_ERROR: row shape".into());
        }
        Ok(rows)
    }
    /// The files read, relative to the repository.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.manifest.iter().map(String::as_str)
    }
    pub fn includes(&self, path: &str) -> bool {
        self.manifest.contains(path)
    }
    /// A missing Python definition is conclusive only for a file the native parser fully understood.
    pub fn verified_python_file(&self, relative: &str) -> Result<bool, String> {
        if !self.includes(relative)
            || !matches!(
                Path::new(relative).extension().and_then(|x| x.to_str()),
                Some("py" | "pyi" | "pyw")
            )
        {
            return Ok(false);
        }
        let file = safe_file(&self.repo, relative)?;
        let content = fs::read(file).map_err(|e| format!("SOURCE_CHANGED: {e}"))?;
        let completed = python::definitions(&content)?.1;
        self.ensure_fresh()?;
        Ok(completed)
    }
    fn calls(&self) -> Result<&relations::CallGraph, String> {
        if let Some(v) = self.calls_cache.get() {
            return Ok(v);
        }
        let rows = self.all_rows(
            "MATCH (a)-[:CALLS]->(b)",
            "a",
            &["a.qualified_name", "b.qualified_name"],
        )?;
        let graph = relations::CallGraph::new(&rows)?;
        self.ensure_fresh()?;
        Ok(self.calls_cache.get_or_init(|| graph))
    }
    fn entities(&self) -> Result<&relations::Symbols, String> {
        if let Some(rows) = self.entities_cache.get() {
            return Ok(rows);
        }

        let columns = [
            "n.qualified_name",
            "n.name",
            "n.file_path",
            "n.start_line",
            "n.end_line",
            "labels(n)",
        ];
        let rows = self.all_rows("MATCH (n)", "n", &columns)?;
        let mut out = Vec::new();
        let parsed = manifest::local_definitions(self)?;
        let mut by_name = std::collections::HashMap::new();
        for (file, definitions) in &parsed {
            for symbol in definitions {
                if let Some(short) = symbol["qualified_name"]
                    .as_str()
                    .and_then(|s| s.rsplit('.').next())
                {
                    by_name
                        .entry((file.as_str(), short))
                        .or_insert_with(Vec::new)
                        .push(symbol);
                }
            }
        }
        let mut linked = std::collections::BTreeSet::new();
        for row in rows {
            let (Some(qualified), Some(short), Some(rel)) =
                (row[0].as_str(), row[1].as_str(), row[2].as_str())
            else {
                continue;
            };
            let labels: Vec<String> = serde_json::from_str(row[5].as_str().unwrap_or("[]"))
                .map_err(|_| "ENGINE_ERROR: labels")?;
            let Some(kind) = labels.iter().find(|k| {
                matches!(
                    k.as_str(),
                    "Function"
                        | "Method"
                        | "Class"
                        | "Struct"
                        | "Interface"
                        | "Enum"
                        | "Type"
                        | "Macro"
                        | "Constructor"
                )
            }) else {
                continue;
            };
            let root = if self.snapshot.root == "." {
                ""
            } else {
                &self.snapshot.root
            };
            let rel = Path::new(root)
                .join(rel)
                .to_string_lossy()
                .replace('\\', "/");
            if Path::new(&rel)
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
            {
                return Err("WORKSPACE_MISMATCH".into());
            }
            if !self.includes(&rel) {
                continue;
            }
            let line_number = |v: &Value| {
                v.as_u64()
                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            };
            let range = line_number(&row[3])
                .zip(line_number(&row[4]))
                .filter(|&(lo, hi)| lo > 0 && hi >= lo);
            let line = range.map_or(0, |(lo, _)| lo);
            let candidates = by_name
                .get(&(rel.as_str(), short))
                .into_iter()
                .flatten()
                .copied()
                .filter(|s| {
                    s["range"]["start_line"].as_u64().is_some_and(|v| v <= line)
                        && s["range"]["end_line"].as_u64().is_some_and(|v| v >= line)
                });
            let mut matched = false;
            for candidate in candidates {
                matched = true;
                linked.insert((
                    rel.clone(),
                    candidate["range"]["start_line"].as_u64(),
                    candidate["qualified_name"].to_string(),
                ));
                out.push((qualified.to_owned(), candidate.clone()));
            }
            if matched {
                continue;
            }
            let indexed = Path::new(row[2].as_str().unwrap());
            let field = indexed
                .with_extension("")
                .to_string_lossy()
                .replace(['/', char::from(92)], ".");
            let prefix = format!("{}.{field}.", self.name);
            let lang = match indexed
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
            {
                "cs" => "csharp",
                "js" => "javascript",
                "ts" => "typescript",
                "rs" => "rust",
                "py" => "python",
                "h" => "c",
                "cc" => "cpp",
                s => s,
            };
            let mut symbol = json!({"file":rel,"qualified_name":qualified.strip_prefix(&prefix).unwrap_or(short),"kind":kind.to_lowercase(),"language":lang,"evidence":"graph"});
            if let Some((lo, hi)) = range {
                symbol["range"] = json!({"start_line":lo,"end_line":hi})
            }
            out.push((qualified.to_owned(), symbol));
        }
        for (file, symbols) in parsed {
            for s in symbols {
                let key = (
                    file.clone(),
                    s["range"]["start_line"].as_u64(),
                    s["qualified_name"].to_string(),
                );
                if !linked.contains(&key) {
                    out.push((
                        format!("unlinked:{}:{}:{}", key.0, key.1.unwrap_or(0), key.2),
                        s,
                    ));
                }
            }
        }
        self.ensure_fresh()?;
        Ok(self
            .entities_cache
            .get_or_init(|| relations::Symbols::new(out)))
    }
}
pub mod c_family;
pub mod python;

/// Whether the reader refused an answer for being too large.
fn too_large(error: &str) -> bool {
    error == "INCOMPLETE_COVERAGE" || error.contains("exceeded 100k rows")
}

/// Text put inside a quoted string of a graph query.
fn quoted(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\'', "\\'")
}

/// A path matched literally inside a regular expression.
fn regex_escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if ".^$*+?()[]{}|\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn private_cache(repo: &Path) -> Result<TempDir, String> {
    let mut base =
        dunce::canonicalize(std::env::temp_dir()).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
    if base.starts_with(repo) {
        let profile = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }))
            .ok_or("INVALID_ARGUMENT: no private cache outside workspace")?;
        base = crate::activity::resolved(&PathBuf::from(profile).join("ArchMap/fact-cache"))?;
        if base.starts_with(repo) {
            return Err("INVALID_ARGUMENT: index cache inside worktree".into());
        }
        fs::create_dir_all(&base).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
        if dunce::canonicalize(&base).ok().as_ref() != Some(&base) {
            return Err("WORKSPACE_MISMATCH: cache directory changed".into());
        }
    }
    tempfile::Builder::new()
        .prefix("archmap-v31-")
        .tempdir_in(base)
        .map_err(|e| format!("ENGINE_ERROR: {e}"))
}

fn spawn_engine(command: Command) -> std::io::Result<Box<dyn ChildWrapper>> {
    let mut wrapped = CommandWrap::from(command);
    #[cfg(windows)]
    wrapped
        .wrap(process_wrap::std::CreationFlags(0x08000000))
        .wrap(process_wrap::std::JobObject);
    #[cfg(unix)]
    wrapped.wrap(process_wrap::std::ProcessGroup::leader());
    wrapped.wrap(KillOnDrop).spawn()
}

#[cfg(all(test, windows))]
mod engine_tree_tests;

fn wait_for_engine(
    child: &mut dyn ChildWrapper,
    cancel: &AtomicBool,
    timeout: Duration,
) -> Result<std::process::ExitStatus, String> {
    let start = Instant::now();
    let failure = loop {
        if cancel.load(Ordering::Acquire) {
            break "CANCELLED".to_owned();
        }
        let left = timeout.saturating_sub(start.elapsed());
        if left.is_zero() {
            break "TIMEOUT".to_owned();
        }
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => std::thread::sleep(left.min(Duration::from_millis(15))),
            Err(e) => break format!("ENGINE_ERROR: {e}"),
        }
    };
    child
        .kill()
        .map_err(|e| format!("ENGINE_ERROR: cannot stop engine process tree: {e}"))?;
    Err(failure)
}

#[cfg(test)]
mod supervision_tests {
    use super::*;
    #[test]
    fn paths_go_into_queries_literally() {
        assert_eq!(regex_escaped("lib/c++/a.b/"), "lib/c\\+\\+/a\\.b/");
        assert_eq!(quoted("it's"), "it\\'s");
        assert!(too_large(
            "ENGINE_ERROR: query_graph: exceeded 100k rows (exit code: 1)"
        ));
        assert!(too_large("INCOMPLETE_COVERAGE"));
        assert!(!too_large(
            "ENGINE_ERROR: query_graph: locked (exit code: 1)"
        ));
    }
    #[test]
    fn cancelled_and_timed_out_processes_are_reaped() {
        for cancel in [true, false] {
            #[cfg(windows)]
            let mut command = {
                let mut cmd = Command::new("ping.exe");
                cmd.args(["-n", "15", "127.0.0.1"]);
                cmd
            };
            #[cfg(not(windows))]
            let mut command = {
                let mut cmd = Command::new("sleep");
                cmd.arg("15");
                cmd
            };
            command
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let mut child = spawn_engine(command).unwrap();
            let flag = Arc::new(AtomicBool::new(false));
            let setter = flag.clone();
            let handle = std::thread::spawn(move || {
                if cancel {
                    std::thread::sleep(Duration::from_millis(30));
                    setter.store(true, Ordering::Release);
                }
            });
            let timeout = if cancel {
                Duration::from_secs(3)
            } else {
                Duration::from_millis(50)
            };
            let result = wait_for_engine(child.as_mut(), &flag, timeout);
            handle.join().unwrap();
            assert_eq!(
                result.unwrap_err(),
                if cancel { "CANCELLED" } else { "TIMEOUT" }
            );
            assert!(child.try_wait().unwrap().is_some());
        }
    }
}
