// What the window is showing and what the person picked. Pages read it from here and ask for changes here, so every page
// says the same thing; when anything changes, whatever is on screen is told once to look again.

import AppKit
import CoevonCore
import UniformTypeIdentifiers

/// How the window was asked to start, for the command line and for pictures of it.
struct Launch {
    var map, repo, view, select, trace: String?
    var agent = false

    /// The same words the Windows program takes: `--map`, `--repo`, `--view`, `--select`, `--trace`, `--agent`, or just a map.
    init(_ args: [String]) {
        var rest = args.dropFirst()
        while let a = rest.popFirst() {
            switch a {
            case "--map": map = rest.popFirst()
            case "--repo": repo = rest.popFirst()
            case "--view": view = rest.popFirst()
            case "--select": select = rest.popFirst()
            case "--trace": trace = rest.popFirst()
            case "--agent": agent = true
            // What the system adds: a debugger's settings, each with its value.
            case _ where a.hasPrefix("-NS") || a.hasPrefix("-Apple"): _ = rest.popFirst()
            case _ where !a.hasPrefix("-"): map = URL(string: a).flatMap { $0.isFileURL ? $0.path : nil } ?? a
            default: break
            }
        }
    }
}

struct Picked {
    var sel: [String] = []
    var set: Set<String> = []
    var focus: String?
    var anchor: String?
    /// "down", "up" or nothing.
    var trace = ""
    var traced: [String: Int] = [:]
    var matches: Set<String>?
    var highlight: Set<String>?
}

@MainActor var app: App {
    guard let a = App.shared else { fatalError("the window exists before its parts") }
    return a
}

@MainActor final class App {
    private(set) static var shared: App?
    static var hasStarted: Bool { shared?.frame != nil }
    static var motionChoice: String { shared?.choices.motion ?? "" }
    static let views = ["guide", "graph", "flow", "modules", "todo", "changes", "tasks", "team"]

    let window: NSWindow
    let host = Host()
    let entry = Entry()
    let trail = Trail()
    private(set) lazy var pages = Pages()
    private var frame: Chrome?
    var chrome: Chrome { frame! }

    var choices: WindowState
    var state = MapState()
    var picked = Picked()
    private var launch: Launch
    private(set) var data: MapData?
    /// The map's file and, where it was chosen apart from it, the code repository.
    private var opened: (map: String, repo: String?)?
    private(set) var view = "guide"
    private(set) var problem: String?
    private(set) var query = ""
    private(set) var recent: [RecentMap] = []
    private(set) var isLoading = false
    private(set) var lost: String?
    private var reading = 0
    private var isFirst = true
    private var newModule: String?
    private var hostRevision: String?
    private var shownProject: String?
    private var lastActivity: String?
    private var watched: (root: String, watch: Watch?) = ("", nil)
    private var isAsking = false
    private var panel: Dialog?
    private var mayEnd = false
    private var decisionsSeen: Set<String>?
    private var isRefreshing = false

    private let reloadSoon = Delay(450) { go { await app.reload(external: true) } }
    private let saveSoon = Delay(800) { app.save() }
    private let activitySoon = Delay(350) { go { await app.readActivity() } }

    // MARK: Starting

    private static var early: String?
    /// What a map opened by double-clicking it, or dropped on the Dock, asks for once there is a window.
    static func open(fromSystem path: String) {
        guard let a = shared else { return early = path }
        a.window.makeKeyAndOrderFront(nil)
        go { await a.open(path) }
    }
    static func start(_ asked: Launch) {
        let choices = WindowState()
        let a = App(choices, asked)
        shared = a
        if let early { a.launch.map = early }
        a.begin()
    }
    private init(_ choices: WindowState, _ launch: Launch) {
        (self.choices, self.launch) = (choices, launch)
        window = Chrome.window(choices)
    }
    private func begin() {
        let launch = launch
        setTheme()
        build()
        host.heard = { [weak self] in self?.heard($0) }
        Activity.onChange { app.refresh() }
        Shortcuts.listen()
        if let v = launch.view { turn(to: v == "diagnose" ? "guide" : v) }
        window.makeKeyAndOrderFront(nil)
        go { [self] in
            if let map = launch.map { await open(map, repo: launch.repo) } else { await openLast() }
            if launch.view == "diagnose" { pages.guide.diagnoseWhenReady() }
        }
    }

