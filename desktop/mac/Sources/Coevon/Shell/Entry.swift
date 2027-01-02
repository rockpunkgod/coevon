// Ways into a project: a map drafted from its code, the sample, a map with nothing in it yet.

import AppKit
import CoevonCore

/// A draft being made, and the panel that shows how far it is.
@MainActor private final class Making {
    var asked = 0
    var isAside = false
    var isReading = true
    var isStopping = false
    let name: String
    let panel: Panel
    let progress = Kit.hint("")
    let result = Kit.hint("").selectable()
    let stopButton = Kit.ghost("stop.fill", tr("chat-stop")) { app.entry.stop() }
    let read = Step(tr("entry-read-code-draft-map"))
    let open = Step(tr("entry-open-map"))

    @MainActor final class Step {
        enum State { case waiting, doing, done, failed, stopped }
        private let sign = Bin()
        private let words = Kit.text("")
        private let name: String
        let root: Stack
        init(_ name: String) {
            self.name = name
            sign.least = CGSize(width: 16, height: 16)
            root = row(12, sign, words)
            state = .waiting
            show()
        }
        var state: State { didSet { show() } }
        private func show() {
            let word: String
            switch state {
            case .waiting: (sign.child, word) = (Kit.quietIcon("circle.fill", 8), "run-waiting-2")
            case .doing: (sign.child, word) = (Spinner(), "tasks-in-progress")
            case .done: (sign.child, word) = (Kit.icon("checkmark"), "run-done-2")
            case .failed: (sign.child, word) = (Kit.icon("xmark"), "entry-didn-t-succeed")
            case .stopped: (sign.child, word) = (Kit.quietIcon("stop.fill", 16), "entry-stopped-word")
            }
            words.text = tr("entry-text-2", ["name": name, "word": tr(word)])
            words.set("dim-label", state == .waiting)
        }
    }

    init(_ name: String, rebuilding: Bool) {
        self.name = name
        panel = Panel(tr(rebuilding ? "guide-rebuild-map" : "entry-make-map-for-repository"), width: 480)
        panel.buttons.clear()
        panel.buttons.add(stopButton)
        panel.buttons.add(Kit.secondary("", tr("entry-keep-in-background")) { [weak panel] in panel?.close() })
        let about = name.isEmpty ? tr("menu-open-project-tip") : tr("entry-repository-reads-code-only", ["repo": name])
        for v in [Kit.hint(about), Kit.hint(tr("entry-can-keep-working")), col(8, read.root, open.root), progress, result] {
            panel.content.add(v)
        }
        panel.onClosed { [weak self] in
            guard let self, isReading else { return }
            set(aside: true)
            app.refresh()
        }
    }
    func set(aside: Bool) {
        isAside = aside
        if asked > 0 { app.send("createMapAside", ["asked": .int(asked), "aside": .bool(aside)]) }
    }
    func stop() {
        guard isReading, !isStopping else { return }
        isStopping = true
        stopButton.isSensitive = false
        progress.text = tr("entry-stopping")
        if asked > 0 { app.send("cancelCreateMap", ["asked": .int(asked)]) }
    }
    func announce(_ words: String) { if !isAside { app.announce(words) } }
}

/// What came of asking for a map.
private enum Made {
    /// The map; true when the project already had one.
    case map(String, had: Bool)
    case stopped
    /// Why not, and whether trying again can help.
    case failed(String, retry: Bool)

    static func failed(_ id: String) -> Made { .failed(tr(id), retry: false) }
}

@MainActor final class Entry {
    private var making: Making?
    /// A draft that ended while the person was doing something else, and whether it redrew the map in place.
    private var result: (draft: CreatingState, redraw: Bool)?
    private var dismissed = 0
    private var heard: [String] = []
    let updates = MapUpdates()

    // MARK: Starting

    /// Starts from a code folder: a project with a map opens, one without gets a draft.
    static func start(_ folder: String? = nil) { go { await app.entry.create(folder) } }

    static func rebuild() {
        guard let project = app.project else { return }
        go { await app.entry.create(project.repo, redraw: true, copyFrom: project) }
    }

