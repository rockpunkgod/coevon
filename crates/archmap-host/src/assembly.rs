//! Putting a new project together from the repo group's modules, as the window works with it: making the new project,
//! adding a step of a group repository to it (with the commit it came from), saying how each is used, and the
//! assembly order, worked out in the background (each source's code is read to find what a module takes along).
use crate::wake::Wake;
use archmap_infra::i18n::say;
use archmap_infra::{
    Workspace,
    assembly::{license, order, plan, take},
    facts::Index,
    map_code::{Owners, root_of},
    repo_group::file::map_of,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

/// How often the source repositories are looked at while a new project is being put together.
const SOURCES_EVERY: Duration = Duration::from_secs(5);

/// A source repository as it was when the order was written: its commit and the files already changed, so only what
/// changes afterwards is reported.
#[derive(Clone)]
struct Baseline {
    dir: PathBuf,
    head: String,
    dirty: BTreeSet<String>,
}

fn standing_of(dir: &Path) -> (String, BTreeSet<String>) {
    let head = archmap_infra::git::text(dir, &["rev-parse", "HEAD"]).unwrap_or_default();
    let dirty = archmap_infra::changes::uncommitted(dir)
        .into_keys()
        .collect();
    (head, dirty)
}

/// What a written order hands back: its text, the files it covers in the new project, and the sources as they were.
struct Written {
    text: String,
    files: Vec<String>,
    sources: BTreeMap<String, Baseline>,
}

/// Reads a map, changes it, and writes it back whole and at once.
fn change_map(
    path: &Path,
    change: impl FnOnce(&mut Value) -> Result<(), String>,
) -> Result<(), String> {
    let raw = std::fs::read(path).map_err(|e| say("asm-new-project-s-map", &[("e", &e)]))?;
    let mut map: Value =
        serde_json::from_slice(&raw).map_err(|e| say("asm-new-project-s-map-2", &[("e", &e)]))?;
    change(&mut map)?;
    let dir = path.parent().ok_or(say("asm-map-has-be-in", &[]))?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut file, &map).map_err(|e| e.to_string())?;
    file.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}

/// Makes a new project in a folder: Git if it has none, and a map with no steps yet that will hold the plan.
pub fn new_project(folder: &Path, name: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder).map_err(|e| say("asm-new-project-s-folder", &[("e", &e)]))?;
    let map = folder.join("docs/arch-map.json");
    if map.exists() {
        return Err(say("asm-folder-already-has-map", &[]));
    }
    if !folder.join(".git").exists() {
        archmap_infra::git::run(folder, &["init", "-q"])?;
    }
    std::fs::create_dir_all(folder.join("docs")).map_err(|e| e.to_string())?;
    let name = if name.trim().is_empty() {
        folder.file_name().map_or(say("asm-new-project", &[]), |n| {
            n.to_string_lossy().into_owned()
        })
    } else {
        name.trim().to_owned()
    };
    let doc = json!({
        "schema": 2, "project": name, "root": ".",
        "summary": say("asm-new-project-put-together", &[]),
        "sources": [], "stages": [], "modules": [], "history": [],
    });
    std::fs::write(
        &map,
        serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(map)
}