    // MARK: What there is

    var guide: Guide? { data?.features }
    var map: String? { opened?.map }
    var chosenRepo: String? { opened?.repo }
    var sel: [String] { picked.sel }
    var isOnMap: Bool { ["graph", "flow", "modules"].contains(view) }
    var isStrict: Bool { host.extensions?.strict == true }
    var hasTeam: Bool { host.extensions?.team == true }
    var project: ProjectState? { host.project }
    func shows(_ view: String) -> Bool { view == "tasks" ? isStrict : view == "team" ? hasTeam : true }
    /// The pages after the first, which have a number each.
    var views: [String] { Self.views.dropFirst().filter(shows) }

    // MARK: The window

    /// The window's frame is made again for another language; the pages stay and say their words again.
    private func build() {
        frame?.dismantle()
        frame = Chrome(self)
        MenuBar.build()
        refreshNow()
    }
    func set(language choice: String) {
        Words.choose(choice)
        choices.language = choice
        saveWindow()
        let turned = Mirror.isOn != Words.current.hasPrefix("ar")
        // Built after the menu that asked for it has closed.
        later { [self] in
            build()
            pages.graph.relayout()
            if turned { message(tr("mac-language-again")) }
            go { await self.quietly("setLanguage", ["code": .string(Words.current)]) }
        }
    }
    func setTheme() {
        let name: NSAppearance.Name?
        switch Programs.setting("ARCHMAP_THEME") ?? choices.theme {
        case "light": name = .aqua
        case "dark": name = .darkAqua
        default: name = nil
        }
        NSApplication.shared.appearance = name.flatMap(NSAppearance.init(named:))
        if frame != nil { refresh() }
    }
    /// Whatever is on screen looks again, once, after everything that changes now has changed.
    func refresh() {
        if isRefreshing { return }
        isRefreshing = true
        later { self.refreshNow() }
    }
    private func refreshNow() {
        isRefreshing = false
        guard let frame else { return }
        frame.refresh()
        pages.refresh(view)
        frame.refreshPane()
    }
    /// The window came to the front.
    func cameForward() {
        Notify.withdraw()
        guard map != nil else { return }
        lookAtActivity()
        go { await self.quietly("refreshRepo") }
    }
    /// Has the window come to the front.
    func comeForward() {
        Self.activate()
        window.makeKeyAndOrderFront(nil)
    }
    static func activate() {
        if #available(macOS 14, *) { NSApplication.shared.activate() } else { NSApplication.shared.activate(ignoringOtherApps: true) }
    }
    /// The system or the person changed between light and dark.
    func looksChanged() {
        for w in NSApplication.shared.windows { if let v = w.contentView { View.dress(under: v) } }
        refresh()
        pages.graph.redraw()
    }

    // MARK: Opening

    func open(_ path: String, repo: String? = nil, inHost: Bool = false) async {
        var p = fullPath(path)
        if isFolder(p) { p += "/docs/arch-map.json" }
        if map != nil {
            pages.chat.saveDraft()
            save()
        }
        lastActivity = nil
        newModule = nil
        let repo = repo.flatMap { $0.isBlank ? nil : fullPath($0) }
        opened = (p, repo)
        trail.step(p, repo)
        data = nil
        picked = Picked()
        Activity.preview(nil)
        Activity.filter(nil)
        Activity.clearDrafts()
        pages.guide.clear()
        state = MapState(map: p)
        if launch.agent { state.details = true }
        isFirst = true
        if launch.view == nil { turn(to: launch.select != nil || launch.trace != nil ? "graph" : state.view) }
        if launch.agent { chrome.set(tab: "chat") }
        let load = go { await self.reload() }
        if !host.isConnected {
            await connect()
        } else if inHost {
            hostRevision = project?.revision
            await readRecent()
        } else {
            await openInHost(p)
        }
        await load.value
        // The file changed meanwhile, so it is being read once more and that reading opens it.
        while isLoading, data == nil, map == p { await wait(50) }
        if view == "tasks", map == p, data != nil { pages.tasks.opened() }
    }
    func isOpen(_ path: String) -> Bool { data != nil && map.map { samePath($0, path) } == true }

