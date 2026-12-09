use super::{git_error, io_error, machine::Phase, store::Project};
use archmap_infra::{activity::resolved, git, worktree};
use serde_json::json;
use std::path::{Path, PathBuf};

fn registered(repo: &Path) -> Result<Vec<PathBuf>, String> {
    let bytes = git::run(repo, &["worktree", "list", "--porcelain", "-z"]).map_err(git_error)?;
    bytes
        .split(|b| *b == 0)
        .filter_map(|field| field.strip_prefix(b"worktree "))
        .map(|path| {
            std::str::from_utf8(path)
                .map(PathBuf::from)
                .map_err(git_error)
        })
        .collect()
}

fn common_git_dir(repo: &Path) -> Result<PathBuf, String> {
    let dir = git::text(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .map_err(git_error)?;
    resolved(Path::new(&dir)).map_err(io_error)
}

impl Project {
    pub fn discard(&self, id: &str) -> Result<(), String> {
        let (_lock, mut r) = self.locked(id)?;
        match r.machine.phase {
            Phase::Discarded => return Ok(()),
            Phase::Failed(_) | Phase::Stopped(_) | Phase::AwaitingConfirmation => {}
            _ => return Err("TEAM_STATE_INVALID: run cannot be discarded".into()),
        }
        let branch = format!("archmap/team/{id}");
        let reference = format!("refs/heads/{branch}");
        let folder = &r.workspace.folder;
        if folder.file_name().and_then(|s| s.to_str()) != Some(id)
            || r.workspace.task_ref != reference
            || resolved(folder).map_err(io_error)? != *folder
        {
            return Err("TEAM_STATE_INVALID: discard workspace mismatch".into());
        }
        let paths = registered(&self.repo)?;
        let common = common_git_dir(&self.repo)?;
        let mut owned = vec![];
        let mut dirty = r.discard_dirty.unwrap_or(false);
        // Git lists its primary worktree first. Never remove it, the project checkout
        // or an unregistered directory, even at a once-valid round path.
        for checkout in self.unreleased_checkouts(&r)? {
            let path = checkout.as_path();
            if path == self.repo || !paths.iter().skip(1).any(|other| other == path) {
                continue;
            }
            if resolved(path).map_err(io_error)? != path
                || paths
                    .iter()
                    .any(|other| other != path && other.starts_with(path))
            {
                return Err("TEAM_STATE_INVALID: worktree path changed".into());
            }
            if path.try_exists().map_err(io_error)? {
                let top = git::text(path, &["rev-parse", "--show-toplevel"]).map_err(git_error)?;
                if resolved(Path::new(&top)).map_err(io_error)? != path
                    || common_git_dir(path)? != common
                {
                    return Err("TEAM_STATE_INVALID: worktree root changed".into());
                }
                dirty |= !git::run(
                    path,
                    &[
                        "--no-optional-locks",
                        "status",
                        "--porcelain",
                        "-z",
                        "--untracked-files=normal",
                    ],
                )
                .map_err(git_error)?
                .is_empty();
            }
            owned.push(checkout);
        }
        if r.discard_dirty != Some(dirty) {
            r.discard_dirty = Some(dirty);
            r.shown = None;
            self.checkpoint_discard(&r)?;
        }
        for path in owned {
            worktree::release_detached(&self.repo, &path).map_err(git_error)?;
        }
        // branch -D refuses a branch checked out in any worktree, including the user's.
        let refs = git::text(
            &self.repo,
            &["for-each-ref", "--format=%(refname)", &reference],
        )
        .map_err(git_error)?;
        if refs.lines().any(|name| name == reference) {
            git::run(&self.repo, &["branch", "-D", "--", &branch]).map_err(git_error)?;
        }
        r.machine.phase = Phase::Discarded;
        r.discard_dirty = None;
        self.save(
            &r,
            "human",
            "discarded",
            json!({"hadUncommittedChanges":dirty}),
        )
    }
}
