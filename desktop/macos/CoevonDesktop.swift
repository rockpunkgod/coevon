import AppKit
import Darwin
import CoreFoundation
import Foundation

private typealias Object = [String: Any]

private func jsonObject(_ data: Data) throws -> Object {
    guard let object = try JSONSerialization.jsonObject(with: data) as? Object else {
        throw DesktopError.message("Expected a JSON object from the bundled service.")
    }
    return object
}

private func decode<T: Decodable>(_ type: T.Type, _ object: Object) throws -> T {
    try JSONDecoder().decode(type, from: JSONSerialization.data(withJSONObject: object))
}

private struct Sidecars {
    let cli, host: URL

    init() throws {
        guard let executable = Bundle.main.executableURL else {
            throw DesktopError.message("Cannot locate the Coevon app bundle.")
        }
        let directory = executable.deletingLastPathComponent()
        cli = directory.appendingPathComponent("coevon")
        host = directory.appendingPathComponent("coevon-host")
        guard [cli, host].allSatisfy({ FileManager.default.isExecutableFile(atPath: $0.path) }) else {
            throw DesktopError.message("The app is incomplete. Install Coevon with both bundled helpers.")
        }
    }
}

// Keep draining oversized output without retaining it or blocking the engine's pipes.
private func readBounded(_ handle: FileHandle, limit: Int) throws -> Data {
    var result = Data()
    var overflow = false
    while let chunk = try handle.read(upToCount: 64 * 1024), !chunk.isEmpty {
        if result.count + chunk.count <= limit && !overflow { result.append(chunk) }
        else { overflow = true }
    }
    guard !overflow else { throw DesktopError.message("The bundled helper returned too much data.") }
    return result
}

private final class GuideRead {
    private let process = Process()
    init(executable: URL, project: ProjectBinding, environment: [String: String],
         completion: @escaping (Result<FeatureMap, Error>) -> Void) throws {
        let output = Pipe(), errors = Pipe(), readers = DispatchGroup()
        process.executableURL = executable
        process.arguments = ["--repo", project.repo, "--map", project.map, "guide"]
        process.currentDirectoryURL = URL(fileURLWithPath: project.repo, isDirectory: true)
        process.environment = environment
        process.standardOutput = output
        process.standardError = errors
        try process.run()
        // Pipe readers and process wait must all make progress concurrently.
        let queues = (DispatchQueue(label: "org.coevon.guide.output"), DispatchQueue(label: "org.coevon.guide.stderr"))
        final class Captures {
            var output: Result<Data, Error>?
            var errors: Result<Data, Error>?
        }
        let captures = Captures()
        readers.enter()
        queues.0.async {
            captures.output = Result { try readBounded(output.fileHandleForReading, limit: 64 * 1024 * 1024) }
            readers.leave()
        }
        readers.enter()
        queues.1.async {
            captures.errors = Result { try readBounded(errors.fileHandleForReading, limit: 128 * 1024) }
            readers.leave()
        }
        let started = process
        readers.notify(queue: .global(qos: .utility)) {
            started.waitUntilExit()
            let result = Result {
                guard started.terminationStatus == 0 else {
                    let detail = captures.errors.flatMap { try? $0.get() }
                        .map { String(decoding: $0, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines) }
                    throw DesktopError.message(detail.flatMap { $0.isEmpty ? nil : $0 } ?? "The feature-map reader failed.")
                }
                guard let data = try captures.output?.get() else {
                    throw DesktopError.message("The feature-map reader returned no data.")
                }
                return try FeatureMap.decode(data, currentRevision: project.revision)
            }
            DispatchQueue.main.async { completion(result) }
        }
    }
    func cancel() {
        if process.isRunning { process.terminate() }
    }
}

// Small transport only: policy, worktree creation, and provider execution stay in the Rust host.
private final class HostSession {
    typealias Reply = (Result<Any, Error>) -> Void
    private let process = Process(), input = Pipe(), output = Pipe(), errors = Pipe()
    private var pending: [Int: Reply] = [:]
    private var nextID = 0
    private(set) var ready = false
    private var closing = false
    var onReady: (() -> Void)?
    var onLost: ((String) -> Void)?
    var onState: ((String, Any) -> Void)?
    var onMessage: ((String, String) -> Void)?

    func start(executable: URL, environment: [String: String]) throws {
        process.executableURL = executable
        process.currentDirectoryURL = executable.deletingLastPathComponent()
        process.environment = environment
        process.standardInput = input
        process.standardOutput = output
        process.standardError = errors
        try process.run()
        let read = output.fileHandleForReading, stderr = errors.fileHandleForReading
        DispatchQueue.global(qos: .utility).async { _ = try? readBounded(stderr, limit: 128 * 1024) }
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            do {
                var data = Data(), chunk = [UInt8](repeating: 0, count: 64 * 1024)
                while true {
                    // A live JSONL pipe may contain only one short response.
                    // One POSIX read must not wait for a full 64 KiB or EOF.
                    let count = chunk.withUnsafeMutableBytes { buffer -> Int in
                        while true {
                            let n = Darwin.read(read.fileDescriptor, buffer.baseAddress, buffer.count)
                            if n >= 0 || errno != EINTR { return n }
                        }
                    }
                    guard count >= 0 else { throw DesktopError.message("Reading the bundled service failed.") }
                    guard count > 0 else { break }
                    data.append(contentsOf: chunk.prefix(count))
                    while let newline = data.firstIndex(of: 10) {
                        let line = Data(data.prefix(upTo: newline))
                        data.removeSubrange(...newline)
                        if !line.isEmpty {
                            let message = try jsonObject(line)
                            DispatchQueue.main.async { [weak self] in self?.receive(message) }
                        }
                    }
                    if data.count > 64 * 1024 * 1024 {
                        throw DesktopError.message("The host sent an oversized response.")
                    }
                }
                DispatchQueue.main.async { [weak self] in self?.fail("The background service disconnected.") }
            } catch {
                DispatchQueue.main.async { [weak self] in self?.fail(error.localizedDescription) }
            }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 15) { [weak self] in
            guard let self = self, !self.ready, !self.closing else { return }
            self.fail("The bundled service did not complete its startup handshake.")
        }
    }

    private func receive(_ message: Object) {
        guard !closing else { return }
        switch message["event"] as? String {
        case "ready":
            guard !ready, let protocolNumber = message["protocol"] as? NSNumber,
                  CFGetTypeID(protocolNumber) != CFBooleanGetTypeID(), protocolNumber.doubleValue == 1 else {
                fail("The app and background service have different protocol versions.")
                return
            }
            ready = true
            onReady?()
        case "state":
            if ready, let scope = message["scope"] as? String, let data = message["data"] {
                onState?(scope, data)
            }
        case "message":
            if ready, let text = message["text"] as? String {
                onMessage?(message["tone"] as? String ?? "", text)
            }
        default:
            guard ready, let id = message["id"] as? Int, let callback = pending.removeValue(forKey: id) else { return }
            if let error = message["error"] as? String { callback(.failure(DesktopError.message(error))) }
            else { callback(.success(message["result"] ?? NSNull())) }
        }
    }

    func call(_ method: String, _ params: Object = [:], reply: @escaping Reply) {
        guard ready, !closing, pending.count < 16 else {
            reply(.failure(DesktopError.message("The bundled service is disconnected or busy.")))
            return
        }
        nextID += 1
        let id = nextID
        pending[id] = reply
        do {
            var data = try JSONSerialization.data(withJSONObject: ["id": id, "method": method, "params": params])
            data.append(10)
            try input.fileHandleForWriting.write(contentsOf: data)
        } catch {
            fail("Could not send a request to the bundled service.")
            return
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 20) { [weak self] in
            guard let self = self, self.pending[id] != nil else { return }
            // Close on timeout rather than allow a late state/reply to authorize a different project.
            self.fail("The background service did not answer. Reopen the app before retrying.")
        }
    }

    func stop() {
        guard !closing else { return }
        closing = true
        ready = false
        try? input.fileHandleForWriting.close()
        let unfinished = pending
        pending.removeAll()
        for callback in unfinished.values { callback(.failure(DesktopError.message("The background service closed."))) }
    }
    private func fail(_ detail: String) {
        guard !closing else { return }
        stop()
        onLost?(detail)
    }
}

private final class ActionButton: NSButton {
    private let invoke: () -> Void
    init(_ title: String, id: String? = nil, action: @escaping () -> Void) {
        self.invoke = action
        super.init(frame: .zero)
        self.title = title
        bezelStyle = .rounded
        target = self
        self.action = #selector(clicked)
        if let id = id { setAccessibilityIdentifier(id) }
    }

    @objc private func clicked() { invoke() }
    required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }
}

private struct LaunchOptions {
    var repo, map: String?
    var smoke = false, selfTest = false
    init(_ args: [String]) throws {
        var i = 0
        while i < args.count {
            switch args[i] {
            case "--repo", "--map":
                guard i + 1 < args.count else { throw DesktopError.message("Provide a path after \(args[i]).") }
                let path = URL(fileURLWithPath: (args[i + 1] as NSString).expandingTildeInPath).standardizedFileURL.path
                if args[i] == "--repo" { repo = path } else { map = path }
                i += 1
            case "--feature-map-smoke": smoke = true
            case "--feature-map-self-test": selfTest = true
            // Finder may include a process serial number on older macOS versions.
            default:
                guard args[i].hasPrefix("-psn_") else { throw DesktopError.message("Unknown option: \(args[i]).") }
            }
            i += 1
        }
        guard (repo == nil) == (map == nil), !smoke || (repo != nil && !selfTest) else {
            throw DesktopError.message("--repo and --map must be supplied together. The smoke test requires both.")
        }
    }
}

#if COEVON_TEST_FIRST_MAP_SHEET_PROBE
// Compiled only in a separate disposable diagnostic build. This probe never
// alters, consumes, or repeats a key, and never affects the alert response.
@MainActor
private final class FirstMapSheetProbe {
    static let toggle = "COEVON_MAC_FIRST_MAP_SHEET_PROBE"
    private let sink: FileHandle
    private let tmpdirRelation: String
    private weak var parent, sheet: NSWindow?
    private weak var cancel, create: NSButton?
    private var monitor: Any?
    private var started = false, presented = false, sawReturn = false, completed = false

    init?(parent: NSWindow, sheet: NSWindow, cancel: NSButton, create: NSButton) {
        guard let output = Self.openFixtureSink() else { return nil }
        self.sink = output.handle
        self.tmpdirRelation = output.tmpdirRelation
        self.parent = parent
        self.sheet = sheet
        self.cancel = cancel
        self.create = create
    }

    private static func canonicalPath(_ path: String) -> String? {
        guard path.hasPrefix("/"), let real = path.withCString({ Darwin.realpath($0, nil) }) else { return nil }
        defer { Darwin.free(real) }
        return String(cString: real)
    }

