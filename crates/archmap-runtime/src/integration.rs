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
/// Keep the reason available to callers that expose machine-readable errors.
pub(crate) enum CheckoutError {
    Moved {
        target: String,
        expected: String,
        branch: String,
        head: String,
    },
    Dirty(Vec<String>),
    Git(String),
}
impl From<String> for CheckoutError {
    fn from(detail: String) -> Self {
        Self::Git(detail)
    }
}
impl From<CheckoutError> for String {
    fn from(error: CheckoutError) -> Self {
        match error {
            CheckoutError::Moved {
                target,
                expected,
                branch,
                head,
            } => say(
                "integration-target-branch-or-head",
                &[
                    ("target", &target),
                    ("expected", &expected),
                    ("branch", &branch),
                    ("head", &head),
                ],
            ),
            CheckoutError::Dirty(paths) => {
                let names = paths
                    .iter()
                    .take(32)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(&say("list-sep", &[]));
                say(
                    "integration-target-workspace-has",
                    &[("paths_count", &paths.len()), ("names", &names)],
                )
            }
            CheckoutError::Git(detail) => detail,
        }
    }
}
pub(crate) fn check_branch(main: &Path, target: &str, expected: &str) -> Result<(), CheckoutError> {
    let branch = git::text(main, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let head = git::text(main, &["rev-parse", "HEAD"])?;
    if branch != target || head != expected {
        return Err(CheckoutError::Moved {
            target: target.into(),
            expected: expected.into(),
            branch,
            head,
        });
    }
    Ok(())
}
pub(crate) fn check_checkout(
    main: &Path,
    target: &str,
    expected: &str,
) -> Result<(), CheckoutError> {
    check_branch(main, target, expected)?;
    let paths = dirty_paths(main)?;
    if paths.is_empty() {
        Ok(())
    } else {
        Err(CheckoutError::Dirty(paths))
    }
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
    check_checkout(&w.main, &w.target, &w.base).map_err(String::from)
}
pub(crate) struct MergeLease(std::fs::File);

impl MergeLease {
    fn acquire(path: &Path) -> Result<Self, String> {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|e| e.to_string())?;
        file.try_lock()
            .map_err(|_| say("integration-another-merge-under-way", &[]))?;
        Ok(Self(file))
    }
}

impl Drop for MergeLease {
    fn drop(&mut self) {
        // A concurrent fork can retain the shared open file description until
        // exec. End the lease at the caller's scope, not the last close.
        let _ = self.0.unlock();
    }
}

/// All Coevon merge callers serialize against the shared repository. The OS
/// releases the lease on process exit, including between Git and SQLite.
pub(crate) fn merge_lock(main: &Path, target: &str) -> Result<MergeLease, String> {
    use sha2::{Digest, Sha256};
    let key = Sha256::digest(target.as_bytes());
    let dir = git::text(
        main,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    MergeLease::acquire(&Path::new(&dir).join(format!("coevon-merge-{key:x}.lock")))
}
pub(crate) fn fast_forward(
    main: &Path,
    target: &str,
    base: &str,
    tip: &str,
) -> Result<(), CheckoutError> {
    check_checkout(main, target, base)?;
    git::run(main, &["merge", "--ff-only", tip])?;
    Ok(())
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
        let _target_lock = merge_lock(&w.main, &w.target)?;
        let task = w
            .repo
            .parent()
            .ok_or(say("integration-task-folder-missing", &[]))?;
        let _task_lock = MergeLease::acquire(&task.join("v31-merge.lock"))?;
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
            fast_forward(&w.main, &w.target, &w.base, &commit)?;
            Ok(())
        })();
        if let Err(reason) = post {
            return Ok(MergeOutcome::CommittedOnly { commit, reason });
        }
        let verified = (|| -> Result<(), String> {
            check_checkout(&w.main, &w.target, &commit)?;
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

#[cfg(all(test, unix))]
mod lock_tests {
    use super::*;

    #[test]
    fn shared_target_lease_releases_even_when_another_descriptor_remains() {
        let temp = tempfile::tempdir().unwrap();
        let main = temp.path().join("main");
        let linked = temp.path().join("linked");
        std::fs::create_dir(&main).unwrap();
        git::run(&main, &["init", "-qb", "target"]).unwrap();
        git::run(
            &main,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "--allow-empty",
                "-qm",
                "base",
            ],
        )
        .unwrap();
        git::run(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                linked.to_str().unwrap(),
                "HEAD",
            ],
        )
        .unwrap();

        let owner = merge_lock(&main, "target").unwrap();
        // Another descriptor may survive the original owner's scope until exec.
        let inherited = owner.0.try_clone().unwrap();
        let busy = |path: &Path| matches!(merge_lock(path, "target"), Err(reason) if reason == say("integration-another-merge-under-way", &[]));
        assert!(busy(&linked), "linked worktrees use the same target lock");
        assert!(
            merge_lock(&linked, "other").is_ok(),
            "unrelated targets are not serialized"
        );
        drop(owner);

        let next = merge_lock(&linked, "target").expect("a finished merge no longer owns the lock");
        drop(inherited);
        assert!(busy(&main), "the new owner still excludes other writers");
        drop(next);
        assert!(merge_lock(&main, "target").is_ok());
    }
}
