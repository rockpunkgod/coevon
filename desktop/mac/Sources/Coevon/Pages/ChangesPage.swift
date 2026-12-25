// What changed in the code since the last commit, by step of the map: what an order was for and what went outside it, what
// was pulled, and where the map no longer agrees with the code.

import CoevonCore

@MainActor final class ChangesPage {
    let root: View
    private let head = Keyed()
    private let rows = Keyed(12)
    private var focus: String?
    /// What the guard refused the connected tools, on the map it was asked for, and what it was last asked about.
    private var blocked: (map: String, found: Blocked.Found)?
    private var asked = ""

    init() { root = col(0, head.root, Kit.pageBody(rows.root, 960).growDown()) }

    func show(_ step: String?) {
        focus = step
        refresh()
    }
    /// The page is turned to: the guard may have refused something since.
    func opened() { asked = "" }
    /// Asks what the guard refused, once for each state of the map and the code. A limit that can't be read says so where
    /// it is set.
    private func lookForBlocked(_ d: MapData, _ about: String) {
        if asked == about { return }
        asked = about
        go { [self] in set(blocked: (try? await Blocked.read(d)) ?? nil, on: d) }
    }
    func set(blocked found: Blocked.Found?, on d: MapData) {
        if blocked?.found == found, found == nil || blocked?.map == d.path { return }
        blocked = found.map { (d.path, $0) }
        refresh()
    }
    func refresh() {
        guard let d = app.data else {
            head.clear()
            return rows.clear()
        }
        let state = app.host.workspace
        lookForBlocked(d, version(d.path, d.doc.revision, state))
        var sub = ""
        if let w = state, w.problem == nil, w.files > 0 {
            sub = tr("changes-sub", ["files": w.files, "steps": w.steps.count])
            if !w.outside.isEmpty { sub += tr("changes-sub-outside", ["count": w.outside.count]) }
        }
        head.show([Item("head", version(sub)) { Kit.pageHead(960, Kit.hint(sub)) }])
        head.root.isVisible = (state?.files ?? 0) > 0

        // First: a file let in now is there for the tool's next edit.
        var cards: [Item] = []
        if let b = blocked, b.map == d.path {
            cards.append(Item("blocked", version(d.path, b.found)) { Blocked.card(d, b.found) })
        }
        func nothing(_ icon: String, _ words: String, _ more: String) {
            rows.show(cards + [Item("none", version(words, more)) { Kit.empty(icon, words, more) }])
        }
        guard let w = state else { return nothing("arrow.clockwise", tr("changes-reading"), tr("changes-reading-said")) }
        if let why = w.problem { return nothing("exclamationmark.triangle", tr("changes-unseen"), why) }
        let map = app.project?.mapState
        let isDrawn = !d.nodes.isEmpty
        let isIncomplete = map?.checkIncomplete == true || d.doc.resolved.checkIncomplete
        let problems = isDrawn ? map?.problems ?? 0 : 0
        if !isIncomplete, w.files == 0, w.pulled == nil, problems == 0 {
            return nothing("checkmark", tr("changes-none"), tr("changes-none-said"))
        }

        if let p = w.pulled { cards.append(Item("pulled", version(p, d.path)) { Self.pulled(d, p) }) }
        if let s = w.scope, w.files > 0 {
            let out = w.outOfScope ?? 0
            cards.append(Item("scope", version(s, out)) { Self.scope(s, out) })
        }
        let focus = focus
        let touched = d.nodes.filter { w.steps.has($0.id) }
        for n in touched.filter({ $0.id == focus }) + touched.filter({ $0.id != focus }) {
            let list = w.steps[n.id] ?? []
            cards.append(Item("step:\(n.id)", version(n.title, list, n.id == focus)) { Self.step(n, list, n.id == focus) })
        }
        if !w.outside.isEmpty { cards.append(Item("outside", version(w.outside)) { Self.outside(w.outside) }) }
        if isIncomplete {
            cards.append(Item("incomplete", version()) { Kit.card(Kit.hint(tr("check-incomplete"))) })
        } else if problems > 0 {
            cards.append(Item("follow", version(problems)) { Self.follow(problems) })
        }
        rows.show(cards)
    }

