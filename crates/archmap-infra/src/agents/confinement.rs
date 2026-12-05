//! Offline Windows MXC probe in a fresh disposable worktree-shaped directory.
use super::*;

#[cfg(windows)]
pub fn probe_codex_confinement(scratch_root: &Path, cancel: &AtomicBool) -> Result<Probe, String> {
    let mut result = probe(Provider::Codex, cancel)?;
    for access in [Access::ReadOnly, Access::WorkspaceWrite] {
        verify_mode(access, scratch_root, cancel)?;
    }
    result.containment_verified = true;
    Ok(result)
}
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
            .args(["sandbox", "-c", CODEX_MXC, "-c"])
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
