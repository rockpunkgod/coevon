// Below the map: the functions of a step, a stage, a file or an interface as cards, with the calls between them.

import AppKit
import CoevonCore

@MainActor final class DrillPage {
    let root: Stack
    private let crumbs = Flow(2, 2).margin(4, 12, 4)
    private let body = Leaves().growDown()
    private let state = Bin()
    private let scroller = Scroller(across: true).growDown()
    /// The cards run from callers to what they call, left to right in every language.
    private let surface = Fixed()
    private let lines = Canvas()
    private let halo = Halo()
    private let legend = Kit.hint("").margin(4, 16, 8)

    private var path: [JSON] = []
    private var map: String?
    private var shown = ""
    private var place = ""
    private var kept: JSON?
    private var scene = Drill.Scene()
    private var cards: [String: View] = [:]
    private var labels: [String] = []
    private(set) var summary = ""

    init() {
        root = col(0, crumbs, body, legend)
        lines.takesClicks = false
        lines.drawing = { [weak self] _ in self?.drawLines() }
        scroller.zooms(0.4, 2)
        scroller.child = surface
        body.add(scroller, named: "cards")
        body.add(state, named: "state")
        surface.onScroll { [weak self] roll in
            guard let self, roll.mods.command else { return false }
            scroller.zoom = min(2, max(0.4, scroller.zoom * exp(roll.by.y * (roll.fine ? 0.01 : 0.12))))
            return true
        }
    }
    private func drawLines() {
        Tint(.text, 0.45).color.setStroke()
        for l in scene.lines {
            let dx = max(24, abs(l.to.x - l.from.x) / 2)
            let b = NSBezierPath()
            b.move(to: CGPoint(x: l.from.x, y: l.from.y))
            b.curve(
                to: CGPoint(x: l.to.x, y: l.to.y), controlPoint1: CGPoint(x: l.from.x + dx, y: l.from.y),
                controlPoint2: CGPoint(x: l.to.x - dx, y: l.to.y))
            b.lineWidth = 1.3
            switch l.dash {
            case .solid: break
            case .handoff: b.dashes(5, 4)
            case .guess: b.dashes(1.5, 4)
            }
            b.stroke()
        }
    }

    // MARK: Where it is

    var isInside: Bool { !path.isEmpty }
    /// The step or interface that is open here.
    func isAt(_ id: String) -> Bool {
        path.last.map { ["step", "module"].contains($0.text("kind")) && $0.text("id") == id } == true
    }
    /// What is shown now, while the page below the map is the one in view.
    var layer: JSON? { isInside && app.view == "graph" ? kept : nil }
    var title: String { labels.last ?? tr("nav-graph") }

    func enter(_ id: String) {
        guard let d = app.data else { return }
        // Another folder of an overview opens as a project of its own.
        if app.project?.mapState?.overview != nil { return Entry.open(folderOf: Entry.overviewFolders(id) ?? []) }
        guard let target = Drill.target(id, d) else { return }
        path = []
        open(target)
    }
    func open(_ target: JSON) {
        guard app.data != nil else { return }
        if path.count >= 64 { return app.message(tr("drillin-path-too-long-click")) }
        path.append(target)
        if app.view != "graph" { app.turn(to: "graph") }
        send()
    }
    private func go(up depth: Int) {
        guard depth < path.count else { return }
        path.removeSubrange(depth...)
        send()
    }
    func up() { go(up: max(0, path.count - 1)) }
    func leave() { go(up: 0) }
    private func open(sibling step: String) {
        if !path.isEmpty { path[path.count - 1] = ["kind": "step", "id": .string(step)] }
        send()
    }
    func open(function name: String, in file: String, line: Int, of step: String) {
        guard let d = app.data, d.isStep(step) else { return }
        path = [Drill.target(step, d)].compactMap { $0 }
        open(["kind": "function", "file": .string(file), "name": .string(name), "line": .int(line)])
    }
    private func send() {
        if path.isEmpty { after(30) { app.pages.graph.focus() } }
        app.send("drill", ["path": JSON(path)])
        app.refresh()
    }
    /// Another map: what was open belongs to the one before.
    func show(map: String?) {
        if self.map != map { path = [] }
        self.map = map
    }
    /// The service answered. After it was started again it has forgotten where this was, and is asked again.
    func changed() {
        if isInside, app.host.raw("drill").object == nil { app.send("drill", ["path": JSON(path)]) }
    }

    // MARK: Showing it

