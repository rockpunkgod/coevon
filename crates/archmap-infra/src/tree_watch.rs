//! Being told when anything in a folder tree changes, without looking. On Windows a thread waits on the system's change
//! notifications for the folder and everything in it, so a window left open on a quiet project costs nothing; it says
//! "something changed" and leaves what changed to Git. Dropping the watch stops the thread at once. Elsewhere, the
//! caller is told to look every few seconds.
use std::path::Path;

/// A folder tree being watched; the watch ends when this is dropped.
pub struct TreeWatch {
    #[cfg(windows)]
    stop: windows::Event,
    #[cfg(windows)]
    thread: Option<std::thread::JoinHandle<()>>,
}

impl TreeWatch {
    /// Calls `changed` each time something in `dir` or below it changes. None when the folder cannot be watched (it
    /// does not exist, or this system cannot): then the caller looks every few seconds instead.
    pub fn start(dir: &Path, changed: impl Fn() + Send + 'static) -> Option<Self> {
        #[cfg(windows)]
        {
            windows::start(dir, changed)
        }
        #[cfg(not(windows))]
        {
            let _ = (dir, changed);
            None
        }
    }
}

#[cfg(windows)]
impl Drop for TreeWatch {
    fn drop(&mut self) {
        self.stop.set();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::TreeWatch;
    use std::{os::windows::ffi::OsStrExt, path::Path, ptr};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0},
        Storage::FileSystem::{
            CreateFileW, ReadDirectoryChangesW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED,
            FILE_LIST_DIRECTORY, FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME,
            FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE, FILE_SHARE_DELETE,
            FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
        },
        System::{
            Threading::{CreateEventW, SetEvent, WaitForMultipleObjects, INFINITE},
            IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
        },
    };

    /// A Windows event, closed when dropped.
    pub struct Event(HANDLE);
    // SAFETY: an event handle can be signalled and waited on from any thread.
    unsafe impl Send for Event {}
    unsafe impl Sync for Event {}

    impl Event {
        fn new(manual: bool) -> Option<Self> {
            // SAFETY: no security attributes, no name; the handle is owned by the returned value.
            let h = unsafe { CreateEventW(ptr::null(), i32::from(manual), 0, ptr::null()) };
            (!h.is_null()).then_some(Self(h))
        }
        pub fn set(&self) {
            // SAFETY: the handle is a valid event for as long as self lives.
            unsafe { SetEvent(self.0) };
        }
        fn duplicate(&self) -> Option<Self> {
            use windows_sys::Win32::{
                Foundation::{DuplicateHandle, DUPLICATE_SAME_ACCESS},
                System::Threading::GetCurrentProcess,
            };
            let mut out: HANDLE = ptr::null_mut();
            // SAFETY: duplicating a valid handle within this process into `out`.
            let ok = unsafe {
                DuplicateHandle(
                    GetCurrentProcess(),
                    self.0,
                    GetCurrentProcess(),
                    &mut out,
                    0,
                    0,
                    DUPLICATE_SAME_ACCESS,
                )
            };
            (ok != 0).then_some(Self(out))
        }
    }

    impl Drop for Event {
        fn drop(&mut self) {
            // SAFETY: closing the handle this value owns.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// The folder, opened for change notifications; closed when dropped.
    struct Folder(HANDLE);
    // SAFETY: the handle is only used by the watching thread once moved there.
    unsafe impl Send for Folder {}
    impl Drop for Folder {
        fn drop(&mut self) {
            // SAFETY: closing the handle this value owns.
            unsafe { CloseHandle(self.0) };
        }
    }

    pub fn start(dir: &Path, changed: impl Fn() + Send + 'static) -> Option<TreeWatch> {
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: a NUL-terminated path; the handle is owned by `Folder`.
        let h = unsafe {
            CreateFileW(
                wide.as_ptr(),
                FILE_LIST_DIRECTORY,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
                ptr::null_mut(),
            )
        };
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let folder = Folder(h);
        let stop = Event::new(true)?;
        let stopping = stop.duplicate()?;
        let done = Event::new(true)?;
        let thread = std::thread::spawn(move || watch(folder, stopping, done, changed));
        Some(TreeWatch {
            stop,
            thread: Some(thread),
        })
    }

    fn watch(folder: Folder, stop: Event, done: Event, changed: impl Fn()) {
        // The system writes what changed here; only that something did is used.
        let mut buffer = vec![0u64; 8 * 1024];
        let filter = FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_LAST_WRITE
            | FILE_NOTIFY_CHANGE_SIZE;
        loop {
            // SAFETY: a zeroed OVERLAPPED is valid; its event is reset by the system when the read starts.
            let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
            overlapped.hEvent = done.0;
            // SAFETY: the buffer and OVERLAPPED outlive the read: it is waited for or cancelled before either goes.
            let started = unsafe {
                ReadDirectoryChangesW(
                    folder.0,
                    buffer.as_mut_ptr().cast(),
                    (buffer.len() * 8) as u32,
                    1,
                    filter,
                    ptr::null_mut(),
                    &mut overlapped,
                    None,
                )
            };
            if started == 0 {
                return;
            }
            let handles = [done.0, stop.0];
            // SAFETY: two valid event handles.
            let woke = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) };
            let mut moved = 0u32;
            if woke != WAIT_OBJECT_0 {
                // Stopping (or a failed wait): cancel the read and wait for it to end before the buffer goes.
                // SAFETY: cancelling this handle's read, then waiting for it with the same OVERLAPPED.
                unsafe {
                    CancelIoEx(folder.0, &overlapped);
                    GetOverlappedResult(folder.0, &overlapped, &mut moved, 1);
                }
                return;
            }
            // SAFETY: the read signalled completion.
            if unsafe { GetOverlappedResult(folder.0, &overlapped, &mut moved, 0) } == 0 {
                return;
            }
            // A full buffer (moved == 0) also means "something changed".
            changed();
        }
    }
}

// The native watcher is Windows-only; elsewhere `start` returns None and callers poll, so there is nothing to test.
#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    #[test]
    fn a_change_deep_in_the_tree_is_told_and_dropping_the_watch_stops_it() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join("src/deep")).unwrap();
        let told = Arc::new(AtomicUsize::new(0));
        let count = told.clone();
        let watch = TreeWatch::start(temp.path(), move || {
            count.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100));
        std::fs::write(temp.path().join("src/deep/a.py"), "x = 1\n").unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while told.load(Ordering::SeqCst) == 0 && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(told.load(Ordering::SeqCst) > 0, "the change was told");
        let started = std::time::Instant::now();
        drop(watch);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "dropping stops at once"
        );
        assert!(TreeWatch::start(&temp.path().join("missing"), || {}).is_none());
    }
}
