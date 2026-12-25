//! PreToolUse checks an explicit, revision-bound selection. This is a guard
//! for structured edits, not a sandbox for shell commands or arbitrary tools.
use super::quick::{clean, clip, View};
use archmap_infra::{guide, i18n::say, map_edit, scope};
use clap::Args;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Args)]
pub struct Options {
    /// Local state directory pinned by the installation that created the hook.
    #[arg(long, hide = true)]
    pub activity_root: Option<PathBuf>,
    /// Check these paths instead of reading a PreToolUse event from stdin.
    #[arg(long)]
    file: Vec<PathBuf>,
    /// Setup checking that the guard works: nobody's attempt.
    #[arg(long, hide = true)]
    probe: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    revision: String,
    source: PathBuf,
    pub groups: Vec<String>,
    pub files: BTreeSet<String>,
    pub clients: Vec<crate::connect::Client>,
    pub command: String,
    #[serde(default)]
    pub created: BTreeSet<crate::connect::Client>,
    /// A commit is checked too (`coevon init --agents --commits`).
    #[serde(default)]
    pub commits: bool,
    /// The files connecting Coevon wrote or found, with the digest of what was in them: not a change by an agent.
    #[serde(default)]
    pub setup: BTreeMap<String, String>,
    /// Files the person let in one by one after they were refused (`coevon blocked --allow`). Also in `files`.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub added: BTreeSet<String>,
}

/// What a file says, whatever its line ends: Git may store them differently from the checkout.
pub fn digest(text: &[u8]) -> String {
    let mut text = text.to_vec();
    let mut kept = 0;
    for at in 0..text.len() {
        if text[at] != b'\r' || text.get(at + 1) != Some(&b'\n') {
            text[kept] = text[at];
            kept += 1;
        }
    }
    text.truncate(kept);
    archmap_infra::evidence::digest(&text)
}

pub fn location(view: &View) -> Result<PathBuf, String> {
    guide::index::local_file(view.ws, view.path, view.activity_root, "selection.json")
}

/// The rules and the map itself are never opened to a tool, nor is anything outside the mapped code.
fn unprotected(view: &View, file: &str) -> Result<(), String> {
    let map = dunce::canonicalize(view.path).map_err(|e| e.to_string())?;
    let name = file.rsplit('/').next().unwrap_or(file);
    let full = view.ws.repo.join(file);
    if !full.starts_with(&view.ws.source)
        || [
            "AGENTS.md",
            "AGENTS.override.md",
            "CLAUDE.md",
            "CLAUDE.local.md",
        ]
        .iter()
        .any(|f| name.eq_ignore_ascii_case(f))
        || full == map
    {
        return Err(say("guard-protected", &[]));
    }
    Ok(())
}

/// Whether one file can be let in by its name: there, a plain file, and not one of the protected ones.
pub fn may_unlock(view: &View, file: &str) -> Result<(), String> {
    unprotected(view, file)?;
    scope::open_plain(&view.ws.repo, file)
        .map(drop)
        .map_err(|_| say("guard-locked", &[("file", &clip(&clean(file), 160))]))
}

impl Selection {
    pub fn new(
        view: &View,
        groups: Vec<String>,
        clients: Vec<crate::connect::Client>,
        command: String,
    ) -> Result<Self, String> {
        let files = guide::edit_files(view.doc, view.ws, &groups)?;
        for file in &files {
            unprotected(view, file)?;
        }
        Ok(Self {
            revision: map_edit::revision(view.path, view.bytes)?,
            source: view.ws.source.clone(),
            groups,
            files,
            clients,
            command,
            created: BTreeSet::new(),
            commits: false,
            setup: BTreeMap::new(),
            added: BTreeSet::new(),
        })
    }

    /// Lets one more file be edited, until the features are chosen again.
    pub fn add(&mut self, view: &View, file: &str) -> Result<(), String> {
        may_unlock(view, file)?;
        self.files.insert(file.to_owned());
        self.added.insert(file.to_owned());
        Ok(())
    }

    /// Whether a changed file is one the person allowed, or is still as Coevon's own setup left it.
    pub fn covers(&self, file: &str, now: impl FnOnce() -> Option<Vec<u8>>) -> bool {
        self.files.contains(file)
            || self
                .setup
                .get(file)
                .is_some_and(|known| now().is_some_and(|text| &digest(&text) == known))
    }

    pub fn load(view: &View) -> Result<Option<Self>, String> {
        let file = location(view)?;
        // Read in bulk, with the same size and link checks as setup. An
        // unbuffered JSON reader issued one file operation per byte here.
        let Some(text) =
            crate::setup::read_managed(&file).map_err(|_| say("guard-unreadable", &[]))?
        else {
            return Ok(None);
        };
        let saved: Self = serde_json::from_str(&text).map_err(|_| say("guard-unreadable", &[]))?;
        if saved.revision != map_edit::revision(view.path, view.bytes)?
            || saved.source != view.ws.source
            || saved.groups.is_empty()
            || saved.files.is_empty()
        {
            return Err(say("guard-changed", &[]));
        }
        Ok(Some(saved))
    }
}