/// Adds a step of a source repository to the new project's map, under stage A unless another is named.
pub fn add_step(
    target: &Path,
    source: &str,
    source_dir: &Path,
    url: Option<String>,
    step: &str,
    stage: Option<&str>,
    settings: &Path,
) -> Result<String, String> {
    let source_map = map_of(source_dir, settings)
        .ok_or_else(|| say("asm-has-no-map-yet", &[("source", &source)]))?;
    let raw = std::fs::read(&source_map).map_err(|e| e.to_string())?;
    let doc: Value = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    let node = doc["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        .find(|n| n["id"] == step)
        .ok_or_else(|| say("asm-s-map-has-no", &[("source", &source), ("step", &step)]))?
        .clone();
    let commit = archmap_infra::git::text(source_dir, &["rev-parse", "HEAD"]).unwrap_or_default();
    let mut id = String::new();
    change_map(target, |map| {
        id = plan::add_step(
            map,
            &plan::Source {
                name: source.to_owned(),
                url,
            },
            &commit,
            &node,
            stage.unwrap_or("A"),
        )?;
        Ok(())
    })?;
    Ok(id)
}

pub fn set_plan(
    target: &Path,
    step: &str,
    how: &str,
    add: &str,
    remove: &str,
    drop: &[String],
) -> Result<(), String> {
    change_map(target, |map| {
        plan::set_plan(map, step, how, add, remove, drop)
    })
}

/// The new project's map before each change made while putting it together (adding a step, saying how it is used),
/// so each can be undone and redone. Kept while the program runs.
#[derive(Default)]
pub struct History {
    undo: Vec<(PathBuf, String, String)>,
    redo: Vec<(PathBuf, String, String)>,
}

impl History {
    /// Notes the map as it is, before a change described by `label`.
    pub fn before(&mut self, map: &Path, label: String) {
        if let Ok(text) = std::fs::read_to_string(map) {
            self.undo.push((map.to_owned(), text, label));
            self.redo.clear();
        }
    }

    fn step(
        from: &mut Vec<(PathBuf, String, String)>,
        to: &mut Vec<(PathBuf, String, String)>,
    ) -> Result<String, String> {
        let (map, text, label) = from.pop().ok_or(say("asm-there-s-no-assembly", &[]))?;
        let now = std::fs::read_to_string(&map).map_err(|e| e.to_string())?;
        std::fs::write(&map, text).map_err(|e| say("asm-map-couldn-t-be", &[("e", &e)]))?;
        to.push((map, now, label.clone()));
        Ok(label)
    }

    pub fn undo(&mut self) -> Result<String, String> {
        Self::step(&mut self.undo, &mut self.redo)
    }

    pub fn redo(&mut self) -> Result<String, String> {
        Self::step(&mut self.redo, &mut self.undo)
    }

    pub fn can(&self, map: &Path) -> (bool, bool) {
        (
            self.undo.last().is_some_and(|(m, ..)| m == map),
            self.redo.last().is_some_and(|(m, ..)| m == map),
        )
    }
}

/// The language a file is written in, by its extension, as people name it.
fn language_of(file: &str) -> Option<&'static str> {
    let ext = Path::new(file).extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "py" => "Python",
        "rs" => "Rust",
        "c" | "h" => "C",
        "cpp" | "cc" | "cxx" | "hpp" | "hh" => "C++",
        "cs" => "C#",
        "ts" | "tsx" => "TypeScript",
        "js" | "jsx" | "mjs" => "JavaScript",
        "go" => "Go",
        "java" => "Java",
        "kt" => "Kotlin",
        "swift" => "Swift",
        _ => return None,
    })
}

/// What a step just added may collide with in the new project, said before any order is written: files another planned
/// step brings too (by their code locations), and a language the new project's other steps are not written in.
pub fn warnings(target: &Path, id: &str) -> Value {
    let Some(map) = std::fs::read(target)
        .ok()
        .and_then(|t| serde_json::from_slice::<Value>(&t).ok())
    else {
        return json!({});
    };
    let files_of = |node: &Value| -> BTreeSet<String> {
        node["code"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|a| {
                archmap_core::anchor_text::split_anchor(a)
                    .0
                    .replace('\\', "/")
            })
            .filter(|f| !f.is_empty())
            .collect()
    };
    let planned: Vec<&Value> = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        .collect();
    let Some(mine) = planned.iter().find(|n| n["id"] == id) else {
        return json!({});
    };
    let my_files = files_of(mine);
    let mut conflicts = Vec::new();
    let mut theirs: BTreeSet<&'static str> = BTreeSet::new();
    for other in planned.iter().filter(|n| n["id"] != id) {
        let files = files_of(other);
        for f in my_files.intersection(&files) {
            conflicts.push(json!({"file": f, "with": other["id"]}));
        }
        theirs.extend(files.iter().filter_map(|f| language_of(f)));
    }
    let ours: BTreeSet<&'static str> = my_files.iter().filter_map(|f| language_of(f)).collect();
    let language =
        (!ours.is_empty() && !theirs.is_empty() && ours.is_disjoint(&theirs)).then(|| {
            say(
                "asm-step-other-steps-in",
                &[
                    (
                        "iter",
                        &(ours
                            .iter()
                            .copied()
                            .collect::<Vec<_>>()
                            .join(&say("list-sep", &[]))),
                    ),
                    (
                        "iter2",
                        &(theirs
                            .iter()
                            .copied()
                            .collect::<Vec<_>>()
                            .join(&say("list-sep", &[]))),
                    ),
                ],
            )
        });
    json!({"conflicts": conflicts, "language": language})
}

