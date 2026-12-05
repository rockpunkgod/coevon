use super::{Conflict, Context, LaterCommit, RevertPreparation};
use crate::integration::dirty_paths;
use archmap_infra::i18n::say;
use archmap_infra::{git, worktree::Worktree};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub(super) fn object_id(id: &str) -> bool {
    matches!(id.len(), 40 | 64) && id.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(super) fn ancestor(repo: &Path, earlier: &str, later: &str) -> Result<bool, String> {
    let output = git::command()
        .arg("-C")
        .arg(repo)
        .args(["merge-base", "--is-ancestor", earlier, later])
        .output()
        .map_err(|_| say("revert-checkout-commit-history-can-t", &[]))?;
    match output.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(say("revert-checkout-commit-history-in-repository", &[])),
    }
}

pub(super) fn target_head(w: &Worktree, files: &mut BTreeSet<String>) -> Result<String, String> {
    if git::text(&w.main, &["symbolic-ref", "--short", "HEAD"]).as_deref() != Ok(w.target.as_str())
    {
        return Err(say("revert-checkout-current-checkout-isn-t", &[]));
    }
    let dirty =
        dirty_paths(&w.main).map_err(|_| say("revert-checkout-target-workspace-can-t", &[]))?;
    if !dirty.is_empty() {
        let reason = say(
            "revert-checkout-target-workspace-has",
            &[("dirty_count", &dirty.len())],
        );
        files.extend(dirty);
        return Err(reason);
    }
    git::text(&w.main, &["rev-parse", "HEAD"])
        .map_err(|_| say("revert-checkout-target-branch-s-current", &[]))
}

pub(super) fn paths(repo: &Path, args: &[&str]) -> Result<BTreeSet<String>, String> {
    git::run(repo, args)
        .map_err(|_| say("revert-checkout-files-revert-touches-can", &[]))?
        .split(|b| *b == 0)
        .filter(|b| !b.is_empty())
        .map(|b| {
            String::from_utf8(b.to_vec()).map_err(|_| say("revert-checkout-file-name-can-t", &[]))
        })
        .collect()
}

/// Only this host-created, detached worktree is disposable. Dropping the form
/// unregisters it even after a conflict, navigation or a dropped worker reply.
#[derive(Debug)]
pub(super) struct PreviewTree {
    main: PathBuf,
    dir: tempfile::TempDir,
}

impl PreviewTree {
    pub(super) fn new(main: &Path, folder: &Path, start: &str) -> Result<Self, String> {
        let dir = tempfile::Builder::new()
            .prefix("revert-")
            .tempdir_in(folder)
            .map_err(|_| say("revert-checkout-revert-s-temporary-folder", &[]))?;
        let tree = Self {
            main: main.into(),
            dir,
        };
        git::run(
            main,
            &[
                "-c",
                "core.hooksPath=/dev/null",
                "worktree",
                "add",
                "--detach",
                "--",
                tree.path()
                    .to_str()
                    .ok_or(say("revert-checkout-temporary-worktree-s-path", &[]))?,
                start,
            ],
        )
        .map_err(|_| say("revert-checkout-revert-s-temporary-worktree", &[]))?;
        Ok(tree)
    }

    pub(super) fn path(&self) -> &Path {
        self.dir.path()
    }

    fn run(&self, args: &[&str]) -> Result<(), String> {
        let mut cmd = vec![
            "-c",
            "rerere.enabled=false",
            "-c",
            "core.hooksPath=/dev/null",
        ];
        cmd.extend_from_slice(args);
        git::run(self.path(), &cmd).map(|_| ())
    }

    pub(super) fn build(
        &self,
        ctx: &Context,
        preview: &mut RevertPreparation,
    ) -> Result<String, String> {
        if !object_id(&ctx.base) || !ancestor(self.path(), &ctx.base, &ctx.commit)? {
            return Err(say("revert-checkout-merge-commit-doesn-t", &[]));
        }
        let range = format!("{}..{}", ctx.base, ctx.commit);
        let message = preview.message.as_str();
        let result = if ctx.map_only {
            // An external-only merge recorded the old target HEAD as its commit.
            // Its tree must survive; the new empty commit receipts the map restore.
            if ctx.commit != ctx.base {
                return Err(say("revert-checkout-external-map-s-merge", &[]));
            }
            self.run(&[
                "commit",
                "--allow-empty",
                "--cleanup=verbatim",
                "-m",
                message,
            ])
        } else {
            let parents = git::text(
                self.path(),
                &["rev-list", "--parents", "-n", "1", &ctx.commit],
            )
            .map_err(|_| say("revert-checkout-merge-commit-can-t", &[]))?;
            let revisions = if parents.split_whitespace().skip(1).eq([ctx.base.as_str()]) {
                &ctx.commit
            } else {
                // A reviewed IDE delivery can fast-forward several linear commits.
                // Undo that whole approved range in one new commit on the target.
                if ctx.commit == ctx.base
                    || !git::text(self.path(), &["rev-list", "--merges", &range])
                        .map_err(|_| say("revert-checkout-merge-s-range-can", &[]))?
                        .is_empty()
                {
                    return Err(say("revert-checkout-merge-s-linear-commit", &[]));
                }
                &range
            };
            self.run(&["revert", "--no-commit", revisions])
                .and_then(|_| self.run(&["commit", "--cleanup=verbatim", "-m", message]))
        };
        if result.is_err() {
            let files = paths(
                self.path(),
                &[
                    "diff",
                    "--name-only",
                    "--no-renames",
                    "--diff-filter=U",
                    "-z",
                    "--",
                ],
            )?;
            if files.is_empty() {
                return Err(say("revert-checkout-revert-commit-couldn-t", &[]));
            }
            let later = format!("{}..{}", ctx.commit, ctx.head);
            for file in &files {
                preview.conflicts.push(Conflict {
                    commits: later_commits(self.path(), &later, file)?,
                    file: file.clone(),
                });
            }
            preview.files = dirty_paths(self.path())
                .map_err(|_| say("revert-checkout-files-revert-touches-can-2", &[]))?
                .into_iter()
                .collect();
            return Err(say("revert-checkout-revert-conflicts-with-later", &[]));
        }
        git::text(self.path(), &["rev-parse", "HEAD"])
            .map_err(|_| say("revert-checkout-revert-commit-can-t", &[]))
    }
}

impl Drop for PreviewTree {
    fn drop(&mut self) {
        if let Some(path) = self.path().to_str() {
            let _ = git::run(&self.main, &["worktree", "remove", "--force", "--", path]);
        }
    }
}

fn later_commits(repo: &Path, range: &str, file: &str) -> Result<Vec<LaterCommit>, String> {
    let log = git::text(
        repo,
        &[
            "--literal-pathspecs",
            "log",
            "--no-show-signature",
            "--full-history",
            "-z",
            "--format=%cI%x00%B",
            range,
            "--",
            file,
        ],
    )
    .map_err(|_| say("revert-checkout-later-commits-conflicting-files", &[]))?;
    let mut fields = log.split_terminator('\0');
    let mut commits = Vec::new();
    while let Some(when) = fields.next() {
        let body = fields
            .next()
            .ok_or(say("revert-checkout-conflicting-files-commit-record", &[]))?;
        commits.push(LaterCommit {
            subject: archmap_infra::redact::display(body.lines().next().unwrap_or_default())
                .into_owned(),
            when: when.into(),
        });
    }
    Ok(commits)
}
