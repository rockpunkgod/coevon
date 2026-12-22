//! Work on the window's thread: futures, things done a moment later, and timers.

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_core_foundation::{CFRunLoop, kCFRunLoopCommonModes};
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

type Work = Pin<Box<dyn Future<Output = ()>>>;

thread_local! {
    static TASKS: RefCell<HashMap<u64, Work>> = Default::default();
    static NEXT: Cell<u64> = const { Cell::new(0) };
}

/// Has the window's thread do this at its next turn. Unlike the main dispatch queue, a run loop also does it while a menu or a
/// question is open.
fn post(act: impl Fn() + 'static) {
    let Some(main) = CFRunLoop::main() else {
        return;
    };
    // SAFETY: the block is run once, on the main thread, by the run loop that keeps it until then.
    unsafe {
        main.perform_block(
            kCFRunLoopCommonModes.map(|m| m.as_ref()),
            Some(&RcBlock::new(act)),
        )
    };
    main.wake_up();
}

struct Task(u64);
impl Wake for Task {
    fn wake(self: Arc<Self>) {
        let id = self.0;
        post(move || step(id));
    }
}
fn step(id: u64) {
    // Taken out while it runs, since it may start or finish others.
    let Some(mut work) = TASKS.with(|t| t.borrow_mut().remove(&id)) else {
        return;
    };
    let waker = Waker::from(Arc::new(Task(id)));
    // A task that wakes itself is stepped again only after it has been put back.
    if work.as_mut().poll(&mut Context::from_waker(&waker)) == Poll::Pending {
        TASKS.with(|t| t.borrow_mut().insert(id, work));
    }
}
pub fn go(work: impl Future<Output = ()> + 'static) {
    let id = NEXT.with(|n| n.replace(n.get() + 1));
    TASKS.with(|t| t.borrow_mut().insert(id, Box::pin(work)));
    post(move || step(id));
}

/// After what just changed has its place.
pub fn later(act: impl FnOnce() + 'static) {
    let act = Cell::new(Some(act));
    post(move || {
        if let Some(act) = act.take() {
            act();
        }
    });
}

fn timer(seconds: f64, again: bool, act: impl Fn() + 'static) -> Retained<NSTimer> {
    let block = RcBlock::new(move |_: NonNull<NSTimer>| act());
    // SAFETY: made and fired on the main thread, which is the only one that has windows.
    unsafe {
        let t = NSTimer::timerWithTimeInterval_repeats_block(seconds, again, &block);
        NSRunLoop::mainRunLoop().addTimer_forMode(&t, NSRunLoopCommonModes);
        t
    }
}
pub fn after(ms: u64, act: impl FnOnce() + 'static) {
    let act = Cell::new(Some(act));
    timer(ms as f64 / 1000.0, false, move || {
        if let Some(act) = act.take() {
            act();
        }
    });
}
/// Again and again until it says to stop.
pub fn every(ms: u64, act: impl Fn() -> bool + 'static) {
    let own: Rc<RefCell<Option<Retained<NSTimer>>>> = Default::default();
    let mine = own.clone();
    let t = timer(ms as f64 / 1000.0, true, move || {
        if !act() {
            if let Some(t) = mine.borrow_mut().take() {
                t.invalidate();
            }
        }
    });
    *own.borrow_mut() = Some(t);
}
pub async fn wait(ms: u64) {
    let (done, waiting) = futures_channel::oneshot::channel();
    after(ms, move || {
        let _ = done.send(());
    });
    let _ = waiting.await;
}
/// What the work came to, or nothing when it took longer than that.
pub async fn within<T>(ms: u64, work: impl Future<Output = T>) -> Option<T> {
    let (mut work, mut end) = (std::pin::pin!(work), std::pin::pin!(wait(ms)));
    std::future::poll_fn(|c| match work.as_mut().poll(c) {
        Poll::Ready(v) => Poll::Ready(Some(v)),
        Poll::Pending => end.as_mut().poll(c).map(|()| None),
    })
    .await
}
/// Runs something slow on a thread of its own.
pub async fn aside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (done, waiting) = futures_channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = done.send(work());
    });
    waiting.await.ok()
}

/// Runs once, a while after the last time it was asked to.
pub struct Timer {
    ms: u64,
    act: Rc<dyn Fn()>,
    due: RefCell<Option<Retained<NSTimer>>>,
}
impl Timer {
    pub fn new(ms: u64, act: impl Fn() + 'static) -> Self {
        Timer {
            ms,
            act: Rc::new(act),
            due: Default::default(),
        }
    }
    pub fn restart(&self) {
        self.stop();
        let act = self.act.clone();
        *self.due.borrow_mut() = Some(timer(self.ms as f64 / 1000.0, false, move || act()));
    }
    pub fn stop(&self) {
        if let Some(t) = self.due.borrow_mut().take() {
            t.invalidate();
        }
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        self.stop();
    }
}