fn patch_files(command: &str) -> Result<Vec<PathBuf>, String> {
    let invalid = || say("guard-patch", &[]);
    let mut lines = command.trim().lines();
    if lines.next() != Some("*** Begin Patch") {
        return Err(invalid());
    }
    let mut files = vec![];
    while let Some(line) = lines.next() {
        if line == "*** End Patch" {
            if !files.is_empty() && lines.next().is_none() {
                return Ok(files);
            }
            return Err(invalid());
        }
        if let Some(path) = line.strip_prefix("*** Update File: ") {
            if path.is_empty() || path.trim() != path || files.len() >= 256 {
                return Err(invalid());
            }
            files.push(PathBuf::from(path));
        } else if line == "*** End of File" && !files.is_empty() {
            // This ends a hunk, not the patch. Check the next file too.
            continue;
        } else if line.starts_with("*** ") {
            // A move has two endpoints. An addition or deletion cannot be
            // checked as an edit to the existing frozen file.
            return Err(say("guard-only-edit", &[]));
        } else if files.is_empty()
            || !(line.is_empty() || line.starts_with([' ', '+', '-']) || line.starts_with("@@"))
        {
            return Err(invalid());
        }
    }
    Err(invalid())
}

fn event(input: impl Read) -> Result<Value, String> {
    const MAX: u64 = 8 * 1024 * 1024;
    let invalid = || say("guard-event", &[]);
    let mut bytes = vec![];
    input
        .take(MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| invalid())?;
    if bytes.len() as u64 > MAX {
        return Err(invalid());
    }
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    if v["hook_event_name"] != "PreToolUse" {
        return Err(invalid());
    }
    Ok(v)
}

fn asked(v: &Value) -> Result<(PathBuf, Vec<PathBuf>), String> {
    let invalid = || say("guard-event", &[]);
    let cwd = PathBuf::from(v["cwd"].as_str().ok_or_else(invalid)?);
    let data = &v["tool_input"];
    let files = match v["tool_name"].as_str() {
        Some("apply_patch") => patch_files(data["command"].as_str().ok_or_else(invalid)?)?,
        Some("Edit" | "Write" | "MultiEdit") => {
            vec![PathBuf::from(
                data["file_path"].as_str().ok_or_else(invalid)?,
            )]
        }
        Some("NotebookEdit") => vec![PathBuf::from(
            data["notebook_path"].as_str().ok_or_else(invalid)?,
        )],
        _ => return Err(invalid()),
    };
    Ok((cwd, files))
}

fn check(
    root: &Path,
    selection: &Selection,
    cwd: &Path,
    paths: Vec<PathBuf>,
) -> Result<(), String> {
    let outside = || say("guard-outside", &[]);
    if !cwd.is_absolute()
        || !cwd.starts_with(root)
        || dunce::canonicalize(cwd).ok().as_deref() != Some(cwd)
    {
        return Err(outside());
    }
    for path in paths {
        let full = cwd.join(path);
        let relative = full
            .strip_prefix(root)
            .map_err(|_| outside())?
            .to_str()
            .ok_or_else(outside)?;
        #[cfg(windows)]
        let file = &*relative.replace('\\', "/");
        #[cfg(not(windows))]
        let file = relative;
        if !selection.files.contains(file) || scope::open_plain(root, file).is_err() {
            return Err(say("guard-locked", &[("file", &clip(&clean(file), 160))]));
        }
    }
    Ok(())
}

pub fn run(view: &View, options: Options) -> Result<(), String> {
    map_edit::check_scope(view.path, Some(&view.ws.repo))?;
    let selected = Selection::load(view)?.ok_or_else(|| say("guard-none", &[]))?;
    let refused = |e: String| {
        let mut names = selected.groups.clone();
        names.extend(selected.added.iter().cloned());
        let scope = clip(&clean(&names.join(", ")), 100);
        format!("{e} | {}", say("guard-allowed", &[("scope", &scope)]))
    };
    if !options.file.is_empty() {
        return check(&view.ws.repo, &selected, &view.ws.repo, options.file).map_err(refused);
    }
    let event = event(std::io::stdin().lock())?;
    let answer = asked(&event)
        .and_then(|(cwd, files)| check(&view.ws.repo, &selected, &cwd, files).map_err(refused));
    if answer.is_err() && !options.probe {
        super::blocked::record(view, &selected, &event);
    }
    answer
}
