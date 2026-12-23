//! Execute a user-confirmed test as argv inside the same verified sandbox
//! workspace policy. The host owns the output file and enforces the deadline.
use super::{contained::Contained, *};
use std::{
    fs::File,
    io::{Read, Write},
    process::{ExitStatus, Stdio},
    sync::{atomic::Ordering, mpsc},
    thread,
    time::Instant,
};

pub fn run_isolated_test(
    worktree: &Path,
    program: &Path,
    args: &[String],
    timeout: Duration,
    cancel: &AtomicBool,
    mut log: File,
) -> Result<ExitStatus, String> {
    require_native_execution()?;
    if !program.is_absolute() || !program.is_file() {
        return Err("Test executable must be an existing absolute path".into());
    }
    super::confinement::verify_mode(Access::WorkspaceWrite, &env::temp_dir(), cancel)?;
    let mut command = guarded_command(Provider::Codex, cancel)?;
    command
        .current_dir(worktree)
        .arg("sandbox")
        .args(CODEX_SANDBOX)
        .args(["-c", r#"sandbox_mode="workspace-write""#])
        .args(CODEX_WRITE_SCOPE)
        .args(["-c", "sandbox_workspace_write.network_access=false"]);
    // Compilers and test frameworks need a temporary folder. The shared one stays out of reach, so the test gets its own,
    // which is gone afterwards.
    #[cfg(not(windows))]
    let _temporary = {
        let folder = tempfile::Builder::new()
            .prefix("coevon-test-")
            .tempdir()
            .map_err(|e| e.to_string())?;
        let path = dunce::canonicalize(folder.path()).map_err(|e| e.to_string())?;
        command
            .arg("-c")
            .arg(format!(
                "sandbox_workspace_write.writable_roots={}",
                json!([path])
            ))
            .env("TMPDIR", &path);
        folder
    };
    command
        .arg("--")
        .arg(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child =
        Contained::spawn(command).map_err(|e| format!("Cannot launch sandboxed test: {e}"))?;
    let (tx, rx) = mpsc::sync_channel(16);
    fn copy(mut pipe: impl Read, tx: mpsc::SyncSender<Result<Vec<u8>, String>>) {
        let mut buf = [0u8; 8192];
        loop {
            match pipe.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if tx.send(Ok(buf[..n].to_vec())).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let _ = tx.send(Err(e.to_string()));
                    break;
                }
            }
        }
    }
    let stdout = child.stdout().ok_or("Missing stdout")?;
    let stderr = child.stderr().ok_or("Missing stderr")?;
    let out_tx = tx.clone();
    thread::spawn(move || copy(stdout, out_tx));
    thread::spawn(move || copy(stderr, tx));
    let start = Instant::now();
    let mut remaining = 8 * 1024 * 1024;
    let mut truncated = false;
    let outcome = (|| loop {
        if cancel.load(Ordering::Acquire) {
            return Err("Required test cancelled".into());
        }
        if start.elapsed() >= timeout {
            return Err("Required test timed out".into());
        }
        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok(block) => {
                let bytes = block?;
                let n = remaining.min(bytes.len());
                log.write_all(&bytes[..n]).map_err(|e| e.to_string())?;
                remaining -= n;
                if n != bytes.len() && !truncated {
                    log.write_all(b"\n[Host: output truncated after 8 MiB]\n")
                        .map_err(|e| e.to_string())?;
                    truncated = true;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if let Some(status) = child.all_ended().map_err(|e| e.to_string())? {
                    log.sync_all().map_err(|e| e.to_string())?;
                    return Ok(status);
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
    })();
    if outcome.is_err() {
        child
            .stop()
            .map_err(|e| format!("Cannot stop the test: {e}"))?;
    }
    outcome
}
