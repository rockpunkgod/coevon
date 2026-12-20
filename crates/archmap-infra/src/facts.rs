//! Pinned, one-shot external indexer. No provider DB is opened by Coevon.
mod functions;
mod handoffs;
pub use handoffs::{HandoffEdge, HandoffEvidence, HandoffSite};
mod manifest;
// The pinned reader on macOS and Linux; its pure parts are tested everywhere.
#[cfg(any(not(windows), test))]
mod reader;
mod relations;
mod rust_calls;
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
/// Whether the code reader reads a file as code, by its extension.
pub use unreadable::parsed as is_source_file;
#[cfg(windows)]
const CBM_SHA: &str = "sha256:9a205fa5ae759fbc866bfe1554f0c05a303be9ae6e0a00f94d875dc0c25e0680";
/// The one-line installer for macOS and Linux, which also brings the pinned reader.
#[cfg(not(windows))]
pub use reader::INSTALL as INSTALL_COMMAND;
#[cfg(not(windows))]
pub(crate) use reader::PIN;
const MAX_ROWS: u64 = 100_000;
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
/// A code reader found to be the build Coevon pins, and allowed to run. Checking hashes the whole reader (270 MB), so a
/// command that reads the code once can check it while it does other things and read with it later.
#[derive(Clone, Debug)]
pub struct Reader {
    path: PathBuf,
}

