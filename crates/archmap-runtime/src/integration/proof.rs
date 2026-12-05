use super::{content, git, Worktree};
use archmap_infra::i18n::say;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::Path};
/// The accepted material can be fast-forwarded after the user commits it in an IDE.
/// Tree identity covers modes and entries; raw hashes cover materialized bytes and filters.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AcceptedTree {
    tree: String,
    #[serde(default)]
    external_digest: Option<String>,
    files: Vec<(String, Option<String>)>,
}
impl AcceptedTree {
    pub(crate) fn capture(w: &Worktree) -> Result<Self, String> {
        let files = w.changed_files()?;
        Ok(Self {
            tree: w.tree_object()?,
            external_digest: (!w.map.starts_with(&w.repo))
                .then(|| git::digest_file(&w.map))
                .transpose()?,
            files: content(&w.repo, &files)?,
        })
    }
    pub(crate) fn matches_commit(&self, w: &Worktree) -> Result<bool, String> {
        if !w.map.starts_with(&w.repo)
            && self.external_digest.as_ref() != Some(&git::digest_file(&w.map)?)
        {
            return Ok(false);
        }
        if !git::run(
            &w.repo,
            &["status", "--porcelain=v1", "--untracked-files=all", "-z"],
        )?
        .is_empty()
            || git::text(&w.repo, &["symbolic-ref", "--short", "HEAD"])? != w.branch
            || git::text(&w.repo, &["rev-parse", "HEAD^{tree}"])? != self.tree
        {
            return Ok(false);
        }
        let range = format!("{}..HEAD", w.base);
        let base = git::text(&w.repo, &["merge-base", &w.base, "HEAD"])?;
        if base != w.base || !git::text(&w.repo, &["rev-list", "--merges", &range])?.is_empty() {
            return Ok(false);
        }
        let files = w.changed_files()?;
        if content(&w.repo, &files)? != self.files {
            return Ok(false);
        }
        // A transient out-of-scope edit must not enter the target's history.
        let paths = git::run(
            &w.repo,
            &[
                "log",
                "--format=",
                "--no-renames",
                "--name-only",
                "-z",
                &range,
            ],
        )?;
        let listed: BTreeSet<&Path> = files.iter().map(Path::new).collect();
        for item in paths.split(|b| *b == 0).filter(|i| !i.is_empty()) {
            let p = std::str::from_utf8(item)
                .map_err(|_| say("integration-proof-file-path-isn-t", &[]))?;
            if !listed.contains(Path::new(p)) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
