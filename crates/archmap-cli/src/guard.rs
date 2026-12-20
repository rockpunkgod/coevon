//! PreToolUse checks an explicit, revision-bound selection. This is a guard
//! for structured edits, not a sandbox for shell commands or arbitrary tools.
use super::quick::{clean, clip, View};
use archmap_infra::{guide, map_edit, scope};
use clap::Args;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeSet,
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
}

pub fn location(view: &View) -> Result<PathBuf, String> {
    guide::index::local_file(view.ws, view.path, view.activity_root, "selection.json")
}

impl Selection {
    pub fn new(
        view: &View,
        groups: Vec<String>,
        clients: Vec<crate::connect::Client>,
        command: String,
    ) -> Result<Self, String> {
        let files = guide::edit_files(view.doc, view.ws, &groups)?;
        let map = dunce::canonicalize(view.path).map_err(|e| e.to_string())?;
        for file in &files {
            if !view.ws.repo.join(file).starts_with(&view.ws.source)
                || [
                    "AGENTS.md",
                    "AGENTS.override.md",
                    "CLAUDE.md",
                    "CLAUDE.local.md",
                ]
                .iter()
                .any(|f| {
                    file.rsplit('/')
                        .next()
                        .unwrap_or(file)
                        .eq_ignore_ascii_case(f)
                })
                || view.ws.repo.join(file) == map
            {
                return Err("不允许解锁规则或地图文件".into());
            }
        }
        Ok(Self {
            revision: map_edit::revision(view.path, view.bytes)?,
            source: view.ws.source.clone(),
            groups,
            files,
            clients,
            command,
            created: BTreeSet::new(),
        })
    }

    pub fn load(view: &View) -> Result<Option<Self>, String> {
        let file = location(view)?;
        // Read in bulk, with the same size and link checks as setup. An
        // unbuffered JSON reader issued one file operation per byte here.
        let Some(text) = crate::setup::read_managed(&file).map_err(|_| "无法读取授权范围")?
        else {
            return Ok(None);
        };
        let saved: Self = serde_json::from_str(&text).map_err(|_| "无法读取授权范围")?;
        if saved.revision != map_edit::revision(view.path, view.bytes)?
            || saved.source != view.ws.source
            || saved.groups.is_empty()
            || saved.files.is_empty()
        {
            return Err("地图或范围已变化，请重新确认可改功能".into());
        }
        Ok(Some(saved))
    }
}

fn patch_files(command: &str) -> Result<Vec<PathBuf>, String> {
    let invalid = "无法确认补丁的全部路径";
    let mut lines = command.trim().lines();
    if lines.next() != Some("*** Begin Patch") {
        return Err(invalid.into());
    }
    let mut files = vec![];
    while let Some(line) = lines.next() {
        if line == "*** End Patch" {
            if !files.is_empty() && lines.next().is_none() {
                return Ok(files);
            }
            return Err(invalid.into());
        }
        if let Some(path) = line.strip_prefix("*** Update File: ") {
            if path.is_empty() || path.trim() != path || files.len() >= 256 {
                return Err(invalid.into());
            }
            files.push(PathBuf::from(path));
        } else if line == "*** End of File" && !files.is_empty() {
            // This ends a hunk, not the patch. Check the next file too.
            continue;
        } else if line.starts_with("*** ") {
            // A move has two endpoints. An addition or deletion cannot be
            // checked as an edit to the existing frozen file.
            return Err("只允许编辑已选文件，不能新建、删除或移动".into());
        } else if files.is_empty()
            || !(line.is_empty() || line.starts_with([' ', '+', '-']) || line.starts_with("@@"))
        {
            return Err(invalid.into());
        }
    }
    Err(invalid.into())
}

fn event(input: impl Read) -> Result<(PathBuf, Vec<PathBuf>), String> {
    const MAX: u64 = 8 * 1024 * 1024;
    let invalid = "无法确认编辑工具和文件";
    let mut bytes = vec![];
    input
        .take(MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| invalid)?;
    if bytes.len() as u64 > MAX {
        return Err(invalid.into());
    }
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| invalid)?;
    if v["hook_event_name"] != "PreToolUse" {
        return Err(invalid.into());
    }
    let cwd = PathBuf::from(v["cwd"].as_str().ok_or(invalid)?);
    let data = &v["tool_input"];
    let files = match v["tool_name"].as_str() {
        Some("apply_patch") => patch_files(data["command"].as_str().ok_or(invalid)?)?,
        Some("Edit" | "Write" | "MultiEdit") => {
            vec![PathBuf::from(data["file_path"].as_str().ok_or(invalid)?)]
        }
        Some("NotebookEdit") => vec![PathBuf::from(
            data["notebook_path"].as_str().ok_or(invalid)?,
        )],
        _ => return Err(invalid.into()),
    };
    Ok((cwd, files))
}

fn check(
    root: &Path,
    selection: &Selection,
    cwd: &Path,
    paths: Vec<PathBuf>,
) -> Result<(), String> {
    let outside = "路径不在当前工作区内";
    if !cwd.is_absolute()
        || !cwd.starts_with(root)
        || dunce::canonicalize(cwd).ok().as_deref() != Some(cwd)
    {
        return Err(outside.into());
    }
    for path in paths {
        let full = cwd.join(path);
        let relative = full
            .strip_prefix(root)
            .map_err(|_| outside)?
            .to_str()
            .ok_or(outside)?;
        #[cfg(windows)]
        let file = &*relative.replace('\\', "/");
        #[cfg(not(windows))]
        let file = relative;
        if !selection.files.contains(file) || scope::open_plain(root, file).is_err() {
            return Err(format!("锁定文件 {}", clip(&clean(file), 160)));
        }
    }
    Ok(())
}

pub fn run(view: &View, options: Options) -> Result<(), String> {
    map_edit::check_scope(view.path, Some(&view.ws.repo))?;
    let selected = Selection::load(view)?.ok_or("尚未确认可改功能")?;
    let (cwd, files) = if options.file.is_empty() {
        event(std::io::stdin().lock())?
    } else {
        (view.ws.repo.clone(), options.file)
    };
    check(&view.ws.repo, &selected, &cwd, files).map_err(|e| {
        format!(
            "{e} | 仅允许 {}",
            clip(&clean(&selected.groups.join(", ")), 100)
        )
    })
}
