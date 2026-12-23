// Coevon's window for macOS. The map engine and the background service are the same programs as on Windows and Linux; this
// one shows what they say, the way a Mac program does.

import AppKit
import CoevonCore

private final class Program: NSObject, NSApplicationDelegate {
    func applicationWillFinishLaunching(_ notification: Notification) { Notify.listen() }
    func applicationDidFinishLaunching(_ notification: Notification) {
        App.start(Launch(CommandLine.arguments))
        App.activate()
        #if DEBUG
        Drive.start()
        #endif
    }
    func application(_ application: NSApplication, open urls: [URL]) {
        if let p = urls.first(where: \.isFileURL)?.path { App.open(fromSystem: p) }
    }
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        guard App.hasStarted else { return .terminateNow }
        guard app.mayClose() else { return .terminateCancel }
        app.end()
        return .terminateLater
    }
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool { true }
    /// The menu of the program's picture in the Dock: projects opened lately.
    func applicationDockMenu(_ sender: NSApplication) -> NSMenu? { App.hasStarted ? .of(MenuBar.recent()) : nil }
    func applicationSupportsSecureRestorableState(_ app: NSApplication) -> Bool { true }
}

@MainActor private func launch() {
    // A program that has gone is an error where it is written to, not the end of this one.
    signal(SIGPIPE, SIG_IGN)
    let shared = Bundle.main.resourceURL ?? URL(fileURLWithPath: "/")
    Words.folder = Programs.setting("ARCHMAP_WORDS").map { URL(fileURLWithPath: $0) } ?? shared.appendingPathComponent("i18n")
    Sample.folder = Programs.setting("ARCHMAP_SAMPLE").map { URL(fileURLWithPath: $0) } ?? shared.appendingPathComponent("sample")
    Words.system = Locale.preferredLanguages
    Words.choose(WindowState().language)
    if Words.current.hasPrefix("ar") { Mirror.turnOn() }
    let program = Program()
    NSApplication.shared.setActivationPolicy(.regular)
    NSApplication.shared.delegate = program
    withExtendedLifetime(program) { NSApplication.shared.run() }
}
MainActor.assumeIsolated(launch)
