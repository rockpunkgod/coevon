use super::Worktree;
use crate::i18n::say;
use crate::{git, map_edit};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Stdio,
};

pub const EXTERNAL_MAP: &str = "@external-map";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ExternalMap {
    pub target: PathBuf,
    pub original_revision: String,
    pub candidate_digest: String,
    pub diff: String,
    pub truncated: bool,
}

/// The two versions are bound by the dispatch and merge journals, independently
/// of the editable map copy left in the task worktree.
#[derive(Debug, Clone, Eq, PartialEq, Serialize)]
pub struct ExternalRestore {
    pub backup: PathBuf,
    pub original_revision: String,
    pub applied_digest: String,
}

impl ExternalRestore {
    fn versions(&self, w: &Worktree, landed: bool) -> Result<(Vec<u8>, Vec<u8>), String> {
        let storage = w
            .repo
            .parent()
            .ok_or(say("integration-task-folder-missing", &[]))?;
        let map = &w.original_map;
        if map.starts_with(storage)
            || map.starts_with(&w.main)
            || !dunce::canonicalize(map).is_ok_and(|p| p == *map)
        {
            return Err(say("worktree-external-map-was-changed-again", &[]));
        }
        if self.backup.parent() != Some(storage)
            || !dunce::canonicalize(&self.backup).is_ok_and(|p| p == self.backup)
            || !self.backup.is_file()
        {
            return Err(say("worktree-external-map-backup-from-before", &[]));
        }
        let original = fs::read(&self.backup)
            .map_err(|_| say("worktree-external-map-backup-from-before-2", &[]))?;
        if map_edit::revision(map, &original)
            .map_err(|_| say("worktree-external-original-map-s-binding", &[]))?
            != self.original_revision
        {
            return Err(say("worktree-external-map-backup-from-before-3", &[]));
        }
        let current =
            fs::read(map).map_err(|_| say("worktree-external-map-was-changed-again", &[]))?;
        if !(landed && current == original)
            && format!("sha256:{:x}", Sha256::digest(&current)) != self.applied_digest
        {
            return Err(say("worktree-external-map-was-changed-again", &[]));
        }
        Ok((current, original))
    }

    pub fn is_restored(&self, w: &Worktree, landed: bool) -> Result<bool, String> {
        let (current, original) = self.versions(w, landed)?;
        Ok(landed && current == original)
    }

    /// Stage both files and hold the ordinary map writer lock across the Git
    /// fast-forward. A failed Git check leaves the published map intact.
    pub fn restore_after(
        &self,
        w: &Worktree,
        restored: bool,
        fast_forward: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        let _guard = map_edit::guard(&w.original_map)
            .map_err(|_| say("worktree-external-external-map-can-t", &[]))?;
        let (current, original) = self.versions(w, restored)?;
        if restored {
            if current != original {
                return Err(say("revert-revert-form-changed-prepare", &[]));
            }
            fast_forward()?;
        } else {
            let folder = w
                .repo
                .parent()
                .ok_or(say("integration-task-folder-missing", &[]))?;
            save_backup(folder, "external-before-revert-", &current)
                .map_err(|_| say("worktree-external-map-from-before-revert", &[]))?;
            let tmp = stage_map(&w.original_map, &original)
                .map_err(|_| say("worktree-external-restoring-map-backup-can", &[]))?;
            self.versions(w, false)?;
            fast_forward()?;
            self.versions(w, false)?;
            tmp.persist(&w.original_map)
                .map_err(|_| say("worktree-external-map-backup-can-t", &[]))?;
        }
        if fs::read(&w.original_map)
            .map_err(|_| say("worktree-external-restored-map-can-t", &[]))?
            != original
        {
            return Err(say("worktree-external-restored-map-s-content", &[]));
        }
        Ok(())
    }
}

