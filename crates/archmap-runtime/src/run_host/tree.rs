use archmap_infra::{git, worktree::Worktree};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::Path,
};

/// Include the index entries as well as working bytes; a stage-only change must be
/// attributable even when it restores the work tree to the original bytes.
pub(super) fn files(w: &Worktree) -> Result<BTreeMap<String, String>, String> {
    let mut state = BTreeMap::<String, String>::new();
    for bytes in git::run(&w.repo, &["ls-files", "--stage", "-z"])?
        .split(|b| *b == 0)
        .filter(|b| !b.is_empty())
    {
        let (entry, path) = std::str::from_utf8(bytes)
            .map_err(|_| "Non-UTF8 path")?
            .split_once('\t')
            .ok_or("Invalid Git index")?;
        state.entry(path.into()).or_default().push_str(entry);
    }
    for bytes in git::run(
        &w.repo,
        &["ls-files", "--others", "--exclude-standard", "-z"],
    )?
    .split(|b| *b == 0)
    .filter(|b| !b.is_empty())
    {
        state
            .entry(
                std::str::from_utf8(bytes)
                    .map_err(|_| "Non-UTF8 path")?
                    .into(),
            )
            .or_default();
    }
    for (path, identity) in state.iter_mut() {
        let abs = w.repo.join(path);
        match fs::symlink_metadata(&abs) {
            Ok(m) if m.file_type().is_symlink() => {
                let target = fs::read_link(abs).map_err(|e| e.to_string())?;
                let _ = write!(
                    identity,
                    ";link:{:x}",
                    Sha256::digest(target.as_os_str().as_encoded_bytes())
                );
            }
            Ok(m)
                if m.is_file()
                    && dunce::canonicalize(&abs)
                        .map_err(|e| e.to_string())?
                        .starts_with(&w.repo) =>
            {
                identity.push_str(&git::digest_file(&abs)?);
            }
            Ok(_) => return Err(format!("Unsupported entry outside scope: {path}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => identity.push_str(";deleted"),
            Err(e) => return Err(e.to_string()),
        }
    }
    if !w.map.starts_with(&w.repo) {
        state.insert("@external-map".into(), git::digest_file(&w.map)?);
    }
    Ok(state)
}

/// Bind the complete frozen file set, including absent paths, to observed Git and working bytes.
pub(super) fn scope_hash(
    files: &BTreeSet<String>,
    state: &BTreeMap<String, String>,
) -> Result<String, String> {
    let scope: BTreeMap<_, _> = files.iter().map(|k| (k, state.get(k))).collect();
    let bytes = serde_json::to_vec(&scope).map_err(|e| e.to_string())?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

pub(super) fn delta(
    a: &BTreeMap<String, String>,
    b: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    a.keys()
        .chain(b.keys())
        .filter(|k| a.get(*k) != b.get(*k))
        .cloned()
        .collect()
}

pub(super) fn check(w: &Worktree) -> Result<(), String> {
    for (repo, branch) in [(&w.repo, &w.branch), (&w.main, &w.target)] {
        if git::text(repo, &["symbolic-ref", "--short", "HEAD"])? != *branch
            || git::text(repo, &["rev-parse", "HEAD"])? != w.base
        {
            return Err("Branch or baseline changed since dispatch".into());
        }
    }
    if !git::run(
        &w.main,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    )?
    .is_empty()
    {
        return Err("Original checkout changed; task work retained".into());
    }
    Ok(())
}

pub(super) struct WriterLease(fs::File);

impl Drop for WriterLease {
    fn drop(&mut self) {
        // Unlock the open file description before closing our descriptor. On Unix
        // a concurrently forked child can briefly retain it until exec, despite CLOEXEC.
        // Closing alone would then keep the lock alive past this guard's scope.
        let _ = self.0.unlock();
    }
}

pub(super) fn lease(folder: &Path) -> Result<WriterLease, String> {
    // Keep the inode at a stable path. Crash recovery still relies on the OS
    // releasing the lock; deleting the file would race openers.
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join("v31-writer.lock"))
        .map_err(|e| e.to_string())?;
    file.try_lock()
        .map_err(|e| format!("Task worktree is leased: {e}"))?;
    Ok(WriterLease(file))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn writer_lease_releases_even_with_a_duplicated_descriptor() {
        let folder = tempfile::tempdir().unwrap();
        let owner = lease(folder.path()).unwrap();
        // Like a descriptor copied by fork before exec: this still refers to
        // the same open file description, not an independent open of the path.
        let inherited = owner.0.try_clone().unwrap();
        assert!(
            lease(folder.path()).is_err(),
            "live writers must be excluded"
        );
        drop(owner);
        let next = lease(folder.path()).expect("a finished writer must not block the next one");
        drop(inherited);
        assert!(
            lease(folder.path()).is_err(),
            "another live writer still owns it"
        );
        drop(next);
        assert!(lease(folder.path()).is_ok());
    }
}