    func create(_ folder: String?, redraw: Bool = false, retry: Int? = nil, copyFrom: ProjectState? = nil) async {
        if let making {
            if making.isAside { await beside(folder, redraw) }
            return
        }
        guard let folder = await chosen(folder) else { return }
        var retry = retry
        while let asked = await make(folder, redraw, retry, copyFrom) { retry = redraw ? asked : nil }
    }
    private func chosen(_ folder: String?) async -> String? {
        if let folder { return folder }
        return await app.pickFolder(tr("menu-open-project"))
    }

    /// While one draft is being made in the background, a project that has a map can still be opened.
    private func beside(_ folder: String?, _ redraw: Bool) async {
        if redraw { return app.message(tr("calls-map-being-made-for"), problem: true) }
        guard let repo = await chosen(folder) else { return }
        if isFile("\(repo)/docs/arch-map.json") { return await app.open(repo) }
        guard let reply = await app.call("createMap", ["repo": .string(repo), "reuseOnly": true]) else { return }
        let checkout = reply["repo"].string ?? repo
        guard reply["opened"] == true, let p = app.project, samePath(p.repo, checkout) else { return }
        await app.open(p.map, repo: checkout, inHost: true)
        if app.isOpen(p.map) { app.message(tr("entry-repository-already-has-map")) }
    }

    /// Makes the map and opens it. Returns the draft to try again when the person asks for that.
    private func make(_ folder: String, _ redraw: Bool, _ retry: Int?, _ copyFrom: ProjectState?) async -> Int? {
        let inside = "\(folder)/docs/arch-map.json"
        if !redraw, isFile(inside) {
            await app.open(folder)
            if app.isOpen(inside) { app.message(tr("entry-repository-already-has-map")) }
            return nil
        }
        let m = Making(fileName(folder), rebuilding: copyFrom != nil)
        making = m
        heard = []
        app.present(m.panel)

        m.read.state = .doing
        let made = await read(m, folder, redraw, retry, copyFrom)
        m.isReading = false
        m.progress.text = ""
        let state = app.host.creating.flatMap { $0.asked == m.asked ? $0 : nil }
        switch made {
        case .map: m.read.state = .done
        case .stopped: m.read.state = .stopped
        case .failed: m.read.state = .failed
        }
        if m.isAside || (state?.aside == true && state?.opened == false) {
            if !m.isAside { m.panel.close() }
            making = nil
            await finishAside(made, state, folder, redraw)
            app.refresh()
            return nil
        }

        m.panel.buttons.clear()
        var isAgain = false
        let said: String?
        switch made {
        case .map(let map, let had): said = await show(m, map, had: had, state, folder)
        case .stopped: said = tr("entry-stopped-no-map-was")
        case .failed(let why, let retry):
            if retry {
                m.panel.buttons.add(Kit.primary("arrow.clockwise", tr("entry-read-again")) {
                    isAgain = true
                    m.panel.close()
                })
            }
            said = (heard + [why]).joined(separator: "\n")
        }
        making = nil
        app.refresh()
        guard let said else {
            m.panel.close()
            return nil
        }
        m.result.text = Team.error(said)
        app.announce(said)
        m.panel.buttons.add(Kit.secondary("", tr("library-close")) { [weak panel = m.panel] in panel?.close() })
        await withCheckedContinuation { (done: CheckedContinuation<Void, Never>) in m.panel.onClosed { done.resume() } }
        return isAgain ? m.asked : nil
    }
    /// Opens the map that was made. What there is to say in the panel, or nothing when that went well.
    private func show(_ m: Making, _ map: String, had: Bool, _ state: CreatingState?, _ folder: String) async -> String? {
        m.open.state = .doing
        m.announce(tr("entry-text", ["names": tr("entry-open-map")]))
        m.panel.canClose = false
        await app.open(map, repo: app.project?.repo ?? folder, inHost: true)
        m.panel.canClose = true
        let opened = app.isOpen(map)
        m.open.state = opened ? .done : .failed
        let problem = state?.problem.flatMap { $0.isEmpty ? nil : $0 }
        if !opened { return tr("entry-map-was-made-but") }
        if had {
            let words = tr("entry-repository-already-has-map")
            app.message(problem.map { "\(words) \($0)" } ?? words)
            return nil
        }
        if let s = state?.summary {
            Self.say(s)
            return nil
        }
        var why = problem ?? tr("entry-no-function-in-code")
        if !why.hasSuffix("。"), !why.hasSuffix(".") { why += tr("group-drawn-end") }
        return (heard + [tr("entry-map-with-no-steps", ["why": why])]).joined(separator: "\n")
    }

