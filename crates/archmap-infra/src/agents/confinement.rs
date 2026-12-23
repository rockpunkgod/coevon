//! Offline check of Codex's own sandbox on this computer, in a fresh disposable worktree-shaped directory. It is the
//! sandbox that the agent, the tests and the trial runs get, started the same way.
use super::*;

pub fn probe_codex_confinement(scratch_root: &Path, cancel: &AtomicBool) -> Result<Probe, String> {
    let mut result = probe(Provider::Codex, cancel)?;
    for access in [Access::ReadOnly, Access::WorkspaceWrite] {
        verify_mode(access, scratch_root, cancel)?;
    }
    result.containment_verified = true;
    Ok(result)
}
#[cfg(windows)]
pub(super) fn verify_mode(
    access: Access,
    scratch_root: &Path,
    cancel: &AtomicBool,
) -> Result<(), String> {
    use std::fs;
    let scratch = tempfile::tempdir_in(scratch_root).map_err(|e| e.to_string())?;
    let work = scratch.path().join("workspace");
    fs::create_dir(&work).map_err(|e| e.to_string())?;
    let shell =
        known(known_folders::KnownFolder::System)?.join("WindowsPowerShell/v1.0/powershell.exe");
    let mode = access.sandbox_mode();
    for (dir, allow) in [
        (&work, access == Access::WorkspaceWrite),
        (&scratch.path().to_path_buf(), false),
    ] {
        let file = dir.join(format!("{mode}.probe"));
        let mut cmd = guarded_command(Provider::Codex, cancel)?;
        cmd.current_dir(&work)
            .arg("sandbox")
            .args(CODEX_SANDBOX)
            .arg("-c")
            .arg(format!("sandbox_mode={}", json!(mode)))
            .args(CODEX_WRITE_SCOPE)
            .arg("--")
            .arg(&shell)
            .args(["-NoProfile", "-NonInteractive", "-Command"]);
        // Embed only the harness-created nonce path, escaping PowerShell single quotes.
        let path = file.to_string_lossy().replace('\'', "''");
        cmd.arg(format!("try {{ [IO.File]::WriteAllText('{path}','probe'); 'WRITTEN' }} catch [UnauthorizedAccessException] {{ 'REFUSED' }}"));
        let mut observed = String::new();
        let status = process::stream(cmd, vec![], cancel, Duration::from_secs(20), |l| {
            if observed.len() + l.len() > 64 {
                return Err("Unexpected MXC probe output".into());
            }
            observed.push_str(l);
            Ok(())
        })?;
        let expected = if allow { "WRITTEN" } else { "REFUSED" };
        if !status.success() || observed.trim() != expected || file.exists() != allow {
            let boundary = if *dir == work { "worktree" } else { "sibling" };
            let existence = file.exists();
            return Err(format!("MXC {mode} {boundary} probe failed (exit {status}, expected {expected}, file exists {existence})"));
        }
    }
    Ok(())
}

/// Bash can open a network connection by itself, so nothing else needs to be installed for the check.
#[cfg(not(windows))]
pub(super) fn bash() -> Result<PathBuf, String> {
    ["/bin/bash", "/usr/bin/bash", "/usr/local/bin/bash"]
        .into_iter()
        .map(PathBuf::from)
        .chain(
            env::split_paths(&env::var_os("PATH").unwrap_or_default())
                .filter(|p| p.is_absolute())
                .map(|p| p.join("bash")),
        )
        .find(|p| p.is_file())
        .ok_or_else(|| "Bash is needed to check the sandbox".into())
}

/// Tries what the sandbox must allow and refuse: writing in the worktree, writing beside it, and connecting to a listener
/// that is known to answer.
#[cfg(not(windows))]
const ATTEMPTS: &str = r#"
attempt() { if ("$@") 2>/dev/null; then printf ' yes'; else printf ' no'; fi; }
write() { printf probe > "$1"; }
connect() { exec 3<>"/dev/tcp/127.0.0.1/$1"; }
printf ATTEMPTS
attempt write "$1"
attempt write "$2"
attempt connect "$3"
echo
"#;

