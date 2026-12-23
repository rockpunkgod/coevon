// The window's frame: pages in the sidebar, the page's name and commands in the toolbar, what is going on above the page,
// and the inspector with the selection's details or the conversation.

import AppKit
import CoevonCore

private extension NSToolbarItem.Identifier {
    static let search = Self("search"), business = Self("business"), bell = Self("bell"), pane = Self("pane"), edge = Self("pane-edge")
}

private final class WindowKeeper: NSObject, NSWindowDelegate {
    /// The window is the program: closing it asks what leaving asks.
    func windowShouldClose(_ sender: NSWindow) -> Bool {
        NSApplication.shared.terminate(nil)
        return false
    }
    func windowDidBecomeKey(_ notification: Notification) { if App.hasStarted { app.cameForward() } }
    func windowDidEndLiveResize(_ notification: Notification) { app.saveWindow() }
}

/// A button of the toolbar.
@MainActor private final class Tool: NSObject {
    let item: NSToolbarItem
    let button = NSButton(frame: .zero)
    private let act: () -> Void

    init(_ id: NSToolbarItem.Identifier, _ icon: String, _ words: String, _ tip: String, _ act: @escaping () -> Void) {
        item = NSToolbarItem(itemIdentifier: id)
        self.act = act
        super.init()
        button.bezelStyle = .toolbar
        button.image = symbol(icon, 15)
        button.title = ""
        button.imagePosition = .imageOnly
        button.toolTip = tip
        button.setAccessibilityLabel(words)
        button.target = self
        button.action = #selector(pressed(_:))
        item.view = button
        item.label = words
        item.paletteLabel = words
        item.toolTip = tip
    }
    @objc private func pressed(_ sender: Any?) { act() }
    var count = 0 {
        didSet {
            button.title = count > 0 ? String(count) : ""
            button.imagePosition = count > 0 ? .imageLeading : .imageOnly
            button.sizeToFit()
        }
    }
}

@MainActor private final class ToolbarKeeper: NSObject, NSToolbarDelegate {
    let split: NSSplitView
    let items: [NSToolbarItem]
    init(_ split: NSSplitView, _ items: [NSToolbarItem]) { (self.split, self.items) = (split, items) }

    func toolbar(_ toolbar: NSToolbar, itemForItemIdentifier id: NSToolbarItem.Identifier, willBeInsertedIntoToolbar: Bool) -> NSToolbarItem? {
        id == .edge
            ? NSTrackingSeparatorToolbarItem(identifier: id, splitView: split, dividerIndex: 1) : items.first { $0.itemIdentifier == id }
    }
    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        [.toggleSidebar, .sidebarTrackingSeparator, .flexibleSpace, .business, .bell, .search, .edge, .flexibleSpace, .pane]
    }
    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] { toolbarDefaultItemIdentifiers(toolbar) }
}

@MainActor final class Chrome {
    // MARK: The window itself

