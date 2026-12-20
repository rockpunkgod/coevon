//! Isolated Git workspaces. Creating one never stages, commits or stashes the original.
mod external;
use crate::git::{self, Identity};
use crate::i18n::say;
pub use external::{ExternalMap, ExternalRestore, EXTERNAL_MAP};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

pub fn clean(repo: &Path) -> Result<(), String> {
    if !git::run(
        repo,
        &["status", "--porcelain=v1", "--untracked-files=all", "-z"],
    )?
    .is_empty()
    {
        return Err(say("worktree-dispatch-needs-clean-git", &[]));
    }
    for state in [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "rebase-apply",
        "rebase-merge",
    ] {
        if repo
            .join(git::text(repo, &["rev-parse", "--git-path", state])?)
            .exists()
        {
            return Err(say("worktree-git-merge-or-rebase", &[]));
        }
    }
    Ok(())
}
/// A disposable checkout starting at an exact host-selected commit.
pub fn detached(repo: &Path, directory: &Path, start: &str) -> Result<(), String> {
    git::run(
        repo,
        &[
            "worktree",
            "add",
            "--detach",
            "--",
            directory.to_str().ok_or("non UTF-8 worktree")?,
            start,
        ],
    )?;
    Ok(())
}
pub fn release_detached(repo: &Path, directory: &Path) -> Result<(), String> {
    git::run(
        repo,
        &[
            "worktree",
            "remove",
            "--force",
            "--",
            directory.to_str().ok_or("non UTF-8 worktree")?,
        ],
    )?;
    Ok(())
}

