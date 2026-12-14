//! One cancel flag for the whole program. On macOS and Linux the command line raises it on Ctrl-C or a request to stop
//! (SIGINT, SIGTERM): the code reader is then killed and temporary folders are removed while the work unwinds, instead
//! of being left behind (the reader runs in its own process group, so the terminal's Ctrl-C never reaches it). Nothing
//! raises it on Windows, where a job object ends the reader together with the program.
//!
//! Work that can be stopped takes `flag()`; `Index::refresh` and its variants without a flag of their own use it too.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, LazyLock,
};

static FLAG: LazyLock<Arc<AtomicBool>> = LazyLock::new(Arc::default);

/// The program's cancel flag, shared by everything that can be stopped.
pub fn flag() -> Arc<AtomicBool> {
    FLAG.clone()
}

/// Asks all work to stop. It cannot be taken back: the program is about to end.
pub fn request() {
    FLAG.store(true, Ordering::Release);
}

/// Whether the program was asked to stop.
pub fn requested() -> bool {
    FLAG.load(Ordering::Acquire)
}