    func reload(external: Bool = false) async {
        guard let (path, repo) = opened else { return }
        reading += 1
        let mine = reading
        isLoading = data == nil
        problem = nil
        refresh()
        let read: Result<MapData, any Error>
        do { read = .success(try await Engine.load(path, repo: repo)) } catch { read = .failure(error) }
        guard reading == mine else { return }
        isLoading = false
        switch read {
        case .success(let d): apply(d, external: external)
        case .failure(let e) where data == nil:
            problem = e.said
            refresh()
        case .failure(let e): message(tr("main-reading-again-failed-so", ["message": e.said]), problem: true)
        }
    }

    private func apply(_ d: MapData, external: Bool) {
        let first = isFirst
        isFirst = false
        let (select, trace) = first ? (launch.select, launch.trace) : (nil, nil)
        (launch.select, launch.trace) = (nil, nil)
        // Evidence laid over the code stays with the code it was read from.
        if let old = data, old.doc.revision == d.doc.revision, old.path == d.path {
            d.features = old.features
            d.signals = old.signals
        }
        _ = d.setDisplayRoles(project)
        data = d
        lastActivity = nil
        watchActivity()
        lookAtActivity()
        var keep = (first ? state.sel : sel).filter(d.has)
        if let select { keep = Self.expand(d, select) }
        if first, keep.isEmpty {
            keep += [d.has(d.doc.start) ? d.doc.start : nil, d.mainNodes.first?.id, d.nodes.first?.id].compactMap { $0 }.prefix(1)
        }
        let sel = d.sorted(keep)
        if let trace, ["down", "up"].contains(trace) { picked.trace = trace }
        picked.set = Set(sel)
        (picked.anchor, picked.focus, picked.sel) = (sel.first, sel.first, sel)
        state.sel = sel
        pages.graph.set(d, keep: !first)
        searchAgain()
        recompute()
        if external { message(tr("main-map-file-changed-was")) }
        if select != nil, let id = sel.first {
            if view == "graph" { pages.graph.open(at: id) } else { reveal(id) }
        }
        if let m = newModule, d.isModule(m) {
            newModule = nil
            self.select([m], focus: m)
            reveal(m, on: "modules")
        }
        if first { saveLater() }
        refresh()
    }
    func moduleAdded(_ map: String, _ id: String) async {
        guard let own = self.map, samePath(own, map) else { return }
        newModule = id
        await reload()
    }
    private func openLast() async {
        isLoading = true
        refresh()
        await connect()
        await readRecent()
        isLoading = false
        if map != nil { return }
        if let last = recent.first { await open(last.map, repo: last.repo) } else { refresh() }
    }
    func readRecent() async { if let rows = try? await host.call("recent") { recent = [RecentMap](rows) } }

    // MARK: The background service

    func connect() async {
        do {
            try await host.begin()
            lost = nil
            if Words.current != "zh-CN" { await quietly("setLanguage", ["code": .string(Words.current)]) }
            if let map { await openInHost(map) }
        } catch { lost = error.said }
        refresh()
    }
    func openInHost(_ path: String) async {
        guard host.isConnected else { return }
        hostRevision = nil
        let asked = await ask("openProject", ["map": .string(path), "repo": JSON(chosenRepo)])
        if asked, map == path { hostRevision = project?.revision }
        await readRecent()
    }
    /// Asks the service; a refusal is shown. Whether it was done.
    @discardableResult func ask(_ method: String, _ params: JSON = [:]) async -> Bool { await call(method, params) != nil }
    @discardableResult func call(_ method: String, _ params: JSON = [:]) async -> JSON? {
        do { return try await host.call(method, params) } catch {
            message(error.said, problem: true)
            return nil
        }
    }
    func quietly(_ method: String, _ params: JSON = [:]) async { _ = try? await host.call(method, params) }
    /// The same without waiting, for a click that needs nothing back.
    func send(_ method: String, _ params: JSON = [:]) { go { await self.ask(method, params) } }