    func refresh() {
        let raw = app.host.raw("drill")
        guard isInside, raw.object != nil else { return }
        let key = version(raw, app.data?.serial)
        if shown == key { return }
        shown = key
        labels = (raw["path"].array ?? []).map { $0.text("label") }
        showPath()
        if raw["layer"].object != nil {
            render(raw["layer"])
            summary = scene.summary + (raw.text("state") == "reading" ? tr("drill-reading-code-again") : "")
        } else {
            showState(raw)
        }
    }
    private func showPath() {
        crumbs.clear()
        crumbs.call(tr("drill-where-you-are"))
        let all = [tr("nav-graph")] + labels
        for (i, l) in all.enumerated() {
            if i > 0 { crumbs.add(Kit.quietIcon("chevron.right", 12)) }
            let b = Kit.ghost("", l) { [weak self] in self?.go(up: i) }
            b.set("heading", i + 1 == all.count)
            crumbs.add(b)
        }
    }
    private func showState(_ raw: JSON) {
        kept = nil
        place = ""
        legend.isVisible = false
        let problem = raw.text("problem")
        if problem.isEmpty {
            summary = tr("drill-reading-code")
            let s = Spinner()
            s.least = CGSize(width: 32, height: 32)
            state.child = col(
                12, s, Kit.strong(tr("changes-reading")).centered(), Kit.hint(tr("drill-first-time-takes-few")).centered()
            ).align(nil, .center)
        } else {
            summary = tr("drill-couldn-t-read-level")
            let retry = Kit.primary("arrow.clockwise", tr("drill-try-again")) { app.send("drillRetry") }
            state.child = Kit.empty("xmark.octagon", summary, problem, raw.text("state") == "failed" ? retry : nil)
        }
        body.show("state")
    }
    private func render(_ layer: JSON) {
        scene = Drill.scene(layer, app.data)
        let here = "\(layer.text("kind"))|\(labels.joined(separator: "/"))"
        let isSame = place == here
        place = here
        let held = isSame ? cards.first { $0.value.hasFocus }?.key : nil
        surface.clear()
        let size = CGSize(width: scene.width, height: scene.height)
        for v in [lines, halo.root, surface] { v.least = size }
        surface.put(lines, .zero)
        cards = [:]
        var first: View?
        for c in scene.cards {
            let w = card(c)
            surface.put(w, CGPoint(x: c.r.x, y: c.r.y))
            if first == nil, w.isFocusable { first = w }
            cards[c.key] = w
        }
        surface.put(halo.root, .zero)
        legend.text = scene.legend
        legend.isVisible = true
        kept = layer
        halo.show(scene.cards.filter(\.working).map(\.r))
        lines.redraw()
        body.show("cards")
        if !isSame {
            scroller.zoom = 1
            scroller.goToStart()
        }
        if let w = held.flatMap({ cards[$0] }) ?? (isSame ? nil : first) { later { w.focus() } }
    }
    private func card(_ c: Drill.Card) -> View {
        let width = CGFloat(Drill.cardW)
        func line(_ l: Label) -> Label { l.oneLine().most(chars: 1).grow() }
        switch c.look {
        case .heading, .hint:
            let l = c.look == .hint ? Kit.hint(c.title).most(chars: 1) : line(Kit.strong(c.title)).tipped(c.title)
            l.least.width = width
            return l
        default: break
        }
        let b = Button().wear("function")
        b.whenClicked { [weak self, weak b] in
            guard let self, let b else { return }
            if !c.inside.isEmpty { return unfold(b, c.inside) }
            switch c.to {
            case .into(let t): open(t)
            case .sibling(let id): open(sibling: id)
            case .module(let id): if let t = app.data.flatMap({ Drill.target(id, $0) }) { open(t) }
            case .nowhere: break
            }
        }
        b.child = col(
            2, line(Kit.strong(c.title)), c.sub.isEmpty ? nil : line(Kit.hint(c.sub)), c.detail.isEmpty ? nil : line(Kit.hint(c.detail))
        ).align(nil, .center)
        b.least = CGSize(width: width, height: c.r.h)
        switch c.look {
        case .center: b.wear("center")
        case .gone: b.wear("gone")
        case .link, .folded: b.wear("flat")
        default: break
        }
        b.set("changed", c.changed)
        b.isFocusable = c.to != .nowhere || c.look == .center || !c.inside.isEmpty
        return b.called(c.name).tipped(c.tip.isEmpty ? c.name : c.tip)
    }
    private func unfold(_ beside: Button, _ inside: [Drill.Inside]) {
        let p = Popover()
        p.mostTall = 420
        p.setChild(col(2, inside.map { i in
            Kit.ghost("", i.label) { [weak self, weak p] in
                p?.popdown()
                self?.open(i.target)
            }.align(.fill).wear("menu-item").called(i.name).tipped(i.label)
        }))
        p.popup(beside)
    }
    func focus() { scene.cards.lazy.compactMap { self.cards[$0.key] }.first { $0.isFocusable }?.focus() }

    // MARK: What can be done with the function in the middle

    private func steps(_ f: JSON) -> [String] { app.data.map { Drill.steps(of: f, path: path, $0) } ?? [] }

    func ask(about f: JSON) async {
        guard app.data != nil else { return }
        if app.host.chat?.live != nil {
            app.message(tr("drillin-reply-being-written-ask"))
            return app.openChat()
        }
        let steps = steps(f)
        if steps.isEmpty {
            app.openChat("Ask")
        } else {
            app.select(steps)
            await app.ask(about: "Ask")
        }
        await app.ask("chatContext", ["addFile": f["file"]])
        await app.ask("chatDraft", ["text": .string(Drill.about(f))])
        app.pages.chat.focusInput()
    }
    func copyBrief(_ layer: JSON) {
        let f = layer["function"]
        guard let d = app.data, f.object != nil else { return }
        let (steps, s, name) = (steps(f), app.state, f.text("short"))
        guard let order = Drill.brief(layer, steps: steps, d, action: s.action, goals: s.goals, note: s.note) else { return }
        app.copy(
            order: order, ids: steps, label: name, tr("drillin-copied-change-order-for", ["str": name]), files: [f.text("file")])
    }
    func addToTodo(_ f: JSON) {
        let (ids, s) = (steps(f), app.state)
        if ids.isEmpty { return app.message(tr("drillin-function-isn-t-in")) }
        let note = tr(
            "drillin-function", ["str": f.text("short"), "str2": f.text("file"), "lines": Drill.lines(of: f), "note": s.note])
        let basket = Basket(ids: ids, action: s.action, goals: s.goals, note: note.trimmed)
        Coevon.go { if await app.add([basket]) { app.message(tr("drillin-added-do-list")) } }
    }
}
