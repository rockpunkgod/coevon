// Work on the window's thread: things done a moment later, timers, and waiting.

import AppKit

/// Has the window's thread do this at its next turn, after what just changed has its place. Unlike the main dispatch queue, a
/// run loop also does it while a menu or a question is open. Any thread may ask.
func later(_ act: @escaping @MainActor () -> Void) {
    CFRunLoopPerformBlock(CFRunLoopGetMain(), CFRunLoopMode.commonModes.rawValue) { MainActor.assumeIsolated(act) }
    CFRunLoopWakeUp(CFRunLoopGetMain())
}
@discardableResult @MainActor func go(_ work: @escaping @MainActor () async -> Void) -> Task<Void, Never> { Task { await work() } }

@MainActor private func timer(_ ms: Int, again: Bool, _ act: @escaping @MainActor (Timer) -> Void) -> Timer {
    let t = Timer(timeInterval: Double(ms) / 1000, repeats: again) { t in MainActor.assumeIsolated { act(t) } }
    RunLoop.main.add(t, forMode: .common)
    return t
}
@MainActor func after(_ ms: Int, _ act: @escaping @MainActor () -> Void) { _ = timer(ms, again: false) { _ in act() } }
/// Again and again until it says to stop.
@MainActor func every(_ ms: Int, _ act: @escaping @MainActor () -> Bool) {
    _ = timer(ms, again: true) { t in if !act() { t.invalidate() } }
}
@MainActor func wait(_ ms: Int) async {
    await withCheckedContinuation { (done: CheckedContinuation<Void, Never>) in after(ms) { done.resume() } }
}
/// What the work came to, or nothing when it took longer than that. The work itself goes on.
@MainActor func within<T>(_ ms: Int, _ work: @escaping @MainActor () async -> T) async -> T? {
    await withCheckedContinuation { (done: CheckedContinuation<T?, Never>) in
        var open = true
        func end(_ v: T?) {
            guard open else { return }
            open = false
            done.resume(returning: v)
        }
        go { end(await work()) }
        after(ms) { end(nil) }
    }
}
/// Runs something slow on a thread of its own.
func aside<T>(_ work: @escaping () -> T) async -> T {
    await withCheckedContinuation { (done: CheckedContinuation<T, Never>) in
        Thread.detachNewThread { done.resume(returning: work()) }
    }
}

/// Runs once, a while after the last time it was asked to.
@MainActor final class Delay {
    private let ms: Int
    private let act: () -> Void
    private var due: Timer?
    init(_ ms: Int, _ act: @escaping () -> Void) { (self.ms, self.act) = (ms, act) }
    func restart() {
        stop()
        due = timer(ms, again: false) { [weak self] _ in self?.act() }
    }
    func stop() {
        due?.invalidate()
        due = nil
    }
    deinit { due?.invalidate() }
}