    private func heard(_ event: Host.Event) {
        switch event {
        case .message(let tone, let text):
            if !entry.overheard(text) { message(text, problem: ["danger", "warn"].contains(tone)) }
        case .copy(let text): copy(text, tr("hostui-copied"))
        case .navigate(let page, let trial):
            if trial { pages.guide.finishTrial() }
            turn(to: page)
        case .lost(let why):
            shownProject = nil
            entry.forget()
            lost = why
        case .state(let scope): changed(scope)
        }
        refresh()
    }
    private func changed(_ scope: String) {
        switch scope {
        case "project": projectChanged()
        case "tasks": nameTasks(host.tasks)
        case "extensions": if !shows(view) { turn(to: "changes") }
        case "drill": pages.graph.drill.changed()
        case "activity": ActivityPanel.refresh()
        case "taskInfo": TaskInfo.show()
        case "chat": pages.chat.changed()
        case "repoGroup", "systemMap", "assembly", "takePreview": Groups.changed(scope)
        case "decisions": decisionsChanged()
        default: break
        }
    }
    private func projectChanged() {
        let project = project
        if let data, data.setDisplayRoles(project) { pages.graph.relayout() }
        if let was = hostRevision, let now = project?.revision, was != now {
            reloadSoon.restart()
            hostRevision = now
        }
        let now = project.map { "\($0.map)\n\($0.repo)\n\($0.revision)" }
        let before = shownProject
        shownProject = now
        if now != before {
            func map(_ s: String?) -> Substring? { s?.split(separator: "\n", omittingEmptySubsequences: false).first }
            if map(now) != map(before) { decisionsSeen = nil }
            lastActivity = nil
            if now != nil { lookAtActivity() }
        }
        watchActivity()
        pages.graph.drill.show(map: project?.map)
    }

    // MARK: What agents did

    func lookAtActivity() { activitySoon.restart() }
    private func readActivity() async {
        guard let map = data else { return }
        do {
            let text = try await Engine.run(map.path, ["--repo", map.repo, "overlay"])
            guard data === map, lastActivity != text, let value = JSON(parsing: text) else { return }
            map.overlay = ActivitySnapshot(value)
            lastActivity = text
            pages.graph.readActivity()
            refresh()
            await share(value, of: map)
        } catch {
            guard data === map, lastActivity != error.said else { return }
            lastActivity = error.said
            message(error.said, problem: true)
        }
    }
    /// The service lists what waits for the person from the same reading.
    func share(_ overlay: JSON, of map: MapData) async {
        guard let p = project, samePath(map.path, p.map), samePath(map.repo, p.repo) else { return }
        await quietly("setDecisionEvidence", ["revision": .string(p.revision), "repo": .string(p.repo), "overlay": overlay])
    }
    private func watchActivity() {
        guard let root = project?.activityRoot, !root.isEmpty, watched.root != root else { return }
        try? FileManager.default.createDirectory(atPath: root, withIntermediateDirectories: true)
        let watch = Watch(root) { app.lookAtActivity() }
        if watch == nil { message(tr("hostui-can-t-watch-agent", ["message": root]), problem: true) }
        watched = (root, watch)
    }

    // MARK: Picking