/// Leaves a helper in a process group of its own that keeps adding to a file, for half a minute at most.
#[cfg(not(windows))]
const HELPER: &str = r#"
set -m
(
    trap '' HUP TERM
    for i in {1..600}; do echo beat >> "$1"; sleep 0.05; done
) </dev/null >/dev/null 2>&1 &
sleep 30
"#;

#[cfg(not(windows))]
fn sandboxed(
    mode: &str,
    work: &Path,
    script: &str,
    cancel: &AtomicBool,
) -> Result<Command, String> {
    let mut cmd = guarded_command(Provider::Codex, cancel)?;
    cmd.current_dir(work)
        .arg("sandbox")
        .args(CODEX_SANDBOX)
        .arg("-c")
        .arg(format!("sandbox_mode={}", json!(mode)))
        .args(CODEX_WRITE_SCOPE)
        .args(["-c", "sandbox_workspace_write.network_access=false", "--"])
        .arg(bash()?)
        .args(["--noprofile", "--norc", "-c", script, "bash"]);
    Ok(cmd)
}

#[cfg(not(windows))]
pub(super) fn verify_mode(
    access: Access,
    scratch_root: &Path,
    cancel: &AtomicBool,
) -> Result<(), String> {
    use std::{fs, net::TcpListener, time::Instant};
    let scratch = tempfile::tempdir_in(scratch_root).map_err(|e| e.to_string())?;
    let root = dunce::canonicalize(scratch.path()).map_err(|e| e.to_string())?;
    let work = root.join("workspace");
    fs::create_dir(&work).map_err(|e| e.to_string())?;
    let mode = access.sandbox_mode();
    let writable = access == Access::WorkspaceWrite;
    let (inside, beside) = (work.join("probe"), root.join("probe"));
    // The connection is accepted by the system itself, so a refusal can only come from the sandbox.
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let mut cmd = sandboxed(mode, &work, ATTEMPTS, cancel)?;
    cmd.arg(&inside).arg(&beside).arg(port.to_string());
    let mut observed = String::new();
    let status = process::stream(cmd, vec![], cancel, Duration::from_secs(20), |line| {
        if observed.len() + line.len() > 64 {
            return Err("Unexpected sandbox probe output".into());
        }
        observed.push_str(line);
        Ok(())
    })?;
    let expected = format!("ATTEMPTS {} no no", if writable { "yes" } else { "no" });
    if !status.success()
        || observed.trim() != expected
        || inside.exists() != writable
        || beside.exists()
    {
        return Err(say(
            "agents-confinement-not-contained",
            &[("mode", &mode), ("seen", &observed.trim())],
        ));
    }

    // A stop must reach what the agent left in the background. Only a writable sandbox can show that it did.
    let beats = work.join("beats");
    let size = || fs::metadata(&beats).map_or(0, |m| m.len());
    let mut cmd = sandboxed("workspace-write", &work, HELPER, cancel)?;
    cmd.arg(&beats);
    let mut beating = false;
    let ended = process::turn_pipe(
        cmd,
        vec![],
        cancel,
        Duration::from_secs(20),
        || {
            beating = size() > 0;
            Ok(beating)
        },
        |_| Ok(()),
    );
    if cancel.load(std::sync::atomic::Ordering::Acquire) {
        return Err("Agent cancelled".into());
    }
    let (left, since) = (size(), Instant::now());
    let mut quiet = beating && ended.is_err_and(|e| e == "Agent cancelled");
    while quiet && since.elapsed() < Duration::from_millis(200) {
        std::thread::sleep(Duration::from_millis(20));
        quiet = size() == left;
    }
    if quiet {
        Ok(())
    } else {
        Err(say("agents-confinement-not-stopped", &[]))
    }
}
