// What the project does, in parts a person knows: which of them an agent may change, what else that touches, and a goal to
// try on a copy.

import CoevonCore
import Foundation

@MainActor final class GuidePage {
    enum Filter { case all, pages, api, selected, impact }
    /// How many cards, places or findings are shown before asking for more.
    static let some = 18
    private static let width: CGFloat = 1300

    let root: View
    private let head = Keyed()
    private let cards = Keyed(12)
    private let status = Keyed()
    private let summary = Keyed(12)
    private let scroll: Scroller
    private let goal = Area(placeholder: " ", least: 80, most: 156)
    private let goalLabel = Kit.hint("")
    private let tryIt = Button().wear("suggested-action")
    private let undoIt = Button()
    private let explain = Button().wear("flat").align(.start)
    private let note = Kit.hint("")

    private(set) var chosen = Set<Int>()
    private var filter = Filter.all
    private var query = ""
    private var shown = GuidePage.some
    private var columns = 1
    /// The file of a part that was just added, kept first until the page is left.
    var added: String?
    /// The guide on screen, and the reading of the map that is being read for.
    private weak var seen: Guide?
    private var reading: UUID?
    private var failed: (map: UUID, why: String)?
    private var wantsChecks = false

    var goalText: String { goal.trimmed }

    init() {
        let side = Kit.card(col(14, summary.root, col(4, goalLabel, goal), wrap(tryIt, undoIt), note, explain))
        // As wide as the cards, and told when that changes.
        let list = col(0, cards.root).grow()
        scroll = Kit.beside(list, side, panel: 320, width: Self.width, gap: 20, least: 760)
        status.root.align(.center, .center).growDown()
        root = col(0, head.root, status.root, scroll)

        list.onSize { [weak self] size in
            let across = min(max(Int((size.width + 30) / 230), 1), 4)
            guard let self, columns != across else { return }
            columns = across
            later { app.refresh() }
        }
        goal.onChange { [weak self] in self?.showActions() }
        tryIt.whenClicked { [weak tryIt] in if let tryIt { go { await Kit.working(tryIt, GuidePlan.startTrial) } } }
        undoIt.whenClicked { [weak undoIt] in if let undoIt { go { await Kit.working(undoIt, GuidePlan.undo) } } }
        explain.whenClicked { [weak explain] in if let explain { go { await Kit.working(explain) { await GuidePlan.explain([]) } } } }
    }

    // MARK: What it is about

    /// The project the background service has open, when it is this very map.
    static func bound(_ d: MapData) -> ProjectState? {
        guard app.host.isConnected, let p = app.project, samePath(d.path, p.map), samePath(d.repo, p.repo),
            d.doc.revision == p.revision
        else { return nil }
        return p
    }
    /// Still the map and the guide a question was asked about.
    static func isStill(_ d: MapData, _ g: Guide) -> Bool { app.data === d && app.guide === g }
    static var undoable: [TaskCard] { (app.host.tasks?.cards ?? []).filter { $0.canUndo && $0.attempt != nil } }
    static var isReviewing: Bool { app.host.review != nil }
    static var isPreparing: Bool { app.host.todos?.preparing == true }

    /// Another project is being opened.
    func clear() {
        goal.text = ""
        added = nil
        failed = nil
        lock()
    }
    /// The work went to a task, so the next one starts from nothing.
    func finishTrial() {
        goal.text = ""
        lock()
        app.refresh()
    }
    private func lock() {
        unpick()
        shown = Self.some
    }
    func unpick() {
        chosen = []
        filter = .all
    }
    /// The code was read again. What was chosen stays only when the parts are the same.
    func take(_ next: Guide, for d: MapData, isSame: Bool) {
        if !isSame, !chosen.isEmpty { unpick() }
        d.features = next
        seen = next
        app.refresh()
    }
    /// The map on screen is no longer the one the code is read for.
    func turnedStale(_ d: MapData) {
        lock()
        d.features = nil
        failed = (d.serial, tr("guide-stale"))
        app.refresh()
    }