/// Stable within a checkout even when a moved file has been completely rewritten.
pub fn file_identity(path: &Path) -> std::io::Result<Option<[u64; 2]>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => m,
        Ok(_) => return Ok(None),
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(None)
        }
        Err(e) => return Err(e),
    };
    #[cfg(windows)]
    let (volume, index) = {
        use std::os::windows::{fs::MetadataExt, io::AsRawHandle};
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };
        if metadata.file_attributes() & 0x400 != 0 {
            return Ok(None);
        }
        let file = fs::File::open(path)?;
        let mut info = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
        // The file owns a live handle and the API initializes the entire structure on success.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let info = unsafe { info.assume_init() };
        (
            u64::from(info.dwVolumeSerialNumber),
            (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        )
    };
    #[cfg(unix)]
    let (volume, index) = {
        use std::os::unix::fs::MetadataExt;
        (metadata.dev(), metadata.ino())
    };
    Ok((index != 0).then_some([volume, index]))
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Worktree {
    pub main: PathBuf,
    pub original_map: PathBuf,
    pub repo: PathBuf,
    pub map: PathBuf,
    pub base: String,
    pub branch: String,
    pub target: String,
}
impl Worktree {
    pub fn create(repo: &Path, map: &Path, storage: &Path) -> Result<Self, String> {
        let repo = dunce::canonicalize(repo).map_err(|e| e.to_string())?;
        let top = dunce::canonicalize(git::text(&repo, &["rev-parse", "--show-toplevel"])?)
            .map_err(|e| e.to_string())?;
        if top != repo {
            return Err(say("worktree-needs-root-folder-git", &[]));
        }
        clean(&repo)?;
        let target = git::text(&repo, &["symbolic-ref", "--short", "HEAD"])?;
        let base = git::text(&repo, &["rev-parse", "HEAD"])?;
        let original_map = dunce::canonicalize(map).map_err(|e| e.to_string())?;
        let inside = original_map.strip_prefix(&repo).ok();
        if let Some(rel) = inside {
            let spec = format!(
                "{}:{}",
                base,
                rel.to_str().ok_or("non UTF-8 map")?.replace('\\', "/")
            );
            if git::text(&repo, &["cat-file", "-t", &spec])? != "blob" {
                return Err(say("worktree-map-isn-t-committed", &[]));
            }
        }
        // Storage must exist and be outside the original checkout, including directory junction aliases.
        let parent = dunce::canonicalize(storage).map_err(|e| e.to_string())?;
        if parent.starts_with(&repo) {
            return Err(say("worktree-task-folder-must-be", &[]));
        }
        let folder = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(&parent)
            .map_err(|e| e.to_string())?
            .keep();
        let id = folder
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or(say("mod-not-valid-task-folder", &[]))?;
        let work = folder.join("work");
        let branch = format!("archmap/{id}");
        let work_arg = work.to_str().ok_or("non UTF-8 path")?;
        git::run(
            &repo,
            &["worktree", "add", "-b", &branch, "--", work_arg, &base],
        )?;
        let task_map = match inside {
            Some(rel) => work.join(rel),
            None => {
                let f = folder.join("map").join(
                    original_map
                        .file_name()
                        .ok_or(say("worktree-map-path-has-no", &[]))?,
                );
                fs::create_dir(f.parent().unwrap())
                    .and_then(|_| fs::copy(&original_map, &f))
                    .map_err(|e| e.to_string())?;
                f
            }
        };
        let task = Self {
            main: repo,
            original_map,
            map: task_map,
            repo: work,
            base,
            branch,
            target,
        };
        let metadata = serde_json::to_vec_pretty(&task).map_err(|e| e.to_string())?;
        fs::write(folder.join("v31-worktree.json"), metadata).map_err(|e| e.to_string())?;
        clean(&task.main)?;
        if git::text(&task.main, &["symbolic-ref", "--short", "HEAD"])? != task.target
            || git::text(&task.main, &["rev-parse", "HEAD"])? != task.base
        {
            return Err(say(
                "worktree-original-branch-changed-during",
                &[("folder", &folder.display())],
            ));
        }
        Ok(task)
    }
    /// Returns both ends of renames, staged and unstaged files, and untracked paths.
    pub fn changed_files(&self) -> Result<BTreeSet<String>, String> {
        let changed = git::run(
            &self.repo,
            &[
                "diff",
                "--no-renames",
                "--name-only",
                "-z",
                &self.base,
                "--",
            ],
        )?;
        let added = git::run(
            &self.repo,
            &["ls-files", "--others", "--exclude-standard", "-z"],
        )?;
        changed
            .split(|b| *b == 0)
            .chain(added.split(|b| *b == 0))
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8(s.to_vec()).map_err(|e| e.to_string()))
            .collect()
    }
    pub fn snapshot(&self) -> Result<String, String> {
        use sha2::{Digest, Sha256};
        let id = Identity::capture(&self.repo)?;
        let map = git::digest_file(&self.map)?;
        Ok(format!(
            "{:x}",
            Sha256::digest(format!("{}\0{}\0{}", id.head, id.fingerprint, map))
        ))
    }
    /// Materialize Git objects with a disposable index in the task directory.
    /// The original and worktree indexes, commits, branches and refs remain untouched.
    pub fn tree_object(&self) -> Result<String, String> {
        let changed = self.changed_files()?;
        if changed.is_empty() {
            return git::text(&self.repo, &["rev-parse", "HEAD^{tree}"]);
        }
        let private = tempfile::tempdir_in(
            self.repo
                .parent()
                .ok_or(say("integration-task-folder-missing", &[]))?,
        )
        .map_err(|e| e.to_string())?;
        let pathspec = private.path().join("paths");
        let paths = changed
            .iter()
            .flat_map(|name| name.as_bytes().iter().copied().chain([0]))
            .collect::<Vec<u8>>();
        fs::write(&pathspec, paths).map_err(|e| e.to_string())?;
        let run = |args: &[&str]| -> Result<String, String> {
            let out = git::command()
                .arg("-C")
                .arg(&self.repo)
                .args(args)
                .env("GIT_INDEX_FILE", private.path().join("index"))
                .stdin(std::process::Stdio::null())
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(say(
                    "worktree-git-snapshot-failed",
                    &[("from_utf8_lossy", &String::from_utf8_lossy(&out.stderr))],
                ));
            }
            Ok(String::from_utf8_lossy(&out.stdout).trim().into())
        };
        run(&["read-tree", "HEAD"])?;
        run(&[
            "--literal-pathspecs",
            "add",
            "--all",
            "--pathspec-file-nul",
            &format!(
                "--pathspec-from-file={}",
                pathspec
                    .to_str()
                    .ok_or(say("worktree-task-folder-path-isn", &[]))?
            ),
        ])?;
        run(&["write-tree"])
    }
    /// Always perform a bounded read and signal truncation. Never execute diff/textconv helpers.
    pub fn diff(&self, limit: usize) -> Result<(Vec<u8>, bool), String> {
        let working = self.tree_object()?;
        self.diff_trees(&self.base, &working, limit)
    }
    pub fn diff_trees(
        &self,
        before: &str,
        after: &str,
        limit: usize,
    ) -> Result<(Vec<u8>, bool), String> {
        self.diff_scope(before, after, None, limit)
    }
    fn diff_command(&self, before: &str, after: &str) -> Result<std::process::Command, String> {
        if [before, after]
            .iter()
            .any(|s| !matches!(s.len(), 40 | 64) || !s.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err(say("worktree-not-valid-git-object", &[]));
        }
        let mut command = git::command();
        command
            .arg("-C")
            .arg(&self.repo)
            .args([
                "--literal-pathspecs",
                "diff",
                "--no-ext-diff",
                "--no-textconv",
                "--find-renames",
                before,
                after,
                "--",
            ])
            .stderr(std::process::Stdio::null());
        Ok(command)
    }
    /// Stream the same diff as the preview, without its byte limit, straight
    /// to a caller-created file. No unbounded output crosses the UI transport.
    pub fn write_diff(&self, output: &fs::File) -> Result<(), String> {
        let tree = self.tree_object()?;
        let out = output.try_clone().map_err(|e| e.to_string())?;
        let status = self
            .diff_command(&self.base, &tree)?
            .stdout(out)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("git diff failed".into());
        }
        Ok(())
    }
    pub fn diff_scope(
        &self,
        before: &str,
        after: &str,
        files: Option<&BTreeSet<String>>,
        limit: usize,
    ) -> Result<(Vec<u8>, bool), String> {
        use std::io::Read;
        if files.is_some_and(|names| names.is_empty()) {
            return Ok((Vec::new(), false));
        }
        let mut child = self
            .diff_command(before, after)?
            .args(files.into_iter().flatten())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut buf = vec![];
        let count = child
            .stdout
            .take()
            .ok_or("missing diff pipe")?
            .take(limit.saturating_add(1) as u64)
            .read_to_end(&mut buf)
            .map_err(|e| e.to_string())?;
        if count > limit {
            let _ = child.kill();
            let _ = child.wait();
            buf.truncate(limit);
            return Ok((buf, true));
        }
        if !child.wait().map_err(|e| e.to_string())?.success() {
            return Err("git diff failed".into());
        }
        Ok((buf, false))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dirty_refused_then_worktree_keeps_source_isolated() {
        let temp = tempfile::tempdir().unwrap();
        let repo = temp.path().join("repo");
        let store = temp.path().join("tasks");
        fs::create_dir(&store).unwrap();
        fs::create_dir(&repo).unwrap();
        git::run(&repo, &["init", "-q", "-b", "feature"]).unwrap();
        let map = repo.join("map.json");
        fs::write(&map, "{}").unwrap();
        git::run(&repo, &["add", "map.json"]).unwrap();
        git::run(
            &repo,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "baseline",
            ],
        )
        .unwrap();
        fs::write(repo.join("dirty"), "draft").unwrap();
        assert!(Worktree::create(&repo, &map, &store).is_err());
        assert!(store.read_dir().unwrap().next().is_none());
        fs::remove_file(repo.join("dirty")).unwrap();
        let wt = Worktree::create(&repo, &map, &store).unwrap();
        assert_eq!(wt.target, "feature");
        let before = wt.snapshot().unwrap();
        fs::write(wt.repo.join("new.rs"), "changed").unwrap();
        fs::write(&wt.map, "{ }").unwrap();
        assert_ne!(wt.snapshot().unwrap(), before);
        assert_eq!(
            wt.changed_files().unwrap(),
            BTreeSet::from(["map.json".into(), "new.rs".into()])
        );
        assert_eq!(fs::read_to_string(map).unwrap(), "{}");
        let (diff, truncated) = wt.diff(8).unwrap();
        assert_eq!(diff.len(), 8);
        assert!(truncated);
    }
}
