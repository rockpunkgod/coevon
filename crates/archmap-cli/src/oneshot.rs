//! `coevon map [PATH]`, and its shorthand `coevon PATH`: from a folder to its map in the browser in one command. The
//! page opens at once, saying the map is being drawn, and turns into the map when it is ready: the repository's own map
//! (`docs/arch-map.json`), the map Coevon keeps for the folder when it may hold someone's work, or a first map drawn from
//! the code now (no model, no network). A tree too large to read at once, or one the code reader can't read, gets an
//! overview of its folders instead. Nothing is written into the repository: the map and its page go to the folder
//! Coevon keeps maps in (where `coevon mcp` and the desktop window find them), or to `--out`.
//!
//! The code is read once: the index a first map is drawn from also gives the functions the page goes down to.
//!
//! `coevon trace` and `coevon report` go the same way to the same page, which then opens on what they found.
pub mod report;
pub mod trace;
use super::publishing::{self, Bound};
use archmap_core::MapDocument;
use archmap_infra::{
    activity::{inside, Journal},
    anchors::Code,
    cancel, evidence,
    facts::{plain_failure, Function, Index, Reader},
    first_map,
    i18n::{self, say},
    map_code::{self, Owners},
    map_update,
    offline_drill::{offline_drill, DrillBudget},
    repo_group::file as kept,
    timings, Workspace,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{atomic::Ordering, Arc, Mutex},
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// A tree with more code files than this, or more files, is too large to read at once (unless `--full`): it gets an
/// overview of its folders. Tests can set lower limits with `COEVON_MAP_MOST_CODE` and `COEVON_MAP_MOST_FILES`.
const MOST_CODE: usize = 8_000;
const MOST_FILES: usize = 50_000;
/// Problems with an existing map said on the command line, at most; the rest are counted.
const PROBLEMS_SAID: usize = 5;

/// What `coevon map` and the shorthand `coevon PATH` take besides the folder.
#[derive(clap::Args, Clone, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    /// Write the page without opening it in a browser
    #[arg(long)]
    pub no_open: bool,
    /// Draw the kept map again from the code even when it may hold someone's work (the old one is kept beside it)
    #[arg(long)]
    pub refresh: bool,
    /// The language of the page and the messages: zh-CN, en, fr, es, ru or ar (default: the system's)
    #[arg(long, value_name = "CODE")]
    pub lang: Option<String>,
    /// Print one JSON object (html, map, kind, stages, steps, files, seconds) and nothing else on stdout
    #[arg(long)]
    pub json: bool,
    /// Map the folder whatever it is: a home or root folder, or a tree too large to read at once
    #[arg(long)]
    pub full: bool,
    /// Write the map and its page into this folder instead of the one Coevon keeps maps in
    #[arg(long, value_name = "DIR")]
    pub out: Option<PathBuf>,
}

/// Draws (or uses) the map of a folder and opens its page in the browser: a page that goes down from the stages to the
/// steps, their functions and the calls between them. Nothing is written into the folder.
#[derive(clap::Args, Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    /// The folder to map (default: --repo, or the current folder). A folder named like a command is written ./check
    #[arg(value_name = "PATH")]
    pub path: Option<PathBuf>,
    #[command(flatten)]
    pub flags: Flags,
}

/// What the page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A first map drawn from the code now.
    Draft,
    /// An overview of the folders.
    Overview,
    /// A map that was there: the repository's own, or the one kept for the folder.
    Existing,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Draft => "draft",
            Kind::Overview => "overview",
            Kind::Existing => "existing",
        }
    }
}

/// Where the map and its page go.
#[derive(Debug)]
struct Place {
    map: PathBuf,
    page: PathBuf,
    /// The folder of the maps' activity journals; `None`: where every command keeps them (tests name their own).
    activity: Option<PathBuf>,
}

/// How the map of the folder is had.
#[derive(Debug, PartialEq, Eq)]
enum Plan {
    /// The repository's own map, used as it is.
    Repository(PathBuf),
    /// The map kept for the folder, used as it is: it may hold someone's work.
    Kept,
    /// A first map drawn now; `backup` keeps the map that was there beside it first.
    Draw { backup: bool },
}

/// What the kept map at a place is.
#[derive(Debug, PartialEq, Eq)]
enum Kept {
    Missing,
    /// A first map this command drew that nobody has changed or worked on since, or a map with no steps: drawn again.
    Untouched,
    /// Anything else may hold a person's or an agent's work: kept.
    Worked,
    Unreadable,
}

/// What came of it.
struct Done {
    kind: Kind,
    map: PathBuf,
    stages: usize,
    steps: usize,
    files: usize,
}

/// What the page is opened for.
pub enum Ask {
    Map,
    Trace(trace::Request),
    Report(report::Request),
}

/// What the page opens on, once the map is there to put it on.
enum Topic {
    Map,
    Trace(String),
    Report(report::Change),
}

/// Where functions and steps are below the map, when the code was read. Files are relative to the repository.
pub struct Below<'a> {
    index: Option<&'a Index>,
    owners: Option<Owners>,
    doc: &'a MapDocument,
    root: String,
}

impl<'a> Below<'a> {
    fn new(doc: &'a MapDocument, code: &Workspace, index: Option<&'a Index>) -> Self {
        let root = map_code::root_of(code);
        let owners = index.and_then(|index| Owners::of_map(doc, &root, index).ok());
        Self {
            index,
            owners,
            doc,
            root,
        }
    }

    /// The innermost functions lines `from` to `to` of a file fall in.
    fn functions(&self, file: &str, from: u64, to: u64) -> Vec<Function> {
        let all = self
            .index
            .and_then(|index| index.functions_in(file).ok())
            .unwrap_or_default();
        let end = |f: &Function| f.end_line.max(f.line);
        let hit: Vec<_> = all
            .into_iter()
            .filter(|f| f.line <= to && from <= end(f))
            .collect();
        hit.iter()
            .filter(|f| {
                !hit.iter().any(|g| {
                    f.line <= g.line && end(g) <= end(f) && (g.line, end(g)) != (f.line, end(f))
                })
            })
            .cloned()
            .collect()
    }