    func select(_ ids: [String], focus: String? = nil) { pick(ids, focus, keepAnchor: false) }
    private func pick(_ ids: [String], _ focus: String?, keepAnchor: Bool) {
        guard let d = data else { return }
        let sel = d.sorted(ids)
        picked.set = Set(sel)
        if !keepAnchor { picked.anchor = sel.first }
        picked.focus = focus ?? sel.first
        picked.sel = sel
        state.sel = sel
        recompute()
        pages.chat.selectionChanged()
        saveLater()
        refresh()
    }
    func click(_ id: String, shift: Bool = false, adds: Bool = false) {
        guard let d = data, d.has(id) else { return }
        let line = d.line(of: id)
        if shift, let anchor = picked.anchor, let a = line.firstIndex(of: anchor), let b = line.firstIndex(of: id) {
            pick(Array(line[min(a, b)...max(a, b)]), id, keepAnchor: true)
        } else if adds {
            var ids = sel
            if let i = ids.firstIndex(of: id) { ids.remove(at: i) } else { ids.append(id) }
            select(ids, focus: id)
            picked.anchor = id
        } else {
            select([id], focus: id)
        }
    }
    func click(_ id: String, _ m: Mods) { click(id, shift: m.shift, adds: m.command) }
    func focus(on id: String) {
        picked.focus = id
        refresh()
    }
    func selectStage(of step: String) { if let s = data?.stage(of: step) { select(s.nodes.map(\.id), focus: step) } }
    func clearSelection() { select([]) }
    func clearAll() {
        chrome.clearSearch()
        query = ""
        picked.matches = nil
        picked.trace = ""
        clearSelection()
    }
    func set(trace direction: String) {
        picked.trace = picked.trace == direction ? "" : direction
        recompute()
        if !picked.trace.isEmpty, !sel.isEmpty, picked.traced.isEmpty {
            message(
                tr("main-no-2", [
                    "join": joined(sel.prefix(3)), "sel": sel.count > 3 ? tr("main-others") : "", "traceName": traceName,
                ]))
        }
        refresh()
    }
    var traceName: String { tr(picked.trace == "down" ? "details-downstream" : "details-upstream") }
    private func recompute() {
        let p = picked
        picked.traced = p.trace.isEmpty || p.sel.isEmpty ? [:] : data?.reach(p.sel, up: p.trace == "up") ?? [:]
        picked.highlight = picked.traced.isEmpty ? p.matches : Set(p.sel).union(picked.traced.keys)
    }
    func search(_ words: String) {
        query = words.trimmed
        searchAgain()
        recompute()
        refresh()
    }
    private func searchAgain() { picked.matches = query.isEmpty || view == "guide" ? nil : data?.search(query) }
    /// The best matches, in the map's order.
    var found: [String] {
        guard let d = data, let m = picked.matches else { return [] }
        return m.sorted { d.rank(of: $0) < d.rank(of: $1) }
    }
    /// Shows an item on a page: the one in view if it has it, else the item's own.
    func reveal(_ id: String, on page: String? = nil) {
        guard let d = data else { return }
        pages.graph.drill.leave()
        let target = page ?? (view == "graph" ? "graph" : d.isModule(id) ? "modules" : "flow")
        turn(to: target)
        // The page has its place and its rows by then.
        after(30) { [self] in
            switch target {
            case "graph": pages.graph.reveal(id)
            case "flow": pages.flow.reveal(id)
            default: pages.modules.reveal(id)
            }
        }
    }

    // MARK: Going places

    func turn(to page: String) {
        var key = Self.views.contains(page) ? page : "graph"
        // Until the service has said which parts are on, the page asked for stands.
        if key == "team", host.extensions?.team == false { key = "changes" }
        let before = view
        view = key
        state.view = key
        if before != key { Tips.close() }
        if (before == "guide") != (key == "guide") {
            searchAgain()
            recompute()
        }
        switch key {
        case "guide": pages.guide.opened()
        case "changes": pages.changes.opened()
        case "team": pages.team.opened()
        case "tasks" where data != nil:
            pages.guide.opened()
            pages.tasks.opened()
        default: break
        }
        saveLater()
        refresh()
    }
    func showChanges(_ step: String? = nil) {
        turn(to: "changes")
        pages.changes.show(step)
    }
    func openTask(_ id: String) {
        turn(to: "tasks")
        if host.task?.id != id { send("openTask", ["id": .string(id)]) }
    }
    func openChat(_ mode: String? = nil) {
        chrome.open(pane: "chat")
        go { [self] in
            if let mode, host.chat?.mode != mode, await !ask("setChat", ["mode": .string(mode)]) { return }
            pages.chat.focusInput()
        }
    }
    func showDetails() { if !chrome.isPaneOpen { chrome.open(pane: "details") } }
    /// Starts a question (or a requirement) about what is selected.
    func ask(about mode: String) async {
        guard !isAsking, data != nil, !sel.isEmpty, let now = host.chat else { return }
        if now.live != nil {
            message(tr("hostui-reply-being-written-ask"))
            return openChat()
        }
        isAsking = true
        let done = await startAsking(mode, sel)
        isAsking = false
        if done { openChat(mode) }
    }
    private func startAsking(_ mode: String, _ ids: [String]) async -> Bool {
        guard await ask("chatPage", ["page": 0]), await ask("setChat", ["mode": .string(mode)]) else { return false }
        // A requirement already being talked about stays its own conversation.
        if mode == "Business", host.chat?.turns.contains(where: { $0.mode == "Business" && $0.current }) == true {
            guard await ask("newChat"), await ask("setChat", ["mode": .string(mode)]) else { return false }
        }
        guard let had = host.chat?.steps else { return false }
        for s in had where !ids.contains(s) { guard await ask("chatContext", ["removeStep": .string(s)]) else { return false } }
        for i in ids where !had.contains(i) { guard await ask("chatContext", ["addStep": .string(i)]) else { return false } }
        return true
    }

