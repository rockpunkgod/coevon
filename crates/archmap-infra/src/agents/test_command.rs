//! Execute a user-confirmed test as argv inside the same verified Windows MXC
//! workspace policy. The host owns the output file and enforces the deadline.
use super::*;
use process_wrap::std::{CommandWrap, KillOnDrop};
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
    if !cfg!(windows) {
        return Err("Required tests need the verified Windows MXC sandbox".into());
    }
    if !program.is_absolute() || !program.is_file() {
        return Err("Test executable must be an existing absolute path".into());
    }
    #[cfg(windows)]
    super::confinement::verify_mode(Access::WorkspaceWrite, &env::temp_dir(), cancel)?;
    let mut command = guarded_command(Provider::Codex, cancel)?;
    command
        .current_dir(worktree)
        .args([
            "sandbox",
            "-c",
            CODEX_MXC,
            "-c",
            r#"sandbox_mode="workspace-write""#,
        ])
        .args(CODEX_WRITE_SCOPE)
        .args(["-c", "sandbox_workspace_write.network_access=false", "--"])
        .arg(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut wrapper = CommandWrap::from(command);
    #[cfg(windows)]
    wrapper
        .wrap(process_wrap::std::CreationFlags(0x08000000))
        .wrap(process_wrap::std::JobObject);
    wrapper.wrap(KillOnDrop);
    let mut child = wrapper
        .spawn()
        .map_err(|e| format!("Cannot launch sandboxed test: {e}"))?;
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
    let stdout = child.stdout().take().ok_or("Missing stdout")?;
    let stderr = child.stderr().take().ok_or("Missing stderr")?;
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
                if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                    log.sync_all().map_err(|e| e.to_string())?;
                    return Ok(status);
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
    })();
    if outcome.is_err() {
        let _ = child.start_kill();
        let _ = child.wait();
    }
    outcome
}
