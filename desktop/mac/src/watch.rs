//! Told by the system when something in a folder changes, however deep.

use crate::ui::run::later;
use objc2::rc::Retained;
use objc2_core_foundation::{CFRunLoop, CFString, kCFRunLoopCommonModes};
use objc2_foundation::{NSArray, NSString};
use std::ffi::c_void;
use std::ptr;

#[repr(C)]
struct Context {
    version: isize,
    info: *mut c_void,
    retain: *const c_void,
    release: *const c_void,
    describe: *const c_void,
}
type Heard =
    extern "C-unwind" fn(*const c_void, *mut c_void, usize, *mut c_void, *const u32, *const u64);
const SINCE_NOW: u64 = u64::MAX;

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C-unwind" {
    fn FSEventStreamCreate(
        allocator: *const c_void,
        heard: Heard,
        context: *mut Context,
        paths: *const c_void,
        since: u64,
        latency: f64,
        flags: u32,
    ) -> *mut c_void;
    fn FSEventStreamScheduleWithRunLoop(
        stream: *mut c_void,
        run: *const c_void,
        mode: *const c_void,
    );
    fn FSEventStreamStart(stream: *mut c_void) -> u8;
    fn FSEventStreamStop(stream: *mut c_void);
    fn FSEventStreamInvalidate(stream: *mut c_void);
    fn FSEventStreamRelease(stream: *mut c_void);
}

type Act = Box<dyn Fn()>;
pub struct Watch {
    stream: *mut c_void,
    act: *mut Act,
}
extern "C-unwind" fn heard(
    _: *const c_void,
    info: *mut c_void,
    _: usize,
    _: *mut c_void,
    _: *const u32,
    _: *const u64,
) {
    // SAFETY: the stream is stopped before what it tells is let go, and both happen on the main thread.
    let act = unsafe { &*(info as *const Act) };
    act();
}
impl Watch {
    pub fn new(folder: &str, act: impl Fn() + Clone + 'static) -> Option<Watch> {
        let act: Act = Box::new(move || later(act.clone()));
        let act = Box::into_raw(Box::new(act));
        let mut context = Context {
            version: 0,
            info: act.cast(),
            retain: ptr::null(),
            release: ptr::null(),
            describe: ptr::null(),
        };
        let paths = NSArray::from_retained_slice(&[NSString::from_str(folder)]);
        // SAFETY: an array of text and a run loop are the same things to both frameworks, and the stream copies the context.
        unsafe {
            let stream = FSEventStreamCreate(
                ptr::null(),
                heard,
                &mut context,
                Retained::as_ptr(&paths).cast(),
                SINCE_NOW,
                0.2,
                0,
            );
            let w = Watch { stream, act };
            if stream.is_null() {
                return None;
            }
            let run = CFRunLoop::main()?;
            let mode: &CFString = kCFRunLoopCommonModes?;
            FSEventStreamScheduleWithRunLoop(
                stream,
                (&raw const *run).cast(),
                (&raw const *mode).cast(),
            );
            (FSEventStreamStart(stream) != 0).then_some(w)
        }
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        // SAFETY: both were made by `new` and are let go once.
        unsafe {
            if !self.stream.is_null() {
                FSEventStreamStop(self.stream);
                FSEventStreamInvalidate(self.stream);
                FSEventStreamRelease(self.stream);
            }
            drop(Box::from_raw(self.act));
        }
    }
}