    fn function(&self, file: &str, line: u64) -> Option<Function> {
        // A decorator stands above the line its function begins at.
        (0..4).find_map(|below| self.functions(file, line + below, line + below).pop())
    }

    fn steps(&self, f: &Function) -> Vec<String> {
        self.owners.as_ref().map(|o| o.of(f)).unwrap_or_default()
    }

    /// The steps that name a whole file.
    fn whole(&self, file: &str) -> Vec<String> {
        self.named(file, true)
    }

    /// The steps that name something else in a file, up to three: the nearest on the map.
    fn near(&self, file: &str) -> Vec<String> {
        let mut near = self.named(file, false);
        near.truncate(3);
        near
    }

    fn named(&self, file: &str, whole: bool) -> Vec<String> {
        self.doc
            .nodes()
            .filter(|n| {
                n.code.iter().any(|anchor| {
                    let (named, symbol) = archmap_core::anchor_text::split_anchor(anchor);
                    symbol.trim().is_empty() == whole
                        && map_code::in_repo(&self.root, named) == file
                })
            })
            .map(|n| n.id.clone())
            .collect()
    }
}

/// A step as a person reads it: its number and title.
fn step_name(doc: &MapDocument, id: &str) -> String {
    match doc.nodes().find(|n| n.id == id) {
        Some(node) => format!("{id} {}", node.title),
        None => id.to_owned(),
    }
}

pub fn run(request: Request, repo: Option<&Path>) -> Result<(), String> {
    open_on(request, Ask::Map, repo, None)
}

pub fn run_trace(request: trace::Request, repo: Option<&Path>) -> Result<(), String> {
    let map = Request {
        path: request.path.clone(),
        flags: request.flags.clone(),
    };
    open_on(map, Ask::Trace(request), repo, None)
}

/// `known`: the map the allowed features were chosen on, when it is not in its usual place.
pub fn run_report(
    request: report::Request,
    repo: Option<&Path>,
    known: Option<&Path>,
) -> Result<(), String> {
    let map = Request {
        path: request.path.clone(),
        flags: request.flags.clone(),
    };
    open_on(map, Ask::Report(request), repo, known)
}

fn open_on(
    request: Request,
    ask: Ask,
    repo: Option<&Path>,
    known: Option<&Path>,
) -> Result<(), String> {
    let started = Instant::now();
    timings::mark("prepare");
    let flags = &request.flags;
    // Everything from here on is said in the person's language.
    let lang = i18n::system_language(flags.lang.as_deref());
    i18n::set(lang);
    if let Some(code) = flags
        .lang
        .as_deref()
        .filter(|code| i18n::language_code(code).is_none())
    {
        return Err(say("oneshot-unknown-language", &[("lang", &code)]));
    }
    let asked = request
        .path
        .clone()
        .or_else(|| repo.map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    let folder = dunce::canonicalize(&asked)
        .ok()
        .filter(|p| p.is_dir())
        .ok_or_else(|| say("oneshot-not-a-folder", &[("path", &asked.display())]))?;
    if !flags.full && too_broad(&folder, std::env::home_dir().as_deref()) {
        return Err(say("oneshot-too-broad", &[("path", &folder.display())]));
    }
    let ws = Workspace::for_source(&folder).map_err(|e| plain(&e))?;
    let place = find_place(&ws, flags.out.as_deref())?;
    let plan = |ws| match known {
        Some(map) => std::path::absolute(map)
            .map(Plan::Repository)
            .map_err(|e| e.to_string()),
        None => plan(ws, &place, flags.refresh),
    };
    let topic = match &ask {
        Ask::Map => Topic::Map,
        Ask::Trace(request) => Topic::Trace(trace::symptom(request.text.as_deref())?),
        Ask::Report(request) => {
            let change = report::Change::read(request, &ws)?;
            // A tool that was stopped every time changed nothing, and that is worth a report too.
            let stopped = || match plan(&ws) {
                Ok(Plan::Repository(map)) => blocked_only(&change, &map, &ws, &place),
                _ => false,
            };
            if change.is_empty() && (request.listed || !stopped()) {
                if flags.json {
                    println!("{}", json!({"report": null}));
                } else {
                    println!("{}", change.nothing());
                }
                return Ok(());
            }
            Topic::Report(change)
        }
    };
    let project = project_name(&ws.source);
    let plan = plan(&ws)?;
    let cancel = cancel::flag();
    // The reader is checked (its whole file hashed) while the page opens and the files are counted.
    let reader = Checking::start();
    let page = Arc::new(Page::new(place.page.clone(), &project, lang));
    let mut opened = None;
    if !flags.no_open {
        page.placeholder()?;
        opened = Some(open(&place.page));
    }
    let watcher = (!flags.no_open).then(|| Watcher::start(page.clone()));
    let stage = progress(started);
    let work = Work {
        ws: &ws,
        project: &project,
        lang,
        flags,
        asked: &asked,
        place: &place,
        page: &page,
        reader,
        say: &stage,
        topic: &topic,
        shown: Mutex::new(None),
    };
    let done = match plan {
        Plan::Repository(map) => {
            stage("repository");
            if flags.refresh {
                eprintln!("{}", say("oneshot-repo-map-not-redrawn", &[]));
            }
            work.existing(&map, false)
        }
        Plan::Kept => {
            eprintln!("{}", say("oneshot-using-kept-map", &[]));
            work.existing(&place.map, true)
        }
        Plan::Draw { backup } => work.draw(backup),
    };
    drop(watcher);
    let shown = work.shown.into_inner().unwrap_or_else(|e| e.into_inner());
    let done = match done {
        Ok(done) => done,
        Err(problem) => {
            if cancel.load(Ordering::Acquire) {
                page.stopped();
            } else {
                page.failed(&problem);
            }
            return Err(problem);
        }
    };
    let seconds = started.elapsed().as_secs_f64();
    let browser = opened.map(|opened: Opening| opened.join());
    if let Some(Ok(false)) | Some(Err(_)) = browser {
        eprintln!(
            "{}",
            say("open-no-browser", &[("path", &place.page.display())])
        );
    }
    let html = dunce::canonicalize(&place.page).map_err(|e| e.to_string())?;
    let map = dunce::canonicalize(&done.map).map_err(|e| e.to_string())?;
    if flags.json {
        let mut out = json!({
            "html": html, "map": map, "kind": done.kind.name(),
            "stages": done.stages, "steps": done.steps, "files": done.files,
            "seconds": (seconds * 100.0).round() / 100.0,
        });
        if let Some((value, _)) = &shown {
            out[topic.key()] = value.clone();
        }
        println!("{out}");
    } else {
        if let Some((_, words)) = &shown {
            println!("{words}\n");
        }
        let id = if done.kind == Kind::Overview {
            "oneshot-done-overview"
        } else {
            "oneshot-done"
        };
        println!(
            "{}",
            say(
                id,
                &[
                    ("project", &project),
                    ("stages", &done.stages),
                    ("steps", &done.steps),
                    ("files", &done.files),
                    ("seconds", &format!("{seconds:.1}")),
                    ("path", &html.display()),
                ]
            )
        );
    }
    report_timings(started);
    match (&ask, &shown) {
        (Ask::Report(request), Some((report, _))) if request.strict && report::refused(report) => {
            Err(say("viewer-report-stop", &[]))
        }
        _ => Ok(()),
    }
}

/// Whether the guard refused something since the commit the change is compared with.
fn blocked_only(change: &report::Change, map: &Path, ws: &Workspace, place: &Place) -> bool {
    let Ok(bytes) = fs::read(map) else {
        return false;
    };
    let Ok(doc) = serde_json::from_slice::<MapDocument>(&bytes) else {
        return false;
    };
    let view = super::quick::View {
        path: map,
        bytes: &bytes,
        ws,
        doc: &doc,
        activity_root: place.activity.as_deref(),
    };
    change.blocked(&view).is_some()
}

impl Topic {
    /// Its name in the page and the JSON.
    fn key(&self) -> &'static str {
        match self {
            Topic::Report(_) => "report",
            _ => "found",
        }
    }
}