    private func read(_ m: Making, _ folder: String, _ redraw: Bool, _ retry: Int?, _ copyFrom: ProjectState?) async -> Made {
        let host = app.host
        if !host.isConnected { await app.connect() }
        if m.isStopping { return .stopped }
        if !host.isConnected { return .failed("entry-background-service-isn-t") }
        let mapLanguage = JSON.string(app.choices.mapLanguage)
        let original: JSON = copyFrom.map { ["map": .string($0.map), "repo": .string($0.repo)] } ?? .null
        let reply: JSON
        do {
            reply = redraw
                ? try await host.call("draftFromCode", ["aside": .bool(m.isAside), "retry": JSON(retry), "mapLanguage": mapLanguage, "copyFrom": original])
                : try await host.call("createMap", ["repo": .string(folder), "aside": .bool(m.isAside), "mapLanguage": mapLanguage])
        } catch { return .failed(error.said, retry: false) }
        let repo = reply["repo"].string ?? folder
        func opened(_ had: Bool) -> Made {
            guard let p = app.project, !p.map.isEmpty, samePath(p.repo, repo) else { return .failed("entry-map-wasn-t-made-2") }
            return .map(p.map, had: had)
        }
        if reply["opened"] == true { return opened(true) }
        guard let asked = reply["asked"].int, asked > 0 else { return .failed("entry-map-wasn-t-made") }
        m.asked = asked
        if m.isStopping { await app.quietly("cancelCreateMap", ["asked": .int(asked)]) }
        if m.isAside { await app.quietly("createMapAside", ["asked": .int(asked), "aside": true]) }
        let started = nowMs()
        var announced = ""
        while true {
            guard host.isConnected else { return .failed("entry-background-service-disconnected-map") }
            if let c = host.creating, c.asked == asked {
                switch c.state {
                case "reading", "stopping":
                    guard let stage = c.stage, !m.isStopping else { break }
                    let part = tr("entry-stage-\(stage)")
                    let now = tr("entry-stage-now", ["stage": part, "time": Kit.since(started)])
                    m.progress.text = stage == "unreadable" ? "\(now)\n\(tr("entry-stage-unreadable-why"))" : now
                    if part != announced {
                        m.announce(part)
                        announced = part
                    }
                case "cancelled": return .stopped
                case "failed": return c.opened ? opened(true) : .failed(c.problem ?? tr("entry-map-wasn-t-made"), retry: c.retry)
                default: return m.isAside || (c.aside && !c.opened) ? .map(c.map ?? "", had: false) : opened(false)
                }
            }
            await wait(250)
        }
    }

    private func finishAside(_ made: Made, _ state: CreatingState?, _ folder: String, _ redraw: Bool) async {
        switch made {
        case .map(let map, had: true):
            await app.open(map, repo: app.project?.repo, inHost: true)
            if app.isOpen(map) { app.message(tr("entry-repository-already-has-map")) }
            return
        case .stopped: return app.message(tr("entry-stopped-no-map-was"))
        default: break
        }
        guard let state, let map = state.map else {
            if case .failed(let why, _) = made { app.message(why, problem: true) }
            return
        }
        let isInHost = state.opened && samePath(app.project?.map ?? "", map)
        if isInHost, app.map.map({ samePath($0, map) }) ?? true {
            await app.open(map, repo: state.repo ?? folder, inHost: true)
            if app.isOpen(map) { Self.say(state) } else { app.message(tr("entry-map-was-made-but"), problem: true) }
            return
        }
        if isInHost, let own = app.map { await app.openInHost(own) } else { await app.readRecent() }
        let name = state.name ?? ""
        switch state.state {
        case "done": app.announce(tr("entry-draft-ready-announce", ["name": name]))
        case "empty": app.announce(tr("entry-draft-empty-what", ["name": name]))
        default: app.announce(state.problem ?? "")
        }
        result = (state, redraw)
    }
    private static func say(_ c: CreatingState) { if let s = c.summary { say(s) } else if let p = c.problem { app.message(p) } }
    private static func say(_ s: CreatingSummary) {
        if s.overview { return app.message(tr("overview-choose-folder")) }
        let share = s.files > 0 ? tr("entry-from-map-you-can", ["files": s.files, "covered": s.covered]) : ""
        app.message(tr("entry-draft-made-was-worked", ["stages": s.stages, "steps": s.steps, "share": share]))
    }

