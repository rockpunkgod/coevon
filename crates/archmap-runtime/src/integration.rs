//! The GUI presents Confirmation to the user. Only its explicit submit button invokes commit_and_merge.
mod proof;
use crate::Coordinator;
use archmap_infra::i18n::say;
use archmap_infra::{
    git,
    worktree::{ExternalMap, Worktree, EXTERNAL_MAP},
};
pub use proof::AcceptedTree;
use std::{collections::BTreeSet, path::Path};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Confirmation {
    pub attempt: u64,
    pub target: String,
    pub base: String,
    pub snapshot: String,
    pub files: BTreeSet<String>,
    pub message: String,
    pub external_map: Option<Box<ExternalMap>>,
    pub confirm_external: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    CommittedOnly {
        commit: String,
        reason: String,
    },
    Merged {
        commit: String,
    },
    ExternalMapApplied {
        commit: String,
        backup: std::path::PathBuf,
        code_merged: bool,
    },
    MergedWithWarning {
        commit: String,
        reason: String,
    },
}
fn check_checkout(w: &Worktree, expected: &str) -> Result<(), String> {
    let branch = git::text(&w.main, &["symbolic-ref", "--short", "HEAD"])?;
    let head = git::text(&w.main, &["rev-parse", "HEAD"])?;
    if branch != w.target || head != expected {
        return Err(say(
            "integration-target-branch-or-head",
            &[
                ("target", &w.target),
                ("expected", &expected),
                ("branch", &branch),
                ("head", &head),
            ],
        ));
    }
    let paths = dirty_paths(&w.main)?;
    if paths.is_empty() {
        return Ok(());
    }
    let names = paths
        .iter()
        .take(32)
        .cloned()
        .collect::<Vec<_>>()
        .join(&say("list-sep", &[]));
    Err(say(
        "integration-target-workspace-has",
        &[("paths_count", &paths.len()), ("names", &names)],
    ))
}

