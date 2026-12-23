// The background service (`coevon-host`): one JSON message a line, over its input and output. Closing its input ends it,
// after it has stopped any agents. It keeps the project's state; this window shows what it says.

import CoevonCore
import Foundation

@MainActor final class Host {
    enum Event {
        /// One scope of the state changed.
        case state(String)
        case message(tone: String, text: String)
        case copy(String)
        case navigate(page: String, trial: Bool)
        /// The service ended although nobody asked it to.
        case lost(String)
    }
    private struct Running {
        var process: Process
        var input: FileHandle
        /// Requests are written one after the other, so they keep the order the person made them in.
        var line = DispatchQueue(label: "coevon-host")
    }
    typealias Answer = Result<JSON, Problem>

    private var service: Running?
    private var state: [String: JSON] = [:]
    private var read: [String: Any] = [:]
    private var waiting: [Int: (Answer) -> Void] = [:]
    private var next = 0
    private var isClosing = false
    /// How the service started, once it said so: ready, or what is wrong. It can say so before anyone waits for it.
    private var start: Result<Void, Problem>?
    private var ready: (() -> Void)?
    private(set) var isConnected = false
    var heard: (Event) -> Void = { _ in }

    // MARK: Starting and ending

    func begin() async throws {
        if isConnected { return }
        guard let program = Programs.own("coevon-host", "ARCHMAP_HOST") else {
            throw Problem(tr("host-installation-incomplete-archmap-host"))
        }
        let p = Programs.make(program)
        let (input, output, errors) = (Pipe(), Pipe(), Pipe())
        p.standardInput = input
        p.standardOutput = output
        p.standardError = errors
        do { try p.run() } catch { throw Problem(tr("host-background-service-can-t")) }
        state = [:]
        read = [:]
        start = nil
        service = Running(process: p, input: input.fileHandleForWriting)
        listen(p, output.fileHandleForReading, errors.fileHandleForReading)
        _ = await within(15_000) { [self] in
            if start == nil { await withCheckedContinuation { (done: CheckedContinuation<Void, Never>) in ready = { done.resume() } } }
        }
        ready?()
        ready = nil
        switch start ?? .failure(Problem(tr("host-background-service-isn-t"))) {
        case .success: isConnected = true
        case .failure(let problem):
            Programs.kill(p)
            throw problem
        }
    }
    private func started(_ problem: String?) {
        guard start == nil else { return }
        start = problem.map { .failure(Problem($0)) } ?? .success(())
        ready?()
        ready = nil
    }

    private func listen(_ p: Process, _ output: FileHandle, _ errors: FileHandle) {
        // Diagnostics go to stderr. Reading them keeps the pipe from filling up and blocking the service.
        let (said, all) = (Kept(), DispatchGroup())
        all.enter()
        Thread.detachNewThread {
            while case let some = errors.availableData, !some.isEmpty { said.add(some) }
            all.leave()
        }
        Thread.detachNewThread { [weak self] in
            var rest = Data()
            while case let some = output.availableData, !some.isEmpty {
                rest.append(some)
                var from = rest.startIndex
                while let end = rest[from...].firstIndex(of: 0x0A) {
                    if let message = JSON(parsing: Data(rest[from..<end])) { later { self?.receive(message, from: p) } }
                    from = rest.index(after: end)
                }
                rest = Data(rest[from...])
            }
            all.wait()
            p.waitUntilExit()
            let detail = said.words
            later { self?.ended(p, detail) }
        }
    }
    /// The end of what a program said. One thread adds to it, and another reads it once that one is done.
    private final class Kept: @unchecked Sendable {
        private var data = Data()
        func add(_ some: Data) {
            data.append(some)
            if data.count > 64 * 1024 { data = data.suffix(32 * 1024) }
        }
        var words: String { String(decoding: data, as: UTF8.self).trimmed }
    }