    func diagnoseWhenReady() {
        wantsChecks = true
        opened()
        showChecks()
    }
    private func showChecks() {
        guard app.guide != nil, wantsChecks else { return }
        wantsChecks = false
        GuideChecks.show()
    }
    /// Reads what the project does, once for each reading of its map.
    func opened() {
        guard let d = app.data, d.features == nil, reading != d.serial, failed?.map != d.serial else { return }
        reading = d.serial
        go { [self] in
            var read: Result<Guide, Problem>
            do {
                let g = try await Engine.guide(d)
                read = g.doc.revision == d.doc.revision ? .success(g) : .failure(Problem(tr("guide-stale")))
            } catch { read = .failure(Problem(error.said)) }
            if reading == d.serial { reading = nil }
            guard app.data?.serial == d.serial else { return }
            switch read {
            case .success(let g): d.features = g
            case .failure(let e): failed = (d.serial, e.said)
            }
            app.refresh()
            showChecks()
        }
    }
    private func again() {
        failed = nil
        opened()
        app.refresh()
    }

    // MARK: Showing it

    func refresh() {
        goalLabel.text = tr("guide-goal")
        goal.view.call(tr("guide-goal"))
        goal.view.placeholder = tr("guide-placeholder")
        note.text = tr("guide-preview-note")
        tryIt.say("play.fill", tr("guide-trial"))
        undoIt.say("arrow.uturn.backward", tr("guide-undo"))
        explain.say("bubble.left", tr("guide-explain"))
        explain.tip = tr("guide-explain-tip")

        let guide = app.guide
        status.root.isVisible = app.data != nil && guide == nil
        scroll.isVisible = guide != nil
        guard let d = app.data else {
            head.clear()
            return status.clear()
        }
        if seen !== guide {
            seen = guide
            lock()
        }
        if query != app.query {
            query = app.query
            shown = Self.some
            scroll.goToStart()
        }
        guard let g = guide else {
            opened()
            head.clear()
            let why = failed?.map == d.serial ? failed?.why : nil
            return status.show([Item("status", version(why)) { [weak self] in Self.waiting(why) { self?.again() } }])
        }
        let order = order(d, g)
        head.show([top(g, order.count)])
        show(cards: order, d, g)
        summary.show([GuidePlan.summary(g, chosen)])
        showActions()
    }
    private static func waiting(_ why: String?, _ again: @escaping () -> Void) -> View {
        guard let why else { return row(10, Spinner(), Kit.hint(tr("guide-reading"))) }
        return col(
            10, Kit.hint(tr("guide-unavailable")), Kit.disclosure(tr("guide-details")) { Kit.mono(why) },
            Kit.secondary("arrow.clockwise", tr("guide-retry"), again).align(.start))
    }
    private func showActions() {
        let isReady = app.data.flatMap(Self.bound) != nil
        let g = app.guide
        explain.isSensitive = isReady && g?.doc.groups.contains { !$0.ids.isEmpty } == true
        let isFree = g.map { !chosen.isEmpty && $0.scope(chosen).blocked.isEmpty } ?? false
        tryIt.isSensitive = isReady && isFree && !goal.trimmed.isEmpty && !Self.isPreparing
        let can = isReady && !Self.undoable.isEmpty
        undoIt.isSensitive = can
        undoIt.tip = tr(can ? "guide-undo-tip" : "guide-nothing")
    }