    private static let keeper = WindowKeeper()
    static func window(_ choices: WindowState) -> NSWindow {
        let w = NSWindow(
            contentRect: CGRect(0, 0, CGFloat(max(760, choices.width)), CGFloat(max(500, choices.height))),
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView], backing: .buffered, defer: false)
        w.isReleasedWhenClosed = false
        w.minSize = NSSize(width: 760, height: 480)
        w.toolbarStyle = .unified
        w.tabbingMode = .disallowed
        w.autorecalculatesKeyViewLoop = true
        w.delegate = keeper
        // Without a kept picture of itself it opens in the middle, and then where it was left.
        w.center()
        if Programs.setting("ARCHMAP_DESKTOP_STATE") == nil { w.setFrameAutosaveName("main") }
        if choices.maximized, !w.isZoomed { w.zoom(nil) }
        return w
    }
    /// A part of the window that keeps clear of the toolbar above it.
    private static func pinned(_ root: View) -> NSViewController {
        let (outer, v) = (NSView(frame: .zero), root.ns)
        v.translatesAutoresizingMaskIntoConstraints = false
        outer.addSubview(v)
        NSLayoutConstraint.activate([
            v.topAnchor.constraint(equalTo: outer.safeAreaLayoutGuide.topAnchor), v.bottomAnchor.constraint(equalTo: outer.bottomAnchor),
            v.leadingAnchor.constraint(equalTo: outer.leadingAnchor), v.trailingAnchor.constraint(equalTo: outer.trailingAnchor),
        ])
        let c = NSViewController()
        c.view = outer
        return c
    }

    private struct Nav {
        var view: String
        var line: View
        var badge: Label
    }
    private static let icons = [
        "guide": "house", "graph": "point.3.connected.trianglepath.dotted", "flow": "list.bullet.indent", "modules": "puzzlepiece.extension",
        "todo": "checklist", "changes": "plus.forwardslash.minus", "tasks": "tray.full", "team": "person.2",
    ]
    private static var made = 0

    private let window: NSWindow
    private let pages: Pages
    private let split = NSSplitViewController()
    private let paneItem: NSSplitViewItem
    private let toolbar: NSToolbar
    private let toolbarKeeper: ToolbarKeeper
    /// What fills the three parts, which the parts themselves do not keep.
    private let side, main, pane: View
    private let project = Kit.ghost("", "").align(.fill).margin(2, 8, 6)
    private let nav = Rows(1).margin(0, 10, 10)
    private var navs: [Nav] = []

    private let searchItem = NSSearchToolbarItem(itemIdentifier: .search)
    let search = SearchField()
    private let hints = Hints()
    private var hinted: (ids: [String], at: Int) = ([], 0)
    private let bell, business, paneTool: Tool
    private let waiting = Popover()
    private var decisionsShown = ""

    private let strip = Strip()
    let commands = Flow(4, 4).margin(6, 12, 2)
    private let allEdges = Toggle()
    private let marks = Toggle()
    private let addModule: Button
    private let notes = Keyed(8)
    private let body = Leaves().growDown()
    private let empty = Keyed()
    let selection = SelectionBar()
    private let toast = Bin().align(.center, .start).visible(false)
    private let tray = Bin()

    private let status: Stack
    private let repo = Kit.ghost("", "") { app.send("refreshRepo") }
    private let problems = Kit.ghost("", "").wear("warning")
    private let trace = Kit.hint("").oneLine()
    private let mapVersion = Kit.hint("").oneLine()
    private let zoom: Stack
    private let zoomText = Kit.ghost("", "") { app.pages.graph.fit() }

    private let tabs = Leaves().growDown()
    private let switcher = Segments([tr("details-properties"), tr("pane-chat")]).align(.center).margin(8, 12, 8)
    /// The controls are being told what is so, rather than used.
    private var isFilling = false
    /// The pane beside a page that is not part of the map.
    private var hasPaneOffMap = false
    private lazy var toastEnds = [3000, 9000].map { ms in Delay(ms) { [weak self] in self?.toast.isVisible = false } }

    // MARK: Putting it together

    init(_ own: App) {
        (window, pages) = (own.window, own.pages)

        // The side with the pages.
        nav.setRole(.list)
        for v in App.views {
            if let h = ["graph": "nav-explore", "todo": "nav-work"][v] { nav.add(Kit.hint(tr(h)).wear("heading").margin(14, 8, 4)) }
            let badge = Label("").wear("count").align(nil, .center).visible(false)
            let icon = Kit.icon(Self.icons[v] ?? "circle").wear("accent")
            icon.least.width = 20
            let line = nav.line(row(7, icon, Kit.text(tr("nav-\(v)")).oneLine().grow(), badge).margin(5, 8, 5))
            navs.append(Nav(view: v, line: line.called(tr("nav-\(v)")).tipped(tr("nav-\(v)-tip")), badge: badge))
        }
        side = surface(col(0, project, Kit.scroll(nav)))

        // Above the page.
        allEdges.wear("flat").say("point.3.filled.connected.trianglepath.dotted", tr("header-all-edges"))
        marks.wear("flat").say("doc.text", tr("header-requirements"))
        addModule = Kit.ghost("plus", tr("header-add-module")) { ModuleDialog.add() }.tipped(tr("header-add-module-name"))
        for b in [
            Kit.ghost("stethoscope", tr("signals-title")) { SignalsPanel.show(boundary: false) }.tipped(tr("signals-input")),
            allEdges.tipped(tr("header-all-edges-tip")), marks.tipped(tr("header-requirements-tip")), addModule,
        ] { commands.add(b) }
        notes.root.margin(6, 12, 2)

        // The page.
        empty.root.align(nil, .center).growDown()
        body.add(Kit.scroll(empty.root), named: "empty")
        for v in App.views { body.add(pages.root(v), named: v) }
        let page = Overlay().growDown()
        page.add(body)
        page.add(selection.root)
        toast.margins.top = 10
        page.add(toast)

        // Below it.
        let graph = pages.graph
        zoom = row(
            0, Kit.iconButton("minus.magnifyingglass", tr("zoom-out")) { graph.zoom(by: 0.8) }.tipped(tr("zoom-out-tip")),
            zoomText.tipped(tr("zoom-fit-tip")),
            Kit.iconButton("plus.magnifyingglass", tr("zoom-in")) { graph.zoom(by: 1.25) }.tipped(tr("zoom-in-tip")))
        status = row(8, repo, problems, trace, Kit.space(), mapVersion, zoom).wear("status")
        status.kids.forEach { $0.valign = .center }
        main = surface(col(0, strip.root, commands, notes.root, page, tray, Separator(), status))

        // The pane.
        tabs.add(pages.details.root, named: "details")
        tabs.add(pages.chat.root, named: "chat")
        switcher.selected = 0
        pane = surface(col(0, switcher, Separator(), tabs))

        let sideItem = NSSplitViewItem(sidebarWithViewController: Self.pinned(side))
        sideItem.minimumThickness = 190
        sideItem.maximumThickness = 280
        let mainItem = NSSplitViewItem(viewController: Self.pinned(main))
        mainItem.minimumThickness = 420
        paneItem = NSSplitViewItem(viewController: Self.pinned(pane))
        paneItem.minimumThickness = 340
        paneItem.maximumThickness = 640
        paneItem.canCollapse = true
        paneItem.holdingPriority = NSLayoutConstraint.Priority(261)
        for i in [sideItem, mainItem, paneItem] { split.addSplitViewItem(i) }
        paneItem.isCollapsed = true
        split.splitView.userInterfaceLayoutDirection = Mirror.isOn ? .rightToLeft : .leftToRight

        // The toolbar.
        search.call(tr("main-search"))
        if let f = search.control as? NSSearchField { searchItem.searchField = f }
        searchItem.preferredWidthForSearchField = 220
        searchItem.label = tr("main-search")
        business = Tool(.business, "square.and.pencil", tr("title-business"), tr("title-business-tip")) { app.openChat("Business") }
        bell = Tool(.bell, "bell", tr("mac-menu-decisions"), tr("title-decisions-tip")) { app.chrome.toggleDecisions() }
        paneTool = Tool(.pane, "sidebar.trailing", tr("main-show-or-hide-right"), tr("pane-toggle-tip")) { app.chrome.togglePane() }
        toolbarKeeper = ToolbarKeeper(split.splitView, [searchItem, business.item, bell.item, paneTool.item])
        // Another name each time, since AppKit shares what it knows of a toolbar by its name.
        Self.made += 1
        toolbar = NSToolbar(identifier: "main\(Self.made)")
        toolbar.delegate = toolbarKeeper
        toolbar.displayMode = .iconOnly
        toolbar.allowsUserCustomization = false

        waiting.width = 400
        // The window takes the size of what it is given, so its own is put back.
        let size = window.frame
        window.contentViewController = split
        window.toolbar = toolbar
        window.setFrame(size, display: true)
        page.onSize { [weak self] _ in later { self?.selection.fit() } }
        wire()
    }
    /// Lets go of the pages, which the next frame takes over.
    func dismantle() {
        hints.hide()
        waiting.popdown()
        for v in App.views { body.child(v).map(body.take) }
        for t in ["details", "chat"] { tabs.child(t).map(tabs.take) }
    }

    private func wire() {
        project.whenClicked { [weak self] in
            self?.project.popMenu(MenuBar.projects())
            go { await app.readRecent() }
        }
        nav.onOpen { [weak self] line in if let n = self?.navs.first(where: { $0.line === line }) { app.turn(to: n.view) } }
        problems.whenClicked { [weak self] in if let b = self?.problems { Entry.showProblems(b) } }
        switcher.onPick { [weak self] i in
            self?.set(tab: i == 0 ? "details" : "chat")
            self?.refreshPane()
        }
        allEdges.whenToggled { [weak self] in
            guard let self, !isFilling else { return }
            app.state.allEdges = allEdges.isOn
            app.saveLater()
            app.refresh()
        }
        marks.whenToggled { [weak self] in
            guard let self, !isFilling else { return }
            app.choices.requirements = marks.isOn
            app.saveWindow()
            app.refresh()
        }
        search.onSearch { [weak self] in
            guard let self, !isFilling else { return }
            app.search(search.text)
            suggest()
        }
        search.onOrder { [weak self] what in
            guard let self else { return false }
            switch what {
            case #selector(NSResponder.insertNewline(_:)): find()
            case #selector(NSResponder.moveDown(_:)) where hints.isShown: hint(1)
            case #selector(NSResponder.moveUp(_:)) where hints.isShown: hint(-1)
            default: return false
            }
            return true
        }
        // A click on a line of the list comes first.
        search.onLeave { [weak self] in after(150) { self?.hints.hide() } }
        // The edge between the page and the pane was dragged.
        pane.onSize { [weak self] size in
            guard let self, !isFilling, isPaneOpen, size.width >= 340 else { return }
            app.state.paneWidth = min(640, Double(size.width))
            app.saveLater()
        }
    }
    /// Files dropped anywhere on the window.
    func onDrop(_ act: @escaping ([String]) -> Bool) { for r in [side, main, pane] { r.onDropFiles(act) } }

    // MARK: Search

    func startSearch() { searchItem.beginSearchInteraction() }
    func clearSearch() {
        search.text = ""
        hints.hide()
    }
    /// The keyboard is in the field, whose text a shared editor holds.
    var isSearching: Bool { search.isTyping }
    private func suggest() {
        let ids = Array(app.found.prefix(10))
        if ids.isEmpty || !isSearching { return hints.hide() }
        hinted = (ids, 0)
        showHints()
    }
    private func hint(_ by: Int) {
        hinted.at = min(max(0, hinted.at + by), hinted.ids.count - 1)
        showHints()
    }
    private func showHints() {
        guard let d = app.data else { return }
        let lines = hinted.ids.enumerated().map { i, id in
            let b = Bin(Kit.text("\(id)  \(d.title(id))").oneLine().margin(4, 8, 4)).wear("line", i == hinted.at ? "now" : "")
            b.onTap { [weak self] in self?.find(id) }
            return b
        }
        hints.show(under: search.control, lines, least: 320)
    }
    /// Goes to what was found: what was clicked, what the list points at, or else the best match.
    private func find(_ id: String? = nil) {
        let pointed = hints.isShown && hinted.ids.indices.contains(hinted.at) ? hinted.ids[hinted.at] : nil
        hints.hide()
        if let id = id ?? pointed ?? app.found.first {
            app.select([id])
            app.reveal(id)
        }
    }

    // MARK: The pane

    var isPaneOpen: Bool { !paneItem.isCollapsed }
    var isOnChat: Bool { tabs.current == "chat" }
    func set(tab: String) {
        tabs.show(tab)
        switcher.selected = tab == "chat" ? 1 : 0
    }
    func open(pane tab: String) {
        set(tab: tab)
        setPane(true)
    }
    func togglePane() { setPane(!isPaneOpen) }
    func toggleSide() { split.toggleSidebar(nil) }
    private func setPane(_ open: Bool) {
        if app.isOnMap { app.state.details = open } else { hasPaneOffMap = open }
        placePane()
        refreshPane()
        app.saveLater()
    }
    private func placePane() {
        let has = app.data != nil
        paneTool.button.isEnabled = has
        let open = has && (app.isOnMap ? app.state.details : hasPaneOffMap)
        if isPaneOpen == open { return }
        let was = isFilling
        isFilling = true
        paneItem.isCollapsed = !open
        if open {
            let s = split.splitView
            s.layoutSubtreeIfNeeded()
            let width = CGFloat(app.state.paneWidth)
            s.setPosition(Mirror.isOn ? width : s.bounds.width - width, ofDividerAt: 1)
        }
        isFilling = was
    }
    func refreshPane() { if isPaneOpen { if isOnChat { pages.chat.refresh() } else { pages.details.refresh() } } }

    /// Whether the keyboard is in the page itself, where the map's own keys work.
    func isInPage(_ at: NSView?) -> Bool { at?.isDescendant(of: body.ns) ?? false }
    func isInPane(_ at: NSView?) -> Bool { at?.isDescendant(of: tabs.ns) ?? false }

    /// A result that needs no answer.
    func toast(_ words: String, _ problem: Bool) {
        let icon = Kit.icon(problem ? "exclamationmark.triangle.fill" : "checkmark.circle.fill").wear(problem ? "warning" : "success")
        let label = Kit.text(words).selectable().most(chars: 70).align(nil, .center).grow()
        let close = Kit.iconButton("xmark", tr("library-close")) { [weak self] in self?.toast.isVisible = false }
        toast.child = row(10, icon.align(nil, .center), label, close).wear("floating")
        toast.isVisible = true
        app.announce(words)
        toastEnds.forEach { $0.stop() }
        toastEnds[problem ? 1 : 0].restart()
    }

    // MARK: Everything else

    func refresh() {
        isFilling = true
        let (d, view, host) = (app.data, app.view, app.host)

        var name = d?.project ?? app.map.map { App.folderName($0, app.chosenRepo) }
        if name?.isBlank == true { name = nil }
        project.say("chevron.up.chevron.down", name ?? tr("title-open-project"))
        project.tip = name.map { tr("title-project-tip", ["name": $0]) } ?? tr("title-open-project-tip")

        let counts = [
            "todo": host.todos?.items.count ?? 0, "changes": max(0, host.workspace?.files ?? 0),
            "tasks": host.tasks?.cards.filter { $0.group == "waiting" }.count ?? 0,
        ]
        for n in navs {
            n.line.isVisible = app.shows(n.view)
            n.line.isSensitive = d != nil
            let count = counts[n.view] ?? 0
            n.badge.text = String(count)
            n.badge.isVisible = count > 0
            if n.view == view, nav.selected !== n.line { nav.select(n.line) }
        }
        business.button.isHidden = d == nil || !app.isStrict
        search.control.placeholderString = tr(view == "guide" ? "guide-search" : "title-search")

        // The page, or why there is none.
        let why = Entry.emptyPage()
        empty.show(why.map { [$0] } ?? [])
        body.show(why == nil ? view : "empty")
        let drill = pages.graph.drill
        let isBelow = drill.isInside && view == "graph"
        window.title = d == nil ? tr("app-name") : isBelow ? drill.title : tr("nav-\(view)")
        window.subtitle = d.map { isBelow ? drill.summary : Self.summary($0, view) } ?? ""
        commands.isVisible = why == nil && d != nil && ["graph", "flow"].contains(view) && !isBelow
        for w in [allEdges, addModule] { w.isVisible = view == "graph" }
        allEdges.isOn = app.state.allEdges
        marks.isOn = app.choices.requirements
        notes.show(why == nil || d != nil ? Entry.notes(view, below: isBelow) : [])
        notes.root.isVisible = !notes.root.kids.isEmpty
        strip.refresh()
        Groups.showTray(tray)
        selection.refresh(why == nil && app.isOnMap && !isBelow && d != nil)
        raiseSelection()

        status.isVisible = d != nil
        if let d {
            zoom.isVisible = view == "graph" && !isBelow && why == nil
            showZoom()
            showStatus(d)
        }
        showRepo()
        bell.button.isHidden = app.project == nil
        fillDecisions()
        placePane()
        isFilling = false
        Tips.afterRefresh()
    }
    private static func summary(_ d: MapData, _ view: String) -> String {
        switch view {
        case "flow", "graph": return tr("header-stages-steps", ["stages": d.stages.count, "steps": d.nodes.count])
        case "modules" where !d.modules.isEmpty:
            return tr("header-modules", ["modules": d.modules.count, "links": d.doc.resolved.links.values.reduce(0) { $0 + $1.count }])
        default: return ""
        }
    }
    private func showStatus(_ d: MapData) {
        let p = app.picked
        trace.isVisible = app.isOnMap
        if !p.trace.isEmpty, !p.sel.isEmpty {
            trace.text = p.traced.isEmpty
                ? tr("main-no", ["traceName": app.traceName]) : tr("main-text", ["traceName": app.traceName, "count": p.traced.count])
        } else {
            trace.text = p.matches.map { tr("main-text-2", ["count": $0.count]) } ?? ""
        }
        let version = d.doc.version
        let day = String(version.prefix(10))
        let isDay = day.range(of: "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", options: .regularExpression) != nil
        mapVersion.text = version.isEmpty ? "" : isDay ? tr("main-map-updated", ["version": day]) : tr("main-map-version", ["version": version])
        let incomplete = d.doc.resolved.checkIncomplete
        problems.isVisible = incomplete || !d.problems.isEmpty
        let words = incomplete ? tr("check-incomplete") : tr("main-match-code", ["count": d.problems.count])
        problems.say("exclamationmark.triangle", String(words.unicodeScalars.drop { "⚠\u{FE0F} ".unicodeScalars.contains($0) }))
        problems.tip = d.problems.prefix(15).joined(separator: "\n")
    }
    private func showRepo() {
        guard app.map != nil, let r = app.host.repo else { return repo.isVisible = false }
        repo.isVisible = true
        repo.say(["success": "checkmark.circle", "warn": "exclamationmark.triangle", "danger": "xmark.octagon"][r.tone] ?? "info.circle", r.text)
        let when = r.checkedAt.map { tr("hostui-checked", ["fromUnixTimeMilliseconds": clock($0)]) } ?? tr("hostui-not-checked-yet")
        repo.tip = [r.hint, when, tr("hostui-click-check-again")].filter { !$0.isEmpty }.joined(separator: "\n")
    }
    func showZoom() {
        let words = Self.percent(pages.graph.zoom)
        zoomText.label = words
        zoomText.tip = tr("main-zoom-fit-window-2", ["text": words])
    }
    static func percent(_ zoom: Double) -> String {
        let n = Int((zoom * 100).rounded())
        switch Words.current {
        case "fr": return "\(n)\u{202F}%"
        case "ru", "es": return "\(n)\u{A0}%"
        default: return "\(n)%"
        }
    }
    /// Above the map's legend, whose height is known once it has been drawn.
    func raiseSelection() { selection.root.margins.bottom = app.view == "graph" ? CGFloat(pages.graph.legendHeight) + 6 : 12 }

    // MARK: What waits for the person

    private func fillDecisions(toShow: Bool = false) {
        let items = app.host.decisions
        bell.count = items.count
        Notify.badge(items.count)
        let said = tr("title-decisions-count", ["count": items.count])
        bell.button.setAccessibilityLabel(said)
        bell.item.label = said
        if !toShow, !waiting.isShown { return }
        let now = version(items, app.data?.serial)
        if decisionsShown == now, waiting.child != nil { return }
        decisionsShown = now
        waiting.mostTall = max(200, window.frame.height - 120)
        waiting.setChild(
            items.isEmpty
                ? Kit.empty("bell", tr("hostui-nothing-waiting-for-you"), tr("hostui-when-something-needs-your"), compact: true)
                : Decisions.list(items) { [weak waiting] in waiting?.popdown() })
    }
    func showDecisions() {
        guard !bell.button.isHidden, bell.button.window != nil else { return }
        fillDecisions(toShow: true)
        waiting.popup(on: bell.button, bell.button.bounds)
    }
    func toggleDecisions() { if waiting.isShown { waiting.popdown() } else { showDecisions() } }
}
