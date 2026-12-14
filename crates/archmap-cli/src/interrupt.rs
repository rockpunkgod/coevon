//! Ctrl-C and requests to stop (SIGINT, SIGTERM) on macOS and Linux. The code reader runs in a process group of its
//! own, so the terminal's Ctrl-C never reaches it, and the default handling would end Coevon at once: the reader kept
//! reading for up to two minutes and its temporary folders stayed behind. Instead the handler only wakes a thread, which
//! raises the program's cancel flag (`archmap_infra::cancel`). The work then stops the reader and unwinds, removing its
//! folders, and `main` ends with 130. Work that does not look at the flag (hashing, drawing, waiting for a client's next
//! request) is ended by the thread with 130 once it has had a moment to unwind.
use nix::sys::signal::{sigaction, SaFlags, SigAction, SigHandler, SigSet, Signal};
use std::{
    io::Read,
    os::{fd::IntoRawFd, unix::net::UnixStream},
    sync::atomic::{AtomicI32, Ordering},
    time::Duration,
};

/// How long the work has to stop by itself once asked to.
const GRACE: Duration = Duration::from_millis(1500);
/// The exit status of a program stopped by Ctrl-C.
pub const STOPPED: i32 = 130;

/// Where the handler writes a byte to wake the thread; none until it is set up.
static WAKE: AtomicI32 = AtomicI32::new(-1);

extern "C" fn on_signal(_: nix::libc::c_int) {
    let fd = WAKE.load(Ordering::Relaxed);
    if fd >= 0 {
        // write(2) is safe in a signal handler; a full socket only means a wake-up is pending already.
        unsafe { nix::libc::write(fd, [1u8].as_ptr().cast(), 1) };
    }
}

/// Installs the handlers, unless the signal was ignored when Coevon started (a background job of a shell without job
/// control is meant to survive the terminal's Ctrl-C).
pub fn install() {
    let Ok((mut wait, wake)) = UnixStream::pair() else {
        return;
    };
    if wake.set_nonblocking(true).is_err() {
        return;
    }
    let cancel = archmap_infra::cancel::flag();
    std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        loop {
            match wait.read(&mut byte) {
                Ok(1) => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                _ => return,
            }
        }
        cancel.store(true, Ordering::Release);
        std::thread::sleep(GRACE);
        std::process::exit(STOPPED);
    });
    // The other end stays open for the life of the program (the socket pair is close-on-exec, so no child inherits it).
    WAKE.store(wake.into_raw_fd(), Ordering::Relaxed);
    let action = SigAction::new(
        SigHandler::Handler(on_signal),
        SaFlags::SA_RESTART,
        SigSet::empty(),
    );
    for signal in [Signal::SIGINT, Signal::SIGTERM] {
        // SAFETY: the handler only reads an atomic and calls write(2).
        if let Ok(old) = unsafe { sigaction(signal, &action) } {
            if matches!(old.handler(), SigHandler::SigIgn) {
                // SAFETY: putting back the disposition the program started with.
                let _ = unsafe { sigaction(signal, &old) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::fd::AsRawFd;

    #[test]
    fn the_handler_wakes_through_the_socket() {
        let (mut wait, wake) = UnixStream::pair().unwrap();
        wake.set_nonblocking(true).unwrap();
        let before = WAKE.swap(wake.as_raw_fd(), Ordering::Relaxed);
        on_signal(0);
        WAKE.store(before, Ordering::Relaxed);
        let mut byte = [0u8; 1];
        assert_eq!(wait.read(&mut byte).unwrap(), 1);
        drop(wake);
    }
}