    /// How much there is, what can be done with all of it, and which parts are shown.
    private func top(_ g: Guide, _ count: Int) -> Item {
        let issues = g.doc.diagnostics.map { $0.errors + $0.review }
        let isMany = g.doc.groups.count > Self.some
        let hasPages = isMany && g.doc.groups.contains { !$0.page.isEmpty }
        let hasAPI = isMany && g.doc.groups.contains(where: \.isAPI)
        let (now, hasChosen, isBusy) = (filter, !chosen.isEmpty, !chosen.isEmpty || !query.isEmpty)
        return Item("head", version(issues, isMany, hasPages, hasAPI, now, hasChosen, count, isBusy)) { [weak self] in
            let check = issues.map { n in
                Kit.secondary("checkmark.seal", tr("guide-diagnose") + (n > 0 ? " · \(n)" : ""), GuideChecks.show)
            }
            let find = Kit.ghost("magnifyingglass", tr("signals-title")) { SignalsPanel.show(boundary: false) }
            let tools = Kit.slow(.secondary, "point.3.filled.connected.trianglepath.dotted", tr("guide-connect"), GuideTools.open)
            let map = Kit.ghost("point.3.connected.trianglepath.dotted", tr("guide-inspect-map")) { app.turn(to: "graph") }
            let rebuild = Kit.ghost("arrow.clockwise", tr("guide-rebuild-map"), Entry.rebuild)
            rebuild.tip = tr("guide-rebuild-map-tip")
            let all: [(Bool, Filter, String)] = [
                (true, .all, "guide-filter-all"), (hasPages, .pages, "guide-filter-pages"), (hasAPI, .api, "guide-filter-api"),
                (true, .selected, "guide-filter-selected"), (true, .impact, "guide-filter-impact"),
            ]
            let filters = all.filter(\.0).map { _, to, words in
                let b = Toggle().wear("pill-tag")
                b.label = tr(words)
                b.isOn = to == now
                b.whenClicked { self?.choose(to) }
                return b.sensitive(hasChosen || ![.selected, .impact].contains(to))
            }
            let about = Kit.hint(tr("guide-count", ["count": count])).align(nil, .center)
            return Kit.pageHead(Self.width, col(
                10, Kit.hint(tr("guide-intro")), wrap(check, find, tools, map, rebuild, about), isMany || isBusy ? wrap(filters) : nil))
        }
    }
    func choose(_ to: Filter) {
        filter = to
        shown = Self.some
        scroll.goToStart()
        if !app.query.isEmpty {
            app.chrome.clearSearch()
            app.search("")
        }
        app.refresh()
    }
    func pick(_ i: Int, _ on: Bool) {
        if on { chosen.insert(i) } else { chosen.remove(i) }
        if chosen.isEmpty, [.selected, .impact].contains(filter) { filter = .all }
        app.refresh()
    }

    /// The parts to show, in the order they lead to one another.
    private func order(_ d: MapData, _ g: Guide) -> [Int] {
        let groups = g.doc.groups
        let q = query.lowercased()
        func hit(_ s: String) -> Bool { s.lowercased().contains(q) }
        let subset: [Int]
        switch filter {
        case .all: subset = Array(groups.indices)
        case .pages: subset = groups.indices.filter { !groups[$0].page.isEmpty }
        case .api: subset = groups.indices.filter { groups[$0].isAPI }
        case .selected: subset = Array(chosen)
        case .impact: subset = chosen + g.affected(chosen)
        }
        let visible = subset.filter { i in
            let x = groups[i]
            if q.isEmpty || hit(x.name) || hit(g.name(i)) || x.readOnlyFile.map(hit) == true { return true }
            return x.routes.contains { hit($0.label) } || x.files.contains(where: hit) || x.ids.contains { hit($0) || hit(d.title($0)) }
        }
        var order = g.diagram(Set(visible))
        if let added, let at = order.firstIndex(where: { groups[$0].files.contains(added) }) { order.insert(order.remove(at: at), at: 0) }
        return order
    }
    private func show(cards order: [Int], _ d: MapData, _ g: Guide) {
        let across = columns
        let blocked = g.scope(chosen).blocked
        let context = filter == .impact ? Set(order) : nil
        let most = (shown + across - 1) / across * across
        var out = stride(from: 0, to: min(most, order.count), by: across).map { from in
            let line = order[from..<min(from + across, order.count)].map {
                GuideCard.Place(i: $0, isOn: chosen.contains($0), isHeld: blocked.contains($0))
            }
            return Item("row \(from / across)", version(ObjectIdentifier(g), line, across, context?.count)) {
                GuideCard.line(d, g, line, across, context)
            }
        }
        let more = order.count - most
        if order.isEmpty {
            out.append(Item("none", version()) { Kit.hint(tr("guide-empty")) })
        } else if more > 0 {
            out.append(Item("more", version(more)) { [weak self] in
                Kit.ghost("chevron.down", tr("guide-more", ["count": more])) {
                    self?.shown += Self.some
                    app.refresh()
                }.align(.start)
            })
        }
        cards.show(out)
    }
}
