//! The first map of a repository, made from code facts alone: no model, no network, and nothing written into the
//! repository. The code index gives the functions and the calls between them; the scanner gives entry points, execution
//! contexts, hand-offs and interfaces; the project's configuration gives more interfaces. From these the repository is cut
//! into a few stages by folder, the stages are put in the order the calls take from the entry point, and each stage gets a
//! few steps named after real functions. Names are the code's own and descriptions say only facts: better words are an
//! agent's job, reviewed by the person. Every code location is checked the way the map check does, so a first map always
//! passes the check.
//!
//! How it is put together, one responsibility to a module:
//! - `input`: what a first map is made of, the contract between reading the repository and composing the map;
//! - `facts`: reading that from the repository, through the code index, the scanner and the project's configuration;
//! - `aside`: what is not the program's own code (tests, examples, other people's code, generated code, build scripts);
//! - `code`: the functions that can become steps, the calls between them and what the scanner recognised on them;
//! - `parts`: cutting the repository into stages by folder;
//! - `order`: putting the stages in the order the calls take from the entry point;
//! - `steps`: picking each stage's steps by what their calls reach;
//! - `names`: how stages, steps and interfaces are named;
//! - `between`: interfaces on the steps that use them, and hand-offs between stages;
//! - `coverage`: how much of the code the steps reach, and what was left out;
//! - `settle`: checking every code location the way the map check does, and taking out what it refuses.
mod aside;
mod between;
mod code;
mod coverage;
mod facts;
mod input;
mod kernel_tree;
mod names;
mod order;
mod parts;
pub(crate) mod registrations;
mod settle;
mod steps;
mod words;
use words::Words;
pub use words::{is_nothing_to_draw, is_own_reason, nothing_to_draw, reviewed};

pub use aside::{named_test, set_aside, TestLocations};
pub use input::{At, Found, Handoff, Input, Registration, RegistrationSite};
pub use names::short;

pub const DEFAULT_LANGUAGE: &str = "en";

pub fn map_language(lang: Option<&str>) -> Result<&'static str, String> {
    match lang {
        None => Ok(DEFAULT_LANGUAGE),
        Some(code) => crate::i18n::language_code(code)
            .ok_or_else(|| crate::i18n::say("oneshot-unknown-language", &[("lang", &code)])),
    }
}

use crate::{
    facts::{Index, Reader},
    Workspace,
};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    path::Path,
    sync::{atomic::AtomicBool, Arc},
};

/// A first map has at least this many stages when the code allows it, and at most this many.
pub const MIN_STAGES: usize = 3;
pub const MAX_STAGES: usize = 12;
/// Steps in a stage, and code locations in a step, at most.
pub const MAX_STEPS: usize = 9;
pub const MAX_CODE: usize = 9;

/// Builds the map from the facts. `valid` says whether a code location passes the map check; only those go on the map.
pub fn compose(input: &Input, lang: &str, valid: &mut dyn FnMut(&str) -> bool) -> Value {
    let (mut map, code, assigned) = layout(input, lang, valid);
    coverage::attach(&mut map, &code, assigned);
    map
}