    private static func openFixtureSink() -> (handle: FileHandle, tmpdirRelation: String)? {
        let env = ProcessInfo.processInfo.environment
        let homeSuffix = "/coevon"
        guard env[toggle] == "1", let home = env["COEVON_HOME"], home.hasSuffix(homeSuffix),
              canonicalPath(home) == home else { return nil }
        // The app-specific fixture home is a trusted *shape*, not a leaf path
        // from an environment variable. Never fall back to process TMPDIR.
        let fixture = String(home.dropLast(homeSuffix.count))
        let tmp = fixture + "/tmp"
        func ownedDirectory(_ path: String, privateRoot: Bool = false) -> Bool {
            var entry = stat()
            return path.withCString({ Darwin.lstat($0, &entry) }) == 0
                && (entry.st_mode & mode_t(S_IFMT)) == mode_t(S_IFDIR) && entry.st_uid == geteuid()
                && (!privateRoot || (entry.st_mode & 0o777) == 0o700)
        }
        guard fixture.split(separator: "/").last?.hasPrefix("coevon-first-map-") == true,
              ownedDirectory(fixture, privateRoot: true), ownedDirectory(home),
              canonicalPath(tmp) == tmp, ownedDirectory(tmp) else { return nil }
        // Only the fixture creates this fixed empty file. The writer never
        // creates, truncates, or follows a symlink, even in diagnostic builds.
        let leaf = tmp + "/coevon-first-map-sheet-probe.jsonl"
        let fd = leaf.withCString { Darwin.open($0, O_WRONLY | O_APPEND | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK) }
        guard fd >= 0 else { return nil }
        var file = stat()
        guard Darwin.fstat(fd, &file) == 0, (file.st_mode & mode_t(S_IFMT)) == mode_t(S_IFREG),
              (file.st_mode & 0o777) == 0o600, file.st_uid == geteuid(),
              file.st_nlink == 1, file.st_size == 0 else {
            _ = Darwin.close(fd)
            return nil
        }
        let relation: String
        if let supplied = env["TMPDIR"] {
            if let actual = canonicalPath(supplied) {
                relation = actual == tmp ? (supplied == actual ? "same-canonical" : "same-noncanonical") : "different"
            } else {
                relation = "unresolved"
            }
        } else {
            relation = "missing"
        }
        return (FileHandle(fileDescriptor: fd, closeOnDealloc: true), relation)
    }

    func start() {
        guard !completed, !started else { return }
        started = true
        // One app-local event for this visible sheet, only before dispatch.
        monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            self?.observeReturn(event)
            return event
        }
        emit("armed", ["monitor_armed": monitor != nil, "tmpdir_relation": tmpdirRelation])
        pollForPresentation(remaining: 40)
        // Keep the owner alive to guarantee token removal even if the sheet
        // is never completed. The local monitor records no event contents.
        DispatchQueue.main.asyncAfter(deadline: .now() + 30) { self.stopMonitor() }
    }

    func finish(_ response: NSApplication.ModalResponse) {
        guard !completed else { return }
        completed = true
        stopMonitor()
        let outcome = response == .alertFirstButtonReturn ? "cancel"
            : response == .alertSecondButtonReturn ? "create" : "other"
        emit("completion", ["outcome": outcome, "presented": presented, "return_observed": sawReturn])
        try? sink.close()
    }

    private func pollForPresentation(remaining: Int) {
        guard !completed, !presented, remaining > 0 else { return }
        if snapshotIfPresented() != nil { return }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) { [weak self] in
            self?.pollForPresentation(remaining: remaining - 1)
        }
    }

    private func observeReturn(_ event: NSEvent) {
        guard !completed, !sawReturn, !event.isARepeat, event.charactersIgnoringModifiers == "\r",
              event.modifierFlags.intersection([.command, .control, .option, .shift, .function]).isEmpty,
              var snapshot = snapshotIfPresented() else { return }
        sawReturn = true
        snapshot["event_window"] = windowKind(event.window)
        emit("return-observed", snapshot)
        DispatchQueue.main.async { [weak self] in self?.stopMonitor() }
    }

    private func snapshotIfPresented() -> Object? {
        guard let parent, let sheet, let cancel, let create,
              parent.attachedSheet === sheet, sheet.isVisible else { return nil }
        let key = NSApp.keyWindow
        let cell = sheet.defaultButtonCell
        let defaultButton = cell == nil ? "none"
            : cell === cancel.cell ? "cancel" : cell === create.cell ? "create" : "other"
        let snapshot: Object = [
            "key_window": windowKind(key),
            "sheet_first_responder": responderKind(sheet.firstResponder),
            "key_first_responder": responderKind(key?.firstResponder),
            "default_button": defaultButton,
            "cancel_key": keyKind(cancel.keyEquivalent), "create_key": keyKind(create.keyEquivalent),
            "cancel_plain": cancel.keyEquivalentModifierMask.isEmpty,
            "create_plain": create.keyEquivalentModifierMask.isEmpty,
            "app_active": NSApp.isActive,
        ]
        if !presented {
            presented = true
            var record = snapshot
            record["monitor_armed"] = monitor != nil
            emit("presented", record)
        }
        return snapshot
    }

    private func windowKind(_ candidate: NSWindow?) -> String {
        guard let candidate else { return "none" }
        return candidate === sheet ? "sheet" : candidate === parent ? "parent" : "other"
    }

    private func responderKind(_ candidate: NSResponder?) -> String {
        guard let candidate else { return "none" }
        if candidate === cancel { return "cancel" }
        if candidate === create { return "create" }
        if candidate is NSWindow { return "window" }
        if candidate is NSTextView || candidate is NSTextField { return "text" }
        return "other"
    }

    private func keyKind(_ key: String) -> String {
        switch key {
        case "\r": return "return"
        case "\u{1b}": return "escape"
        case "": return "none"
        default: return "other"
        }
    }

    private func emit(_ phase: String, _ values: Object) {
        var record = values
        record["version"] = 1
        record["dialog"] = 1
        record["phase"] = phase
        guard var data = try? JSONSerialization.data(withJSONObject: record, options: [.sortedKeys]),
              data.count <= 768 else { return }
        data.append(0x0a)
        try? sink.write(contentsOf: data)
    }

    private func stopMonitor() {
        guard let token = monitor else { return }
        monitor = nil
        NSEvent.removeMonitor(token)
    }
}
#endif
private final class Desktop: NSObject, NSApplicationDelegate, NSWindowDelegate, NSTableViewDelegate, NSTableViewDataSource, NSSearchFieldDelegate {
    enum Panel { case plan, evidence, code, explain, review, tasks }

    private let options: LaunchOptions, sidecars: Sidecars
    private let host = HostSession()
    private let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1110, height: 760),
                                  styleMask: [.titled, .closable, .miniaturizable, .resizable],
                                  backing: .buffered, defer: false)
    private let search = NSSearchField(), table = NSTableView(), goal = NSTextField()
    private let summaryTitle = NSTextField(labelWithString: ""), status = NSTextField(labelWithString: "")
    private let coverage = NSTextField(labelWithString: ""), heading = NSTextField(labelWithString: "Feature Map")
    private let reading = NSTextView.scrollableTextView(), controls = NSStackView()
    private var report: NSTextView {
        // AppKit supplies the text view and its scrolling/layout defaults together.
        reading.documentView as! NSTextView
    }
    private var environment: [String: String]
    private var target: (repo: String, map: String)?
    private var firstMap: FirstMapIntake?, firstMapBindingTimer = false
    private var firstMapNotice: (ProjectBinding, String)?
#if COEVON_TEST_FIRST_MAP_SHEET_PROBE
    private var observedFirstMapSheet = false