/// How far the new project has come: its planned steps (those taken from other repositories), how many have landed
/// (every code location found in the new project: the file there, and the function named in it), and the first that
/// has not. Quick: reads the map and the named files only.
pub fn progress(target: &Path) -> Result<Value, String> {
    let map: Value = serde_json::from_slice(&std::fs::read(target).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let folder = target
        .parent()
        .and_then(Path::parent)
        .ok_or(say("asm-new-project-s-map-3", &[]))?;
    let root = map["root"].as_str().unwrap_or(".");
    let base = if root == "." || root.is_empty() {
        folder.to_owned()
    } else {
        folder.join(root)
    };
    let mut steps = 0;
    let mut landed = 0;
    let mut next = Value::Null;
    for node in map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        .filter(|n| n.get("from").is_some())
    {
        steps += 1;
        let here = node["code"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .all(|anchor| {
                let (file, name) = archmap_core::anchor_text::split_anchor(anchor);
                let Ok(text) = std::fs::read_to_string(base.join(file)) else {
                    return false;
                };
                let name = name.rsplit(['.', ':']).next().unwrap_or("");
                name.is_empty() || text.contains(name)
            });
        if here {
            landed += 1;
        } else if next.is_null() {
            next = node["id"].clone();
        }
    }
    Ok(json!({
        "project": map["project"], "steps": steps, "landed": landed, "next": next,
    }))
}

/// What taking a step along means, said for the window: files, lines, each function, the steps it needs, the libraries.
pub fn take_view(took: &take::Take) -> Value {
    let functions: Vec<Value> = took
        .functions
        .iter()
        .flat_map(|(file, list)| {
            list.iter().map(move |f| {
                json!({"file": file, "name": f.name, "line": f.line, "endLine": f.end_line})
            })
        })
        .collect();
    json!({
        "files": took.files(), "lines": took.lines(), "functions": functions,
        "needs": took.needs, "outside": took.outside.len(), "missing": took.missing,
    })
}

/// A step of the open project, from the code already read for it.
pub fn preview_open(
    doc: &archmap_core::MapDocument,
    root: &str,
    index: &Index,
    step: &str,
) -> Result<Value, String> {
    let owners = Owners::of_map(doc, root, index)?;
    Ok(take_view(&take::take(doc, root, index, &owners, step)?))
}

/// A step of another repository of the group: its code is read for it.
fn preview_in(dir: &Path, settings: &Path, step: &str) -> Result<Value, String> {
    let map_path = map_of(dir, settings).ok_or(say("asm-repository-has-no-map", &[]))?;
    let doc: archmap_core::MapDocument =
        serde_json::from_slice(&std::fs::read(&map_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let ws = Workspace::bind(&map_path, &doc, Some(dir))?;
    let index =
        Index::refresh(&Index::installed(), &ws).map_err(|e| crate::code_facts::plain(&e))?;
    index.warm()?;
    preview_open(&doc, &root_of(&ws), &index, step)
}

/// What a step would take along, worked out before it is added (or to choose functions to leave out); the last one
/// asked for, by key.
#[derive(Default)]
pub struct Previews {
    pending: Option<(String, mpsc::Receiver<Result<Value, String>>)>,
    pub view: Value,
}

impl Previews {
    pub fn ready(&mut self, key: String, made: Result<Value, String>) -> Value {
        self.pending = None;
        self.view = match made {
            Ok(mut v) => {
                v["key"] = key.into();
                v["state"] = "ready".into();
                v
            }
            Err(e) => json!({"key": key, "state": "failed", "problem": e}),
        };
        self.view.clone()
    }

    pub fn start(
        &mut self,
        key: String,
        dir: PathBuf,
        settings: PathBuf,
        step: String,
        wake: &Wake,
    ) -> Value {
        let (tx, rx) = mpsc::channel();
        let wake = wake.clone();
        std::thread::spawn(move || {
            let _ = tx.send(preview_in(&dir, &settings, &step));
            wake.now();
        });
        self.pending = Some((key.clone(), rx));
        self.view = json!({"key": key, "state": "reading"});
        self.view.clone()
    }

    pub fn poll(&mut self) {
        let Some((key, rx)) = &self.pending else {
            return;
        };
        let made = match rx.try_recv() {
            Ok(made) => made,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err(say("asm-code-reading-thread-ended", &[])),
        };
        let key = key.clone();
        self.ready(key, made);
    }
}

/// The assembly order being written, or the last one; and, once written, whether its source repositories change.
#[derive(Default)]
pub struct Orders {
    pending: Option<mpsc::Receiver<Result<Written, String>>>,
    pub view: Value,
    /// The source repositories of the last order, as they were then. Nothing should change them while the new
    /// project is put together.
    watch: BTreeMap<String, Baseline>,
    looked: Option<Instant>,
}

impl Orders {
    /// Works out the order in the background: each source's code is read once to find what its modules take along.
    pub fn start(
        &mut self,
        target: PathBuf,
        sources: BTreeMap<String, PathBuf>,
        settings: PathBuf,
        wake: &Wake,
    ) {
        let (tx, rx) = mpsc::channel();
        let wake = wake.clone();
        std::thread::spawn(move || {
            let _ = tx.send(write_order(&target, &sources, &settings));
            wake.now();
        });
        self.pending = Some(rx);
        self.view = json!({"state": "writing"});
    }

    pub fn poll(&mut self) {
        let Some(rx) = &self.pending else { return };
        let done = match rx.try_recv() {
            Ok(done) => done,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(say("asm-assembly-order-thread-ended", &[]))
            }
        };
        self.pending = None;
        self.view = match done {
            Ok(written) => {
                self.watch = written.sources;
                self.looked = Some(Instant::now());
                json!({"state": "ready", "text": written.text, "files": written.files, "sourcesChanged": []})
            }
            Err(e) => json!({"state": "failed", "problem": e}),
        };
    }

    /// How long until the source repositories are looked at again, while there are any to watch.
    pub fn next_check(&self) -> Option<Duration> {
        (!self.watch.is_empty()).then(|| {
            SOURCES_EVERY.saturating_sub(self.looked.map_or(SOURCES_EVERY, |t| t.elapsed()))
        })
    }

    /// Looks at the source repositories when it is time: files changed there since the order was written (new
    /// uncommitted changes, or commits made since) are said on the assembly view.
    pub fn check_sources(&mut self) {
        if self.next_check() != Some(Duration::ZERO) {
            return;
        }
        self.looked = Some(Instant::now());
        let mut changed = Vec::new();
        for (name, base) in &self.watch {
            let (head, dirty) = standing_of(&base.dir);
            let mut files: BTreeSet<String> = dirty.difference(&base.dirty).cloned().collect();
            if !base.head.is_empty() && head != base.head {
                let range = format!("{}..{}", base.head, head);
                if let Ok(names) = archmap_infra::git::text(
                    &base.dir,
                    &["-c", "core.quotePath=false", "diff", "--name-only", &range],
                ) {
                    files.extend(names.lines().map(str::to_owned));
                }
            }
            if !files.is_empty() {
                changed.push(json!({"name": name, "files": files}));
            }
        }
        if self.view.is_object() && self.view["sourcesChanged"] != json!(changed) {
            self.view["sourcesChanged"] = json!(changed);
        }
    }
}

fn write_order(
    target: &Path,
    sources: &BTreeMap<String, PathBuf>,
    settings: &Path,
) -> Result<Written, String> {
    let raw = std::fs::read(target).map_err(|e| e.to_string())?;
    let map: Value = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    let steps: Vec<Value> = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        .filter(|n| n.get("from").is_some())
        .cloned()
        .collect();
    if steps.is_empty() {
        return Err(say("asm-new-project-s-map-4", &[]));
    }
    // Each source read once: its map, its code index, who owns what, its license.
    struct Read {
        doc: archmap_core::MapDocument,
        root: String,
        index: Index,
        owners: Owners,
        license: Option<license::License>,
        dir: PathBuf,
        files: usize,
    }
    let mut read: BTreeMap<String, Read> = BTreeMap::new();
    let mut takes = Vec::new();
    for step in &steps {
        let name = step["from"]["source"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        if !read.contains_key(&name) {
            let dir = sources
                .get(&name)
                .ok_or_else(|| say("asm-source-isn-t-in", &[("name", &name)]))?;
            let map_path =
                map_of(dir, settings).ok_or_else(|| say("asm-has-no-map", &[("name", &name)]))?;
            let doc: archmap_core::MapDocument =
                serde_json::from_slice(&std::fs::read(&map_path).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            let ws = Workspace::bind(&map_path, &doc, Some(dir))?;
            let index = Index::refresh(&Index::installed(), &ws)
                .map_err(|e| crate::code_facts::plain(&e))?;
            index.warm()?;
            let root = root_of(&ws);
            let owners = Owners::of_map(&doc, &root, &index)?;
            let files = index
                .definitions()?
                .iter()
                .map(|f| f.file.clone())
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            read.insert(
                name.clone(),
                Read {
                    doc,
                    root,
                    index,
                    owners,
                    license: license::of_repo(dir),
                    dir: dir.clone(),
                    files,
                },
            );
        }
        let r = &read[&name];
        let from_step = step["from"]["step"].as_str().unwrap_or_default();
        let mut took = take::take(&r.doc, &r.root, &r.index, &r.owners, from_step)?;
        // Functions the person left out are not taken along (the order says to drop calls to them).
        let dropped: BTreeSet<&str> = step["plan"]["drop"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        for (file, list) in took.functions.iter_mut() {
            list.retain(|f| !dropped.contains(format!("{file}:{}", f.name).as_str()));
        }
        took.functions.retain(|_, list| !list.is_empty());
        takes.push((name, took));
    }
    let modules: Vec<order::Module> = steps
        .iter()
        .zip(&takes)
        .map(|(step, (name, took))| order::Module {
            step,
            source_dir: read[name].dir.to_string_lossy().into_owned(),
            take: took,
            license: read[name].license.as_ref(),
        })
        .collect();
    let files: usize = read.values().map(|r| r.files).sum();
    let project = map["project"].as_str().unwrap_or("新项目");
    let folder = target
        .parent()
        .and_then(Path::parent)
        .map_or_else(String::new, |p| p.to_string_lossy().into_owned());
    let check = format!("archmap --map \"{}\" check", target.display());
    let mut text = order::write(project, &folder, &modules, files, &check);
    // Two modules bringing the same file: settled before anything is copied.
    let mut by_file: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (step, (_, took)) in steps.iter().zip(&takes) {
        for file in took.functions.keys() {
            by_file
                .entry(file.as_str())
                .or_default()
                .push(step["id"].as_str().unwrap_or_default());
        }
    }
    let clashes: Vec<String> = by_file
        .iter()
        .filter(|(_, ids)| ids.len() > 1)
        .map(|(file, ids)| format!("{file}（{}）", ids.join("、")))
        .collect();
    if !clashes.is_empty() {
        text.push_str(&format!(
            "\n【同一个文件】{} 不止一个模块要带：先定改名、合并成一个还是只留一个，再动手。\n",
            clashes.join("；")
        ));
    }
    // The files the order covers, as they will be in the new project (the same places as in their source), so changes
    // outside them can be told apart.
    let covered: BTreeSet<String> = takes
        .iter()
        .flat_map(|(_, took)| took.functions.keys().cloned())
        .collect();
    let watched = read
        .iter()
        .map(|(name, r)| {
            let (head, dirty) = standing_of(&r.dir);
            (
                name.clone(),
                Baseline {
                    dir: r.dir.clone(),
                    head,
                    dirty,
                },
            )
        })
        .collect();
    Ok(Written {
        text,
        files: covered.into_iter().collect(),
        sources: watched,
    })
}