/// The folder, the map and the means to read the code, for the two ways to a page.
struct Work<'a> {
    ws: &'a Workspace,
    project: &'a str,
    lang: &'static str,
    flags: &'a Flags,
    asked: &'a Path,
    place: &'a Place,
    page: &'a Page,
    /// The reader, being checked.
    reader: Checking,
    say: &'a (dyn Fn(&'static str) + Sync),
    topic: &'a Topic,
    /// What the page opens on, and how the command line says it.
    shown: Mutex<Option<(Value, String)>>,
}

impl Work<'_> {
    /// Counts the files the reader would read, unless `--full`: whether there are too many to read at once.
    fn too_large(&self) -> Result<bool, String> {
        if self.flags.full {
            return Ok(false);
        }
        (self.say)("counting");
        timings::mark("count");
        let limit = |name: &str, default: usize| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(default)
        };
        let count = evidence::count_files(
            &self.ws.repo,
            &self.ws.source,
            limit("COEVON_MAP_MOST_FILES", MOST_FILES),
            limit("COEVON_MAP_MOST_CODE", MOST_CODE),
            &cancel::flag(),
        )
        .map_err(|e| plain(&e))?;
        Ok(count.over)
    }

    /// A first map drawn from the code, or an overview of the folders when the code can't be read in detail.
    fn draw(&self, backup: bool) -> Result<Done, String> {
        if self.too_large()? {
            let example = self.asked.display().to_string();
            return self.overview(backup, Fallback::Large(example));
        }
        if let Some(problem) = self.reader.failed() {
            return self.overview(backup, Fallback::NoReader(problem));
        }
        let progress = |stage| (self.say)(stage);
        let reader = || self.reader.get();
        let drawn = first_map::build_with(
            self.ws,
            self.project,
            self.lang,
            &reader,
            cancel::flag(),
            &progress,
        );
        let (map, index) = match drawn {
            Ok(drawn) => drawn,
            // The check of the reader, done while the files were listed, failed.
            Err(_) if self.reader.failed().is_some() => {
                let problem = self.reader.failed().unwrap_or_default();
                return self.overview(backup, Fallback::NoReader(problem));
            }
            Err(e) if first_map::is_nothing_to_draw(&e) => {
                return self.overview(backup, Fallback::NoCode)
            }
            Err(e) => return Err(plain(&e)),
        };
        let kind = if map.get("overview").is_some() {
            Kind::Overview
        } else {
            Kind::Draft
        };
        self.finish(map, index, kind, backup)
    }

    fn overview(&self, backup: bool, why: Fallback) -> Result<Done, String> {
        let progress = |stage| (self.say)(stage);
        timings::mark("draft");
        let map = first_map::folder_overview(
            self.ws,
            self.project,
            self.lang,
            &cancel::flag(),
            &progress,
        )
        .map_err(|e| plain(&e))?;
        let hint = match why {
            Fallback::Large(asked) => {
                let example = largest_folder(&map)
                    .map(|dir| Path::new(&asked).join(dir).display().to_string())
                    .unwrap_or(asked);
                say("oneshot-large", &[("example", &example)])
            }
            Fallback::NoReader(problem) => say("oneshot-no-reader", &[("problem", &problem)]),
            Fallback::NoCode => say("oneshot-no-code", &[]),
        };
        eprintln!("{hint}");
        self.finish(map, None, Kind::Overview, backup)
    }

    /// Saves a map drawn now as the kept map (keeping the one that was there first, when asked), and writes its page.
    fn finish(
        &self,
        map: Value,
        index: Option<Index>,
        kind: Kind,
        backup: bool,
    ) -> Result<Done, String> {
        timings::mark("write");
        let mut bytes = serde_json::to_vec_pretty(&map).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        if backup {
            if let Some(kept) = keep_before_refresh(&self.place.map)? {
                eprintln!(
                    "{}",
                    say("oneshot-kept-backup", &[("path", &kept.display())])
                );
            }
        }
        write_atomically(&self.place.map, &bytes)?;
        mark_drawn(
            &self.place.map,
            &bytes,
            &self.ws.repo,
            self.place.activity.as_deref(),
        );
        let doc = MapDocument::deserialize(&map).map_err(|e| e.to_string())?;
        let files = map["overview"]["files"]
            .as_u64()
            .or_else(|| map["draft"]["coverage"]["files"].as_u64())
            .unwrap_or_default() as usize;
        let bound = Bound {
            ws: self.ws,
            bytes: &bytes,
            code: index.as_ref().map_or(Code::Unread, Code::Index),
            checked: true,
            rebind_root: false,
        };
        // Drawing checked at its end that the code did not change while it was read; the page adds nothing from the
        // code but the functions and calls already read.
        let page = self.page_of(&self.place.map, &doc, map, &bound, index.as_ref(), self.ws)?;
        self.put(page)?;
        Ok(Done {
            kind,
            map: self.place.map.clone(),
            stages: doc.stages.len(),
            steps: doc.nodes().count(),
            files,
        })
    }

    /// The map that was there, with the functions read now. Its code is the folder's: a kept map is bound to the
    /// folder mapped, and so is a repository's own map that names the checkout it was drawn in (another clone, or one
    /// gone: its root is read in this checkout). The code is read only inside the folder's checkout.
    fn existing(&self, map: &Path, kept: bool) -> Result<Done, String> {
        let unreadable = |e: &dyn std::fmt::Display| {
            say(
                "oneshot-map-unreadable",
                &[("path", &map.display()), ("problem", e)],
            )
        };
        let bytes = fs::read(map).map_err(|e| unreadable(&e))?;
        let raw: Value = serde_json::from_slice(&bytes).map_err(|e| unreadable(&e))?;
        let doc = MapDocument::deserialize(&raw).map_err(|e| unreadable(&e))?;
        let names_checkout = doc.extra.get("repo").and_then(Value::as_str).is_some();
        let requested = (kept || names_checkout).then_some(self.ws.repo.as_path());
        let bound = Workspace::bind(map, &doc, requested)
            .ok()
            .filter(|ws| inside(&ws.source, &self.ws.repo))
            .and_then(|ws| {
                Workspace::for_source(&ws.source)
                    .ok()
                    .map(|code| (ws, code))
            });
        let Some((ws, code)) = bound else {
            return self.unbound(map, &doc, raw, &bytes);
        };
        let unread = |problem: &str| {
            eprintln!(
                "{}",
                say("build-drill-unavailable", &[("problem", &problem)])
            )
        };
        let mut index = None;
        if self.too_large()? {
            eprintln!("{}", say("oneshot-large-no-drill", &[]));
        } else if let Some(problem) = self.reader.failed() {
            unread(&problem);
        } else {
            let progress = |stage| (self.say)(stage);
            let reader = || self.reader.get();
            // Read once; whether the code changed meanwhile is checked once the page is made from it.
            let read = Index::read_once(&reader, &code, cancel::flag(), &progress, None).and_then(
                |index| {
                    progress("relating");
                    timings::mark("relate");
                    index.warm()?;
                    Ok(index)
                },
            );
            match read {
                Ok(read) => index = Some(read),
                Err(e) if e == "CANCELLED" => return Err(plain(&e)),
                Err(e) => unread(&self.reader.failed().unwrap_or_else(|| plain(&e))),
            }
        }
        // The anchors are checked against the functions read (for a map in a package folder of the checkout too).
        let bound = Bound {
            ws: &ws,
            bytes: &bytes,
            code: index.as_ref().map_or(Code::Unread, Code::Index),
            checked: false,
            rebind_root: requested.is_some(),
        };
        let mut page = self.page_of(map, &doc, raw, &bound, index.as_ref(), &code)?;
        let changed = match &index {
            None => None,
            Some(read) => {
                timings::mark("check");
                match read.ensure_fresh() {
                    Ok(()) => None,
                    Err(e) if e == "CANCELLED" => return Err(plain(&e)),
                    Err(e) => Some(e),
                }
            }
        };
        if let Some(e) = changed {
            // The code changed while it was read: the page goes no further than the steps.
            unread(&plain(&e));
            index = None;
            let bound = Bound {
                ws: &ws,
                bytes: &bytes,
                code: Code::Unread,
                checked: false,
                rebind_root: requested.is_some(),
            };
            let raw = serde_json::from_slice(&bytes).map_err(|e| unreadable(&e))?;
            page = self.page_of(map, &doc, raw, &bound, None, &code)?;
        }
        self.put(page)?;
        let files = match &index {
            Some(index) => index
                .files()
                .filter(|f| archmap_infra::facts::is_source_file(f))
                .count(),
            None => named_files(&doc),
        };
        Ok(Done {
            kind: Kind::Existing,
            map: map.to_path_buf(),
            stages: doc.stages.len(),
            steps: doc.nodes().count(),
            files,
        })
    }

    /// The page of a map whose code is not in the folder's checkout (its root is missing there, or lies outside it):
    /// the map as it is, without functions. Nothing is checked, as there is no code of its to check it against.
    fn unbound(
        &self,
        map: &Path,
        doc: &MapDocument,
        raw: Value,
        bytes: &[u8],
    ) -> Result<Done, String> {
        let root = doc.extra.get("root").and_then(Value::as_str).unwrap_or(".");
        eprintln!(
            "{}",
            say(
                "oneshot-map-code-elsewhere",
                &[("root", &root), ("folder", &self.ws.source.display())]
            )
        );
        let bound = Bound {
            ws: self.ws,
            bytes,
            code: Code::Unread,
            checked: true,
            rebind_root: false,
        };
        let page = self.page_of(map, doc, raw, &bound, None, self.ws)?;
        self.put(page)?;
        Ok(Done {
            kind: Kind::Existing,
            map: map.to_path_buf(),
            stages: doc.stages.len(),
            steps: doc.nodes().count(),
            files: named_files(doc),
        })
    }

    /// The page of a map: with the functions and calls when the code was read (`index`, of the code `code`), and where
    /// an existing map and the code no longer match.
    fn page_of(
        &self,
        path: &Path,
        doc: &MapDocument,
        raw: Value,
        bound: &Bound,
        index: Option<&Index>,
        code: &Workspace,
    ) -> Result<Made, String> {
        let mut drill = None;
        if let Some(index) = index {
            timings::mark("drill export");
            let made = index.definitions().and_then(|defs| {
                let pairs = index.call_pairs()?;
                offline_drill(
                    doc,
                    &map_code::root_of(code),
                    &defs,
                    &pairs,
                    index,
                    &DrillBudget::default(),
                )
            });
            match made {
                Ok(made) => drill = Some(made),
                Err(e) if e == "CANCELLED" => return Err(plain(&e)),
                Err(e) => eprintln!(
                    "{}",
                    say("build-drill-unavailable", &[("problem", &plain(&e))])
                ),
            }
        }
        let topic = self.topic_of(path, doc, bound, index, code)?;
        (self.say)("page");
        timings::mark("render");
        let mut problems = Vec::new();
        let html = publishing::html_page(path, doc, raw, bound, false, self.lang, |page| {
            problems = page["problems"]
                .as_array()
                .map(|p| {
                    p.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            if let Some(drill) = drill {
                page["drill"] = drill;
            }
            if let Some(topic) = topic {
                page[self.topic.key()] = topic;
            }
            Ok(())
        })
        .map_err(|e| plain(&e))?;
        Ok(Made { html, problems })
    }

    /// What the page opens on, put on the map.
    fn topic_of(
        &self,
        path: &Path,
        doc: &MapDocument,
        bound: &Bound,
        index: Option<&Index>,
        code: &Workspace,
    ) -> Result<Option<Value>, String> {
        let below = Below::new(doc, code, index);
        let (value, words) = match self.topic {
            Topic::Map => return Ok(None),
            Topic::Trace(text) => {
                timings::mark("trace");
                let found = trace::find(doc, code, self.project, text, &below)?;
                let words = trace::told(&found, doc);
                (found, words)
            }
            Topic::Report(change) => {
                timings::mark("report");
                let view = super::quick::View {
                    path,
                    bytes: bound.bytes,
                    ws: code,
                    doc,
                    activity_root: self.place.activity.as_deref(),
                };
                let report = report::write(change, &view, self.project, index, &below)?;
                let words = report["brief"].as_str().unwrap_or_default().to_owned();
                (report, words)
            }
        };
        *self.shown.lock().unwrap_or_else(|e| e.into_inner()) = Some((value.clone(), words));
        Ok(Some(value))
    }

    /// Says briefly where the map and the code don't match, and puts the page over the placeholder.
    fn put(&self, page: Made) -> Result<(), String> {
        let problems = page.problems;
        if !problems.is_empty() {
            eprintln!("{}", say("oneshot-problems", &[("count", &problems.len())]));
            for problem in problems.iter().take(PROBLEMS_SAID) {
                eprintln!("  {}", plain_problem(problem));
            }
            if problems.len() > PROBLEMS_SAID {
                eprintln!(
                    "  {}",
                    say(
                        "oneshot-problems-more",
                        &[("count", &(problems.len() - PROBLEMS_SAID))]
                    )
                );
            }
        }
        timings::mark("write");
        if !self.page.finish(&page.html)? {
            // Stopped meanwhile: the page says so, and the program ends as stopped.
            return Err(plain("CANCELLED"));
        }
        Ok(())
    }
}

/// A page made, and where its map and the code don't match.
struct Made {
    html: String,
    problems: Vec<String>,
}

/// Why a folder overview is drawn instead of a first map.
enum Fallback {
    /// Too many files to read at once; the folder as it was named, for the example.
    Large(String),
    NoReader(String),
    NoCode,
}

/// The installed code reader, checked (its whole file hashed) on a thread of its own from the start, so the page opens
/// and the files are counted and listed meanwhile; asked for when the code is about to be read.
struct Checking {
    thread: Mutex<Option<JoinHandle<Result<Reader, String>>>>,
    done: std::sync::OnceLock<Result<Reader, String>>,
}

impl Checking {
    fn start() -> Self {
        let binary = Index::installed();
        let checking = Self {
            thread: Mutex::new(None),
            done: std::sync::OnceLock::new(),
        };
        if !binary.is_file() {
            // Nothing to check: what is missing is said at once (no hashing).
            let _ = checking.done.set(Reader::check(&binary));
            return checking;
        }
        *checking.thread.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(std::thread::spawn(move || {
                let start = Instant::now();
                let checked = Reader::check(&binary);
                timings::record("reader check", start.elapsed());
                checked
            }));
        checking
    }

    /// The checked reader, waiting for the check if it is still under way.
    fn get(&self) -> Result<Reader, String> {
        self.done
            .get_or_init(|| {
                let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take();
                timings::mark("reader wait");
                let checked = match thread.map(JoinHandle::join) {
                    Some(Ok(checked)) => checked,
                    _ => Err("ENGINE_UNAVAILABLE".into()),
                };
                timings::mark("index");
                checked
            })
            .clone()
    }

    /// What is wrong with the reader in the person's words, once the check has failed.
    fn failed(&self) -> Option<String> {
        match self.done.get() {
            Some(Err(e)) => Some(Reader::problem(e)),
            _ => None,
        }
    }
}

/// A failure in the person's words: what the code reader and the checks say is put plainly, and words already meant for
/// a person are kept.
fn plain(error: &str) -> String {
    plain_failure(error).unwrap_or_else(|| say("code-facts-code-couldn-t-be", &[]))
}

/// A line of where the map and the code don't match (`A1 · unverified · <why>`), with a reason that is the code
/// reader's code said in plain words; any other reason is kept as the check said it.
fn plain_problem(line: &str) -> String {
    let (head, reason) = match line.rsplit_once(" · ") {
        Some((head, reason)) => (Some(head), reason),
        None => (None, line),
    };
    match plain_failure(reason) {
        Some(words) if words != reason => match head {
            Some(head) => format!("{head} · {words}"),
            None => words,
        },
        _ => line.to_owned(),
    }
}

/// The home folder, a folder above it, or the root of a file system or drive: far more than one project.
fn too_broad(folder: &Path, home: Option<&Path>) -> bool {
    folder.parent().is_none()
        || home
            .and_then(|home| dunce::canonicalize(home).ok())
            .is_some_and(|home| home.starts_with(folder))
}

fn project_name(source: &Path) -> String {
    source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| source.display().to_string())
}