#endif
    private var project: ProjectBinding?, hasBoundProject = false
    private var projectMapEmpty: Bool?, firstMapReadOnly: ProjectBinding?
    private var projectButtons: [NSButton] = []
    private var map: FeatureMap?, names: [String] = [], visible: [Int] = []
    private var load: GuideRead?, loadID = 0
    private var chosen: Set<String> = []
    private var focusedID: String?
    private var focus: Int? { focusedID.flatMap { id in map?.groups.firstIndex { $0.id == id } } }
    private var panel: Panel = .plan
    private var review: Object?, tasks: [Object] = [], task: Object?, drill: Object?
    // A task title is not its identity. A retry can reuse a worktree and task ID.
    private struct ReportRound: Equatable {
        let id: String, attempt: UInt64? // nil is the explicitly legacy, roundless card
        static func unsigned(_ raw: Any?) -> UInt64? {
            guard let number = raw as? NSNumber, CFGetTypeID(number) != CFBooleanGetTypeID(),
                  ["c", "C", "s", "S", "i", "I", "l", "L", "q", "Q"].contains(String(cString: number.objCType))
            else { return nil }
            return UInt64(number.stringValue)
        }

        init?(_ card: Object) {
            guard let id = card["id"] as? String, !id.isEmpty else { return nil }
            self.id = id
            if let n = Self.unsigned(card["attempt"]), n > 0 { attempt = n }
            else if card["group"] as? String == "legacy", card["attempt"] is NSNull { attempt = nil }
            else { return nil }
        }

        func matches(_ detail: Object?) -> Bool {
            guard let detail, detail["id"] as? String == id,
                  let legacy = detail["legacy"] as? NSNumber, CFGetTypeID(legacy) == CFBooleanGetTypeID()
            else { return false }
            if let attempt { return !legacy.boolValue && Self.unsigned(detail["attempt"]) == attempt }
            return legacy.boolValue && Self.unsigned(detail["attempt"]) == 0
        }

        var label: String { attempt.map { "round \($0)" } ?? "legacy" }
    }
    private struct ReportDiffBinding: Equatable {
        let project: ProjectBinding
        let round: ReportRound
        let generation: Int
        let worktree, base: String
    }

    private struct ReportDiffPreview: Equatable {
        let files: [String]
        let text: String
        let truncated: Bool
        let stamp: String?

        init?(_ task: Object) {
            guard let changes = task["changes"] as? Object,
                  let files = changes["files"] as? [String], let text = changes["diff"] as? String,
                  let cut = changes["truncated"] as? NSNumber, CFGetTypeID(cut) == CFBooleanGetTypeID()
            else { return nil }
            if let stamp = task["stamp"] as? String, !stamp.isEmpty { self.stamp = stamp }
            else if task["stamp"] is NSNull { self.stamp = nil }
            else { return nil }
            self.files = files
            self.text = text
            truncated = cut.boolValue
        }
    }

    private struct ReportDiffRead: Equatable {
        let id = UUID()
        let binding: ReportDiffBinding
    }

    private var selectedReport: ReportRound?, openedReport: ReportRound?
    private var reportGeneration = 0
    private var reportDiffRead: ReportDiffRead?
    private var reportDiff: (binding: ReportDiffBinding, preview: ReportDiffPreview)?
    private struct TrialRequest {
        let project: ProjectBinding
        let groups, files: [String]
    }
    private var requestedTrial: TrialRequest?
    private var ownReviewToken: String?
    private var drillPath: [Object] = []
    private var drillID = 0, drillPending = false
    private var sourcePreview: String?
    private var preparing = false, strict = false, actionPending = false, opening = false
    private var pinned: String?
    private var renderingTable = false, ranSmoke = false

    init(_ options: LaunchOptions) throws {
        self.options = options
        let sidecars = try Sidecars()
        self.sidecars = sidecars
        var env = ProcessInfo.processInfo.environment
#if COEVON_TEST_FIRST_MAP_SHEET_PROBE
        env[FirstMapSheetProbe.toggle] = nil
#endif
        env["ARCHMAP_CLI"] = sidecars.cli.path
        if options.smoke {
            let root = FileManager.default.temporaryDirectory.appendingPathComponent("coevon-mac-smoke-\(UUID().uuidString)")
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false,
                                                    attributes: [.posixPermissions: 0o700])
            env["HOME"] = root.path
            env["XDG_CONFIG_HOME"] = root.path
            env["XDG_DATA_HOME"] = root.path
            env["XDG_CACHE_HOME"] = root.path
            env["ARCHMAP_DESKTOP_STATE"] = root.appendingPathComponent("workspace.json").path
            env["ARCHMAP_TASK_ROOT"] = root.appendingPathComponent("tasks").path
            env["ARCHMAP_DATA_DIR"] = root.appendingPathComponent("data").path
            env["ARCHMAP_ACTIVITY_ROOT"] = root.appendingPathComponent("activity").path
            env["COEVON_CBM"] = nil
            env["ARCHMAP_CBM"] = nil
            env["ARCHMAP_LEGACY_DATA_DIR"] = root.appendingPathComponent("no-legacy").path
        }
        self.environment = env
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        buildWindow()
        host.onReady = { [weak self] in
            guard let self = self else { return }
            if let repo = self.options.repo, let map = self.options.map { self.open(repo: repo, map: map) }
            else { self.render(); self.setStatus("Open a source folder or choose an existing map. Nothing starts unlocked.") }
        }
        host.onLost = { [weak self] message in
            guard let self = self else { return }
            self.firstMap = nil
            self.firstMapBindingTimer = false
            self.loadID += 1
            self.load?.cancel()
            self.load = nil
            self.project = nil
            self.resetMap(clearGoal: false)
            self.panel = .plan
            self.render()
            self.setStatus(message)
            if self.options.smoke { self.endSmoke(error: message) }
        }
        host.onMessage = { [weak self] tone, text in
            guard let self = self else { return }
            if tone == "danger", self.selectedReport != nil {
                // openTask may retain an old detail and report a read error as a
                // danger event before an otherwise successful RPC acknowledgement.
                self.selectReport(self.selectedReport)
                if self.panel == .tasks { self.render() }
            }
            self.setStatus(text)
            if self.options.smoke && self.map == nil && tone == "danger" { self.endSmoke(error: text) }
        }
        host.onState = { [weak self] scope, value in self?.state(scope, value) }
        do { try host.start(executable: sidecars.host, environment: environment) }
        catch {
            setStatus(error.localizedDescription)
            if options.smoke { endSmoke(error: error.localizedDescription) }
        }
        if options.smoke {
            DispatchQueue.main.asyncAfter(deadline: .now() + 90) { [weak self] in self?.endSmoke(error: "native window did not finish its smoke test") }
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationWillTerminate(_ notification: Notification) { host.stop(); load?.cancel() }

    private func buildWindow() {
        window.title = "Coevon · Feature Map — macOS Preview"
        window.minSize = NSSize(width: 840, height: 590)
        window.delegate = self
        window.isReleasedWhenClosed = false
        let root = NSView()
        window.contentView = root
        let main = NSStackView()
        main.orientation = .vertical
        main.alignment = .leading
        main.spacing = 10
        main.translatesAutoresizingMaskIntoConstraints = false
        root.addSubview(main)
        NSLayoutConstraint.activate([
            main.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 20),
            main.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -20),
            main.topAnchor.constraint(equalTo: root.topAnchor, constant: 16),
            main.bottomAnchor.constraint(equalTo: root.bottomAnchor, constant: -14)
        ])

        heading.font = .systemFont(ofSize: 26, weight: .semibold)
        let spacer = NSView()
        spacer.setContentHuggingPriority(.defaultLow, for: .horizontal)
        let open = ActionButton("Open Project…", id: "GuideOpen") { [weak self] in self?.pickProject() }
        let refresh = ActionButton("Reload", id: "GuideReload") { [weak self] in self?.reloadCurrent() }
        let taskButton = ActionButton("Change Reports", id: "GuideReports") { [weak self] in
            guard let self = self, self.firstMap == nil else { return }
            self.panel = .tasks
            self.render()
            self.request("refreshTasks")
        }
        projectButtons = [open, refresh, taskButton]
        let toolbar = NSStackView(views: [heading, spacer, taskButton, refresh, open])
        toolbar.spacing = 8
        main.addArrangedSubview(toolbar)
        toolbar.widthAnchor.constraint(equalTo: main.widthAnchor).isActive = true

        coverage.textColor = .secondaryLabelColor
        coverage.setAccessibilityIdentifier("GuideCoverage")
        coverage.lineBreakMode = .byTruncatingTail
        main.addArrangedSubview(coverage)
        coverage.widthAnchor.constraint(equalTo: main.widthAnchor).isActive = true

        let sideBySide = NSStackView()
        sideBySide.alignment = .top
        sideBySide.spacing = 14
        let left = NSStackView(), right = NSStackView()
        for pane in [left, right] {
            pane.orientation = .vertical
            pane.alignment = .leading
            pane.spacing = 8
            sideBySide.addArrangedSubview(pane)
            pane.heightAnchor.constraint(equalTo: sideBySide.heightAnchor).isActive = true
        }
        left.widthAnchor.constraint(equalTo: sideBySide.widthAnchor, multiplier: 0.5, constant: -7).isActive = true
        main.addArrangedSubview(sideBySide)
        sideBySide.widthAnchor.constraint(equalTo: main.widthAnchor).isActive = true
        sideBySide.setContentHuggingPriority(.defaultLow, for: .vertical)

        search.placeholderString = "Search features, routes, or files"
        search.setAccessibilityIdentifier("GuideSearch")
        search.delegate = self
        left.addArrangedSubview(search)
        search.widthAnchor.constraint(equalTo: left.widthAnchor).isActive = true

        let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("feature"))
        column.resizingMask = .autoresizingMask
        table.addTableColumn(column)
        table.columnAutoresizingStyle = .lastColumnOnlyAutoresizingStyle
        table.headerView = nil
        table.rowHeight = 60
        table.delegate = self
        table.dataSource = self
        table.usesAlternatingRowBackgroundColors = true
        table.setAccessibilityIdentifier("GuideCards")
        let scroll = NSScrollView()
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.borderType = .bezelBorder
        scroll.documentView = table
        left.addArrangedSubview(scroll)
        scroll.widthAnchor.constraint(equalTo: left.widthAnchor).isActive = true
        scroll.setContentHuggingPriority(.defaultLow, for: .vertical)

        goal.placeholderString = "What should change? (up to 2,000 characters)"
        goal.setAccessibilityIdentifier("GuideGoal")
        goal.delegate = self
        let details = ActionButton("Details", id: "GuideDetails") { [weak self] in self?.showDetails() }
        let evidence = ActionButton("Evidence", id: "GuideEvidence") { [weak self] in self?.show(.evidence) }
        let explain = ActionButton("Explanation Draft", id: "GuideExplain") { [weak self] in self?.show(.explain) }
        let plan = ActionButton("Change Plan", id: "GuidePlan") { [weak self] in self?.show(.plan) }
        let tabs = NSStackView(views: [plan, details, evidence, explain])
        tabs.spacing = 4
        right.addArrangedSubview(tabs)
        right.addArrangedSubview(goal)
        goal.widthAnchor.constraint(equalTo: right.widthAnchor).isActive = true

        summaryTitle.font = .systemFont(ofSize: 16, weight: .semibold)
        summaryTitle.lineBreakMode = .byTruncatingTail
        summaryTitle.setAccessibilityIdentifier("GuideInspectorTitle")
        right.addArrangedSubview(summaryTitle)
        summaryTitle.widthAnchor.constraint(equalTo: right.widthAnchor).isActive = true
        report.isEditable = false
        report.isSelectable = true
        report.font = .systemFont(ofSize: 13)
        report.textColor = .labelColor
        report.backgroundColor = .textBackgroundColor
        report.textContainerInset = NSSize(width: 10, height: 8)
        report.setAccessibilityIdentifier("GuideInspector")
        report.isVerticallyResizable = true
        report.isHorizontallyResizable = false
        report.autoresizingMask = .width
        report.textContainer?.widthTracksTextView = true
        report.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        reading.hasVerticalScroller = true
        reading.borderType = .bezelBorder
        reading.documentView = report
        right.addArrangedSubview(reading)
        reading.widthAnchor.constraint(equalTo: right.widthAnchor).isActive = true
        reading.setContentHuggingPriority(.defaultLow, for: .vertical)
        controls.spacing = 4
        right.addArrangedSubview(controls)
        controls.widthAnchor.constraint(lessThanOrEqualTo: right.widthAnchor).isActive = true

        status.textColor = .secondaryLabelColor
        status.setAccessibilityIdentifier("GuideStatus")
        status.lineBreakMode = .byTruncatingTail
        main.addArrangedSubview(status)
        status.widthAnchor.constraint(equalTo: main.widthAnchor).isActive = true
        setStatus("Starting the bundled service…")
        render()
        window.center()
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    private func resetMap(clearGoal: Bool) {
        selectReport(nil)
        chosen.removeAll()
        map = nil
        names = []
        clearInspection()
        if clearGoal { goal.stringValue = ""; search.stringValue = ""; pinned = nil }
        refreshTable()
    }

    private func clearInspection() {
        focusedID = nil
        drillID += 1
        sourcePreview = nil
        drillPending = false
        drillPath = []
        drill = nil
    }

    private func hostMapEmpty(_ payload: Object?) -> Bool? {
        guard let mapState = payload?["mapState"] as? Object, let empty = mapState["empty"] as? NSNumber,
              CFGetTypeID(empty) == CFBooleanGetTypeID() else { return nil }
        return empty.boolValue
    }

    private var mayEditMap: Bool {
        guard let binding = project else { return false }
        return FirstMapIntake.Disposition.permitsChanges(hostEmpty: projectMapEmpty, explicitlyReadOnly: firstMapReadOnly == binding)
    }

    private func state(_ scope: String, _ value: Any) {
        if let intake = firstMap, scope == "project" || scope == "creating" {
            if scope == "project" {
                let data = value as? Object
                intake.project = data.flatMap { try? decode(ProjectBinding.self, $0) }
                intake.name = data?["name"] as? String
                intake.hostEmpty = hostMapEmpty(data)
            } else if let object = value as? Object, let frame = try? decode(FirstMapIntake.Frame.self, object) {
                intake.observe(frame)
            }
            reconcileFirstMap()
            return
        }
        switch scope {
        case "project":
            guard let target = target, let payload = value as? Object,
                  let bound = try? decode(ProjectBinding.self, payload),
                  ProjectBinding.sameLocation(bound.map, target.map),
                  ProjectBinding.sameLocation(bound.repo, target.repo) else {
                if project != nil {
                    loadID += 1
                    load?.cancel()
                    load = nil
                    project = nil
                    resetMap(clearGoal: false)
                    render()
                }
                return
            }
            let previousEmpty = projectMapEmpty
            projectMapEmpty = hostMapEmpty(payload)
            guard bound != project else {
                if previousEmpty != projectMapEmpty {
                    if !mayEditMap { chosen.removeAll() }
                    refreshTable()
                    render()
                }
                return
            }
            project = bound
            hasBoundProject = true
            let name = payload["name"] as? String ?? ""
            heading.stringValue = name.isEmpty ? "Feature Map" : "Feature Map · \(name)"
            heading.toolTip = name
            startRead(bound)
        case "todos":
            preparing = (value as? Object)?["preparing"] as? Bool == true
        case "extensions":
            strict = (value as? Object)?["strict"] as? Bool == true
        case "review":
            review = value as? Object
            if let review = review {
                if reviewedFiles(review) != nil { ownReviewToken = review["revision"] as? String }
            } else {
                requestedTrial = nil
                ownReviewToken = nil
            }
        case "tasks":
            tasks = (value as? Object)?["cards"] as? [Object] ?? []
            if let selectedReport, listedRound(selectedReport.id) != selectedReport { selectReport(nil) }
        case "task":
            task = value as? Object
            if let openedReport, !openedReport.matches(task) { self.openedReport = nil }
            let binding = reportDiffBinding()
            if let read = reportDiffRead, read.binding != binding { reportDiffRead = nil }
            if let shown = reportDiff, shown.binding != binding
                || task.flatMap(ReportDiffPreview.init) != shown.preview {
                reportDiff = nil
            }
        case "drill":
            guard focusedID != nil, !drillPath.isEmpty else { return }
            drill = value as? Object
            if drillPending { return }
        default:
            return
        }
        render()
    }

    private func setStatus(_ message: String) {
        status.stringValue = message
        status.toolTip = message
    }

    private func request(_ method: String, _ params: Object = [:], then: ((Any) -> Void)? = nil) {
        guard firstMap == nil else { return }
        host.call(method, params) { [weak self] result in
            guard let self = self else { return }
            switch result {
            case .success(let value): then?(value)
            case .failure(let error): self.setStatus(error.localizedDescription)
            }
        }
    }

    // Cold-start entry only. Switching an already-open project retains the external
    // map picker and never silently starts a scan.
    private func pickFirstMapSource() {
        guard canStartFirstMap else { return }
        let picker = NSOpenPanel()
        picker.title = "Open a Source Folder"
        picker.prompt = "Choose Source Folder"
        picker.canChooseFiles = false
        picker.canChooseDirectories = true
        picker.allowsMultipleSelection = false
        picker.beginSheetModal(for: window) { [weak self] response in
            guard let self = self, self.canStartFirstMap, response == .OK, let url = picker.url else { return }
            let source = url.resolvingSymlinksInPath().standardizedFileURL
            let conventional = source.appendingPathComponent("docs/arch-map.json")
            if FileManager.default.fileExists(atPath: conventional.path) {
                self.open(repo: source.path, map: conventional.path)
                return
            }
            let alert = NSAlert()
            alert.messageText = "Open or draft the first map?"
            alert.informativeText = "\(source.path)\n\nIf Coevon already keeps a map for this folder, it will reopen it. Otherwise the local service reads the source and saves a draft in Coevon’s data folder, not the checkout. No model starts. To use an existing JSON elsewhere, cancel and choose Open Project."
            let cancel = alert.addButton(withTitle: "Cancel")
            let create = alert.addButton(withTitle: "Create Offline Draft")
            alert.layout()
            let sheet = alert.window
            // A button titled Cancel gets Escape instead of the first button's
            // usual Return equivalent. Bind Return explicitly to Cancel, never
            // to Create, instead of relying on the sheet's default button cell.
            create.keyEquivalent = ""
            cancel.keyEquivalent = "\r"
            cancel.keyEquivalentModifierMask = []
            // NSButton has one key equivalent. Preserve plain Escape only for
            // this visible, active confirmation sheet and use its normal Cancel action.
            let escapeMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) {
                [weak parent = self.window, weak sheet, weak cancel] event in
                guard let parent, let sheet, let cancel, cancel.isEnabled,
                      NSApp.isActive, NSApp.keyWindow === sheet, event.window === sheet,
                      parent.attachedSheet === sheet, sheet.isVisible, !event.isARepeat,
                      event.charactersIgnoringModifiers == "\u{1b}",
                      event.modifierFlags.intersection([.command, .control, .option, .shift, .function]).isEmpty
                else { return event }
                cancel.performClick(nil)
                return nil
            }
#if COEVON_TEST_FIRST_MAP_SHEET_PROBE
            let probe = self.observedFirstMapSheet ? nil
                : FirstMapSheetProbe(parent: self.window, sheet: sheet, cancel: cancel, create: create)
            if let probe {
                self.observedFirstMapSheet = true
                probe.start()
            }
#endif
            alert.beginSheetModal(for: self.window) { [weak self] choice in
                if let escapeMonitor { NSEvent.removeMonitor(escapeMonitor) }
#if COEVON_TEST_FIRST_MAP_SHEET_PROBE
                probe?.finish(choice)
#endif
                guard let self = self, self.canStartFirstMap, choice == .alertSecondButtonReturn else { return }
                self.beginFirstMap(source: source.path)
            }
        }
    }

    private var showsFirstMapEntry: Bool {
        // target can be only an unbound JSON for Reload after a failed open.
        // A previously bound session is not a new session, even if a switch failed.
        !hasBoundProject && project == nil && !options.smoke
    }

    private var canStartFirstMap: Bool {
        host.ready && showsFirstMapEntry && firstMap == nil && !opening && !actionPending && !preparing && review == nil
    }

    private func beginFirstMap(source: String) {
        guard canStartFirstMap else { return }
        let intake = FirstMapIntake(source: source)
        firstMap = intake
        firstMapBindingTimer = false
        firstMapNotice = nil
        panel = .plan
        render()
        setStatus("Requesting the local draft…")
        watchFirstMap(intake, .scan, after: 120)
        host.call("createMap", ["repo": source, "aside": false]) { [weak self] result in
            guard let self = self, self.firstMap === intake else { return }
            switch result {
            case .success(let value):
                guard let object = value as? Object, let reply = try? decode(FirstMapIntake.Reply.self, object) else {
                    self.endFirstMap("The service did not identify the first map.")
                    return
                }
                intake.reply = reply
                self.reconcileFirstMap()
            case .failure(let error):
                self.endFirstMap(error.localizedDescription)
            }
        }
    }

    private func endFirstMap(_ message: String) {
        firstMap = nil
        firstMapBindingTimer = false
        panel = .plan
        render()
        setStatus(message)
    }

    private func watchFirstMap(_ intake: FirstMapIntake, _ wait: FirstMapIntake.Wait, after seconds: TimeInterval) {
        DispatchQueue.main.asyncAfter(deadline: .now() + seconds) { [weak self, weak intake] in
            guard let self = self, let intake = intake, self.firstMap === intake,
                  intake.watchdogElapsed(wait) else { return }
            self.render()
        }
    }

    private func reconcileFirstMap() {
        guard let intake = firstMap else { return }
        switch intake.outcome {
        case .closed(let message):
            endFirstMap(message)
        case .open(let bound, let notice, let disposition):
            firstMap = nil
            firstMapBindingTimer = false
            firstMapNotice = (bound, notice)
            if disposition != .available { firstMapReadOnly = bound }
            target = (repo: bound.repo, map: bound.map)
            // Feed the already verified snapshot through the ordinary binding gate.
            // No second openProject, task, grant or review action is sent.
            var payload = bound.wire
            payload["name"] = intake.name
            if let empty = intake.hostEmpty { payload["mapState"] = ["empty": empty] }
            state("project", payload)
        case .waiting:
            if intake.stopRequested, !intake.stopSent, let id = intake.reply?.asked, id > 0,
               intake.current?.state != "done" && intake.current?.state != "empty" && intake.current?.state != "failed" {
                intake.stopSent = true
                host.call("cancelCreateMap", ["asked": id]) { [weak self] result in
                    guard let self = self, self.firstMap === intake else { return }
                    if case .failure(let error) = result { self.setStatus(error.localizedDescription) }
                }
            }
            if !firstMapBindingTimer && intake.awaitingProject {
                firstMapBindingTimer = true
                watchFirstMap(intake, .binding, after: 10)
            }
            render()
        }
    }

    private func pickProject() {
        guard host.ready && !opening && !actionPending && firstMap == nil && !options.smoke else { return }
        let repoPicker = NSOpenPanel()
        repoPicker.title = "Choose the Git worktree"
        repoPicker.canChooseFiles = false
        repoPicker.canChooseDirectories = true
        repoPicker.allowsMultipleSelection = false
        repoPicker.beginSheetModal(for: window) { [weak self] response in
            guard let self = self, response == .OK, let repo = repoPicker.url else { return }
            let picker = NSOpenPanel()
            picker.title = "Choose the repository's feature map JSON"
            picker.canChooseFiles = true
            picker.canChooseDirectories = false
            picker.allowsMultipleSelection = false
            picker.directoryURL = repo.appendingPathComponent("docs", isDirectory: true)
            picker.beginSheetModal(for: self.window) { [weak self] response in
                guard response == .OK, let map = picker.url else { return }
                self?.open(repo: repo.path, map: map.path)
            }
        }
    }

    private func open(repo: String, map: String) {
        guard firstMap == nil, !opening, !actionPending, !preparing, review == nil else {
            setStatus("Close the current trial review before opening another project.")
            return
        }
        guard host.ready else { return }
        opening = true
        firstMapNotice = nil
        loadID += 1
        load?.cancel()
        load = nil
        target = (repo: repo, map: map)
        project = nil
        resetMap(clearGoal: true)
        task = nil
        tasks = []
        panel = .plan
        render()
        setStatus("Opening project…")
        host.call("openProject", ["repo": repo, "map": map]) { [weak self] result in
            guard let self = self else { return }
            self.opening = false
            switch result {
            case .failure(let error):
                self.setStatus(error.localizedDescription)
                if self.options.smoke { self.endSmoke(error: error.localizedDescription) }
            case .success:
                if self.project == nil {
                    self.setStatus("The background service could not bind this map to that worktree.")
                    if self.options.smoke { self.endSmoke(error: "no canonical project state") }
                }
            }
            self.render()
        }
    }

    private func reloadCurrent() {
        guard host.ready, firstMap == nil, !opening, !actionPending, !preparing, review == nil else { return }
        guard let project = project else {
            if let target = target { open(repo: target.repo, map: target.map) }
            return
        }
        startRead(project)
    }

    private func startRead(_ project: ProjectBinding) {
        loadID += 1
        let id = loadID
        load?.cancel()
        resetMap(clearGoal: false)
        panel = .plan
        render()
        setStatus("Reading the shared feature map…")
        do {
            load = try GuideRead(executable: sidecars.cli, project: project, environment: environment) { [weak self] result in
                guard let self = self, self.loadID == id, self.project == project else { return }
                self.load = nil
                switch result {
                case .success(let guide):
                    self.map = guide
                    self.names = guide.titles()
                    if let pinned = self.pinned {
                        self.focusedID = guide.groups.first { $0.files.contains(pinned) }?.id
                    }
                    self.pinned = nil
                    self.refreshTable()
                    self.render()
                    let notice = self.firstMapNotice.flatMap { $0.0 == project ? $0.1 : nil }
                    self.setStatus(notice ?? "Feature map loaded. Only the files you explicitly allow can enter a trial.")
                    if self.options.smoke && !self.ranSmoke {
                        DispatchQueue.main.async { [weak self] in self?.runSmoke() }
                    }
                case .failure(let error):
                    self.setStatus(error.localizedDescription)
                    if self.options.smoke { self.endSmoke(error: error.localizedDescription) }
                }
            }
            DispatchQueue.main.asyncAfter(deadline: .now() + 60) { [weak self] in
                guard let self = self, self.loadID == id, self.load != nil else { return }
                self.loadID += 1
                self.load?.cancel()
                self.load = nil
                self.setStatus("Reading the feature map took too long. Use Reload to retry without any selections.")
            }
        } catch {
            setStatus(error.localizedDescription)
            if options.smoke { endSmoke(error: error.localizedDescription) }
        }
    }

    func controlTextDidChange(_ obj: Notification) {
        if (obj.object as? NSTextField) === search { refreshTable(); render() }
        if (obj.object as? NSTextField) === goal && panel == .plan { render() }
    }

    private func refreshTable() {
        renderingTable = true
        visible = map?.visible(query: search.stringValue, names: names) ?? []
        table.reloadData()
        if let focused = focus, let row = visible.firstIndex(of: focused) {
            table.selectRowIndexes(IndexSet(integer: row), byExtendingSelection: false)
        } else {
            // Filtered-out cards no longer own an inspector or its actions.
            // Permission is a separate explicit choice; never change it here.
            if focusedID != nil { clearInspection() }
            table.deselectAll(nil)
        }
        renderingTable = false
    }

    func numberOfRows(in tableView: NSTableView) -> Int { visible.count }

    private func rowStatus(_ group: FeatureMap.Group) -> String {
        !mayEditMap || !group.grantable ? "Read only" : chosen.contains(group.id) ? "Allowed" : "Locked"
    }

    func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
        guard let map = map, visible.indices.contains(row) else { return nil }
        let i = visible[row], group = map.groups[i], name = names[i]
        let main = NSTextField(labelWithString: name)
        main.font = .systemFont(ofSize: 14, weight: .semibold)
        main.lineBreakMode = .byTruncatingTail
        let relationship = map.links.first { $0.from == i && $0.to != i }.map { " → " + names[$0.to] } ?? ""
        let sub = NSTextField(labelWithString: (group.routes.first?.label ?? group.readOnlyFile ?? group.files.first ?? group.id) + relationship)
        sub.textColor = .secondaryLabelColor
        sub.font = .systemFont(ofSize: 11)
        sub.lineBreakMode = .byTruncatingTail
        let labels = NSStackView(views: [main, sub])
        labels.orientation = .vertical
        labels.alignment = .leading
        labels.spacing = 3
        let toggle = ActionButton(rowStatus(group), id: "GuideSelect-" + group.id) { [weak self] in
            self?.toggle(group.id)
        }
        toggle.setContentCompressionResistancePriority(.required, for: .horizontal)
        toggle.setAccessibilityLabel("\(name): \(rowStatus(group))")
        toggle.isEnabled = mayEditMap && group.grantable
        toggle.contentTintColor = toggle.isEnabled ? (chosen.contains(group.id) ? .systemGreen : .systemRed) : .secondaryLabelColor
        let cell = NSTableCellView()
        let frame = NSStackView(views: [labels, toggle])
        frame.alignment = .centerY
        frame.spacing = 8
        frame.translatesAutoresizingMaskIntoConstraints = false
        cell.addSubview(frame)
        NSLayoutConstraint.activate([
            frame.leadingAnchor.constraint(equalTo: cell.leadingAnchor, constant: 9),
            frame.trailingAnchor.constraint(equalTo: cell.trailingAnchor, constant: -9),
            frame.centerYAnchor.constraint(equalTo: cell.centerYAnchor)
        ])
        return cell
    }

    func tableViewSelectionDidChange(_ notification: Notification) {
        guard !renderingTable, let map = map else { return }
        guard visible.indices.contains(table.selectedRow) else {
            if focusedID != nil { clearInspection(); render() }
            return
        }
        focusedID = map.groups[visible[table.selectedRow]].id
        if panel == .code { showDetails() }
        else { render() }
    }

    private func toggle(_ id: String) {
        guard mayEditMap, let map = map, let i = map.groups.firstIndex(where: { $0.id == id }),
              map.groups[i].grantable, project?.revision == map.revision, host.ready else { return }
        if !chosen.insert(id).inserted { chosen.remove(id) }
        focusedID = id
        panel = .plan
        refreshTable()
        render()
    }

    private func show(_ panel: Panel) {
        guard firstMap == nil else { return }
        self.panel = panel
        render()
    }

    private func showDetails() {
        guard firstMap == nil else { return }
        drill = nil
        drillPath = []
        panel = .code
        guard let map = map, let i = focus, let bound = project, map.revision == bound.revision else { render(); return }
        let group = map.groups[i]
        if group.id.hasPrefix("stage:") { drillPath = [["kind": "stage", "id": String(group.id.dropFirst(6))]] }
        else if group.id.hasPrefix("module:") { drillPath = [["kind": "module", "id": String(group.id.dropFirst(7))]] }
        else if group.id.hasPrefix("file:") {
            // Use repository-relative files, not the source-relative ID suffix.
            if let file = group.readOnlyFile ?? group.files.first {
                drillPath = [["kind": "file", "file": file]]
            }
        } else if let step = group.ids.first { drillPath = [["kind": "step", "id": step]] }
        readDrill()
    }

    private func readDrill() {
        drillID += 1
        let requestID = drillID
        let bound = project
        drill = nil
        sourcePreview = nil
        drillPending = !drillPath.isEmpty
        if let bound = bound, let map = map, let i = focus, drillPath.last?["kind"] as? String == "file",
           let file = drillPath.last?["file"] as? String,
           map.groups[i].files.contains(file) || map.groups[i].readOnlyFile == file {
            let line = map.groups[i].routes.first { $0.file == file }?.line ?? 1
            DispatchQueue.global(qos: .utility).async { [weak self] in
                let preview: String
                do { preview = try SourcePreview.text(repo: bound.repo, file: file, around: line) }
                catch { preview = error.localizedDescription }
                DispatchQueue.main.async { [weak self] in
                    guard let self = self, self.drillID == requestID, self.project == bound else { return }
                    self.sourcePreview = preview
                    self.render()
                }
            }
        }
        render()
        guard drillPending else { return }
        host.call("drill", ["path": drillPath]) { [weak self] result in
            guard let self = self, self.drillID == requestID, self.project == bound else { return }
            self.drillPending = false
            if case .failure(let error) = result {
                self.drill = ["problem": error.localizedDescription]
                self.setStatus(error.localizedDescription)
            }
            self.render()
            if self.options.smoke && self.ranSmoke {
                self.finishInspectionSmoke()
            }
        }
    }

    private func addControl(_ title: String, id: String? = nil, enabled: Bool = true, _ action: @escaping () -> Void) {
        let button = ActionButton(title, id: id, action: action)
        button.isEnabled = enabled
        controls.addArrangedSubview(button)
    }

    private func setReport(_ title: String, _ text: String) {
        summaryTitle.stringValue = title
        if report.string != text { report.string = text; report.scrollRangeToVisible(NSRange(location: 0, length: 0)) }
    }

    private var goalText: String { goal.stringValue.trimmingCharacters(in: .whitespacesAndNewlines) }

    private func render() {
        for button in projectButtons { button.isEnabled = firstMap == nil }
        for view in controls.arrangedSubviews { controls.removeArrangedSubview(view); view.removeFromSuperview() }
        goal.isHidden = panel != .plan || firstMap != nil || (map != nil && !mayEditMap)
        if let map = map {
            let c = map.coverage
            coverage.stringValue = "\(visible.count) of \(map.groups.count) features · \(c.parsed) read · \(c.skipped) skipped · \(c.unmatched) unmatched"
                + (c.limited ? " · scan capped" : "")
        } else { coverage.stringValue = "Read-only relationships are hints, not permission to change another feature." }
        if let intake = firstMap {
            let stage = intake.current?.stage ?? "waiting for the local service"
            let progress = intake.stopRequested ? "Waiting for the service to confirm the stop." :
                "Reading \(intake.source)\n\(stage). Drafting starts no provider or task."
            if let recovery = intake.recovery {
                setReport("First Map", recovery.detail + " No map was opened here. A draft may already have been saved. Keep waiting, or close and reopen Coevon before trying again.")
            } else {
                setReport("First Map", progress)
            }
            addControl("Stop Draft", id: "GuideCancelFirstMap", enabled: !intake.stopRequested && !intake.awaitingProject) { [weak self] in
                guard let self = self, self.firstMap === intake, !intake.stopRequested, !intake.awaitingProject else { return }
                intake.stopRequested = true
                self.watchFirstMap(intake, .stop, after: 15)
                self.reconcileFirstMap()
            }
            if intake.recovery != nil {
                // A timeout is not a stop receipt. Keep listening, and do not open a
                // second project against this host while the outcome is unknown.
                addControl("Close Window", id: "GuideCloseUnconfirmedFirstMap") { [weak self] in
                    guard let self = self, self.firstMap === intake else { return }
                    self.window.performClose(nil)
                }
            }
            return
        }
        if panel == .tasks { renderTasks(); return }
        if panel == .review { renderReview(); return }
        guard let map = map else {
            if showsFirstMapEntry {
                setReport("Start with a map", "Choose a source folder to open its map or create an offline draft. Use Open Project for a map JSON stored elsewhere.")
                addControl("Open Source Folder…", id: "GuideOpenSource", enabled: canStartFirstMap) { [weak self] in self?.pickFirstMapSource() }
            } else {
                setReport("Start with a map", "Use Open Project to choose an existing map JSON, or Reload to retry the current map.")
            }
            return
        }
        if panel == .plan {
            guard mayEditMap else {
                setReport("Read-only Map", "An empty or retained draft is not ready for changes. You can inspect its details and evidence without selecting a scope or preparing a trial.")
                return
            }
            let scope = map.scope(for: chosen)
            var text = "All features are locked until you allow them. Affected features stay locked unless chosen explicitly."
            if !chosen.isEmpty {
                let impact = map.affected(by: chosen)
                let selected = map.groups.indices.filter { chosen.contains(map.groups[$0].id) }
                text = "Allowed features\n" + selected.map { "  " + names[$0] }.joined(separator: "\n")
                let partial = map.affectedIsLimited(by: chosen)
                text += "\n\nPossible effects · no permission change"
                if !impact.isEmpty {
                    text += "\n" + impact.map { "  " + names[$0] }.joined(separator: "\n")
                } else if !partial {
                    text += "\n  No effects were identified."
                }
                if partial {
                    text += "\n  This list is incomplete; other features may be affected."
                }
                text += "\n\nAllowed files (\(scope.files.count))\n" + (scope.files.isEmpty ? "  None." : scope.files.map { "  " + $0 }.joined(separator: "\n"))
                if !scope.lockedFiles.isEmpty {
                    text += "\n\nShared files still locked\n" + scope.lockedFiles.map { "  " + $0 }.joined(separator: "\n")
                    text += "\nOther owners: " + scope.lockedBy.map { names[$0] }.joined(separator: ", ")
                }
                if scope.containsEmptyGroup { text += "\n\nOne selected feature has no remaining allowed files." }
            }
            text += "\n\nA red lock describes a delivery boundary, not operating-system file permissions."
            setReport("Change Plan", text)
            addControl("Review Trial", id: "GuideTry",
                       enabled: scope.canReview && !goalText.isEmpty && goalText.unicodeScalars.count <= 2000
                           && !opening && !actionPending && !preparing && host.ready) { [weak self] in self?.prepareTrial() }
            addControl("Clear Selection", enabled: !chosen.isEmpty) { [weak self] in
                self?.chosen.removeAll()
                self?.refreshTable()
                self?.render()
            }
            return
        }
        guard let i = focus else {
            if visible.isEmpty && !search.stringValue.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                setReport("No matching features", "Change or clear the search, then choose a feature to inspect. Your allowed files have not changed.")
            } else {
                setReport("Inspect a feature", "Choose a feature row to see its details and evidence. Viewing a feature never unlocks it.")
            }
            return
        }
        let group = map.groups[i]
        let facts = map.evidence(for: i, names: names)
        switch panel {
        case .evidence:
            let note = "Paths and positive line numbers are relative to the repository. Static discovery may miss dynamic paths or external systems."
            setReport("Evidence · \(names[i])", ([note] + (facts.isEmpty ? ["No relationship locations were recorded."] : facts) + group.files)
                .joined(separator: "\n\n"))
            if mayEditMap && group.pinnableFile != nil {
                addControl("Add to Map…", id: "GuidePin", enabled: !actionPending && review == nil && !preparing && !options.smoke) { [weak self] in
                    self?.addFeature(i)
                }
            }
        case .code:
            renderCode(i, facts: facts)
        case .explain:
            let text = "Explain how \(names[i]) works, with its entry point, callers, dependencies, and relevant acceptance checks. Do not change any files."
                + (facts.isEmpty ? "" : "\n\nKnown evidence:\n" + facts.prefix(12).joined(separator: "\n"))
            setReport("Explanation Draft · \(names[i])", "This is a local draft only. It does not alter permissions or send a model request.\n\n" + text)
            addControl("Copy Draft", id: "GuideCopyDraft") {
                NSPasteboard.general.clearContents()
                NSPasteboard.general.setString(text, forType: .string)
            }
        default: break
        }
    }

    private func renderCode(_ i: Int, facts: [String]) {
        let state = drillPending ? nil : drill
        let current = state?["layer"] as? Object
        var text = state?["problem"] as? String ?? ""
        let path = (state?["path"] as? [Object] ?? []).compactMap { $0["label"] as? String }
        if !path.isEmpty { text += "\n" + path.joined(separator: " › ") }
        let functions = current?["functions"] as? [Object]
            ?? (current?["uses"] as? [Object] ?? []).flatMap { $0["functions"] as? [Object] ?? [] }
        if !functions.isEmpty {
            text += "\n\nFunctions\n" + functions.map(functionLabel).joined(separator: "\n")
            let picker = NSPopUpButton(frame: .zero, pullsDown: false)
            picker.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
            picker.setAccessibilityIdentifier("GuideFunction")
            picker.addItems(withTitles: functions.map(functionLabel))
            controls.addArrangedSubview(picker)
            addControl("Inspect Function") { [weak self] in
                let at = picker.indexOfSelectedItem
                guard let self = self, functions.indices.contains(at), self.panel == .code, self.focus == i,
                      let file = functions[at]["file"] as? String, let name = functions[at]["name"] as? String,
                      let line = functions[at]["line"] as? Int, self.drillPath.count < 16 else { return }
                self.drillPath.append(["kind": "function", "file": file, "name": name, "line": line])
                self.readDrill()
            }
        } else if let files = current?["files"] as? [Object], !files.isEmpty {
            text += "\n\nFiles\n" + files.compactMap { $0["file"] as? String }.joined(separator: "\n")
            let paths = files.compactMap { $0["file"] as? String }
            let picker = NSPopUpButton(frame: .zero, pullsDown: false)
            picker.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
            picker.addItems(withTitles: paths)
            controls.addArrangedSubview(picker)
            addControl("Inspect File") { [weak self] in
                guard let self = self, self.panel == .code, self.focus == i, paths.indices.contains(picker.indexOfSelectedItem),
                      self.drillPath.count < 16 else { return }
                self.drillPath.append(["kind": "file", "file": paths[picker.indexOfSelectedItem]])
                self.readDrill()
            }
        } else if !drillPath.isEmpty && (drillPending || state?["state"] as? String == "reading") {
            text += "\nReading code details…"
        } else if current != nil {
            text += "\nNo indexed functions were returned for this layer."
        }
        if let current = current, let function = current["function"] as? Object {
            text += "\n\n" + functionLabel(function)
            for key in ["callers", "callees"] {
                let bag = current[key] as? Object
                let rows = (bag?["groups"] as? [Object] ?? []).flatMap { $0["functions"] as? [Object] ?? [] }
                text += "\n\n" + key.capitalized + "\n" + (rows.isEmpty ? "  No indexed links." : rows.map(functionLabel).joined(separator: "\n"))
            }
            if let source = current["source"] as? Object, let lines = source["lines"] as? [String] {
                text += "\n\nSource\n" + lines.joined(separator: "\n")
            }
        }
        if drillPath.count > 1 {
            addControl("Back") { [weak self] in
                guard let self = self else { return }
                self.drillPath.removeLast()
                self.readDrill()
            }
        }
        if let source = sourcePreview {
            text += "\n\nCheckout source preview (not an index)\n" + source
            if state?["state"] as? String == "failed" {
                text += "\n\nIndexed callers and callees are unavailable on this host."
            }
        }
        if text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { text = "This feature has no indexed code step." }
        setReport("Details · \(names[i])", text + (facts.isEmpty ? "" : "\n\nLocations\n" + facts.joined(separator: "\n")))
    }

    private func functionLabel(_ f: Object) -> String {
        let name = (f["short"] ?? f["name"]) as? String ?? "Function"
        return "\(name)   \(f["file"] as? String ?? ""):\(f["line"] as? Int ?? 0)"
    }

    private func prepareTrial() {
        guard !options.smoke, mayEditMap, let bound = project, let map = map, map.revision == bound.revision,
              !actionPending, !opening, !preparing else { return }
        if review != nil { show(.review); return }
        let requested = chosen
        let allow = map.scope(for: requested)
        let note = goalText
        guard allow.canReview, !note.isEmpty, note.unicodeScalars.count <= 2000 else { return }
        let buildReview: () -> Void = { [weak self] in
            guard let self = self, self.mayEditMap, self.project == bound, self.chosen == requested,
                  self.goalText == note, self.review == nil, !self.preparing, self.strict else { return }
            var params = bound.wire
            params["groups"] = requested.sorted()
            params["files"] = allow.files
            params["note"] = note
            self.requestedTrial = TrialRequest(project: bound, groups: requested.sorted(), files: allow.files)
            self.ownReviewToken = nil
            self.actionPending = true
            self.panel = .review
            self.render()
            self.host.call("prepareTrial", params) { [weak self] result in
                guard let self = self else { return }
                self.actionPending = false
                if case .failure(let error) = result {
                    self.requestedTrial = nil
                    self.ownReviewToken = nil
                    self.setStatus(error.localizedDescription)
                }
                self.render()
            }
        }
        if strict { buildReview(); return }
        let alert = NSAlert()
        alert.messageText = "Enable strict task checks?"
        alert.informativeText = "This changes the Coevon preference on this computer. The macOS preview only shows the scope review; it does not create a worktree or start a provider."
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Enable and Review")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self = self, response == .alertSecondButtonReturn,
                  self.mayEditMap, self.project == bound, self.chosen == requested, self.goalText == note,
                  !self.actionPending, self.review == nil, !self.preparing else { return }
            self.request("setExtension", ["name": "strict", "on": true]) { _ in buildReview() }
        }
    }

    private func reviewedFiles(_ review: Object) -> [String]? {
        guard let requested = requestedTrial, requested.project == project,
              review["trial"] as? Bool == true, review["mapRevision"] as? String == requested.project.revision,
              let token = review["revision"] as? String, !token.isEmpty,
              let groups = review["trialGroups"] as? [String], groups.sorted() == requested.groups,
              let roles = review["roles"] as? [Object], roles.allSatisfy({ $0["files"] is [String] }) else { return nil }
        let files = Set(roles.flatMap { $0["files"] as? [String] ?? [] }).sorted()
        return files == requested.files ? files : nil
    }

    private func renderReview() {
        let limitation = "Review only. This preview does not create a worktree, run providers, or integrate code."
        guard let review = review else {
            setReport("Trial Review", (actionPending || preparing ? "Preparing host validation…" : "No host review is available. Check the status at the bottom of the window.") + "\n\n" + limitation)
            addControl("Back", enabled: !actionPending && !preparing) { [weak self] in self?.show(.plan) }
            return
        }
        if let files = reviewedFiles(review) {
            let warnings = review["problems"] as? [String] ?? []
            setReport("Trial Review · Host Checked Scope", limitation + "\n\nBranch: \(review["branch"] as? String ?? "—")"
                + "\nBase: \(review["base"] as? String ?? "—")\n\nReviewed files (\(files.count))\n"
                + files.joined(separator: "\n") + (warnings.isEmpty ? "" : "\n\n" + warnings.joined(separator: "\n")))
        } else {
            setReport("Review Scope Changed", "This does not match the current trial's scope and is not shown as approved. Return to the map or reopen the app.")
        }
        let token = review["revision"] as? String
        addControl("Close Review", enabled: !actionPending && !preparing && token != nil && token == ownReviewToken) { [weak self] in
            guard let self = self, let token = token, token == self.ownReviewToken,
                  token == self.review?["revision"] as? String, !self.actionPending, !self.preparing else { return }
            self.actionPending = true
            self.render()
            self.host.call("closeReview") { [weak self] result in
                guard let self = self else { return }
                self.actionPending = false
                switch result {
                case .success: self.show(.plan)
                case .failure(let error): self.setStatus(error.localizedDescription); self.render()
                }
            }
        }
        addControl("Back to Map") { [weak self] in self?.show(.plan) }
    }

    private func addFeature(_ i: Int) {
        guard mayEditMap, let bound = project, let map = map, map.revision == bound.revision, map.groups.indices.contains(i),
              let file = map.groups[i].pinnableFile, !actionPending, !preparing, review == nil else { return }
        let card = map.groups[i]
        let alert = NSAlert()
        alert.messageText = "Add this file to the map?"
        alert.informativeText = "\(file)\n\nThis updates \(bound.map), resets selection, and does not make a Git commit or unlock the file."
        let name = NSTextField(string: card.name)
        name.frame = NSRect(x: 0, y: 0, width: 360, height: 26)
        alert.accessoryView = name
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Add to Map")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self = self, response == .alertSecondButtonReturn,
                  self.mayEditMap, self.project == bound, let current = self.map, current.revision == bound.revision,
                  current.groups.indices.contains(i), current.groups[i].id == card.id,
                  current.groups[i].pinnableFile == file, !self.actionPending, !self.preparing, self.review == nil else { return }
            let title = name.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !title.isEmpty, title.unicodeScalars.count <= 160 else {
                self.setStatus("Enter a feature name from 1 to 160 characters.")
                return
            }
            var params = bound.wire
            params["file"] = file
            params["name"] = title
            self.pinned = file
            self.actionPending = true
            self.render()
            self.host.call("addFeature", params) { [weak self] result in
                guard let self = self else { return }
                self.actionPending = false
                switch result {
                case .success:
                    self.chosen.removeAll()
                    self.refreshTable()
                    if let current = self.project, current.revision != bound.revision {
                    self.setStatus("Map updated. All features remain locked.")
                } else {
                    self.setStatus("The map write was acknowledged but its new revision is not visible. Reload before selecting files.")
                    if let current = self.project { self.startRead(current) }
                }
                case .failure(let error):
                    self.pinned = nil
                    self.setStatus(error.localizedDescription)
                }
                self.render()
            }
        }
    }

    private func currentCheckLines(_ task: Object) -> [String] {
        // Redlines describe the current check or an explicitly archived review.
        // task["tests"] is the separate test panel's cached command state.
        let archived = BeginnerAcceptanceReport.isArchived(task)
        let redlines = task["redlines"] as? Object
        let running = task["running"].map { !($0 is NSNull) } ?? false
        let state = running ? "waiting" : (redlines?["state"] as? String ?? "not recorded")
        guard state == "ready", let rows = redlines?["rows"] as? [Object] else {
            let heading = archived ? "Archived host checks" : "Current host checks"
            var lines = ["\(heading): \(state). No verified project-test result."]
            if state == "error", let error = redlines?["error"] as? String { lines.append(error) }
            return lines
        }
        let scope = redlines?["scope"] as? String ?? "not recorded"
        var lines = [archived ? "Archived scope: \(scope) (not a current worktree check)" : "Current scope: \(scope)"]
        var recorded = false
        for row in rows {
            let label: String
            let title: String? = (row["title"] as? String).flatMap { $0.isEmpty ? nil : $0 }
            let result = row["result"] as? String ?? "not recorded"
            // Keep the host title: the same test name can appear in more than one stage.
            // A built-in map check has no project test name.
            if let name = row["test"] as? String, !name.isEmpty {
                recorded = recorded || result == "passed" || result == "failed"
                label = "Project test · " + (title ?? name)
            } else {
                label = title ?? "Host check"
            }
            lines.append("\(label): \(result)")
            if let outside = row["outside"] as? [String], !outside.isEmpty {
                lines.append("Outside scope: " + outside.joined(separator: ", "))
            }
        }
        if !recorded { lines.append("No verified project-test result.") }
        return lines
    }

    private func listedRound(_ id: String) -> ReportRound? {
        let matches = tasks.filter { $0["id"] as? String == id }
        guard matches.count == 1, let only = matches.first else { return nil }
        return ReportRound(only)
    }

    private func selectReport(_ choice: ReportRound?) {
        reportGeneration += 1
        selectedReport = choice
        openedReport = nil
        reportDiffRead = nil
        reportDiff = nil
    }

    @discardableResult private func acceptReportRead(_ selected: ReportRound, project bound: ProjectBinding, generation: Int) -> Bool {
        guard host.ready, !opening, project == bound, reportGeneration == generation,
              selectedReport == selected, listedRound(selected.id) == selected, selected.matches(task) else { return false }
        // The host deduplicates identical frames. Show its recorded snapshot, not
        // a claim that a new verdict, a new diff or any project test was produced.
        openedReport = selected
        return true
    }

    private func reportDiffBinding() -> ReportDiffBinding? {
        guard panel == .tasks, host.ready, !opening, firstMap == nil, let bound = project,
              let selected = selectedReport, openedReport == selected, listedRound(selected.id) == selected,
              let task, selected.matches(task), task["running"] is NSNull,
              let worktree = task["path"] as? String, !worktree.isEmpty,
              let base = task["base"] as? String, !base.isEmpty else { return nil }
        return ReportDiffBinding(project: bound, round: selected, generation: reportGeneration, worktree: worktree, base: base)
    }

    private func beginReportDiffRead(_ binding: ReportDiffBinding) -> ReportDiffRead? {
        guard reportDiffRead == nil, reportDiffBinding() == binding else { return nil }
        let read = ReportDiffRead(binding: binding)
        reportDiffRead = read
        reportDiff = nil
        render()
        return read
    }

    @discardableResult private func finishReportDiffRead(_ read: ReportDiffRead, _ result: Result<Any, Error>) -> Bool {
        guard reportDiffRead == read else { return false }
        reportDiffRead = nil
        defer { render() }
        guard reportDiffBinding() == read.binding else { return false }
        switch result {
        case .success(let reply):
            // State precedes the reply; the host can omit an unchanged state frame.
            guard reply is NSNull, let task, let preview = ReportDiffPreview(task) else {
                setStatus("No readable diff was returned for the selected worktree.")
                return false
            }
            reportDiff = (read.binding, preview)
            return true
        case .failure(let error):
            setStatus(error.localizedDescription)
            return false
        }
    }

    private func readReportDiff(_ binding: ReportDiffBinding) {
        guard let read = beginReportDiffRead(binding) else { return }
        host.call("taskDiff") { [weak self] result in
            _ = self?.finishReportDiffRead(read, result)
        }
    }

    @objc private func changeReportSelection(_ picker: NSPopUpButton) {
        guard panel == .tasks, controls.arrangedSubviews.contains(where: { $0 === picker }) else { return }
        let id = picker.selectedItem?.representedObject as? String
        selectReport(id.flatMap(listedRound))
        render()
    }

    private func renderTasks() {
        // The picker is rebuilt on every host event. Preserve the user's explicit
        // choice, never the last globally opened task or the old positional index.
        if !tasks.isEmpty {
            let picker = NSPopUpButton(frame: .zero, pullsDown: false)
            picker.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
            picker.setAccessibilityIdentifier("GuideTaskPicker")
            picker.autoenablesItems = false
            picker.target = self
            picker.action = #selector(changeReportSelection(_:))
            picker.addItem(withTitle: "Choose a recorded task…")
            for card in tasks {
                guard let key = ReportRound(card), listedRound(key.id) == key else { continue }
                let title = card["title"] as? String ?? key.id
                let phase = card["phase"] as? String ?? ""
                picker.addItem(withTitle: "\(key.id) · \(key.label) · \(title) · \(phase)")
                guard let item = picker.item(at: picker.numberOfItems - 1) else { continue }
                item.representedObject = key.id
                if selectedReport == key { picker.select(item) }
            }
            controls.addArrangedSubview(picker)
            addControl("View Report", enabled: selectedReport != nil && project != nil && host.ready && !opening
                       && reportDiffRead == nil) { [weak self] in
                guard let self, let selected = self.selectedReport, self.listedRound(selected.id) == selected,
                      self.host.ready, let bound = self.project, !self.opening, self.panel == .tasks,
                      self.reportDiffRead == nil else { return }
                self.selectReport(selected)
                let generation = self.reportGeneration
                self.render()
                self.request("openTask", ["id": selected.id]) { [weak self] _ in
                    guard let self, self.acceptReportRead(selected, project: bound, generation: generation) else { return }
                    self.render()
                }
            }
        }
        guard host.ready, !opening, project != nil, let selected = selectedReport, openedReport == selected,
              listedRound(selected.id) == selected, let task, selected.matches(task) else {
            setReport("Change Reports", tasks.isEmpty ? "This project has no recorded tasks." : "Choose a task and use View Report to read its current worktree and round.")
            return
        }
        var lines = ["Goal: \(task["trialGoal"] as? String ?? "No recorded trial goal")",
                     "Worktree: \(task["path"] as? String ?? "—")", "Baseline: \(task["base"] as? String ?? "—")"]
        if let stages = task["stages"] as? [Object] {
            for stage in stages {
                if let delivery = stage["delivery"] as? Object, let note = delivery["note"] as? String {
                    lines.append("Implementer statement · \(stage["role"] as? String ?? "")\n\(note)")
                }
            }
        }
        if reportDiffRead == nil {
            lines.append(contentsOf: currentCheckLines(task))
            lines.append(contentsOf: BeginnerAcceptanceReport.lines(for: task))
        } else {
            lines.append("Reading the selected worktree diff. No verification is shown while it is being read.")
        }
        if let binding = reportDiffBinding() {
            let preview = ReportDiffPreview(task)
            if let shown = reportDiff, shown.binding == binding, shown.preview == preview {
                lines.append("Recorded Git diff preview" + (shown.preview.truncated ? " (truncated)" : "") + "\n"
                             + "The host checks above are separate records, not proof for this diff.\n" + shown.preview.text)
            }
            addControl(preview == nil ? "Read Diff" : "Refresh Diff", id: "GuideTaskRefreshDiff",
                       enabled: reportDiffRead == nil) { [weak self] in
                self?.readReportDiff(binding)
            }
        }
        setReport("Recorded Change Report · \(task["title"] as? String ?? selected.id) · \(selected.id) · \(selected.label)", lines.joined(separator: "\n\n"))
    }

    private func runSmoke() {
        guard !ranSmoke, let map = map else { return }
        ranSmoke = true
        let api = "file:api/orders.py", checkout = "file:app/checkout/page.tsx", pay = "file:components/Pay.tsx"
        func check(_ ok: @autoclosure () -> Bool, _ text: String) throws {
            guard ok() else { throw DesktopError.message(text) }
        }
        func findButton(_ view: NSView, id: String) -> ActionButton? {
            if let button = view as? ActionButton, button.accessibilityIdentifier() == id { return button }
            for child in view.subviews { if let button = findButton(child, id: id) { return button } }
            return nil
        }
        do {
            try check(window.isVisible && host.ready && project?.revision == map.revision, "window or bound project absent")
            try check(chosen.isEmpty && map.groups.filter(\.grantable).allSatisfy { rowStatus($0) == "Locked" },
                      "a feature began unlocked")
            guard let group = map.groups.firstIndex(where: { $0.id == api }),
                  let row = visible.firstIndex(of: group), let root = window.contentView else {
                throw DesktopError.message("the orders API is missing")
            }
            try check(map.groups.contains { $0.id == "file:app/help/page.tsx" && !$0.grantable }, "read-only evidence missing")
            table.scrollRowToVisible(row)
            root.layoutSubtreeIfNeeded()
            guard let view = table.view(atColumn: 0, row: row, makeIfNecessary: true),
                  let toggle = findButton(view, id: "GuideSelect-" + api) else {
                throw DesktopError.message("orders permission control is missing")
            }
            try check(toggle.title == "Locked", "orders control did not start locked")
            toggle.performClick(nil)
            try check(chosen == [api] && map.scope(for: chosen).files == ["src/api/orders.py"], "unintended permission expanded")
            let impact = map.affected(by: chosen).map { map.groups[$0].id }
            try check(Set(impact) == [checkout, pay], "checkout/Pay impact differs from the Windows fixture")
            try check(report.string.contains("Possible effects") && report.string.contains("checkout"), "native scope panel omitted the impact")
            guard let details = findButton(root, id: "GuideDetails") else {
                throw DesktopError.message("native inspection controls missing")
            }
            details.performClick(nil)
            try check(panel == .code && summaryTitle.stringValue.hasPrefix("Details ·"), "Details did not open the native code view")
            try check(drillPath.last?["file"] as? String == "src/api/orders.py", "Details did not request the repository-relative file")
        } catch { endSmoke(error: error.localizedDescription) }
    }

    private func finishInspectionSmoke() {
        let state = drill?["state"] as? String ?? ""
        let layer = drill?["layer"] as? Object
        let indexed = layer?["kind"] as? String == "file" && layer?["file"] as? String == "src/api/orders.py"
        let explanation = drill?["problem"] as? String ?? ""
        let unavailable = state == "failed" && !explanation.isEmpty && report.string.contains(explanation)
        if state == "reading" || state == "idle" || sourcePreview == nil {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { [weak self] in self?.finishInspectionSmoke() }
            return
        }
        guard (indexed || unavailable) && report.string.contains("def order()") else {
            endSmoke(error: "the orders source view was missing its checkout preview or honest index status: \(explanation)")
            return
        }
        guard let root = window.contentView else { endSmoke(error: "the window vanished"); return }
        func find(_ view: NSView) -> ActionButton? {
            if let button = view as? ActionButton, button.accessibilityIdentifier() == "GuideEvidence" { return button }
            for child in view.subviews { if let button = find(child) { return button } }
            return nil
        }
        guard let evidence = find(root) else { endSmoke(error: "native Evidence control missing"); return }
        evidence.performClick(nil)
        guard panel == .evidence && report.string.contains("src/api/orders.py:") && chosen == ["file:api/orders.py"] else {
            endSmoke(error: "source evidence missing or viewing it expanded permission")
            return
        }
        // Use the real search delegate, table and inspector. Filtering must not
        // authorize the visible match, revoke a hidden grant, or silently reselect it.
        func filter(_ query: String) {
            search.stringValue = query
            controlTextDidChange(Notification(name: NSControl.textDidChangeNotification, object: search))
        }
        filter("api/orders.py")
        guard focusedID == "file:api/orders.py", table.selectedRow >= 0,
              report.string.contains("src/api/orders.py:") else {
            endSmoke(error: "a search that kept the card lost its inspection"); return
        }
        filter("app/help/page.tsx")
        guard !visible.isEmpty, focusedID == nil, table.selectedRow == -1,
              summaryTitle.stringValue == "Inspect a feature",
              !report.string.contains("src/api/orders.py"), controls.arrangedSubviews.isEmpty,
              chosen == ["file:api/orders.py"] else {
            endSmoke(error: "a hidden card retained its inspector or changed permissions"); return
        }
        filter("__coevon_no_such_feature__")
        guard visible.isEmpty, summaryTitle.stringValue == "No matching features",
              controls.arrangedSubviews.isEmpty else {
            endSmoke(error: "an empty search exposed a card action"); return
        }
        filter("")
        guard focusedID == nil, table.selectedRow == -1,
              summaryTitle.stringValue == "Inspect a feature", chosen == ["file:api/orders.py"] else {
            endSmoke(error: "clearing search silently selected or granted a card"); return
        }
        // Synthetic read-only task states rendered in the actual report widget.
        // No host request, worktree, or provider is involved.
        let cached: Object = ["stage": [["name": "old-result", "status": "Passed"]]]
        let builtIn: Object = ["title": "Internal map", "result": "passed", "test": NSNull()]
        let first: Object = ["id": "report-fixture", "title": "Same title", "phase": "Review", "attempt": 1]
        let second: Object = ["id": "another-report", "title": "Same title", "phase": "Review", "attempt": 1]
        var fixture: Object = ["id": "report-fixture", "attempt": 1, "legacy": false, "running": NSNull(), "tests": cached,
                               "path": "/synthetic/first/work", "base": "synthetic-base", "stamp": NSNull()]
        let modern = ReportRound(first)
        guard modern?.matches(fixture) == true,
              ReportRound(["id": "report-fixture", "attempt": 0]) == nil,
              ReportRound(["id": "report-fixture", "attempt": true]) == nil,
              modern?.matches(["id": "report-fixture", "attempt": 1, "legacy": 0]) == false,
              modern?.matches(["id": "report-fixture", "attempt": 1, "legacy": true]) == false else {
            endSmoke(error: "worktree report accepted a malformed or legacy round")
            return
        }
        tasks = [first, second]
        selectReport(ReportRound(first))
        openedReport = selectedReport
        func shows(_ checks: Object, _ expected: String) -> Bool {
            fixture["redlines"] = checks
            task = fixture
            show(.tasks)
            return report.string.contains(expected) && !report.string.contains("old-result")
                && !report.string.contains("Project test · Internal map")
        }
        let passed: Object = ["test": "checkout", "title": "Required test · Build · checkout", "result": "passed"]
        let failed: Object = ["test": "checkout", "title": "Required test · Review · checkout", "result": "failed",
                              "detail": "Unrendered fixture test detail"]
        let ready: Object = ["state": "ready", "rows": [passed, failed, builtIn]]
        let buildResult = "Project test · Required test · Build · checkout: passed"
        let reviewResult = "Project test · Required test · Review · checkout: failed"
        guard shows(["state": "checking", "rows": [failed]], "No verified project-test result"),
              !report.string.contains(reviewResult),
              shows(ready, reviewResult), report.string.contains(buildResult),
              !report.string.contains("Unrendered fixture test detail"),
              shows(["state": "ready", "rows": [["test": "checkout", "result": "passed"]]], "Project test · checkout: passed"),
              shows(["state": "ready", "rows": [builtIn]], "No verified project-test result") else {
            endSmoke(error: "the change report did not distinguish current project tests from cached or built-in checks")
            return
        }
        // Render a current aggregate and an older stage annotation in the actual report widget.
        // The obsolete stage verdict must never replace the host's current item status.
        fixture["acceptance"] = ["applies": true, "rows": [
            ["key": "1", "text": "One confirmation", "status": "open",
             "stages": [["role": "Reviewer", "verdict": "failed", "reason": "obsolete stage reason"]]],
            ["key": "2", "text": "Inspect on screen", "status": "waived"]
        ]] as Object
        guard shows(ready, "1. One confirmation — Open · no current verdict"),
              report.string.contains("2. Inspect on screen — Waived · not a pass"),
              !report.string.contains("obsolete stage reason"),
              shows(["state": "checking", "rows": []], "1. One confirmation — Not verified"),
              !report.string.contains("2. Inspect on screen — Waived") else {
            endSmoke(error: "the itemized acceptance report treated a stale or waived verdict as current")
            return
        }
        guard shows(ready, "Current scope: not recorded"),
              report.string.contains("Acceptance criteria · last host check (not a sign-off)") else {
            endSmoke(error: "the live report lost its current check label")
            return
        }
        let activeAcceptance = fixture["acceptance"] as? Object ?? [:]
        var archivedAcceptance = activeAcceptance
        archivedAcceptance["evidenceState"] = "archived"
        fixture["acceptance"] = archivedAcceptance
        guard shows(ready, "Archived scope: not recorded (not a current worktree check)"),
              !report.string.contains("Current scope:"),
              report.string.contains("Acceptance criteria · archived host check (not a sign-off)"),
              report.string.contains("2. Inspect on screen — Waived · not a pass"),
              shows(["state": "checking", "rows": []], "Archived host checks: checking"),
              report.string.contains("Acceptance criteria · archived host results unavailable"),
              !report.string.contains("2. Inspect on screen — Waived") else {
            endSmoke(error: "the report mistook archived evidence for a current worktree check")
            return
        }
        fixture["acceptance"] = activeAcceptance
        fixture["running"] = ["role": "worker"]
        guard shows(ready, "No verified project-test result"),
              !report.string.contains(buildResult), !report.string.contains(reviewResult) else {
            endSmoke(error: "a running task showed an acceptance result")
            return
        }
        // Exercise the native diff button presentation and the same completion logic
        // used by its action, with synthetic state/receipts, not a real task request.
        func diffButton() -> ActionButton? {
            controls.arrangedSubviews.compactMap { $0 as? ActionButton }
                .first { $0.accessibilityIdentifier() == "GuideTaskRefreshDiff" }
        }
        fixture["running"] = NSNull()
        fixture["stamp"] = "synthetic-old-stamp"
        fixture["changes"] = ["files": ["src/a.py"], "diff": "old-fixture-diff", "truncated": false] as Object
        self.state("task", fixture)
        guard let binding = reportDiffBinding(), diffButton()?.title == "Refresh Diff",
              diffButton()?.isEnabled == true, !report.string.contains("old-fixture-diff"),
              let firstRead = beginReportDiffRead(binding), diffButton()?.isEnabled == false,
              !report.string.contains("old-fixture-diff"),
              finishReportDiffRead(firstRead, .success(NSNull())),
              report.string.contains("old-fixture-diff"), diffButton()?.isEnabled == true,
              let refresh = beginReportDiffRead(binding),
              !report.string.contains("old-fixture-diff") else {
            endSmoke(error: "the bound refresh button or deduplicated readback did not work")
            return
        }
        fixture["stamp"] = "synthetic-new-stamp"
        fixture["changes"] = ["files": ["src/a.py"], "diff": "new-fixture-diff", "truncated": true] as Object
        self.state("task", fixture)
        guard finishReportDiffRead(refresh, .success(NSNull())),
              report.string.contains("Recorded Git diff preview (truncated)"),
              report.string.contains("new-fixture-diff"), !report.string.contains("old-fixture-diff"),
              let failed = beginReportDiffRead(binding),
              !finishReportDiffRead(failed, .failure(DesktopError.message("Synthetic diff read failed."))),
              !report.string.contains("new-fixture-diff"), diffButton()?.isEnabled == true,
              let moved = beginReportDiffRead(binding) else {
            endSmoke(error: "a refreshed or failed read displayed the wrong diff")
            return
        }
        fixture["path"] = "/synthetic/moved/work"
        self.state("task", fixture)
        fixture["path"] = "/synthetic/first/work"
        self.state("task", fixture)
        guard let obsolete = beginReportDiffRead(binding),
              !finishReportDiffRead(moved, .success(NSNull())), reportDiffRead == obsolete,
              !report.string.contains("new-fixture-diff") else {
            endSmoke(error: "a stale diff receipt survived a worktree identity change")
            return
        }
        // Drive the real picker action. Selecting the other identically titled task
        // immediately clears this report, its diff button, and any late receipt.
        guard let picker = controls.arrangedSubviews.compactMap({ $0 as? NSPopUpButton }).first,
              picker.numberOfItems == 3,
              picker.item(at: 1)?.title != picker.item(at: 2)?.title else {
            endSmoke(error: "worktree selector did not distinguish equal task titles")
            return
        }
        picker.selectItem(at: 2)
        guard picker.sendAction(picker.action, to: picker.target),
              selectedReport == ReportRound(second), openedReport == nil,
              !report.string.contains("No verified project-test result"), diffButton() == nil,
              !finishReportDiffRead(obsolete, .success(NSNull())),
              !report.string.contains("new-fixture-diff") else {
            endSmoke(error: "the next worktree displayed the previous report or diff action")
            return
        }
        self.state("tasks", ["cards": [second, first]])
        guard selectedReport == ReportRound(second),
              let refreshed = controls.arrangedSubviews.compactMap({ $0 as? NSPopUpButton }).first,
              refreshed.selectedItem?.representedObject as? String == "another-report" else {
            endSmoke(error: "card reordering changed the selected worktree")
            return
        }
        guard let round = ReportRound(second), let bound = project else {
            endSmoke(error: "the second synthetic task did not have a project and round")
            return
        }
        let beforeError = reportGeneration
        self.state("task", ["id": "another-report", "attempt": 1, "legacy": false])
        guard acceptReportRead(round, project: bound, generation: beforeError) else {
            endSmoke(error: "a matching recorded report could not be shown")
            return
        }
        host.onMessage?("danger", "Synthetic read error retaining the previous snapshot.")
        guard openedReport == nil, !acceptReportRead(round, project: bound, generation: beforeError) else {
            endSmoke(error: "an old matching detail survived a failed report read")
            return
        }
        var retry = second
        retry["attempt"] = 2
        self.state("tasks", ["cards": [retry, first]])
        guard selectedReport == nil, openedReport == nil, !report.string.contains("No verified project-test result") else {
            endSmoke(error: "the retry inherited another round's task selection")
            return
        }
        do {
            try reviewPresentationSmoke()
        } catch {
            endSmoke(error: error.localizedDescription)
            return
        }
        print("feature-map-appkit-smoke: review presentation ok (synthetic)")
        endSmoke(error: nil)
    }

    // Exercise the real window with synthetic host state. Smoke mode still
    // cannot prepare a trial; only Back to Map is clicked, never Close Review.
    private func reviewPresentationSmoke() throws {
        let groups = ["file:api/orders.py"]
        let files = ["src/api/orders.py"]
        guard options.smoke, let bound = project, let map = map, map.revision == bound.revision,
              chosen == Set(groups), map.scope(for: chosen).files == files, review == nil,
              requestedTrial == nil, ownReviewToken == nil else {
            throw DesktopError.message("the review smoke is missing its one-file fixture selection")
        }

        func button(_ title: String) -> ActionButton? {
            controls.arrangedSubviews.compactMap { $0 as? ActionButton }.first { $0.title == title }
        }
        let previousPanel = panel
        defer {
            state("review", NSNull())
            show(previousPanel)
        }
        requestedTrial = TrialRequest(project: bound, groups: groups, files: files)
        show(.review)

        let matching: Object = [
            "trial": true, "mapRevision": bound.revision, "revision": "smoke-owned-review",
            "trialGroups": groups, "roles": [["files": files]], "branch": "fixture-trial", "base": "fixture-base",
        ]
        state("review", matching)
        guard summaryTitle.stringValue == "Trial Review · Host Checked Scope",
              report.string.hasPrefix("Review only."),
              report.string.hasSuffix("Reviewed files (1)\nsrc/api/orders.py"),
              button("Close Review")?.isEnabled == true else {
            throw DesktopError.message("an owned review did not show its exact one-file scope and Close control")
        }

        let replacements: [(String, Object)] = [
            ("different-files", ["roles": [["files": files + ["src/app/checkout/page.tsx"]]]]),
            ("different-groups", ["trialGroups": ["file:app/checkout/page.tsx"]]),
            ("stale-map", ["mapRevision": "smoke-stale-map"]),
            ("not-a-trial", ["trial": false]),
        ]
        for (name, changes) in replacements {
            var replacement = matching
            replacement["revision"] = "smoke-replacement-\(name)"
            replacement.merge(changes) { _, fresh in fresh }
            state("review", replacement)
            guard summaryTitle.stringValue == "Review Scope Changed",
                  !report.string.contains("Reviewed files ("),
                  button("Close Review")?.isEnabled != true else {
                throw DesktopError.message("a replacement review was shown as owned: \(name)")
            }
        }
        guard let back = button("Back to Map"), back.isEnabled else {
            throw DesktopError.message("a replacement review hid the safe return to the map")
        }
        back.performClick(nil)
        guard panel == .plan, chosen == Set(groups),
              report.string.contains("Allowed files (1)\n  src/api/orders.py") else {
            throw DesktopError.message("returning to the map changed the selected permission")
        }

        state("review", NSNull())
        show(.review)
        guard ownReviewToken == nil, requestedTrial == nil,
              button("Close Review") == nil, report.string.contains("No host review is available.") else {
            throw DesktopError.message("clearing the host review left ownership or stale scope in the window")
        }
    }

    private func endSmoke(error: String?) {
        host.stop()
        load?.cancel()
        if let error = error {
            FileHandle.standardError.write(Data("feature-map-appkit-smoke: \(error)\n".utf8))
            exit(1)
        }
        print("feature-map-appkit-smoke: ok")
        exit(0)
    }
}

@main
private struct AppMain {
    static func main() {
        // Disconnected helper pipes must be delivered as errors, not kill the window.
        signal(SIGPIPE, SIG_IGN)
        do {
            let options = try LaunchOptions(Array(CommandLine.arguments.dropFirst()))
            if options.selfTest { try FeatureMapSelfTest.run(); return }
            let app = NSApplication.shared
            app.setActivationPolicy(.regular)
            let desktop = try Desktop(options)
            app.delegate = desktop
            withExtendedLifetime(desktop) { app.run() }
        } catch {
            FileHandle.standardError.write(Data("\(error.localizedDescription)\n".utf8))
            if !CommandLine.arguments.contains("--feature-map-smoke") && !CommandLine.arguments.contains("--feature-map-self-test") {
                let alert = NSAlert()
                alert.messageText = "Coevon cannot start"
                alert.informativeText = error.localizedDescription
                alert.runModal()
            }
            exit(1)
        }
    }
}