fn save_backup(folder: &Path, prefix: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let mut backup = tempfile::Builder::new()
        .prefix(prefix)
        .suffix(".json")
        .tempfile_in(folder)
        .map_err(|e| e.to_string())?;
    backup
        .write_all(bytes)
        .and_then(|_| backup.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    backup
        .keep()
        .map(|(_, path)| path)
        .map_err(|e| e.to_string())
}

fn stage_map(map: &Path, bytes: &[u8]) -> Result<tempfile::NamedTempFile, String> {
    let mut tmp = tempfile::NamedTempFile::new_in(
        map.parent()
            .ok_or(say("worktree-external-map-folder-missing", &[]))?,
    )
    .map_err(|e| e.to_string())?;
    tmp.write_all(bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    Ok(tmp)
}

impl Worktree {
    pub fn external_diff(&self) -> Result<Option<ExternalMap>, String> {
        if self.map.starts_with(&self.repo) {
            return Ok(None);
        }
        self.check_external_paths()?;
        let original = fs::read(&self.original_map).map_err(|e| e.to_string())?;
        let prior = map_edit::revision(&self.original_map, &original)?;
        let candidate = git::digest_file(&self.map)?;
        if candidate == format!("sha256:{:x}", Sha256::digest(&original)) {
            return Ok(None);
        }
        let (diff, truncated) = self.external_patch_since(&self.original_map, 96 * 1024)?;
        if git::digest_file(&self.map)? != candidate
            || fs::read(&self.original_map).map_err(|e| e.to_string())? != original
        {
            return Err(say("worktree-external-external-map-changed-during", &[]));
        }
        Ok(Some(ExternalMap {
            target: self.original_map.clone(),
            original_revision: prior,
            candidate_digest: candidate,
            diff,
            truncated,
        }))
    }

    pub fn external_patch_since(
        &self,
        before: &Path,
        limit: usize,
    ) -> Result<(String, bool), String> {
        self.check_external_paths()?;
        let mut child = git::command()
            .current_dir(&self.repo)
            .args(["diff", "--no-index", "--no-ext-diff", "--no-textconv", "--"])
            .arg(before)
            .arg(&self.map)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        child
            .stdout
            .take()
            .ok_or(say("worktree-external-map-difference-output-missing", &[]))?
            .take(limit as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let truncated = bytes.len() > limit;
        if truncated {
            bytes.truncate(limit);
            let _ = child.kill();
        }
        let status = child.wait().map_err(|e| e.to_string())?;
        if !truncated && !matches!(status.code(), Some(0 | 1)) {
            return Err(say("worktree-external-external-map-comparison-failed", &[]));
        }
        let text = String::from_utf8_lossy(&bytes);
        let diff = text
            .lines()
            .skip_while(|s| !s.starts_with("@@"))
            .collect::<Vec<_>>()
            .join("\n");
        Ok((diff, truncated))
    }
    fn check_external_paths(&self) -> Result<(), String> {
        let storage = self
            .repo
            .parent()
            .ok_or(say("integration-task-folder-missing", &[]))?;
        let expected = storage.join("map").join(
            self.original_map
                .file_name()
                .ok_or(say("worktree-external-map-name-missing", &[]))?,
        );
        let exact = |path: &Path| dunce::canonicalize(path).is_ok_and(|p| p == path);
        if expected != self.map
            || !exact(&self.map)
            || !exact(&self.original_map)
            || self.original_map.starts_with(storage)
            || self.original_map.starts_with(&self.main)
        {
            return Err(say("worktree-external-external-map-s-binding", &[]));
        }
        Ok(())
    }

    /// Apply only the separately confirmed bytes, retaining the original in task storage.
    pub fn apply_external(&self, accepted: &ExternalMap) -> Result<PathBuf, String> {
        self.check_external_paths()?;
        let _guard = map_edit::guard(&self.original_map)?;
        if self.external_diff()?.as_ref() != Some(accepted) {
            return Err(say("worktree-external-external-map-s-review", &[]));
        }
        let old = fs::read(&self.original_map).map_err(|e| e.to_string())?;
        let new = fs::read(&self.map).map_err(|e| e.to_string())?;
        if map_edit::revision(&self.original_map, &old)? != accepted.original_revision
            || format!("sha256:{:x}", Sha256::digest(&new)) != accepted.candidate_digest
        {
            return Err(say("worktree-external-external-map-s-content", &[]));
        }
        let _: archmap_core::MapDocument =
            serde_json::from_slice(&new).map_err(|e| e.to_string())?;
        let backup = save_backup(
            self.repo
                .parent()
                .ok_or(say("integration-task-folder-missing", &[]))?,
            "external-before-",
            &old,
        )?;
        let tmp = stage_map(&self.original_map, &new)?;
        self.check_external_paths()?;
        if fs::read(&self.original_map).map_err(|e| e.to_string())? != old {
            return Err(say("worktree-external-original-map-changed-before", &[]));
        }
        tmp.persist(&self.original_map)
            .map_err(|e| e.error.to_string())?;
        Ok(backup)
    }
}
