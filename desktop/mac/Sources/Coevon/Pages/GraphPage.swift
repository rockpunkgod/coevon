// The map. CoevonCore lays it out, draws it and says what a click meant; this page gives it a view and carries out what was
// meant. A double click goes below the map, to the functions.

import AppKit
import CoevonCore

@MainActor final class GraphPage {
    let root = Leaves()
    let drill = DrillPage()
    private let map = Canvas()
    private let halo = Halo()
    private let graph = Graph()
    private let brush = Brush()
    private var isTicking = false
    private let began = Date()
    private lazy var hint = Delay(500) { [weak self] in self?.map.tip = self?.graph.hint }

    init() {
        map.drawing = { [weak self] _ in self?.draw() }
        map.onSize { [graph] size in graph.resize(size.width, size.height) }
        map.isFocusable = true
        map.setRole(.image)
        let over = Overlay()
        over.add(map)
        over.add(halo.root)
        root.add(over, named: "map")
        root.add(drill.root, named: "drill")
        wire()
    }
    /// Says so when the legend came out at another height: the bar above it moves along.
    private func draw() {
        let before = graph.legendHeight
        graph.draw(brush)
        if graph.legendHeight != before { later { app.chrome.raiseSelection() } }
    }

    private func wire() {
        map.onFocus { [weak self] on in
            self?.graph.look.keyboard = on
            self?.moved()
        }
        // Takes the keyboard; what a key means here is said with the window's own keys.
        map.onKey { _, _ in false }
        map.onMove { [weak self] at in
            guard let self else { return }
            let (pointer, changed) = graph.pointerMoved(Pt(at))
            show(pointer)
            if changed {
                map.tip = nil
                hint.restart()
            }
            moved()
        }
        map.onHover { [weak self] on in
            guard let self, !on else { return }
            NSCursor.arrow.set()
            graph.pointerLeft()
            moved()
        }
        map.onPress { [weak self] stage, at, held in
            self?.press(stage, Pt(at), held)
            return true
        }
        map.onMenu { [weak self] at in
            guard let self else { return false }
            map.focus()
            carryOut(graph.rightClicked(Pt(at)))
            return true
        }
        // Two fingers move the map and a pinch zooms it, as elsewhere; a wheel zooms with the command key held.
        map.onScroll { [weak self] roll in
            guard let self else { return false }
            let unit = roll.fine ? 1.0 : 16
            if roll.mods.command {
                let by = exp(roll.by.y * unit / 96 * 0.15 * (roll.fine ? 4 : 6))
                graph.zoom(by: by, at: Pt(roll.at), now, 0)
            } else {
                graph.scrolled(-roll.by.x * unit, -roll.by.y * unit)
            }
            moved()
            return true
        }
        map.onZoom { [weak self] by, at in
            self?.graph.pinched(1 + by, Pt(at))
            self?.moved()
        }
    }
    private func press(_ stage: Press, _ at: Pt, _ held: Mods) {
        var act: Graph.Act?
        switch stage {
        case .down:
            if NSApplication.shared.currentEvent?.clickCount == 2 {
                act = graph.doubleClicked(at, now)
                graph.cancelled()
            } else {
                graph.pressed(at, shift: held.shift)
            }
        case .move: show(graph.pointerMoved(at).pointer)
        case .up: act = graph.released(at, shift: held.shift, command: held.command)
        }
        moved()
        carryOut(act)
    }
    private func show(_ pointer: Graph.Pointer) {
        switch pointer {
        case .arrow: NSCursor.arrow.set()
        case .hand: NSCursor.pointingHand.set()
        case .move: NSCursor.closedHand.set()
        case .cross: NSCursor.crosshair.set()
        }
    }