/// Where the map and its page go: `--out`, or the place Coevon keeps the folder's map; outside the repository either way.
fn find_place(ws: &Workspace, out: Option<&Path>) -> Result<Place, String> {
    let map = match out {
        Some(dir) => {
            if dir.exists() && !dir.is_dir() {
                return Err(say("oneshot-out-not-folder", &[("path", &dir.display())]));
            }
            // Where it really is: the part of it that exists is resolved.
            let dir = publishing::within_task(dir)?;
            if inside(&dir, &ws.repo) {
                return Err(say("oneshot-out-in-repo", &[("path", &dir.display())]));
            }
            dir.join("arch-map.json")
        }
        None => outside_repository(kept_place(ws)?, ws)?,
    };
    Ok(Place {
        page: map.with_extension("html"),
        map,
        activity: None,
    })
}

/// A kept map's place, unless it is in the repository (or the repository in it): `COEVON_MAPS` can name any folder.
fn outside_repository(map: PathBuf, ws: &Workspace) -> Result<PathBuf, String> {
    let folder = map.parent().unwrap_or(&map);
    if inside(folder, &ws.repo) || inside(&ws.repo, folder) {
        return Err(say("oneshot-place-in-repo", &[("path", &folder.display())]));
    }
    Ok(map)
}

fn kept_place(ws: &Workspace) -> Result<PathBuf, String> {
    #[cfg(not(windows))]
    let settings = kept::try_settings_path()?;
    #[cfg(windows)]
    let settings = kept::settings_path();
    kept::kept_map(&ws.source, &settings).ok_or_else(|| {
        #[cfg(not(windows))]
        let problem = archmap_infra::paths::maps_location()
            .err()
            .unwrap_or_default();
        #[cfg(windows)]
        let problem = String::new();
        say("oneshot-no-place", &[("problem", &problem)])
    })
}