impl Reader {
    /// Whether `binary` is the pinned reader and can run. The errors are the ones `Index::refresh` gives.
    pub fn check(binary: &Path) -> Result<Self, String> {
        #[cfg(windows)]
        {
            if !binary.is_absolute() || matches!(binary.try_exists(), Ok(false)) {
                return Err("ENGINE_UNAVAILABLE: expected CBM Windows amd64 0.9.0".into());
            }
            if digest_file(binary).as_deref() != Ok(CBM_SHA) {
                return Err("ENGINE_ERROR: cannot verify the installed code reader".into());
            }
        }
        #[cfg(not(windows))]
        reader::check(binary)?;
        Ok(Self {
            path: binary.to_path_buf(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// What a failed `check` means for a person: what to do to get the reader. On macOS and Linux the check already
    /// says it in their words, after its code; on Windows the reader comes with the program, so it is reinstalled.
    pub fn problem(error: &str) -> String {
        #[cfg(not(windows))]
        if let Some((_, words)) = error
            .split_once(": ")
            .filter(|(code, _)| code.starts_with("ENGINE_"))
        {
            return words.to_owned();
        }
        let _ = error;
        crate::i18n::say("code-facts-code-reading-component-installed", &[])
    }
}

pub struct Index {
    /// Repository paths in listing order, with the content hash used to share local parses.
    manifest: std::collections::BTreeMap<String, String>,
    // Temporary CBM request/result files are shared by calls on this instance.
    executor: std::sync::Mutex<()>,
    entities_cache: std::sync::OnceLock<relations::Symbols>,
    calls_cache: std::sync::OnceLock<relations::CallGraph>,
    node_count: Option<u64>,
    edge_count: Option<u64>,
    calls_hint: std::sync::OnceLock<Result<Option<u64>, String>>,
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
    /// Whether the code is checked to be unchanged only at the end, by the command (see `read_once`).
    checked_at_end: bool,
}
impl Index {
    /// The code reader to use: `COEVON_CBM`, then `ARCHMAP_CBM`, then the one installed with this program. On macOS and
    /// Linux that is in `tools` beside the program or under `../share/coevon` (see `reader`); when there is none, the
    /// place it belongs, so the error names it.
    pub fn installed() -> PathBuf {
        let named = std::env::var_os("COEVON_CBM")
            .filter(|path| !path.is_empty())
            .or_else(|| std::env::var_os("ARCHMAP_CBM").filter(|path| !path.is_empty()))
            .map(PathBuf::from);
        #[cfg(windows)]
        {
            named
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
        #[cfg(not(windows))]
        {
            named.unwrap_or_else(reader::installed)
        }
    }
    pub fn refresh(binary: &Path, ws: &Workspace) -> Result<Self, String> {
        Self::refresh_with_context(binary, ws, None)
    }
    pub fn refresh_with_context(
        binary: &Path,
        ws: &Workspace,
        build: Option<BuildContext>,
    ) -> Result<Self, String> {
        // The program's own flag: never raised on Windows; on macOS and Linux Ctrl-C raises it (see `cancel`).
        Self::refresh_controlled(binary, ws, build, crate::cancel::flag())
    }
    pub fn refresh_controlled(
        binary: &Path,
        ws: &Workspace,
        build: Option<BuildContext>,
        cancel: Arc<AtomicBool>,
    ) -> Result<Self, String> {
        Self::refresh_reporting(binary, ws, build, cancel, &|_| ())
    }
    /// Reads the code and says what it is doing as it goes: `listing` the files, `reading` the code, and finding a file
    /// the reader can't read (`unreadable`), which can take most of a minute.
    pub fn refresh_reporting(
        binary: &Path,
        ws: &Workspace,
        build: Option<BuildContext>,
        cancel: Arc<AtomicBool>,
        progress: &(dyn Fn(&'static str) + Sync),
    ) -> Result<Self, String> {
        if cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".into());
        }
        progress("listing");
        let reader = Reader::check(binary)?;
        Self::read_with(
            &|| Ok(reader.clone()),
            ws,
            build,
            cancel,
            progress,
            false,
            None,
        )
    }
    /// Reads the code once, for a command that checks when it is done (`ensure_fresh`) that the code did not change
    /// while it worked, instead of after each part of the reading as `refresh` does. `reader` gives the checked reader
    /// (see `Reader`): it is asked for once the files are listed, so a check under way on another thread goes on
    /// meanwhile, and nothing runs the reader before it has passed. `alongside` runs on a thread of its own while the
    /// reader reads: it starts once the files are listed, so what it reads of them is what the final check covers.
    pub fn read_once(
        reader: &(dyn Fn() -> Result<Reader, String> + Sync),
        ws: &Workspace,
        cancel: Arc<AtomicBool>,
        progress: &(dyn Fn(&'static str) + Sync),
        alongside: Option<&(dyn Fn() + Sync)>,
    ) -> Result<Self, String> {
        if cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".into());
        }
        progress("listing");
        Self::read_with(reader, ws, None, cancel, progress, true, alongside)
    }
    fn read_with(
        reader: &(dyn Fn() -> Result<Reader, String> + Sync),
        ws: &Workspace,
        build: Option<BuildContext>,
        cancel: Arc<AtomicBool>,
        progress: &(dyn Fn(&'static str) + Sync),
        checked_at_end: bool,
        alongside: Option<&(dyn Fn() + Sync)>,
    ) -> Result<Self, String> {
        crate::timings::mark("list");
        if !ws.source.starts_with(&ws.repo) {
            return Err("WORKSPACE_MISMATCH: scope outside repository".into());
        }
        if ws.source.join(".codebase-memory/graph.db.zst").exists() {
            return Err("INDEX_STALE: shared index present".into());
        }
        if crate::git::checkout_root(&ws.repo)? != ws.repo {
            return Err("WORKSPACE_MISMATCH: expected Git checkout root".into());
        }
        let config = build
            .as_ref()
            .map(BuildContext::fingerprint)
            .transpose()
            .map_err(|e| format!("SOURCE_CHANGED: {e}"))?;
        let contents = source_identity(&ws.repo, &ws.source, config.as_deref())?;
        let reader = reader()?;
        let binary = reader.path();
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
            .filter_map(|(file, hash)| Some((file, hash.as_str()?.to_owned())))
            .collect();
        let mut index = Self {
            manifest,
            executor: Default::default(),
            entities_cache: Default::default(),
            calls_cache: Default::default(),
            node_count: None,
            edge_count: None,
            calls_hint: Default::default(),
            binary: binary.into(),
            cache,
            name,
            repo: ws.repo.clone(),
            source: ws.source.clone(),
            build,
            cancel,
            snapshot,
            copy: None,
            checked_at_end,
        };
        match alongside {
            None => index.read_code(ws, &files, &prefix, progress)?,
            Some(work) => std::thread::scope(|scope| {
                let side = scope.spawn(work);
                let read = index.read_code(ws, &files, &prefix, progress);
                if let Err(panic) = side.join() {
                    std::panic::resume_unwind(panic);
                }
                read
            })?,
        }
        index.checkpoint()?;
        Ok(index)
    }
    /// Has the reader read the listed `files`, leaving out any it crashes on, and checks what it made.
    fn read_code(
        &mut self,
        ws: &Workspace,
        files: &[unreadable::File],
        prefix: &str,
        progress: &(dyn Fn(&'static str) + Sync),
    ) -> Result<(), String> {
        let index = self;
        // A file the reader crashes on is left out, and the rest read from a private copy without it.
        let mut left_out = unreadable::known(files);
        if left_out.len() > unreadable::MOST_LEFT_OUT {
            return Err("ENGINE_ERROR: too many unreadable files".into());
        }
        if !left_out.is_empty() {
            index.copy = Some(unreadable::copy_without(&ws.repo, files, &left_out)?);
        }
        progress("reading");
        crate::timings::mark("index");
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
                        progress("unreadable");
                        match unreadable::find(
                            &index.binary,
                            &ws.repo,
                            files,
                            &left_out,
                            &index.cancel,
                        )? {
                            Some(file) => left_out.push(file),
                            None => return Err(e),
                        }
                        progress("reading");
                    }
                    index.copy = Some(unreadable::copy_without(&ws.repo, files, &left_out)?);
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
        (index.node_count, index.edge_count) = graph_size(&state);
        for field in ["skipped_count", "excluded"] {
            index
                .snapshot
                .coverage_details
                .insert(field.into(), summary[field].clone());
        }
        Ok(())
    }
    /// After each part of the reading, and of what is made from it: the code must not have changed meanwhile
    /// (`ensure_fresh`), unless the command checks that once at its end (`read_once`); stopping is still noticed at once.
    pub(crate) fn checkpoint(&self) -> Result<(), String> {
        if !self.checked_at_end {
            return self.ensure_fresh();
        }
        if self.cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".into());
        }
        Ok(())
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
    pub fn matches_workspace(&self, ws: &Workspace) -> bool {
        self.repo == ws.repo && self.source == ws.source
    }
    /// The checkout the code was read from, and the folder read in it.
    pub fn workspace(&self) -> Workspace {
        Workspace {
            repo: self.repo.clone(),
            source: self.source.clone(),
        }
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
        let mut child = spawn_engine(command).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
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
    /// Every row a query matches, with `var` the node the rows are about. The reader answers at most 100,000 rows at a
    /// time, and a project with its vendor libraries can have several hundred thousand, so a larger answer is asked for
    /// kind by kind (functions, methods, ...; a question by kind takes the reader a fraction of a second), and a kind that
    /// is still too large folder by folder (see `rows_under`). `wanted` keeps only nodes of those kinds, the first of
    /// them a node has deciding which question brings it, so every node comes exactly once.
    fn all_rows(
        &self,
        pattern: &str,
        var: &str,
        columns: &[&str],
        wanted: Option<&[&str]>,
        whole: Option<u64>,
    ) -> Result<Vec<Value>, String> {
        let labels = format!("labels({var})");
        let mut asked = columns.to_vec();
        let at = match columns.iter().position(|c| *c == labels) {
            Some(at) => at,
            None => {
                asked.push(&labels);
                asked.len() - 1
            }
        };
        // The fast path needs labels only for a filtered query. The split
        // queries always need them to deduplicate multi-label nodes.
        let whole_columns = if wanted.is_some() { &asked } else { columns };
        let select = |rows, kind: Option<&str>| select_rows(rows, at, columns.len(), wanted, kind);
        if whole_fits(whole) {
            match self.graph_rows(pattern, whole_columns) {
                Ok(rows) => return select(rows, None),
                Err(e) if too_large(&e) => (),
                Err(e) => return Err(e),
            }
        }
        let Some(kinds) = self.kinds_in(pattern, var, wanted)? else {
            return select(self.rows_under(pattern, var, whole_columns, "")?, None);
        };
        let node = format!("({var})");
        let mut rows = Vec::new();
        for kind in kinds {
            let narrowed = pattern.replacen(&node, &format!("({var}:{kind})"), 1);
            let batch = self.rows_under(&narrowed, var, &asked, "")?;
            rows.extend(select(batch, Some(&kind))?);
        }
        Ok(rows)
    }
    /// The kinds to ask for one at a time: `wanted`, or the first kind of every node the pattern finds as `var`. None
    /// when that can't be done (a node without a kind, or a kind that isn't a plain name), and the rows are then asked
    /// for folder by folder.
    fn kinds_in(
        &self,
        pattern: &str,
        var: &str,
        wanted: Option<&[&str]>,
    ) -> Result<Option<Vec<String>>, String> {
        if !pattern.contains(&format!("({var})")) {
            return Ok(None);
        }
        if let Some(wanted) = wanted {
            return Ok(Some(wanted.iter().map(|k| (*k).to_owned()).collect()));
        }
        let mut kinds = std::collections::BTreeSet::new();
        let query = format!("{pattern} RETURN DISTINCT labels({var})");
        // CBM chooses the column name for DISTINCT. Only this query accepts any single named column.
        let rows = self.answered(&query, None)?;
        for row in rows {
            match first_kind(&row[0], None)? {
                Some(kind) if plain_name(&kind) => kinds.insert(kind),
                _ => return Ok(None),
            };
        }
        Ok(Some(kinds.into_iter().collect()))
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
        for file in self.manifest.keys() {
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
        self.answered(&query, Some(columns))
    }
    fn answered(&self, query: &str, columns: Option<&[&str]>) -> Result<Vec<Value>, String> {
        let q = self.call(
            "query_graph",
            json!({"project":self.name, "query":query, "max_rows":MAX_ROWS}),
        )?;
        checked_rows(q, columns)
    }
    /// The files read, relative to the repository.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.manifest.keys().map(String::as_str)
    }
    pub fn includes(&self, path: &str) -> bool {
        self.manifest.contains_key(path)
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
    fn call_count_hint(&self) -> Result<Option<u64>, String> {
        if whole_fits(self.edge_count) {
            return Ok(None);
        }
        self.calls_hint
            .get_or_init(
                || match self.call("get_graph_schema", json!({"project":self.name})) {
                    Ok(schema) => Ok(calls_in_schema(&schema)),
                    Err(e) if e == "CANCELLED" => Err(e),
                    Err(_) => Ok(None),
                },
            )
            .clone()
    }

    fn calls(&self) -> Result<&relations::CallGraph, String> {
        if let Some(v) = self.calls_cache.get() {
            return Ok(v);
        }
        let rows = self.all_rows(
            "MATCH (a)-[:CALLS]->(b)",
            "a",
            &CALL_COLUMNS,
            None,
            self.call_count_hint()?,
        )?;
        let definitions = self.definitions()?;
        let mut additions = handoffs::collect(&self.repo, &definitions, &rows, &self.cancel)?;
        rust_calls::collect(
            &self.repo,
            &definitions,
            &rows,
            &self.cancel,
            &mut additions,
        )?;
        let graph = relations::CallGraph::new(&rows, additions, self.entities()?)?;
        self.checkpoint()?;
        Ok(self.calls_cache.get_or_init(|| graph))
    }
    fn entities(&self) -> Result<&relations::Symbols, String> {
        if let Some(rows) = self.entities_cache.get() {
            return Ok(rows);
        }

        let rows = self.all_rows(
            "MATCH (n)",
            "n",
            &DEFINITION_COLUMNS,
            Some(&DEFINITION_KINDS),
            self.node_count,
        )?;
        let parsed = manifest::local_definitions(&self.repo, &self.manifest, &self.cancel)?;
        let root = if self.snapshot.root == "." {
            ""
        } else {
            &self.snapshot.root
        };
        let symbols = merge_entities(rows, parsed, root, &self.name, |f| self.includes(f))?;
        self.checkpoint()?;
        Ok(self.entities_cache.get_or_init(|| symbols))
    }
}

fn merge_entities(
    rows: Vec<Value>,
    parsed: std::collections::BTreeMap<String, Vec<Value>>,
    root: &str,
    project: &str,
    includes: impl Fn(&str) -> bool,
) -> Result<relations::Symbols, String> {
    let mut out = Vec::new();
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
    let mut counts = std::collections::HashMap::new();
    for row in &rows {
        if let (Some(file), Some(key)) = (row[2].as_str(), row[0].as_str()) {
            *counts.entry((file, key)).or_insert(0usize) += 1;
        }
    }
    for row in &rows {
        let (Some(qualified), Some(short), Some(indexed_file)) =
            (row[0].as_str(), row[1].as_str(), row[2].as_str())
        else {
            continue;
        };
        let Some(kind) = first_kind(&row[5], Some(&DEFINITION_KINDS))? else {
            continue;
        };
        let rel = Path::new(root)
            .join(indexed_file)
            .to_string_lossy()
            .replace('\\', "/");
        if Path::new(&rel)
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return Err("WORKSPACE_MISMATCH".into());
        }
        if !includes(&rel) {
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
        let indexed = Path::new(indexed_file);
        let field = indexed
            .with_extension("")
            .to_string_lossy()
            .replace(['/', char::from(92)], ".");
        let prefix = format!("{project}.{field}.");
        let local_name = qualified.strip_prefix(&prefix);
        let candidates = by_name
            .get(&(rel.as_str(), short))
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut exact = candidates
            .iter()
            .copied()
            .filter(|s| s["kind"] == "function" && s["qualified_name"].as_str() == local_name);
        let first = exact.next();
        let unique_key = counts.get(&(indexed_file, qualified)) == Some(&1);
        let prefer_body = first.is_some_and(|s| s["language"] == "c")
            && unique_key
            && kind == "Function"
            && exact
                .clone()
                .any(|s| first.is_some_and(|f| f["branch"] != s["branch"]));
        let preferred = if prefer_body || kind == "Macro" {
            first.into_iter().chain(exact).max_by_key(|s| {
                let lo = s["range"]["start_line"].as_u64().unwrap_or(0);
                let hi = s["range"]["end_line"].as_u64().unwrap_or(lo);
                (hi.saturating_sub(lo), std::cmp::Reverse(lo))
            })
        } else {
            None
        };
        let contains_start = |s: &Value| {
            s["range"]["start_line"].as_u64().is_some_and(|v| v <= line)
                && s["range"]["end_line"].as_u64().is_some_and(|v| v >= line)
        };
        let by_start = line == 0 || candidates.iter().any(|s| contains_start(s));
        let candidates = candidates.iter().copied().filter(|s| match preferred {
            Some(chosen) => std::ptr::eq(*s, chosen),
            None if by_start => contains_start(s),
            // CBM can include the previous declaration's attribute in the node range.
            None => {
                s["node_start"].as_u64() == Some(line)
                    && s["qualified_name"].as_str() == local_name
                    && s["range"]["end_line"].as_u64() == range.map(|(_, hi)| hi)
            }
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
                // A recovered, file-local C body has no CBM identity. The C
                // reader can still attach direct calls to its own unique key.
                let source = if s["conditional_body"] == true {
                    "adapter"
                } else {
                    "unlinked"
                };
                out.push((
                    format!("{source}:{}:{}:{}", key.0, key.1.unwrap_or(0), key.2),
                    s,
                ));
            }
        }
    }
    for (_, symbol) in &mut out {
        if let Some(object) = symbol.as_object_mut() {
            object.shift_remove("branch");
            object.shift_remove("node_start");
            object.shift_remove("conditional_body");
        }
    }
    Ok(relations::Symbols::new(out))
}

/// What a failed read of the code means for a person, in the interface language: what to do about it. The window and
/// the command line say the same; the reader's own codes and words are not for people. `None` when those words name
/// nothing a person can act on: the caller then says `code-facts-code-couldn-t-be` and keeps the words for its log.
pub fn plain_failure(e: &str) -> Option<String> {
    let say = |id| crate::i18n::say(id, &[]);
    Some(if e.starts_with("ENGINE_UNAVAILABLE") {
        say("code-facts-code-reading-component-installed")
    } else if e.starts_with("WORKSPACE_MISMATCH") {
        say("code-facts-project-s-code-folder")
    } else if e.starts_with("INDEX_STALE") {
        say("code-facts-code-folder-has-index")
    } else if e == "CANCELLED" {
        say("code-facts-reading-code-was-cancelled")
    } else if e.contains("TIMEOUT") {
        say("code-facts-reading-code-timed-out")
    } else if !e.starts_with(|c: char| c.is_ascii())
        || crate::first_map::is_own_reason(e)
        || crate::i18n::original(e) != e
    {
        // Already said for a person (the first map's own reasons).
        e.to_owned()
    } else {
        return None;
    })
}

#[cfg(test)]
mod plain_failure_tests {
    use super::plain_failure;
    use crate::i18n::say;

    #[test]
    fn a_failed_read_is_said_without_the_readers_codes() {
        let missing =
            plain_failure("ENGINE_UNAVAILABLE: expected CBM Windows amd64 0.9.0").unwrap();
        assert_eq!(
            missing,
            say("code-facts-code-reading-component-installed", &[])
        );
        assert!(!missing.contains("ENGINE_UNAVAILABLE") && !missing.contains("CBM"));
        assert_eq!(
            plain_failure("TIMEOUT: deadline"),
            Some(say("code-facts-reading-code-timed-out", &[]))
        );
        assert_eq!(
            plain_failure("ENGINE_ERROR: cannot verify the installed code reader"),
            None
        );
        // Words already meant for a person pass through.
        assert_eq!(plain_failure("找不到地图").as_deref(), Some("找不到地图"));
    }
}

pub mod c_family;
#[cfg(test)]
mod entity_tests;
pub mod python;

const DEFINITION_COLUMNS: [&str; 6] = [
    "n.qualified_name",
    "n.name",
    "n.file_path",
    "n.start_line",
    "n.end_line",
    "labels(n)",
];
const CALL_COLUMNS: [&str; 2] = ["a.qualified_name", "b.qualified_name"];

/// Total nodes and edges in the private index named by this status reply.
fn graph_size(status: &Value) -> (Option<u64>, Option<u64>) {
    (status["nodes"].as_u64(), status["edges"].as_u64())
}

fn calls_in_schema(schema: &Value) -> Option<u64> {
    let calls = schema["edge_types"]
        .as_array()?
        .iter()
        .find(|edge| edge["type"] == "CALLS")?;
    calls["count"].as_u64()
}

/// An unknown count still needs the whole query. At the limit the reply could be truncated.
fn whole_fits(whole: Option<u64>) -> bool {
    whole.is_none_or(|n| n < MAX_ROWS)
}

/// The kinds of node that are definitions: what can become a step.
const DEFINITION_KINDS: [&str; 9] = [
    "Function",
    "Method",
    "Class",
    "Struct",
    "Interface",
    "Enum",
    "Type",
    "Macro",
    "Constructor",
];

/// Verify the reader's schema before allowing an oversized answer to be retried in smaller pieces.
fn checked_rows(mut q: Value, columns: Option<&[&str]>) -> Result<Vec<Value>, String> {
    let Some(Value::Array(rows)) = q.get_mut("rows").map(Value::take) else {
        return Err("ENGINE_ERROR: rows".into());
    };
    let named = q["columns"]
        .as_array()
        .ok_or("ENGINE_ERROR: unexpected columns")?;
    let matches = match columns {
        Some(expected) => named
            .iter()
            .map(Value::as_str)
            .eq(expected.iter().copied().map(Some)),
        None => matches!(named.as_slice(), [name] if name.is_string()),
    };
    if !matches {
        return Err("ENGINE_ERROR: unexpected columns".into());
    }
    if rows.len() as u64 >= MAX_ROWS {
        return Err("INCOMPLETE_COVERAGE".into());
    }
    if q["total"].as_u64() != Some(rows.len() as u64) {
        return Err("ENGINE_ERROR: incomplete row count".into());
    }
    if rows
        .iter()
        .any(|r| r.as_array().is_none_or(|v| v.len() != named.len()))
    {
        return Err("ENGINE_ERROR: row shape".into());
    }
    Ok(rows)
}

/// All query plans must apply the same requested node kinds and projection.
fn select_rows(
    rows: Vec<Value>,
    labels: usize,
    width: usize,
    wanted: Option<&[&str]>,
    batch: Option<&str>,
) -> Result<Vec<Value>, String> {
    if wanted.is_none() && batch.is_none() {
        return Ok(rows);
    }
    let mut selected = Vec::with_capacity(rows.len());
    for mut row in rows {
        let Some(kind) = first_kind(&row[labels], wanted)? else {
            continue;
        };
        if batch.is_some_and(|asked| asked != kind) {
            continue;
        }
        if labels == width {
            row.as_array_mut().ok_or("ENGINE_ERROR: row shape")?.pop();
        }
        selected.push(row);
    }
    Ok(selected)
}

/// A node's first kind among `wanted` (any kind when none are given), from the reader's `labels(...)` column.
fn first_kind(labels: &Value, wanted: Option<&[&str]>) -> Result<Option<String>, String> {
    let labels: Vec<String> = serde_json::from_str(labels.as_str().ok_or("ENGINE_ERROR: labels")?)
        .map_err(|_| "ENGINE_ERROR: labels")?;
    Ok(labels
        .into_iter()
        .find(|k| wanted.is_none_or(|w| w.contains(&k.as_str()))))
}

/// A kind that can go into a query as it is.
fn plain_name(kind: &str) -> bool {
    kind.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && kind.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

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

#[cfg(windows)]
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

/// What private reading folders are named; on macOS and Linux the process id follows, then a random part.
#[cfg(any(not(windows), test))]
const CACHE_PREFIX: &str = "archmap-v31-";

/// A private folder for one reading of the code, outside the repository. On Linux it is in the cache folder, on disk:
/// /tmp is often memory (tmpfs), too small for a large index, and files there cannot be linked from a repository on
/// another disk. macOS's temporary folder is the person's own and on disk already. A folder a killed run left behind is
/// removed once it is a day old; the process id in the name keeps a running reading's folder.
#[cfg(not(windows))]
fn private_cache(repo: &Path) -> Result<TempDir, String> {
    let cache = || {
        crate::paths::cache_dir()
            .and_then(|dir| crate::paths::private_under(&dir.join("fact-cache")))
    };
    let temp = || Ok(std::env::temp_dir());
    let places: [&dyn Fn() -> Result<PathBuf, String>; 2] = if cfg!(target_os = "macos") {
        [&temp, &cache]
    } else {
        [&cache, &temp]
    };
    let mut failure = String::from("INVALID_ARGUMENT: index cache inside worktree");
    for place in places {
        let base = match place().and_then(|dir| dunce::canonicalize(dir).map_err(|e| e.to_string()))
        {
            Ok(base) if !base.starts_with(repo) => base,
            Ok(_) => continue,
            Err(e) => {
                failure = format!("ENGINE_ERROR: {e}");
                continue;
            }
        };
        sweep(&base);
        return tempfile::Builder::new()
            .prefix(&format!("{CACHE_PREFIX}{}-", std::process::id()))
            .tempdir_in(base)
            .map_err(|e| format!("ENGINE_ERROR: {e}"));
    }
    Err(failure)
}

/// Removes, once per folder and process, the reading folders killed runs left there (see `left_behind`).
#[cfg(not(windows))]
fn sweep(base: &Path) {
    use std::os::unix::fs::MetadataExt;
    static SWEPT: std::sync::Mutex<std::collections::BTreeSet<PathBuf>> =
        std::sync::Mutex::new(std::collections::BTreeSet::new());
    if !SWEPT
        .lock()
        .is_ok_and(|mut swept| swept.insert(base.to_owned()))
    {
        return;
    }
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    let me = nix::unistd::geteuid().as_raw();
    let running = |pid: u32| {
        // Signal 0 only asks whether the process exists; EPERM means it does, under another user.
        let pid = nix::unistd::Pid::from_raw(pid as i32);
        !matches!(
            nix::sys::signal::kill(pid, None),
            Err(nix::errno::Errno::ESRCH)
        )
    };
    for entry in entries.flatten() {
        // Not following links: only a real folder of this user's is removed.
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let age = meta.modified().ok().and_then(|t| t.elapsed().ok());
        let name = entry.file_name();
        if meta.is_dir() && meta.uid() == me && left_behind(&name.to_string_lossy(), age, running) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// Whether a folder named so, last changed `age` ago, is a reading folder a killed run left behind: older than a day,
/// and not of a process still running (folders from before the process id was in the name go by age alone).
#[cfg(any(not(windows), test))]
fn left_behind(name: &str, age: Option<Duration>, running: impl Fn(u32) -> bool) -> bool {
    let Some(rest) = name.strip_prefix(CACHE_PREFIX) else {
        return false;
    };
    if age.is_none_or(|age| age < Duration::from_secs(24 * 3600)) {
        return false;
    }
    match rest
        .split_once('-')
        .and_then(|(pid, _)| pid.parse::<u32>().ok())
    {
        Some(pid) => pid != std::process::id() && !running(pid),
        None => true,
    }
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

    fn diagnostic_index() -> Index {
        let repo = dunce::canonicalize(std::env::var("ARCHMAP_DIAG_REPO").unwrap()).unwrap();
        let ws = Workspace {
            source: repo.clone(),
            repo,
        };
        Index::refresh(&Index::installed(), &ws).unwrap()
    }

    #[test]
    #[ignore]
    fn counts_on_the_private_index() {
        let index = diagnostic_index();
        let timed = |op| {
            let start = Instant::now();
            let reply = index.call(op, json!({"project":index.name})).unwrap();
            eprintln!("{op} in {:.3} s: {reply}", start.elapsed().as_secs_f64());
            reply
        };
        let status = timed("index_status");
        let schema = timed("get_graph_schema");
        let count = |query| {
            let rows = index.answered(query, None).unwrap();
            assert_eq!(rows.len(), 1, "{query}");
            let value = &rows[0][0];
            let n = value
                .as_u64()
                .or_else(|| value.as_str()?.parse().ok())
                .unwrap();
            eprintln!("{query}: {n}");
            n
        };
        let nodes = count("MATCH (n) RETURN count(n)");
        let calls = count("MATCH (a)-[:CALLS]->(b) RETURN count(a)");
        assert_eq!(graph_size(&status).0, Some(nodes));
        assert_eq!(index.node_count, Some(nodes));
        assert_eq!(calls_in_schema(&schema), Some(calls));
    }

    #[test]
    #[ignore]
    fn whole_query_hints_preserve_row_order() {
        let index = diagnostic_index();
        let started = Instant::now();
        let calls = index.call_count_hint().unwrap();
        eprintln!(
            "call count hint {calls:?} in {:.3} s",
            started.elapsed().as_secs_f64()
        );
        for (pattern, var, columns, wanted, whole) in [
            (
                "MATCH (n)",
                "n",
                &DEFINITION_COLUMNS[..],
                Some(&DEFINITION_KINDS[..]),
                index.node_count,
            ),
            (
                "MATCH (a)-[:CALLS]->(b)",
                "a",
                &CALL_COLUMNS[..],
                None,
                calls,
            ),
        ] {
            let started = Instant::now();
            let hinted = index
                .all_rows(pattern, var, columns, wanted, whole)
                .unwrap();
            let hinted_time = started.elapsed();
            let started = Instant::now();
            let original = index.all_rows(pattern, var, columns, wanted, None).unwrap();
            let original_time = started.elapsed();
            let equal = hinted == original;
            eprintln!(
                "{pattern}: {} rows, hint {whole:?}, hinted {hinted_time:.3?}, no hint {original_time:.3?}, equal {equal}",
                hinted.len()
            );
            assert!(equal, "{pattern}: the rows differ");
            if wanted.is_none() && original.len() as u64 >= MAX_ROWS {
                assert_eq!(whole, Some(original.len() as u64));
            }
        }
    }

    /// Where the time goes when a large project is read, on ARCHMAP_DIAG_REPO with the reader from ARCHMAP_CBM. Runs only
    /// when asked; prints, asserts nothing.
    #[test]
    #[ignore]
    fn time_reading_a_large_project() {
        let repo = dunce::canonicalize(std::env::var("ARCHMAP_DIAG_REPO").unwrap()).unwrap();
        let ws = Workspace {
            repo: repo.clone(),
            source: repo.clone(),
        };
        let lap = |what: &str, started: Instant| {
            eprintln!("{:>7.1} s  {what}", started.elapsed().as_secs_f64())
        };
        let t = Instant::now();
        let contents = source_identity(&repo, &repo, None).unwrap();
        lap("listing and hashing the files once", t);
        let files: Vec<unreadable::File> = contents
            .manifest
            .iter()
            .filter_map(|(f, h)| {
                Some(unreadable::File {
                    relative: f.clone(),
                    path: repo.join(f),
                    hash: h.as_str()?.to_owned(),
                })
            })
            .collect();
        let binary = Index::installed();
        let t = Instant::now();
        let crashed = unreadable::copy_without(&repo, &files, &[]).unwrap();
        lap("one private copy of every file", t);
        drop(crashed);
        let cancel = AtomicBool::new(false);
        let t = Instant::now();
        let found = unreadable::find(&binary, &repo, &files, &[], &cancel).unwrap();
        lap(
            &format!("finding the file the reader crashes on: {found:?}"),
            t,
        );
        let t = Instant::now();
        let index = Index::refresh(&binary, &ws).unwrap();
        lap("reading the code (the crashing file known already)", t);
        let t = Instant::now();
        index.ensure_fresh().unwrap();
        lap("one freshness check", t);
        let t = Instant::now();
        let parsed =
            manifest::local_definitions(&index.repo, &index.manifest, &index.cancel).unwrap();
        lap(
            &format!("parsing {} files for definitions", parsed.len()),
            t,
        );
        let t = Instant::now();
        index.entities().unwrap();
        lap("definitions from the graph (with the parse)", t);
        let t = Instant::now();
        index.calls().unwrap();
        lap("calls from the graph", t);
    }

    #[test]
    fn fast_and_split_queries_apply_the_same_filter_and_projection() {
        let rows = vec![
            json!(["A", r#"["File","Function","Method"]"#]),
            json!(["B", r#"["File"]"#]),
            json!(["C", r#"["Method"]"#]),
        ];
        let kinds = ["Function", "Method"];
        let select = |batch| select_rows(rows.clone(), 1, 1, Some(&kinds), batch).unwrap();
        assert_eq!(select(None), [json!(["A"]), json!(["C"])]);
        assert_eq!(select(Some("Function")), [json!(["A"])]);
        assert_eq!(select(Some("Method")), [json!(["C"])]);
        assert_eq!(select_rows(rows.clone(), 1, 2, None, None).unwrap(), rows);
        assert!(select_rows(vec![json!(["A", "broken"])], 1, 1, Some(&kinds), None).is_err());
    }

    /// Force the split path even when the fixture fits in a single response.
    #[test]
    #[ignore]
    fn asking_by_kind_brings_what_asking_by_folder_does() {
        let index = diagnostic_index();
        let sorted = |rows: Vec<Value>| {
            let mut rows: Vec<String> = rows.iter().map(Value::to_string).collect();
            rows.sort_unstable();
            rows
        };
        for (pattern, var, columns, wanted) in [
            (
                "MATCH (n)",
                "n",
                &DEFINITION_COLUMNS[..],
                Some(&DEFINITION_KINDS[..]),
            ),
            ("MATCH (a)-[:CALLS]->(b)", "a", &CALL_COLUMNS[..], None),
        ] {
            let t = Instant::now();
            let whole = index.all_rows(pattern, var, columns, wanted, None).unwrap();
            let by_kind = index
                .all_rows(pattern, var, columns, wanted, Some(MAX_ROWS))
                .unwrap();
            let fast = t.elapsed().as_secs_f64();
            let t = Instant::now();
            let mut by_folder = index.rows_under(pattern, var, columns, "").unwrap();
            let slow = t.elapsed().as_secs_f64();
            if let Some(wanted) = wanted {
                by_folder.retain(|r| first_kind(&r[5], Some(wanted)).unwrap().is_some());
            }
            let (by_kind, by_folder) = (sorted(by_kind), sorted(by_folder));
            eprintln!(
                "{pattern}: {} rows by kind in {fast:.1} s, {} by folder in {slow:.1} s",
                by_kind.len(),
                by_folder.len()
            );
            assert!(
                sorted(whole) == by_folder,
                "{pattern}: whole and folder differ"
            );
            assert!(by_kind == by_folder, "{pattern}: kind and folder differ");
        }
    }
    #[test]
    fn only_old_reading_folders_of_no_running_process_are_left_behind() {
        let day = Some(Duration::from_secs(24 * 3600));
        let hour = Some(Duration::from_secs(3600));
        let none_running = |_| false;
        assert!(left_behind("archmap-v31-4242-AbC123", day, none_running));
        assert!(
            left_behind("archmap-v31-AbC123", day, none_running),
            "old naming"
        );
        assert!(!left_behind("archmap-v31-4242-AbC123", hour, none_running));
        assert!(!left_behind("archmap-v31-4242-AbC123", None, none_running));
        assert!(!left_behind("archmap-v31-4242-AbC123", day, |pid| pid == 4242));
        let mine = format!("archmap-v31-{}-AbC123", std::process::id());
        assert!(!left_behind(&mine, day, none_running));
        for other in [
            "unreadable-cbm-0.9.0.json",
            "archmap-v3-1-x",
            "cbm-digest.json",
        ] {
            assert!(!left_behind(other, day, none_running), "{other}");
        }
    }

    #[test]
    fn size_fields_are_independent_unsigned_counts() {
        assert_eq!(
            graph_size(&json!({"nodes":10, "edges":20})),
            (Some(10), Some(20))
        );
        assert_eq!(graph_size(&json!({"edges":0})), (None, Some(0)));
        assert_eq!(graph_size(&json!({"nodes":-1})), (None, None));
    }

    #[test]
    fn schema_count_belongs_to_the_calls_edge_type() {
        let schema = json!({"edge_types":[{"type":"USES","count":8},{"type":"CALLS","count":0}]});
        assert_eq!(calls_in_schema(&schema), Some(0));
        for schema in [
            json!({}),
            json!({"edge_types":[{"type":"USES","count":8}]}),
            json!({"edge_types":[{"type":"CALLS"}]}),
            json!({"edge_types":[{"type":"CALLS","count":"100000"}]}),
        ] {
            assert_eq!(calls_in_schema(&schema), None);
        }
    }

    #[test]
    fn only_a_known_count_at_or_above_the_limit_skips_the_whole_query() {
        assert!(whole_fits(None));
        assert!(whole_fits(Some(MAX_ROWS - 1)));
        assert!(!whole_fits(Some(MAX_ROWS)));
        assert!(!whole_fits(Some(MAX_ROWS + 1)));
    }

    #[test]
    fn only_kind_discovery_accepts_a_reader_chosen_column_name() {
        let reply = json!({"columns":["kind"], "total":1, "rows":[["[\"Field\",\"Method\"]"]]});
        let rows = checked_rows(reply.clone(), None).unwrap();
        assert_eq!(
            first_kind(&rows[0][0], None).unwrap().as_deref(),
            Some("Field")
        );
        assert_eq!(
            first_kind(&rows[0][0], Some(&DEFINITION_KINDS))
                .unwrap()
                .as_deref(),
            Some("Method")
        );
        assert!(checked_rows(reply.clone(), Some(&["labels(a)"])).is_err());
        for (key, value) in [
            ("columns", json!([])),
            ("rows", json!([[]])),
            ("total", json!(2)),
        ] {
            let mut bad = reply.clone();
            bad[key] = value;
            assert!(checked_rows(bad, None).is_err());
        }
    }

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
                // The fixture only needs to stay alive; ICMP can be disabled on an offline machine.
                let mut cmd = Command::new("powershell.exe");
                cmd.args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Start-Sleep -Seconds 15",
                ]);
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

    /// On macOS and Linux the reader runs in a process group of its own, which the terminal's Ctrl-C does not reach.
    /// Dropping it, as a cancelled reading does while it unwinds, must end the whole group, helpers included.
    #[cfg(unix)]
    #[test]
    fn dropping_the_engine_kills_its_whole_process_group() {
        use nix::{errno::Errno, sys::signal::killpg, unistd::Pid};
        let mut command = Command::new("sh");
        command
            .args(["-c", "sleep 30 & sleep 30"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = spawn_engine(command).unwrap();
        let group = Pid::from_raw(child.id() as i32);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(killpg(group, None), Ok(()), "the group runs");
        drop(child);
        // The helper was the shell's child: its parent's parent reaps it, which can take a moment.
        let deadline = Instant::now() + Duration::from_secs(5);
        while killpg(group, None) != Err(Errno::ESRCH) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(killpg(group, None), Err(Errno::ESRCH), "nothing left");
    }
}