    // MARK: A draft in the background

    private static func isGoing(_ c: CreatingState) -> Bool { c.aside && ["reading", "stopping"].contains(c.state) }

    /// While a draft is being made in view, the service's remarks belong to it.
    func overheard(_ text: String) -> Bool {
        guard let making, making.isReading, !making.isAside else { return false }
        heard.append(text)
        return true
    }
    func forget() {
        result = nil
        dismissed = 0
    }
    /// The name of the project that is being drafted.
    var draftingAside: String? {
        if let making, making.isAside, making.isReading { return making.name }
        return app.host.creating.flatMap { Self.isGoing($0) ? $0.name ?? "" : nil }
    }
    /// The draft that belongs on the strip: one going on in the background, or one that ended there.
    var shownDraft: CreatingState? {
        let now = app.host.creating
        if let now, Self.isGoing(now) { return now }
        guard let done = result?.draft, now?.asked == done.asked, done.asked != dismissed else { return nil }
        let isOpen = ["done", "empty"].contains(done.state) && done.map.map(app.isOpen) == true
        return isOpen ? nil : done
    }
    func expand() {
        guard let making, making.isAside, making.isReading else { return }
        making.set(aside: false)
        app.present(making.panel)
        app.refresh()
    }
    func stop() {
        if let making { making.stop() } else if let c = app.host.creating { app.send("cancelCreateMap", ["asked": .int(c.asked)]) }
    }
    func retry() {
        guard let (c, redraw) = result else { return }
        result = nil
        go { await self.create(c.source ?? c.repo, redraw: redraw, retry: redraw ? c.asked : nil) }
    }
    func openDraft() async {
        guard let c = result?.draft, let map = c.map else { return }
        await app.open(map, repo: c.repo)
        guard app.isOpen(map) else { return }
        dismiss(c.asked)
        Self.say(c)
    }
    func dismiss(_ asked: Int) {
        dismissed = asked
        if result?.draft.asked == asked { result = nil }
        app.refresh()
    }

    // MARK: Folders and the sample

    /// The folders behind an item of an overview map: those of one step, or of every step in a stage.
    static func overviewFolders(_ id: String) -> [(id: String, folder: String)]? {
        guard let folders = app.project?.mapState?.overview, let d = app.data else { return nil }
        let stage = id.hasPrefix("stage:") ? d.stage(String(id.dropFirst(6))) : nil
        return (stage?.nodes.map(\.id) ?? [id]).flatMap { i in (folders[i] ?? []).map { (i, $0) } }
    }
    /// A map of a project too large to draw at once names folders; each opens as a project of its own.
    static func open(folderOf options: [(id: String, folder: String)]) {
        go {
            guard let project = app.project else { return }
            guard !options.isEmpty else { return app.message(tr("overview-folder-only")) }
            let list = Rows()
            let lines = options.map { list.line(Kit.text($0.folder).margin(6, 10, 6)) }
            list.select(lines.first)
            if options.count > 1 {
                let s = Kit.scrollDown(list, 320)
                guard await app.form(tr("overview-choose-folder"), "", fields: s, action: tr("entry-open-map"), sure: true) else { return }
            }
            guard let at = lines.firstIndex(where: { $0 === list.selected }) else { return }
            let asked: JSON = [
                "revision": .string(project.revision), "repo": .string(project.repo), "id": .string(options[at].id),
                "folder": .string(options[at].folder),
            ]
            if let source = await app.call("overviewFolder", asked)?["source"].string { await app.entry.create(source) }
        }
    }
    static func openSample() {
        go {
            do {
                let map = try Sample.write()
                await app.open(map)
                if app.isOpen(map) { app.message(tr("sample-sample-project-click-try")) }
            } catch { app.message(tr("sample-sample-project-couldn-t", ["message": error.said]), problem: true) }
        }
    }
}