/// How the folder's map is had: the repository's own, the kept one, or drawn now. A kept map that can't be read is
/// drawn over only when `refresh` asks for it.
fn plan(ws: &Workspace, place: &Place, refresh: bool) -> Result<Plan, String> {
    let own = ws.source.join("docs/arch-map.json");
    if own.is_file() {
        return Ok(Plan::Repository(own));
    }
    match kept_state(&place.map, &ws.repo, place.activity.as_deref()) {
        Kept::Missing | Kept::Untouched => Ok(Plan::Draw { backup: false }),
        Kept::Worked if refresh => Ok(Plan::Draw { backup: true }),
        Kept::Worked => Ok(Plan::Kept),
        Kept::Unreadable if refresh => Ok(Plan::Draw { backup: true }),
        Kept::Unreadable => Err(say(
            "oneshot-kept-unreadable",
            &[("path", &place.map.display())],
        )),
    }
}

/// Whether the map at `map` may be drawn over. A first map this command drew is marked (the digest of what it wrote,
/// beside it); one that is still exactly that, with no agent's report or update about it since, is a draft nobody has
/// touched. A map with no steps is drawn over too, as the window does. Any other map may hold what a person or an
/// agent added (records, reviews, an agent's update taken in, anchors) and is kept: the window opens a kept map with
/// steps as it is. `activity`: the folder of the activity journals (`None`: the usual one).
fn kept_state(map: &Path, repo: &Path, activity: Option<&Path>) -> Kept {
    let bytes = match fs::read(map) {
        Ok(bytes) => bytes,
        Err(_) if fs::symlink_metadata(map).is_err() => return Kept::Missing,
        Err(_) => return Kept::Unreadable,
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return Kept::Unreadable;
    };
    let has_steps = value["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|s| s["nodes"].as_array().is_some_and(|n| !n.is_empty()));
    if !has_steps {
        return Kept::Untouched;
    }
    match drawn_mark(map) {
        Some(mark)
            if mark.digest == evidence::digest(&bytes)
                && !worked_on_beside(map, repo, activity, &mark) =>
        {
            Kept::Untouched
        }
        _ => Kept::Worked,
    }
}

/// What agents leave about a map outside it, since it was drawn: an update handed in beside it, or reports in its
/// activity journal (claims, progress, questions, proposals, evidence) that name its steps. What was there when it was
/// drawn is about the map before it.
fn worked_on_beside(map: &Path, repo: &Path, activity: Option<&Path>, mark: &Mark) -> bool {
    let update = map_update::proposal_path(map);
    if update.exists() {
        let handed_in = fs::read(&update).ok().map(|b| evidence::digest(&b));
        if handed_in.is_none() || handed_in != mark.update {
            return true;
        }
    }
    match Journal::open(map, repo, activity) {
        // A journal that can't be read may hold reports: the map is kept.
        Ok(journal) => journal
            .events(mark.journal)
            .map_or(true, |events| !events.is_empty()),
        Err(_) => false,
    }
}

/// The mark beside a map this command drew: `.arch-map.drawn` for `arch-map.json`.
fn mark_path(map: &Path) -> PathBuf {
    let stem = map
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    map.with_file_name(format!(".{stem}.drawn"))
}

/// What the mark says: the digest of the map drawn, the last report in its journal then (0: none) and the digest of an
/// update lying beside it then.
#[derive(Debug, PartialEq, Eq)]
struct Mark {
    digest: String,
    journal: i64,
    update: Option<String>,
}

fn drawn_mark(map: &Path) -> Option<Mark> {
    let text = fs::read_to_string(mark_path(map)).ok()?;
    let mark = serde_json::from_str::<Value>(&text).ok()?;
    Some(Mark {
        digest: mark["digest"].as_str()?.to_owned(),
        journal: mark["journal"].as_i64().unwrap_or(0),
        update: mark["update"].as_str().map(str::to_owned),
    })
}

/// Marks a map as drawn by this command just now, with what lay beside it already. A mark that can't be written only
/// means the map is kept next time; a journal that can't be read, that each report in it counts as work.
fn mark_drawn(map: &Path, bytes: &[u8], repo: &Path, activity: Option<&Path>) {
    let journal = Journal::open(map, repo, activity)
        .and_then(|journal| journal.events(0))
        .ok()
        .and_then(|events| events.last().and_then(|e| e["seq"].as_i64()))
        .unwrap_or(0);
    let update = fs::read(map_update::proposal_path(map))
        .ok()
        .map(|b| evidence::digest(&b));
    let mark = json!({"digest": evidence::digest(bytes), "journal": journal, "update": update});
    let _ = write_atomically(&mark_path(map), mark.to_string().as_bytes());
}

/// Copies the map at `map` to `<name>.json.before-refresh-<UTC time>` beside it, before it is drawn over.
fn keep_before_refresh(map: &Path) -> Result<Option<PathBuf>, String> {
    if !map.is_file() {
        return Ok(None);
    }
    let name = map
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ");
    let mut copy = map.with_file_name(format!("{name}.before-refresh-{stamp}"));
    let mut n = 2;
    while fs::symlink_metadata(&copy).is_ok() {
        copy = map.with_file_name(format!("{name}.before-refresh-{stamp}-{n}"));
        n += 1;
    }
    fs::copy(map, &copy).map_err(|e| e.to_string())?;
    Ok(Some(copy))
}

/// Files the map's code locations name, when the code was not read.
fn named_files(doc: &MapDocument) -> usize {
    let files: std::collections::BTreeSet<&str> = doc
        .nodes()
        .flat_map(|n| n.code.iter())
        .chain(doc.modules.iter().flat_map(|m| m.code.iter()))
        .map(|c| archmap_core::anchor_text::split_anchor(c).0)
        .filter(|f| !f.is_empty())
        .collect();
    files.len()
}

/// The top-level folder of an overview with the most files, to suggest drawing it alone.
fn largest_folder(map: &Value) -> Option<String> {
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    for (dir, files) in map["overview"]["tree"].as_object()? {
        if dir != "." {
            let top = dir.split('/').next().unwrap_or(dir);
            *counts.entry(top).or_default() += files.as_array().map_or(0, Vec::len);
        }
    }
    counts
        .into_iter()
        .max_by_key(|(dir, files)| (*files, std::cmp::Reverse(*dir)))
        .map(|(dir, _)| dir.to_owned())
}

/// Writes by way of a file beside it, renamed over it, so a browser reloading the page never reads half of one.
pub(crate) fn write_atomically(path: &Path, data: &[u8]) -> Result<(), String> {
    let dir = path.parent().ok_or("no folder")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    file.write_all(data)
        .and_then(|()| file.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    // A browser reading the old page can hold it open for a moment on Windows.
    let mut tries = 0;
    loop {
        match file.persist(path) {
            Ok(_) => return Ok(()),
            Err(e) if tries < 20 && cfg!(windows) => {
                tries += 1;
                file = e.file;
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(e.error.to_string()),
        }
    }
}

/// Says on stderr what the work is doing, as the first map does: `[m:ss] words`.
fn progress(started: Instant) -> impl Fn(&'static str) + Sync {
    let last = Mutex::new("");
    move |stage: &'static str| {
        let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
        // Listing the files right after counting them is the same step to a person.
        if stage == *last || (stage == "listing" && *last == "counting") {
            return;
        }
        *last = stage;
        let id = match stage {
            "counting" => "oneshot-stage-counting",
            "page" => "oneshot-stage-page",
            "repository" => "oneshot-using-repo-map",
            other => return say_stage(started, &format!("entry-stage-{other}")),
        };
        say_stage(started, id)
    }
}

fn say_stage(started: Instant, id: &str) {
    let elapsed = started.elapsed().as_secs();
    eprintln!("[{}:{:02}] {}", elapsed / 60, elapsed % 60, say(id, &[]));
}

/// The time each phase took, on stderr, when `COEVON_TIMINGS=1`.
fn report_timings(started: Instant) {
    let spent = timings::taken();
    if spent.is_empty() {
        return;
    }
    eprintln!("coevon timings (seconds):");
    for s in spent {
        let beside = if s.beside { "  (alongside)" } else { "" };
        eprintln!("  {:<14}{:>7.3}{beside}", s.phase, s.took.as_secs_f64());
    }
    eprintln!("  {:<14}{:>7.3}", "total", started.elapsed().as_secs_f64());
}

/// Opening the page: the browser is asked on a thread of its own (an opener can take a moment to say whether it
/// started), so the drawing goes on meanwhile.
struct Opening(JoinHandle<Result<bool, String>>);

impl Opening {
    fn join(self) -> Result<bool, String> {
        self.0.join().unwrap_or(Ok(false))
    }
}

fn open(page: &Path) -> Opening {
    let page = page.to_path_buf();
    Opening(std::thread::spawn(move || {
        let start = Instant::now();
        let Ok(url) = url::Url::from_file_path(&page) else {
            return Ok(false);
        };
        let opened = super::browser::open_in_browser(url.as_str());
        timings::record("open", start.elapsed());
        opened
    }))
}

/// The page at its place: first a note that the map is being drawn, which reloads itself every second, then the map
/// (which doesn't), or a note that drawing failed or stopped. Whatever replaces the note first is the last word.
struct Page {
    path: PathBuf,
    project: String,
    lang: &'static str,
    /// `None` until the note is written; `Some(true)` once the page has its last word.
    state: Mutex<Option<bool>>,
}

impl Page {
    fn new(path: PathBuf, project: &str, lang: &'static str) -> Self {
        Self {
            path,
            project: project.to_owned(),
            lang,
            state: Mutex::new(None),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, Option<bool>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn placeholder(&self) -> Result<(), String> {
        let mut state = self.state();
        let title = i18n::tr_in(
            self.lang,
            "oneshot-page-drawing",
            &[("project", self.project.as_str().into())],
        );
        let note = i18n::tr_in(self.lang, "oneshot-page-drawing-note", &[]);
        write_atomically(
            &self.path,
            note_page(self.lang, &title, &note, true).as_bytes(),
        )?;
        *state = Some(false);
        Ok(())
    }

    /// Puts the map in place; false when the page already said that drawing stopped.
    fn finish(&self, html: &str) -> Result<bool, String> {
        let mut state = self.state();
        if *state == Some(true) {
            return Ok(false);
        }
        write_atomically(&self.path, html.as_bytes())?;
        *state = Some(true);
        Ok(true)
    }

    /// Replaces the note, if it is still there, with one that drawing stopped.
    fn stopped(&self) {
        let title = i18n::tr_in(
            self.lang,
            "oneshot-page-stopped",
            &[("project", self.project.as_str().into())],
        );
        let note = i18n::tr_in(self.lang, "oneshot-page-stopped-note", &[]);
        self.last_note(&title, &note);
    }

    /// Replaces the note, if it is still there, with what went wrong.
    fn failed(&self, problem: &str) {
        let title = i18n::tr_in(
            self.lang,
            "oneshot-page-failed",
            &[("project", self.project.as_str().into())],
        );
        self.last_note(&title, problem);
    }

    fn last_note(&self, title: &str, note: &str) {
        let mut state = self.state();
        if *state == Some(false) {
            let _ = write_atomically(
                &self.path,
                note_page(self.lang, title, note, false).as_bytes(),
            );
            *state = Some(true);
        }
    }
}

/// A small page of its own (no script, nothing fetched): a title and a line, reloading itself every second while the
/// map is drawn.
fn note_page(lang: &str, title: &str, note: &str, reload: bool) -> String {
    let refresh = if reload {
        "<meta http-equiv=\"refresh\" content=\"1\">"
    } else {
        ""
    };
    let busy = if reload { " class=\"busy\"" } else { "" };
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\" dir=\"{dir}\"><head><meta charset=\"utf-8\">{refresh}\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{title}</title><style>\
body{{margin:0;font:16px/1.5 system-ui,-apple-system,\"Segoe UI\",sans-serif;color:#1d1d1f;background:#fbfbfd}}\
main{{max-width:36rem;margin:18vh auto;padding:0 1.5rem}}h1{{font-size:1.5rem;font-weight:600;margin:0 0 .5rem}}\
p{{margin:0;color:#6e6e73;white-space:pre-wrap}}.busy h1::after{{content:\"\";display:inline-block;width:.8em;height:.8em;\
margin-inline-start:.5em;border:2px solid #c7c7cc;border-top-color:#0071e3;border-radius:50%;animation:s 1s linear infinite}}\
@keyframes s{{to{{transform:rotate(360deg)}}}}@media(prefers-color-scheme:dark){{body{{color:#f5f5f7;background:#000}}p{{color:#a1a1a6}}}}\
</style></head><body><main{busy}><h1>{title}</h1><p>{note}</p></main></body></html>\n",
        dir = i18n::direction(lang),
        title = escape(title),
        note = escape(note),
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The page waiting for its map, for whatever stops the program meanwhile (Ctrl-C) to say so on it.
static WAITING: Mutex<Option<Arc<Page>>> = Mutex::new(None);

fn waiting() -> std::sync::MutexGuard<'static, Option<Arc<Page>>> {
    WAITING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Says on the page that drawing stopped, when the program is asked to stop before the map is ready: on macOS and Linux
/// when the cancel flag goes up (Ctrl-C, see `interrupt`), on Windows from the console's Ctrl-C handler, just before the
/// program ends.
struct Watcher {
    done: Option<std::sync::mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Watcher {
    fn start(page: Arc<Page>) -> Self {
        *waiting() = Some(page);
        #[cfg(windows)]
        stop_handler::install();
        let (done, finished) = std::sync::mpsc::channel::<()>();
        let thread = std::thread::spawn(move || loop {
            match finished.recv_timeout(Duration::from_millis(50)) {
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if cancel::requested() {
                        on_stop();
                        return;
                    }
                }
                _ => return,
            }
        });
        Self {
            done: Some(done),
            thread: Some(thread),
        }
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        waiting().take();
        drop(self.done.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn on_stop() {
    let page = waiting().take();
    if let Some(page) = page {
        page.stopped();
    }
}

#[cfg(windows)]
mod stop_handler {
    use windows::{core::BOOL, Win32::System::Console::SetConsoleCtrlHandler};

    /// Ctrl-C or closing the console: the page says drawing stopped; then the console's own handling ends the program
    /// (the code reader goes with it, in its job object).
    unsafe extern "system" fn on_console(_: u32) -> BOOL {
        super::on_stop();
        BOOL(0)
    }

    pub(super) fn install() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        // SAFETY: the handler only writes the waiting page, from the thread the console starts for it.
        ONCE.call_once(|| unsafe {
            let _ = SetConsoleCtrlHandler(Some(on_console), true);
        });
    }
}

#[cfg(test)]
mod tests;