    private static func onMap(_ id: String) -> Button {
        Kit.ghost("point.3.connected.trianglepath.dotted", tr("changes-on-map")) { app.reveal(id, on: "graph") }.tipped(tr("changes-on-map-tip"))
    }
    private static func openFile(_ file: String) -> Button {
        Kit.ghost("arrow.up.forward.square", tr("changes-open-file")) { app.openCode(at: file, line: 1) }
    }
    private static func outsideOrder(_ isIn: Bool?) -> Label? { isIn == false ? Kit.pill("warn", tr("changes-outside-order")) : nil }

    private static func pulled(_ d: MapData, _ p: WorkspacePulled) -> View {
        let outside = p.outside > 0 ? tr("changes-pulled-outside", ["count": p.outside]) : ""
        let said = tr("changes-pulled-said", ["files": p.files, "steps": p.steps.count]) + outside
        let seen = Kit.slow(.ghost, "checkmark", tr("changes-seen")) { (try? await app.host.call("seenPulled")) != nil }
        let steps = d.nodes.compactMap { n in
            p.steps[n.id].map { touched in
                let names = touched.map(\.name).reduce(into: [String]()) { if !$1.isEmpty, !$0.contains($1) { $0.append($1) } }
                let words = col(2, Kit.text("\(n.id) \(n.title)"), names.isEmpty ? nil : Kit.mono(joined(names)).oneLine())
                return Kit.split(words, onMap(n.id))
            }
        }
        return Kit.card(col(
            8, Kit.split(col(2, Kit.strong(tr("changes-pulled")), Kit.hint(said)), seen.tipped(tr("changes-seen-tip"))), steps))
    }
    private static func scope(_ s: WorkspaceScope, _ out: Int) -> View {
        let state = out > 0
            ? Kit.pill("warn", tr("changes-out-of-scope", ["count": out]), tip: tr("changes-out-of-scope-tip"))
            : Kit.pill("success", tr("changes-in-scope"))
        return Kit.card(col(
            6, Kit.strong(tr("changes-last-order", ["label": s.label])), Kit.hint(tr("changes-order-scope", ["files": s.files])), state))
    }
    private static func step(_ n: Step, _ list: [WorkspaceTouch], _ isFocused: Bool) -> View {
        let card = Kit.card(col(8, Kit.split(Kit.strong("\(n.id) \(n.title)"), onMap(n.id)), list.map { t in
            let isNamed = !t.name.isEmpty
            let at = isNamed ? tr("changes-lines", ["file": t.file, "from": String(t.line), "to": String(t.endLine)]) : t.file
            let words = col(
                2, isNamed ? Kit.mono(t.name).oneLine() : Kit.hint(tr("changes-no-function")), Kit.hint(at).oneLine())
            let see = isNamed
                ? Kit.ghost("doc.text", tr("changes-see-code")) {
                    app.pages.graph.drill.open(function: t.name, in: t.file, line: t.line, of: n.id)
                }.tipped(tr("changes-see-code-tip")) : openFile(t.file)
            return Kit.split(words, row(4, outsideOrder(t.inScope), see))
        }))
        if isFocused { later { [weak card] in card?.intoView() } }
        return card
    }
    private static func outside(_ list: [WorkspaceFile]) -> View {
        Kit.card(col(8, Kit.strong(tr("changes-off-map")), Kit.hint(tr("changes-off-map-said")), list.map {
            Kit.split(Kit.mono($0.file).oneLine(), row(4, outsideOrder($0.inScope), openFile($0.file)))
        }))
    }
    private static func follow(_ problems: Int) -> View {
        let copy = Kit.slow(.secondary, "doc.on.doc", tr("changes-copy-follow"), Entry.copyImproveOrder)
        return Kit.card(col(
            8, Kit.strong(tr("changes-check-problems", ["count": problems])), Kit.hint(tr("changes-check-said")),
            copy.tipped(tr("changes-copy-follow-tip"))))
    }
}