    // MARK: Orders and the to-do list

    func copy(_ text: String, _ message: String) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
        self.message(message)
    }
    func copyBrief() {
        guard let d = data, !sel.isEmpty else { return }
        let label = d.label(sel)
        copy(
            order: d.brief(sel, action: state.action, goals: state.goals, note: state.note, howto: true), ids: sel, label: label,
            tr("main-copied-change-order-for", ["label": label]))
    }
    /// The service then watches whether the changes stay inside what the order was for.
    func copy(order text: String, ids: [String], label: String, _ message: String, files: [String] = []) {
        copy(text, message)
        guard let d = data, project != nil else { return }
        let scope = (d.scopeFiles(ids) + files).reduce(into: [String]()) { if !$1.isEmpty, !$0.contains($1) { $0.append($1) } }
        if !scope.isEmpty { go { await self.quietly("orderScope", ["files": JSON(scope), "label": .string(label)]) } }
    }
    func add(_ baskets: [Basket]) async -> Bool {
        guard await ask("addBaskets", ["items": JSON(baskets.map(\.json))]) else { return false }
        message(tr("hostui-added-do-list-in", ["host": host.todos?.items.count ?? 0]))
        return true
    }
    @discardableResult func addToTodo() async -> Bool {
        guard data != nil, !sel.isEmpty else { return false }
        let note = state.note
        guard await add([Basket(ids: sel, action: state.action, goals: state.goals, note: note)]) else { return false }
        if state.note == note {
            state.note = ""
            pages.details.syncComposer()
            save()
        }
        return true
    }

    // MARK: Files

    func openCode(_ anchor: String) {
        guard let d = data else { return }
        let (file, name) = splitAnchor(anchor)
        let path = d.diskPath(file)
        let last = String(name.split(whereSeparator: { ".:".contains($0) }).last ?? "")
        let text = last.isEmpty ? nil : FileManager.default.contents(atPath: path).map { String(decoding: $0, as: UTF8.self) }
        open(file: path, line: text.map { Self.line(in: $0, of: last) } ?? 0)
    }
    func openCode(at repoFile: String, line: Int) { if let d = data { open(file: "\(d.repo)/\(repoFile)", line: line) } }
    /// In VS Code when it is installed, since it goes to the line; otherwise in the program the person opens such files with.
    func open(file path: String, line: Int = 0) {
        guard isFile(path) else { return message(tr("main-file-not-found", ["path": path]), problem: true) }
        // Opened from the Finder this program does not see the person's own path, so the editor is also looked for in its bundle.
        let bundle = "/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code"
        if let code = Programs.find("code") ?? Programs.find("codium") ?? (isFile(bundle) ? bundle : nil) {
            let p = Programs.make(code, ["-g", line > 0 ? "\(path):\(line)" : path])
            (p.standardInput, p.standardOutput, p.standardError) = (FileHandle.nullDevice, FileHandle.nullDevice, FileHandle.nullDevice)
            if (try? p.run()) != nil { return }
        }
        launch(URL(fileURLWithPath: path), path)
    }
    func launch(_ uri: String) {
        if let u = URL(string: uri) { launch(u, uri) } else { message(tr("main-can-t-open", ["message": uri]), problem: true) }
    }
    private func launch(_ url: URL, _ said: String) {
        if !NSWorkspace.shared.open(url) { message(tr("main-can-t-open", ["message": said]), problem: true) }
    }
    /// In whatever the person opens such files with.
    func open(path: String) { launch(URL(fileURLWithPath: path), path) }
    /// Shows a file or folder where it is, in the person's file manager.
    func showInFiles(_ path: String) { NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)]) }

    func pickFolder(_ title: String) async -> String? {
        if let chosen = Programs.setting("ARCHMAP_TEST_PICK_FOLDER"), !chosen.isEmpty { return chosen }
        let d = NSOpenPanel()
        d.canChooseDirectories = true
        d.canChooseFiles = false
        d.canCreateDirectories = false
        #if DEBUG
        Drive.prepare(d)
        #endif
        return await pick(d, title)
    }
    /// A file to read, or a new one to write; `kinds` are the endings it may have.
    func pickFile(_ title: String, kinds: [String] = [], saveAs: String? = nil) async -> String? {
        if let chosen = Programs.setting("ARCHMAP_TEST_PICK_FILE"), !chosen.isEmpty { return chosen }
        let d = saveAs == nil ? NSOpenPanel() : NSSavePanel()
        if let saveAs { d.nameFieldStringValue = saveAs }
        let types = kinds.compactMap { UTType(filenameExtension: $0) }
        if !types.isEmpty { d.allowedContentTypes = types }
        return await pick(d, title)
    }
    private func pick(_ d: NSSavePanel, _ title: String) async -> String? {
        d.message = title
        let r: NSApplication.ModalResponse = await withCheckedContinuation { done in
            d.beginSheetModal(for: Dialog.topWindow) { done.resume(returning: $0) }
        }
        return r == .OK ? d.url?.path : nil
    }

    // MARK: Saying things

    /// A result that needs no answer. A problem stays longer.
    func message(_ text: String, problem: Bool = false) {
        #if DEBUG
        Drive.said(text)
        #endif
        chrome.toast(Team.error(text), problem)
    }
    func announce(_ words: String) {
        NSAccessibility.post(
            element: window, notification: .announcementRequested,
            userInfo: [.announcement: words, .priority: NSAccessibilityPriorityLevel.medium.rawValue])
    }
    func confirm(_ title: String, _ text: String, _ action: String) async -> Bool { await form(title, text, action: action) }
    /// A question with fields of its own below the words. `sure` makes the action the one Enter picks.
    func form(_ title: String, _ text: String, fields: View? = nil, action: String, sure: Bool = false) async -> Bool {
        let q = Question(title, text, fields: fields).answer("yes", action, main: true)
        if !sure { q.careful() }
        return await q.ask() == "yes"
    }
    /// A panel over the window, in place of the one that was there.
    func present(_ dialog: Dialog) {
        if panel !== dialog { panel?.forceClose() }
        panel = dialog
        dialog.present()
    }
    var isDialogOpen: Bool { window.attachedSheet != nil }

    // MARK: What waits for the person

    private func decisionsChanged() {
        guard project != nil else { return }
        let items = host.decisions
        let keys = Set(items.map(\.key))
        guard let before = decisionsSeen else { return decisionsSeen = keys }
        decisionsSeen = before.union(keys)
        let fresh = items.filter { !before.contains($0.key) }
        guard let first = fresh.first else { return }
        announce(tr("notify-waiting-for-you-new", ["count": fresh.count, "count2": items.count]))
        if window.isKeyWindow || Programs.setting("ARCHMAP_NOTIFY") == "0" { return }
        let about = [first.title, first.why].filter { !$0.isBlank }
        Notify.show(
            fresh.count == 1
                ? tr("notify-something-new-waiting-for", ["count": items.count])
                : tr("notify-new-things-are-waiting", ["count": fresh.count, "count2": items.count]),
            about.isEmpty ? tr("notify-open-archmap-see") : about.joined(separator: tr("graph-text-3")))
    }
    func open(_ item: DecisionItem) {
        let t = item.target
        switch t.page {
        case "tasks":
            guard let task = t.task else { return turn(to: "tasks") }
            openTask(task)
            if let stage = t.stage { pages.tasks.pick(stage: stage, of: task) }
        case "activity":
            guard let step = item.steps.first(where: { data?.has($0) == true }) else { return ActivityPanel.show() }
            if !isOnMap { turn(to: "graph") }
            select([step])
            reveal(step)
            chrome.open(pane: "details")
            pages.details.open(tag: "asks")
        case "chat": openChat("Business")
        case "todo": turn(to: "todo")
        default: turn(to: "tasks")
        }
    }

    // MARK: Keeping and leaving

    func saveLater() { saveSoon.restart() }
    func save() { if let map, !isFirst { state.save(map: map) } }
    func saveWindow() {
        choices.maximized = window.isZoomed
        let size = window.frame.size
        if !choices.maximized, size.width > 0 { (choices.width, choices.height) = (Int(size.width), Int(size.height)) }
        choices.save()
    }
    /// Asks first when closing would stop work.
    func mayClose() -> Bool {
        if mayEnd || !host.isConnected { return true }
        let (running, isReplying, drafting) = (host.running.count, host.chat?.live != nil, entry.draftingAside)
        if running == 0, !isReplying, drafting == nil { return true }
        var (what, body): ([String], [String]) = ([], [])
        if running > 0 {
            what.append(tr("hostui-still-running", ["count": running]))
        } else if isReplying {
            what.append(tr("hostui-reply-still-being-written"))
        }
        if running > 0 || isReplying { body.append(tr("hostui-closing-stops-agents-first")) }
        if let drafting {
            what.append(tr("hostui-draft-still-running", ["name": drafting]))
            body.append(tr("hostui-closing-stops-draft"))
        }
        go { [self] in
            let title = tr("hostui-close-anyway", ["what": joined(what)])
            guard await confirm(title, body.joined(separator: "\n"), tr("hostui-stop-close")) else { return }
            mayEnd = true
            // Leaving waits for `end()`, whose work can't begin before this one is over.
            later { NSApplication.shared.terminate(nil) }
        }
        return false
    }
    /// The service stops its agents before it ends, and the program waits for that with its window already gone.
    func end() {
        pages.chat.saveDraft()
        save()
        saveWindow()
        window.orderOut(nil)
        go { [self] in
            await wait(60)
            host.close()
            await host.closed()
            NSApplication.shared.reply(toApplicationShouldTerminate: true)
        }
    }

    // MARK: Small things

    static func folderName(_ map: String, _ repo: String?) -> String {
        if let repo { return fileName(repo) }
        let folder = parent(map)
        return fileName(fileName(folder).lowercased() == "docs" ? parent(folder) : folder)
    }
    /// The line that defines a name, or the first that uses it.
    private static func line(in text: String, of name: String) -> Int {
        let marks = ["\(name)(", "def \(name)", "class \(name)", "\(name) =", "\(name)="]
        var line = 0
        for (i, l) in text.split(separator: "\n", omittingEmptySubsequences: false).enumerated() where marks.contains(where: l.contains) {
            line = i + 1
            if !String(l).trimmed.hasSuffix(";") { break }
        }
        return line
    }
    /// "A1-A4,B2,gateway": ids, runs of steps and whole stages.
    private static func expand(_ d: MapData, _ spec: String) -> [String] {
        let order = d.nodes.map(\.id)
        return spec.split(whereSeparator: { ", ，、".contains($0) }).map(String.init).flatMap { token -> [String] in
            if d.has(token) { return [token] }
            for mark in ["--", "–", "..", "~", "-"] {
                guard let r = token.range(of: mark) else { continue }
                if let a = order.firstIndex(of: String(token[..<r.lowerBound])), let b = order.firstIndex(of: String(token[r.upperBound...])) {
                    return Array(order[min(a, b)...max(a, b)])
                }
                break
            }
            return d.stage(token)?.nodes.map(\.id) ?? []
        }
    }
}
