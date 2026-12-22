//! The check before a commit (`coevon init --agents --commits`): a commit that holds files outside the allowed ones is
//! refused, however they were changed. The edit guard only sees an editor's own editing tools; a command in a terminal
//! passes it by, and stops here. A person can still commit past any Git hook, so this is a check, not a wall.
use super::{guard::Selection, quick::View};
use archmap_infra::{git, i18n::say};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

const SAID: usize = 12;

#[derive(clap::Args)]
pub struct Options {
    /// Local state directory pinned by the installation that created the hook.
    #[arg(long, hide = true)]
    pub activity_root: Option<PathBuf>,
}

/// Whether the commit being made is one of this checkout. Every worktree of a repository runs the same hook, and the
/// limit was set for one of them.
pub fn concerns(repo: &Path) -> bool {
    let here = git::text(Path::new("."), &["rev-parse", "--show-toplevel"])
        .ok()
        .and_then(|top| dunce::canonicalize(top).ok());
    here.is_some() && here == dunce::canonicalize(repo).ok()
}

pub fn run(view: &View) -> Result<(), String> {
    let refused = |reason: String| format!("{reason}\n{}", say("commit-how", &[]));
    let Some(selection) = Selection::load(view).map_err(refused)? else {
        return Ok(());
    };
    let repo = &view.ws.repo;
    let out: Vec<_> = staged(repo)?
        .into_iter()
        .filter(|file| {
            !selection.covers(file, || {
                git::run(repo, &["cat-file", "blob", &format!(":0:{file}")]).ok()
            })
        })
        .collect();
    if out.is_empty() {
        return Ok(());
    }
    let mut lines = vec![say("commit-blocked", &[("count", &out.len())])];
    lines.extend(out.iter().take(SAID).map(|f| format!("  {f}")));
    if out.len() > SAID {
        let more = say("oneshot-problems-more", &[("count", &(out.len() - SAID))]);
        lines.push(format!("  {more}"));
    }
    Err(refused(lines.join("\n")))
}

/// The files the commit changes itself. What a merge brings in from the other side was decided there, and a rebase
/// replays commits that were made before.
fn staged(repo: &Path) -> Result<BTreeSet<String>, String> {
    let place = |name: &str| {
        git::text(repo, &["rev-parse", "--git-path", name]).map(|path| repo.join(path))
    };
    if place("rebase-merge")?.is_dir() || place("rebase-apply")?.is_dir() {
        return Ok(BTreeSet::new());
    }
    let names = |out: Vec<u8>| -> Result<BTreeSet<String>, String> {
        out.split(|b| *b == 0)
            .filter(|name| !name.is_empty())
            .map(|name| String::from_utf8(name.to_vec()).map_err(|_| "UTF-8 path".into()))
            .collect()
    };
    if git::run(repo, &["rev-parse", "--verify", "--quiet", "HEAD"]).is_err() {
        return names(git::run(repo, &["ls-files", "--cached", "-z"])?);
    }
    let against = |commit: &str| {
        names(git::run(
            repo,
            &[
                "diff",
                "--cached",
                "--name-only",
                "--no-renames",
                "--no-ext-diff",
                "-z",
                commit,
                "--",
            ],
        )?)
    };
    let mut files = against("HEAD")?;
    if let Ok(merged) = std::fs::read_to_string(place("MERGE_HEAD")?) {
        for commit in merged.lines() {
            let changed = against(commit)?;
            files.retain(|file| changed.contains(file));
        }
    }
    Ok(files)
}