    private func carryOut(_ act: Graph.Act?) {
        guard let act else { return }
        switch act {
        case .select(let ids, let focus): app.select(ids, focus: focus)
        case .click(let id, let shift, let command): app.click(id, shift: shift, adds: command)
        case .focus(let id):
            app.focus(on: id)
            app.announce(graph.spoken)
        case .clear: app.clearSelection()
        case .enter(let id): drill.enter(id)
        case .menu(let id, let at): StepMenu.open(id, on: map, at: CGPoint(at))
        case .questions(let id, let at): Self.questions(on: map, at: CGPoint(at), id)
        case .proposal(let id, let at):
            if let (p, task) = graph.proposal(id) { Self.pop(on: map, at: CGPoint(at), Runs.proposal(p, task)) }
        case .changes(let step): app.showChanges(step)
        case .details(let id):
            app.select([id])
            app.showDetails()
        }
    }
    /// What an agent asked about a step, beside its mark.
    static func questions(on place: View, at: CGPoint, _ id: String) {
        guard let d = app.data, let run = Activity.steps(d)[id], !run.questions.isEmpty else { return }
        let title = Kit.strong(tr("graph-open-questions", ["id": data(id), "title": data(d.title(id))]))
        pop(on: place, at: at, col(24, title, run.questions.map { Runs.question($0.event, $0.task) }))
    }
    private static func pop(on place: View, at: CGPoint, _ content: View) {
        let p = Popover()
        p.width = 420
        p.setChild(content)
        p.popup(in: place, at: at)
    }

    /// The map's own keys, wherever on the page the keyboard is.
    func press(_ key: Key, shift: Bool, adds: Bool) -> Bool {
        if drill.isInside { return false }
        let own: Graph.Key
        switch key {
        case .up: own = .up
        case .down: own = .down
        case .left: own = .left
        case .right: own = .right
        case .space: own = .space
        case .enter: own = .enter
        case .char("+"), .char("="): own = .zoomIn
        case .char("-"): own = .zoomOut
        case .char("0"): own = .fit
        default: return false
        }
        let act = graph.key(own, shift: shift, command: adds, now)
        moved()
        carryOut(act)
        return true
    }
    func openMenuInMiddle(_ id: String) { StepMenu.open(id, on: map, at: CGPoint(x: map.size.width / 2, y: map.size.height / 2)) }

    // MARK: Drawing

    private var now: Double { Date().timeIntervalSince(began) }
    /// Something about the picture changed: draw it, and keep drawing until everything has come to rest.
    private func moved() {
        map.redraw()
        if isTicking { return }
        isTicking = true
        every(16) { [weak self] in
            guard let self else { return false }
            isTicking = graph.tick(now)
            map.redraw()
            halo.show(graph.working)
            if App.hasStarted { app.chrome.showZoom() }
            return isTicking
        }
    }
    /// The same picture in other colours.
    func redraw() {
        brush.clear()
        moved()
    }
    func refresh() {
        drill.refresh()
        root.show(drill.isInside ? "drill" : "map")
        if app.data == nil { return }
        let picked = app.picked
        var look = graph.look
        look.sel = picked.sel
        look.focus = picked.focus
        look.trace = picked.trace
        look.traced = picked.traced
        look.matches = picked.matches
        look.highlight = picked.highlight
        look.unreviewed = Set(app.project?.mapState?.draft?.unreviewed ?? [])
        look.requirements = app.host.requirements
        look.showRequirements = app.choices.requirements
        look.running = Set((app.host.kept("running") as RunningState?)?.steps ?? [])
        look.changed = Set(app.host.workspace?.steps.keys ?? [])
        look.allEdges = app.state.allEdges
        look.motion = Kit.motion
        look.palette = palette()
        graph.look = look
        graph.sync()
        map.call(graph.spoken)
        moved()
    }
    func set(_ d: MapData, keep: Bool) {
        graph.setData(d, keepView: keep)
        moved()
    }
    func readActivity() {
        graph.readActivity()
        moved()
    }
    /// The words changed with the language.
    func relayout() {
        brush.clear()
        graph.relayout()
        moved()
    }
    func open(at id: String) {
        graph.open(at: id)
        moved()
    }
    func reveal(_ id: String) {
        map.focus()
        graph.reveal(id, now)
        moved()
    }
    var zoom: Double { graph.zoom }
    func zoom(by k: Double) {
        graph.zoom(by: k, now)
        moved()
    }
    func fit() {
        graph.fit(now)
        moved()
    }
    var legendHeight: Double { graph.legendHeight }
    func focus() {
        if drill.isInside { drill.focus() } else { map.focus() }
    }
}
private extension Pt { init(_ p: CGPoint) { self.init(Double(p.x), Double(p.y)) } }
private extension CGPoint { init(_ p: Pt) { self.init(x: p.x, y: p.y) } }