    private func ended(_ p: Process, _ detail: String) {
        guard service?.process === p else { return }
        started(detail.isEmpty ? tr("host-background-service-quit-as") : detail)
        service = nil
        let was = isConnected
        isConnected = false
        // Nobody should wait for an answer that can no longer come.
        let open = waiting.values
        waiting = [:]
        open.forEach { $0(.failure(Problem(tr("host-background-service-disconnected-s")))) }
        if was, !isClosing {
            heard(.lost(detail.isEmpty ? tr("host-background-service-quit-2") : tr("host-background-service-quit", ["detail": detail])))
        }
    }
    /// Ends the service: it stops its agents once its input is closed.
    func close() {
        isClosing = true
        isConnected = false
        if let r = service { r.line.async { try? r.input.close() } }
    }
    /// Waits for the service to have stopped everything it started.
    func closed() async {
        for _ in 0..<400 {
            guard service?.process.isRunning == true else { return }
            await wait(50)
        }
    }

    // MARK: What it says

    private func receive(_ m: JSON, from p: Process) {
        guard service?.process === p else { return }
        switch m["event"].string {
        case "ready": started(m["protocol"].int == 1 ? nil : tr("host-window-background-service-are"))
        case "state":
            let scope = m.text("scope")
            state[scope] = m["data"]
            read[scope] = nil
            heard(.state(scope))
        case "message": heard(.message(tone: m.text("tone"), text: m.text("text")))
        case "copy": heard(.copy(m.text("text")))
        case "navigate": heard(.navigate(page: m.text("page"), trial: m["trial"] == true))
        case .some: break
        case nil:
            guard let id = m["id"].int, let answer = waiting.removeValue(forKey: id) else { return }
            answer(m["error"].isNull ? .success(m["result"]) : .failure(Problem(Team.error(m.text("error")))))
        }
    }
    func raw(_ scope: String) -> JSON { state[scope] ?? .null }
    /// The state of a scope; nil while the service has nothing to say there.
    func kept<T: Readable>(_ scope: String) -> T? {
        if let known = read[scope] as? T { return known }
        guard let v = state[scope], v.object != nil else { return nil }
        let made = T(v)
        read[scope] = made
        return made
    }

    // MARK: What it is asked

    func call(_ method: String, _ params: JSON = [:]) async throws -> JSON {
        guard isConnected, let r = service else { throw Problem(tr("host-background-service-isn-t-2")) }
        next += 1
        let id = next
        let request: JSON = ["id": .int(id), "method": .string(method), "params": params]
        let line = Data((request.description + "\n").utf8)
        let answer: Answer = await withCheckedContinuation { done in
            waiting[id] = { done.resume(returning: $0) }
            r.line.async { try? r.input.write(contentsOf: line) }
        }
        return try answer.get()
    }
}

/// The scopes the service keeps.
extension Host {
    var project: ProjectState? { kept("project") }
    var extensions: ExtensionsState? { kept("extensions") }
    var workspace: WorkspaceState? { kept("workspace") }
    var repo: RepoState? { kept("repo") }
    var repoGroup: RepoGroupState? { kept("repoGroup") }
    var systemMap: SystemMapState? { kept("systemMap") }
    var assembly: AssemblyState? { kept("assembly") }
    var takePreview: TakePreviewState? { kept("takePreview") }
    var creating: CreatingState? { kept("creating") }
    var mapUpdate: MapUpdateState? { kept("mapUpdate") }
    var todos: TodoState? { kept("todos") }
    var review: ReviewState? { kept("review") }
    var requirements: RequirementsState? { kept("requirements") }
    var decisions: [DecisionItem] { (kept("decisions") as DecisionsState?)?.items ?? [] }
    var running: [RunningTask] { (kept("running") as RunningState?)?.tasks ?? [] }
    var tasks: TasksState? { kept("tasks") }
    var task: TaskState? { kept("task") }
    var taskInfo: TaskInfoState? { kept("taskInfo") }
    var chat: ChatState? { kept("chat") }
    var activity: ActivityState? { kept("activity") }
}