pub(crate) fn dirty_paths(repo: &Path) -> Result<Vec<String>, String> {
    // Disable rename pairing to give each NUL-delimited status record one path.
    let status = git::run(
        repo,
        &[
            "-c",
            "status.renames=false",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
        ],
    )?;
    Ok(status
        .split(|b| *b == 0)
        .filter_map(|line| line.get(3..))
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect())
}
fn check_target(w: &Worktree) -> Result<(), String> {
    check_checkout(w, &w.base)
}
pub(crate) fn content(
    repo: &Path,
    files: &BTreeSet<String>,
) -> Result<Vec<(String, Option<String>)>, String> {
    let mut results = vec![];
    for file in files {
        let path = repo.join(file);
        if std::path::Path::new(file)
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return Err(say("integration-path-outside-scope", &[]));
        }
        let digest = match std::fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Ok(m)
                if m.is_file()
                    && dunce::canonicalize(&path)
                        .map_err(|e| e.to_string())?
                        .starts_with(repo) =>
            {
                Some(git::digest_file(&path)?)
            }
            _ => return Err(say("integration-file-type-or-content", &[])),
        };
        results.push((file.clone(), digest));
    }
    Ok(results)
}
impl Coordinator {
    pub fn prepare(&self, w: &Worktree) -> Result<Confirmation, String> {
        let receipt = self
            .receipt
            .as_ref()
            .ok_or(say("integration-current-review-receipt-missing", &[]))?;
        if w.repo
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            != Some(&self.plan.task)
            || receipt.task != self.plan.task
            || receipt.attempt != self.attempt
            || w.base != self.plan.base
            || w.target != self.plan.branch
        {
            return Err(say("integration-task-target-branch-or", &[]));
        }
        let expected = w.snapshot()?;
        if receipt.snapshot != expected
            && !receipt
                .accepted_tree
                .as_ref()
                .map(|proof| proof.matches_commit(w))
                .transpose()?
                .unwrap_or(false)
        {
            return Err(say("integration-review-receipt-has-expired", &[]));
        }
        check_target(w)?;
        let external_map = w.external_diff()?.map(Box::new);
        if external_map
            .as_ref()
            .is_some_and(|e| e.original_revision != self.plan.map_revision)
            || external_map.is_some()
                && !self
                    .plan
                    .assignments
                    .values()
                    .any(|a| a.files.contains(EXTERNAL_MAP))
        {
            return Err(say("integration-external-map-has-no", &[]));
        }
        Ok(Confirmation {
            attempt: self.attempt,
            target: w.target.clone(),
            base: w.base.clone(),
            snapshot: expected,
            files: w.changed_files()?,
            message: String::new(),
            external_map,
            confirm_external: false,
        })
    }
    pub fn commit_and_merge(
        &self,
        w: &Worktree,
        confirmed: &Confirmation,
    ) -> Result<MergeOutcome, String> {
        use std::fs::OpenOptions;
        let guard = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(
                w.repo
                    .parent()
                    .ok_or(say("integration-task-folder-missing", &[]))?
                    .join("v31-merge.lock"),
            )
            .map_err(|e| e.to_string())?;
        guard
            .try_lock()
            .map_err(|_| say("integration-another-merge-under-way", &[]))?;
        let live = self.prepare(w)?;
        if live.snapshot != confirmed.snapshot
            || live.base != confirmed.base
            || live.target != confirmed.target
            || live.external_map != confirmed.external_map
            || live.files != confirmed.files
            || live.attempt != confirmed.attempt
            || confirmed.message.trim().is_empty()
        {
            return Err(say("integration-review-sheet-changed-or", &[]));
        }
        if git::text(&w.repo, &["symbolic-ref", "--short", "HEAD"])? != w.branch {
            return Err(say("integration-task-branch-changed", &[]));
        }
        if live.external_map.is_some() && !confirmed.confirm_external {
            return Err(say("integration-review-tick-confirm-external", &[]));
        }
        if live.files.is_empty() {
            let external = live
                .external_map
                .as_ref()
                .ok_or(say("integration-there-are-no-changes", &[]))?;
            check_target(w)?;
            if w.snapshot()? != confirmed.snapshot {
                return Err(say("integration-external-map-s-review", &[]));
            }
            let backup = w.apply_external(external)?;
            return Ok(MergeOutcome::ExternalMapApplied {
                commit: live.base,
                backup,
                code_merged: false,
            });
        }
        let bytes = content(&w.repo, &live.files)?;
        let mut add = vec!["--literal-pathspecs", "add", "--all", "--"];
        add.extend(live.files.iter().map(String::as_str));
        let dirty = !git::run(
            &w.repo,
            &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
        )?
        .is_empty();
        let head = git::text(&w.repo, &["rev-parse", "HEAD"])?;
        if !git::command()
            .arg("-C")
            .arg(&w.repo)
            .args(["merge-base", "--is-ancestor", &w.base, &head])
            .status()
            .map_err(|e| e.to_string())?
            .success()
        {
            return Err(say("integration-task-branch-has-moved", &[]));
        }
        let commit = if dirty {
            if w.snapshot()? != live.snapshot {
                return Err(say("integration-worktree-changed-before-committing", &[]));
            }
            git::run(&w.repo, &add)?;
            if !git::run(&w.repo, &["diff", "--name-only", "-z", "--"])?.is_empty()
                || w.changed_files()? != live.files
                || content(&w.repo, &live.files)? != bytes
            {
                return Err(say("integration-files-changed-after-staging", &[]));
            }
            let tree = git::text(&w.repo, &["write-tree"])?;
            git::run(&w.repo, &["commit", "-m", &confirmed.message])?;
            let commit = git::text(&w.repo, &["rev-parse", "HEAD"])?;
            if git::text(&w.repo, &["rev-parse", "HEAD^{tree}"])? != tree {
                return Ok(MergeOutcome::CommittedOnly {
                    commit,
                    reason: say("integration-commit-hook-changed-content", &[]),
                });
            }
            commit
        } else {
            head
        };
        let post = (|| -> Result<(), String> {
            if !git::run(
                &w.repo,
                &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
            )?
            .is_empty()
                || content(&w.repo, &live.files)? != bytes
            {
                return Err(say("integration-committed-but-task-worktree", &[]));
            }
            // Checkout filters (including core.autocrlf) may materialize different bytes
            // than the ones the reviewer accepted. Detect this before changing the target.
            use sha2::{Digest, Sha256};
            for (file, expected) in &bytes {
                if let Some(expected) = expected {
                    let materialized = git::run(
                        &w.repo,
                        &[
                            "cat-file",
                            "--filters",
                            &format!("--path={file}"),
                            &format!("{commit}:{file}"),
                        ],
                    )?;
                    if &format!("sha256:{:x}", Sha256::digest(materialized)) != expected {
                        return Err(say(
                            "integration-git-checkout-filter-would",
                            &[("file", &file)],
                        ));
                    }
                }
            }
            check_target(w)?;
            git::run(&w.main, &["merge", "--ff-only", &commit])?;
            Ok(())
        })();
        if let Err(reason) = post {
            return Ok(MergeOutcome::CommittedOnly { commit, reason });
        }
        let verified = (|| -> Result<(), String> {
            check_checkout(w, &commit)?;
            let actual = content(&w.main, &live.files)?;
            for ((path, expected), (_, found)) in bytes.iter().zip(&actual) {
                if expected != found {
                    return Err(say(
                        "integration-target-workspace-s-file",
                        &[("path", &path)],
                    ));
                }
            }
            Ok(())
        })();
        Ok(match verified {
            Ok(()) => match live.external_map {
                Some(external) => match w.apply_external(&external) {
                    Ok(backup) => MergeOutcome::ExternalMapApplied {
                        commit,
                        backup,
                        code_merged: true,
                    },
                    Err(reason) => MergeOutcome::MergedWithWarning {
                        commit,
                        reason: say(
                            "integration-code-merged-external-map",
                            &[("reason", &reason)],
                        ),
                    },
                },
                None => MergeOutcome::Merged { commit },
            },
            Err(reason) => MergeOutcome::MergedWithWarning { commit, reason },
        })
    }
}
