//! Host-owned isolation shared by manual probes and generated tests.
use super::{local_name, trace, Workspace};
use crate::{agents, git, worktree};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    io::{Read, Seek},
    path::Path,
    sync::atomic::AtomicBool,
    time::Duration,
};

#[derive(Clone, Debug, Deserialize, Serialize, Ord, PartialOrd, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    pub file: String,
    pub symbol: String,
    pub line: usize,
}

pub(super) fn javascript(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|v| v.to_str()),
        Some("js" | "cjs" | "mjs" | "ts" | "cts" | "mts")
    )
}

pub(super) fn validate_files<'a>(
    ws: &Workspace,
    checkout: &Path,
    files: impl Iterator<Item = &'a str>,
    runtime: Option<bool>,
) -> Result<(), String> {
    let scope = ws
        .source
        .strip_prefix(&ws.repo)
        .map_err(|_| "WORKSPACE_MISMATCH")?;
    let listing = git::run(checkout, &["ls-files", "--cached", "-z"])?;
    let tracked: BTreeSet<_> = listing.split(|&b| b == 0).collect();
    for file in files {
        let path = Path::new(file);
        let js = javascript(path);
        // A manual probe must remain restricted to its chosen interpreter.
        let native = runtime.is_none() && super::boundary::native_source(file);
        if file.len() > 512
            || file
                .chars()
                .any(|c| c.is_control() || matches!(c, '"' | '<' | '>'))
            || (!js && !file.ends_with(".py") && !native)
            || runtime.is_some_and(|want| want != js)
            || !tracked.contains(file.as_bytes())
            || !path.starts_with(scope)
            || local_name(file).as_deref() != Some(file)
            || trace::dependency(file)
            || dunce::canonicalize(checkout.join(path)).ok().as_ref() != Some(&checkout.join(path))
            || !checkout.join(path).is_file()
        {
            return Err("Expected tracked project files for the selected runtime, relative to the repository".into());
        }
    }
    Ok(())
}

pub(super) fn head(ws: &Workspace) -> Result<String, String> {
    git::text(&ws.repo, &["rev-parse", "--verify", "HEAD"])
}

struct Checkout<'a> {
    repo: &'a Path,
    path: &'a Path,
    active: bool,
}

impl Checkout<'_> {
    fn release(&mut self) -> Result<(), String> {
        // Windows can hold a just-exited child's files for a little longer.
        self.active = false;
        let mut result = worktree::release_detached(self.repo, self.path);
        for delay in [60, 180] {
            if result.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(delay));
            result = worktree::release_detached(self.repo, self.path);
        }
        result
    }
}

impl Drop for Checkout<'_> {
    fn drop(&mut self) {
        if self.active {
            let _ = self.release();
        }
    }
}

// The caller obtains the commit from Git, never directly from client input.
// Keep the original error and report the checkout path if release fails.
pub(super) fn checkout<T>(
    ws: &Workspace,
    commit: &str,
    run: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    let scratch = tempfile::Builder::new()
        .prefix("coevon-probe-")
        .tempdir()
        .map_err(|e| e.to_string())?;
    let parent = dunce::canonicalize(scratch.path()).map_err(|e| e.to_string())?;
    if parent.starts_with(&ws.repo) {
        return Err("Temporary folder must be outside the checkout".into());
    }
    let path = parent.join("project");
    // A failed checkout hook can leave an already registered worktree behind.
    let added = match worktree::detached(&ws.repo, &path, commit) {
        Err(e) if !path.join(".git").is_file() => return Err(e),
        result => result,
    };
    let mut checkout = Checkout {
        repo: &ws.repo,
        path: &path,
        active: true,
    };
    let result = added.and_then(|()| run(&path));
    if let Err(e) = checkout.release() {
        let path = scratch.keep();
        let detail = result.err().unwrap_or_default();
        return Err(format!(
            "Cleanup failed at {}: {e}. {detail}",
            path.display()
        ));
    }
    result
}

pub(super) fn execute(
    checkout: &Path,
    program: &Path,
    args: &[String],
) -> Result<(bool, String), String> {
    let mut log = tempfile::tempfile().map_err(|e| e.to_string())?;
    let status = agents::run_isolated_test(
        checkout,
        program,
        args,
        Duration::from_secs(30),
        &AtomicBool::new(false),
        log.try_clone().map_err(|e| e.to_string())?,
    )?;
    log.rewind().map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    log.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    Ok((
        status.success(),
        String::from_utf8_lossy(&bytes).into_owned(),
    ))
}