fn layout<'a>(
    input: &'a Input,
    lang: &str,
    valid: &mut dyn FnMut(&str) -> bool,
) -> (Value, code::Code<'a>, Vec<Option<String>>) {
    let words = Words::new(lang);
    let mut code = code::Code::new(input);
    code.start = code.select_start(valid);
    let parts = parts::Parts::new(&code, &input.project, &words);
    let order = order::Order::new(&code, &parts);

    let mut taken = steps::Taken::new(code.len());
    let mut stages = Vec::new();
    let mut stage_parts = Vec::new();
    let mut lanes_used: BTreeSet<&str> = BTreeSet::new();
    let letters: Vec<char> = ('A'..='Z').collect();
    for (rank, &p) in order.stages.iter().enumerate() {
        let sid = letters[stages.len()].to_string();
        let Some(stage) = steps::stage(&code, &parts, p, &sid, &mut taken, valid, &words) else {
            continue;
        };
        lanes_used.insert(stage.lane);
        let mut json = json!({
            "id": sid, "name": parts.names[p], "lane": stage.lane, "main": order.main.contains(&p) && rank < order.main.len(),
            "nodes": stage.nodes,
        });
        if let Some(wheres) = parts.where_of(p, &words) {
            json["where"] = wheres.into();
        }
        stages.push(json);
        stage_parts.push(p);
    }

    steps::include_missing_files(
        &code,
        &parts,
        &stage_parts,
        &mut stages,
        &mut taken,
        valid,
        &words,
    );
    steps::remember_definitions(&code, &taken, &mut stages);
    let between = between::Between::new(input, &code, &taken, &words);
    names::distinct_titles(&mut stages, &words);
    between.attach(&mut stages, &words);
    let steps: usize = stages
        .iter()
        .map(|s| s["nodes"].as_array().map_or(0, Vec::len))
        .sum();
    let mut map = json!({
        "schema": 2, "project": input.project, "repo": input.repo, "root": ".",
        "summary": words.summary(stages.len(), steps),
        "version": words.say("first-map-version", &[]),
        "lanes": code::lanes(&lanes_used, &words), "stages": stages, "modules": between.modules, "links": between.links, "history": [],
        "draft": {
            "by": "code",
            "unreviewed": [],
        },
    });
    let ids: Vec<Value> = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| s["id"].clone())
        .collect();
    map["draft"]["unreviewed"] = ids.into();
    if let Some(first) = map["stages"][0]["nodes"][0]["id"]
        .as_str()
        .map(str::to_owned)
    {
        map["start"] = first.into();
    }
    (map, code, taken.assigned)
}

/// The first map from facts already read: the index, and the repository on disk for the scanner and the check.
pub fn from_index(
    repo: &Path,
    project: &str,
    lang: &str,
    index: &Index,
    progress: &(dyn Fn(&'static str) + Sync),
) -> Result<Value, String> {
    from_index_scanned(repo, project, lang, index, progress, None)
}

fn from_index_scanned(
    repo: &Path,
    project: &str,
    lang: &str,
    index: &Index,
    progress: &(dyn Fn(&'static str) + Sync),
    scan: Option<facts::Scanned>,
) -> Result<Value, String> {
    let snapshot = index.snapshot();
    let checkout = Path::new(&snapshot.repo_path);
    let source = checkout.join(&snapshot.root);
    let requested = dunce::canonicalize(repo).map_err(|e| e.to_string())?;
    if requested != source && requested != checkout {
        return Err("WORKSPACE_MISMATCH: index belongs to a different source".into());
    }
    let input = facts::read_scanned(&source, project, index, scan)?;
    progress("drafting");
    crate::timings::mark("draft");
    let mut valid = settle::validator(&source)?;
    let (mut map, code, assigned) = layout(&input, lang, &mut valid);
    map["root"] = snapshot.root.clone().into();
    if map["stages"].as_array().is_none_or(Vec::is_empty) {
        index.ensure_fresh()?;
        return Err(nothing_to_draw(lang));
    }
    progress("checking");
    crate::timings::mark("check");
    let mut map = settle::settle(map, checkout, &source, &Words::new(lang))?;
    coverage::attach(&mut map, &code, assigned);
    // Fluent resources belong to diagnostics, never to the denominator of
    // function coverage. Keep only files in this exact source snapshot.
    let mut evidence = input.source_files;
    evidence.extend(
        index
            .files()
            .filter(|f| f.ends_with(".ftl"))
            .map(|f| crate::map_code::in_map(&snapshot.root, f))
            .filter(|f| aside::why(f, &input.others).is_none()),
    );
    crate::guide::remember(&mut map, &evidence, &source, checkout);
    // Files the code reader crashed on were left out; the draft names them.
    let unreadable = index.unreadable();
    if !unreadable.is_empty() {
        map["draft"]["coverage"]["unreadable"] = unreadable
            .iter()
            .map(|f| crate::map_code::in_map(&snapshot.root, f))
            .collect();
    }
    // Scanning and validating anchors read the live files after the graph was built.
    index.ensure_fresh()?;
    Ok(map)
}

/// The first map of a repository: reads its code (the slow part: seconds, minutes on a project with large libraries),
/// then composes and checks the map. Says what it is doing as it goes (see `Index::refresh_reporting`), then
/// `relating` (functions and calls), `drafting` and `checking`.
pub fn build(
    repo: &Path,
    project: &str,
    lang: &str,
    cancel: Arc<AtomicBool>,
    progress: &(dyn Fn(&'static str) + Sync),
) -> Result<(Value, Option<Index>), String> {
    let ws = Workspace::for_source(repo)?;
    build_in(&ws, project, lang, cancel, progress)
}

/// Draw an already bound map without rediscovering or changing its source scope.
pub fn build_in(
    ws: &Workspace,
    project: &str,
    lang: &str,
    cancel: Arc<AtomicBool>,
    progress: &(dyn Fn(&'static str) + Sync),
) -> Result<(Value, Option<Index>), String> {
    if let Some(map) = kernel_tree::overview(ws, project, lang, &cancel, progress)? {
        return Ok((map, None));
    }
    let index = Index::refresh_reporting(&Index::installed(), ws, None, cancel, progress)?;
    drawn(ws, project, lang, index, progress, None)
}

/// `build_in` for a command that reads the code once (see `Index::read_once`): `reader` gives the code reader checked
/// (see `Reader`) on another thread while the files are listed; the scanner runs while the reader reads; and the code
/// is checked to be unchanged when the map is done rather than after each part of the reading. The map is the same.
pub fn build_with(
    ws: &Workspace,
    project: &str,
    lang: &str,
    reader: &(dyn Fn() -> Result<Reader, String> + Sync),
    cancel: Arc<AtomicBool>,
    progress: &(dyn Fn(&'static str) + Sync),
) -> Result<(Value, Option<Index>), String> {
    if let Some(map) = kernel_tree::overview(ws, project, lang, &cancel, progress)? {
        return Ok((map, None));
    }
    let scanned = std::sync::Mutex::new(None);
    let scan = || {
        let found = crate::scanner::Scan::for_map(&ws.source);
        *scanned.lock().unwrap_or_else(|e| e.into_inner()) = Some(found);
    };
    let index = Index::read_once(reader, ws, cancel, progress, Some(&scan))?;
    let scanned = scanned.into_inner().unwrap_or_else(|e| e.into_inner());
    drawn(ws, project, lang, index, progress, scanned)
}

fn drawn(
    ws: &Workspace,
    project: &str,
    lang: &str,
    index: Index,
    progress: &(dyn Fn(&'static str) + Sync),
    scanned: Option<facts::Scanned>,
) -> Result<(Value, Option<Index>), String> {
    progress("relating");
    crate::timings::mark("relate");
    index.warm()?;
    let map = from_index_scanned(&ws.source, project, lang, &index, progress, scanned)?;
    Ok((map, Some(index)))
}

/// A map of the folders of any tree, for one too large to read in detail or with no code the reader can read: each stage
/// a group of top-level folders, each step a folder (or a few) with how many files it holds, opened from the page's
/// folder browser. A Linux kernel tree gets its own overview (subsystems grouped, Kbuild's rules as links). Reads no
/// code: only the file names.
pub fn folder_overview(
    ws: &Workspace,
    project: &str,
    lang: &str,
    cancel: &AtomicBool,
    progress: &(dyn Fn(&'static str) + Sync),
) -> Result<Value, String> {
    kernel_tree::folders(ws, project, lang, cancel, progress)
}

#[cfg(test)]
mod tests;
