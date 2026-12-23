import Foundation

extension Comparable {
    public func clamped(_ low: Self, _ high: Self) -> Self { min(max(self, low), high) }
}

/// What the rest of the window knows that the map shows.
public struct Look {
    public var sel: [String] = []
    public var focus: String?
    /// "down", "up" or nothing.
    public var trace = ""
    public var traced: [String: Int] = [:]
    public var matches: Set<String>?
    public var highlight: Set<String>?
    public var unreviewed = Set<String>()
    public var requirements: RequirementsState?
    public var showRequirements = true
    /// Steps an agent works on now, and steps with changes not yet committed.
    public var running = Set<String>()
    public var changed = Set<String>()
    public var allEdges = false
    public var motion = true
    /// The keyboard is on the map, so the focused item gets a ring.
    public var keyboard = false
    public var palette = Palette(dark: false, accent: Ink(0x1C71D8), accentText: Ink(0x1A5FB4))
    public init() {}
}

/// The map as the person moves around it: camera, pointer, keys, and what they lead to. It knows no window system; the window
/// hands it events and draws what it asks for.
public final class Graph {
    /// What the person asked for on the map.
    public enum Act: Equatable {
        case select(ids: [String], focus: String?)
        case click(id: String, shift: Bool, command: Bool)
        case focus(String)
        case clear
        case enter(String)
        case menu(String, Pt)
        case questions(String, Pt)
        /// A proposal, by its event's id.
        case proposal(String, Pt)
        case changes(String)
        case details(String)
    }
    public enum Key { case up, down, left, right, space, enter, zoomIn, zoomOut, fit }
    public enum Pointer { case arrow, hand, move, cross }

    struct Mark {
        let r: Box
        let act: Act
        let tip: String
        let priority: Int
    }
    struct Fading {
        var value: Double
        var target: Double
        var kind: String?
    }
    struct Proposal {
        let event: ActivityEvent
        let task: TaskActivity?
        let items: [ProposalItem]
    }
    private struct View {
        var x: Double
        var y: Double
        var z: Double
    }
    private struct Move {
        let from: View
        let to: View
        let start: Double
        let length: Double
    }
    private struct Press {
        let at: Pt
        let cam: Pt
        var moved = false
        let selecting: Bool
    }

    private(set) var data: MapData?
    public internal(set) var layout = Layout()
    public var look = Look()
    private(set) var selected = Set<String>()
    private(set) var size = Pt()
    /// The point of the map at the window's top left, and the scale.
    private(set) var cam = Pt()
    public private(set) var zoom = 1.0
    private var moving: Move?
    /// The whole map has been shown once; `autoFit` while it still is, so a new size fits it again.
    private var fitted = false
    private var autoFit = false
    /// The item last brought into view: whether zooming in was wanted, and whether the map was opened at it.
    private var shown: (id: String, zoomIn: Bool, opened: Bool)?
    private(set) var hover: String?
    private(set) var hoverRoute: Int?
    private var hoverMark: String?
    private var press: Press?
    private var boxEnd: Pt?
    private(set) var glow: [String: Double] = [:]
    private(set) var dim = 0.0
    private var last = 0.0
    private(set) var runs: [String: Activity.StepRun] = [:]
    private(set) var proposals: [Proposal] = []
    var marks: [Mark] = []
    private(set) var outlines: [String: Fading] = [:]
    private(set) var badges: [String: Fading] = [:]
    public internal(set) var legendHeight = 0.0

    static let page = 0.30, normal = 0.167, minZoom = 0.15, maxZoom = 2.5

    public init() {}

    // MARK: Data

    public func setData(_ d: MapData, keepView: Bool) {
        layout = Layout(d)
        data = d
        glow = [:]
        // Another map's marks never fade out over this one.
        outlines = [:]
        badges = [:]
        hover = nil
        hoverRoute = nil
        readActivity()
        if !keepView { shown = nil }
        if !keepView || !fitted {
            fitted = false
            place()
        }
    }
    /// The words changed, so everything measured from them is laid out again.
    public func relayout() {
        if let data { layout = Layout(data) }
    }
    /// The agents' work, or what of it is being looked at, changed.
    public func readActivity() {
        guard let data else { return }
        runs = Activity.steps(data)
        proposals = Activity.proposals(data).map { Proposal(event: $0.event, task: $0.task, items: Activity.items($0.event)) }
        sync()
    }
    /// After `look` changed.
    public func sync() {
        selected = Set(look.sel)
        let view = Activity.view
        func kind(_ m: Activity.Mark) -> String { m == .done ? "done" : m == .extra ? "extra" : "planned" }
        wish(&outlines, (view.preview ?? []).filter { layout.row($0) != nil }.map { ($0, view.marks?[$0].map(kind)) })
        let steps = look.showRequirements ? look.requirements?.steps : nil
        wish(&badges, (steps.map(Array.init) ?? []).filter { layout.row($0.key) != nil }.map { ($0.key, $0.value.state) })
    }
    private func wish(_ fades: inout [String: Fading], _ wanted: [(String, String?)]) {
        let keep = Set(wanted.map(\.0))
        for id in fades.keys where !keep.contains(id) {
            fades[id]!.target = 0
            if !look.motion { fades[id] = nil }
        }
        for (id, kind) in wanted { fades[id] = Fading(value: look.motion ? fades[id]?.value ?? 0 : 1, target: 1, kind: kind) }
    }
    private func step(_ fades: inout [String: Fading], _ dt: Double) -> Bool {
        var busy = false
        for (id, was) in fades {
            var f = was
            let far = f.target - f.value
            f.value += look.motion ? (far < 0 ? -1 : 1) * min(abs(far), dt / Self.normal) : far
            if abs(f.value - f.target) < 0.01 {
                f.value = f.target
                fades[id] = f.target > 0 ? f : nil
            } else {
                busy = true
                fades[id] = f
            }
        }
        return busy
    }

    // MARK: Camera

    public func resize(_ w: Double, _ h: Double) {
        if size == Pt(w, h) { return }
        size = Pt(w, h)
        if fitted, let shown, !selected.contains(shown.id) { self.shown = nil }
        guard data != nil, w > 0 else { return }
        if !fitted || autoFit || shown?.opened ?? false {
            place()
        } else if let shown {
            reveal(shown.id, zoomIn: shown.zoomIn, instant: true, 0)
        }
    }
    public func fit(_ now: Double) { fit(now, Self.page) }
    private func fit(_ now: Double, _ length: Double) {
        if size.x < 10 { return }
        let b = layout.bounds
        let z = min(size.x / b.w, size.y / b.h).clamped(0.55, 1)
        go(
            View(
                x: b.w * z <= size.x ? b.x + b.w / 2 - size.x / 2 / z : b.x, y: b.h * z <= size.y ? b.y + b.h / 2 - size.y / 2 / z : b.y, z: z),
            now, length)
        fitted = true
        autoFit = true
    }
    public func zoom(by k: Double, _ now: Double) { zoom(by: k, at: Pt(size.x / 2, size.y / 2), now, Self.normal) }
    public func zoom(by k: Double, at p: Pt, _ now: Double, _ length: Double) {
        let v = moving?.to ?? View(x: cam.x, y: cam.y, z: zoom)
        let to = (v.z * k).clamped(Self.minZoom, Self.maxZoom)
        go(View(x: v.x + p.x / v.z - p.x / to, y: v.y + p.y / v.z - p.y / to, z: to), now, length)
    }
    /// The map opens at an item: its place is worked out from the whole map for every window size.
    public func open(at id: String) {
        shown = (id, false, true)
        place()
    }
    private func place() {
        let item = shown
        fit(0, 0)
        if let item, size.x >= 10 { reveal(item.id, zoomIn: item.zoomIn, instant: true, 0) }
        shown = item
    }
    public func reveal(_ id: String, _ now: Double) { reveal(id, zoomIn: true, instant: false, now) }
    private func reveal(_ id: String, zoomIn: Bool, instant: Bool, _ now: Double) {
        if !fitted {
            shown = (id, zoomIn, true)
            return
        }
        guard let r = layout.rect(of: id) ?? layout.stage(id)?.r else { return }
        let z = zoomIn ? max(zoom, 0.75) : zoom
        let sx = (r.x - cam.x) * z, sy = (r.y - cam.y) * z
        // A request leaves room around the item. Opening or resizing moves the map only when the item is cut off.
        let edge = instant ? 8.0 : 40.0
        let seen = z == zoom && sx > edge && sy > edge && sx + r.w * z < size.x - edge && sy + r.h * z < size.y - edge
        if !seen { go(View(x: r.mid.x - size.x / 2 / z, y: r.mid.y - size.y / 2 / z, z: z), now, instant ? 0 : Self.page) }
        shown = (id, zoomIn, false)
    }
    private func moved() {
        autoFit = false
        shown = nil
    }
    private func go(_ to: View, _ now: Double, _ length: Double) {
        moved()
        if length <= 0 || !look.motion {
            cam = Pt(to.x, to.y)
            zoom = to.z
            moving = nil
        } else {
            moving = Move(from: View(x: cam.x, y: cam.y, z: zoom), to: to, start: now, length: length)
        }
    }
    /// Moves everything that is moving on to this time; false once all of it has come to rest.
    public func tick(_ now: Double) -> Bool {
        let dt = (now - last).clamped(0, 0.05)
        last = now
        var busy = false
        if let m = moving {
            let t = (now - m.start) / m.length, k = decelerate(t)
            if t >= 1 {
                cam = Pt(m.to.x, m.to.y)
                zoom = m.to.z
                moving = nil
            } else {
                // The scale moves in even proportions, so zooming feels steady.
                zoom = exp(log(m.from.z) + (log(m.to.z) - log(m.from.z)) * k)
                cam = Pt(m.from.x + (m.to.x - m.from.x) * k, m.from.y + (m.to.y - m.from.y) * k)
                busy = true
            }
        }
        let target = look.highlight != nil || Activity.view.preview != nil ? 1.0 : 0
        if abs(dim - target) > 0.004 {
            dim += (target - dim) * (look.motion ? min(1, dt / 0.06) : 1)
            busy = true
        } else {
            dim = target
        }
        for (id, was) in glow {
            let to = hover == id ? 1.0 : 0
            let v = was + (to - was) * (look.motion ? min(1, dt / 0.05) : 1)
            if abs(v - to) < 0.01 {
                glow[id] = to > 0 ? to : nil
            } else {
                glow[id] = v
                busy = true
            }
        }
        let a = step(&outlines, dt), b = step(&badges, dt)
        return busy || a || b
    }

    func sx(_ x: Double) -> Double { (x - cam.x) * zoom }
    func sy(_ y: Double) -> Double { (y - cam.y) * zoom }
    func s(_ p: Pt) -> Pt { Pt(sx(p.x), sy(p.y)) }
    func s(_ r: Box) -> Box { Box(sx(r.x), sy(r.y), r.w * zoom, r.h * zoom) }
    private func world(_ p: Pt) -> Pt { Pt(cam.x + p.x / zoom, cam.y + p.y / zoom) }

    // MARK: Pointer

    /// A step, a module, "stage:" and a stage, or a line, by its place in the layout.
    private func hit(_ at: Pt) -> (id: String?, route: Int?) {
        let w = world(at)
        if let s = layout.stages.first(where: { $0.r.has(w) }) {
            return (s.rows.first { $0.r.has(w) }?.id ?? (s.header.has(w) ? "stage:\(s.id)" : nil), nil)
        }
        if let m = layout.mods.first(where: { $0.r.has(w) }) { return (m.id, nil) }
        let near = 6 / zoom
        let line = layout.flow.firstIndex { r in
            [.loop, .link, .exit].contains(r.kind)
                && zip(r.pts, r.pts.dropFirst()).contains { Self.box($0, $1, least: 0).grow(near).has(w) }
        }
        return (nil, line)
    }
    private func mark(at p: Pt) -> Mark? {
        var best: Mark?
        for m in marks where m.r.has(p) && m.priority >= best?.priority ?? .min { best = m }
        return best
    }
    /// Which pointer to show, and whether what is under it changed, so a hint for it may be due.
    public func pointerMoved(_ at: Pt) -> (pointer: Pointer, changed: Bool) {
        if let p = press {
            let dx = at.x - p.at.x, dy = at.y - p.at.y
            if abs(dx) + abs(dy) > 4 { press!.moved = true }
            if !press!.moved { return (.arrow, false) }
            if p.selecting {
                boxEnd = at
                return (.cross, false)
            }
            cam = Pt(p.cam.x - dx / zoom, p.cam.y - dy / zoom)
            moving = nil
            moved()
            return (.move, false)
        }
        let mark = mark(at: at)?.tip, (id, route) = hit(at)
        let changed = mark != hoverMark || id != hover || route != hoverRoute
        if let id, glow[id] == nil { glow[id] = 0 }
        (hoverMark, hover, hoverRoute) = (mark, id, route)
        return (mark != nil || id != nil || route != nil ? .hand : .arrow, changed)
    }
    public func pointerLeft() {
        if press == nil { (hoverMark, hover, hoverRoute) = (nil, nil, nil) }
    }
    public func pressed(_ at: Pt, shift: Bool) { press = Press(at: at, cam: cam, selecting: shift && Activity.view.preview == nil) }
    public func cancelled() {
        press = nil
        boxEnd = nil
    }
    public func released(_ at: Pt, shift: Bool, command: Bool) -> Act? {
        guard let p = press else { return nil }
        cancelled()
        func add(_ ids: [String]) -> Act { .select(ids: command ? look.sel + ids : ids, focus: ids.first) }
        if p.moved {
            guard p.selecting else { return nil }
            let area = Self.box(p.at, at)
            func hits(_ r: Box) -> Bool {
                let r = s(r)
                return r.right > area.x && r.x < area.right && r.y < area.bottom && r.bottom > area.y
            }
            return add(layout.rows.filter { hits($0.r) }.map(\.id) + layout.mods.filter { hits($0.r) }.map(\.id))
        }
        if let m = mark(at: at) {
            switch m.act {
            case .questions(let id, _): return .questions(id, at)
            case .proposal(let id, _): return .proposal(id, at)
            default: return m.act
            }
        }
        guard let id = hit(at).id else { return shift || command ? nil : .clear }
        if id.hasPrefix("stage:") { return add(layout.stage(String(id.dropFirst(6)))?.rows.map(\.id) ?? []) }
        return .click(id: id, shift: shift, command: command)
    }
    private static func box(_ a: Pt, _ b: Pt, least: Double = 1) -> Box {
        Box(min(a.x, b.x), min(a.y, b.y), max(least, abs(a.x - b.x)), max(least, abs(a.y - b.y)))
    }
    var selecting: Box? {
        guard let press, let boxEnd else { return nil }
        return Self.box(press.at, boxEnd)
    }
    public func doubleClicked(_ at: Pt, _ now: Double) -> Act? {
        if mark(at: at) != nil { return nil }
        if let id = hit(at).id { return .enter(id) }
        fit(now)
        return nil
    }
    public func rightClicked(_ at: Pt) -> Act? { hit(at).id.flatMap { $0.hasPrefix("stage:") ? nil : .menu($0, at) } }
    public func scrolled(_ dx: Double, _ dy: Double) {
        moving = nil
        moved()
        cam = Pt(cam.x + dx / zoom, cam.y + dy / zoom)
    }
    /// Two fingers: the scale changes about a point.
    public func pinched(_ scale: Double, _ at: Pt) {
        let w = world(at)
        moving = nil
        moved()
        zoom = (zoom * scale).clamped(Self.minZoom, Self.maxZoom)
        cam = Pt(w.x - at.x / zoom, w.y - at.y / zoom)
    }

    // MARK: Words

    /// What is under the pointer, said in words.
    public var hint: String? {
        guard let d = data else { return nil }
        if let hoverMark { return hoverMark }
        if let r = hoverRoute.map({ layout.flow[$0] }) {
            let kind = tr(r.kind == .loop ? "legend-loop" : r.kind == .link ? "run-jump" : "graph-exit")
            return tr("graph-text", ["kind": kind, "label": r.label]) + (r.how.isEmpty ? "" : "\n" + howShown(r.how))
        }
        guard let id = hover else { return nil }
        if let n = d.step(id) { return "\(n.id) \(n.title)\n\(n.what)".trimmed + runHint(id) + boundaryHint(id) }
        if let m = d.module(id) {
            let kept = Activity.evidence(d, module: id).count
            let said = tr("graph-used-by", ["name": m.name, "kind": m.kind, "what": m.what, "count": d.users(of: id).count])
            return kept > 0 ? said + tr("graph-run-evidence-attached-see", ["evidenceCount": kept]) : said
        }
        guard id.hasPrefix("stage:"), let s = d.stage(String(id.dropFirst(6))) else { return nil }
        let lines = ["\(s.id) \(s.name)", s.where, s.states].map(\.trimmed).filter { !$0.isEmpty }
        return lines.joined(separator: "\n") + (look.unreviewed.contains(s.id) ? tr("graph-draft-worked-out-from") : "")
            + tr("graph-click-select-whole-stage")
    }
    private func runHint(_ id: String) -> String {
        guard let run = runs[id] else { return "" }
        var lines: [String] = []
        if let label = run.status.map(Activity.label), !label.isEmpty { lines.append(tr("graph-state") + label) }
        if let j = run.failed {
            let last = Dictionary(run.checks.map { ($0.key, $0.result) }) { $1 }
            let count = last.values.filter { $0 != "通过" }.count
            let said = tr(
                "graph-review", ["resultLabel": Activity.resultLabel(j.result), "checkLabel": Activity.checkLabel(j.key), "reason": j.reason])
            lines.append(count > 1 ? said + tr("graph-not-passed-in-all", ["failedCount": count]) : said)
        }
        if !run.claims.isEmpty { lines.append(tr("details-claimed-agent-says") + run.claimsLine) }
        if !run.progress.isEmpty { lines.append(tr("details-latest-progress-agent-says") + run.progress) }
        if let t = run.test { lines.append(Activity.testLabel(t) + (t == "stale" ? tr("graph-code-changed-so-old") : "")) }
        if !run.questions.isEmpty { lines.append(tr("graph-click-question-mark-answer", ["count": run.questions.count])) }
        return lines.isEmpty ? "" : "\n\n" + lines.joined(separator: "\n")
    }
    private func boundaryHint(_ id: String) -> String {
        guard let layer = data?.signals else { return "" }
        for n in layer.nodes(of: id) {
            if let c = layer.checks[n.id]?.first(where: \.hasFailed) { return "\n\n\(n.name) · \(c.basisText)\n\(c.details)" }
        }
        return ""
    }
    /// The focused item and its state, for people who cannot see the map.
    public var spoken: String {
        guard let d = data, let id = look.focus, d.has(id) else { return tr("nav-graph") }
        let said = "\(id) \(d.title(id))"
        guard look.showRequirements, let r = look.requirements, let step = r.steps[id] else { return said }
        return "\(said) · \(requirementHint(step, r))"
    }

    // MARK: Keys

    public func key(_ key: Key, shift: Bool, command: Bool, _ now: Double) -> Act? {
        let cur = look.focus ?? look.sel.first
        let next: String?
        switch key {
        case .up: next = neighbour(cur, 0, -1)
        case .down: next = neighbour(cur, 0, 1)
        case .left: next = neighbour(cur, -1, 0)
        case .right: next = neighbour(cur, 1, 0)
        case .space: return cur.map { command ? .click(id: $0, shift: false, command: true) : .select(ids: [$0], focus: $0) }
        case .enter: return cur.map(Act.enter)
        case .zoomIn, .zoomOut:
            zoom(by: key == .zoomIn ? 1.25 : 0.8, now)
            return nil
        case .fit:
            fit(now)
            return nil
        }
        guard let next else { return nil }
        reveal(next, now)
        return command && !shift ? .focus(next) : .click(id: next, shift: shift, command: false)
    }
    private func neighbour(_ id: String?, _ dx: Int, _ dy: Int) -> String? {
        let l = layout
        guard let id else { return l.stages.first?.rows.first?.id }
        if let row = l.row(id) {
            let s = l.stages[row.stage]
            if dy != 0 {
                if s.rows.indices.contains(row.index + dy) { return s.rows[row.index + dy].id }
                func at(_ band: Int) -> Layout.StageBox? { l.stages.first { $0.band == band && $0.col == s.col } }
                if dy < 0 { return at(s.band - 1)?.rows.last?.id }
                if let below = at(s.band + 1) ?? l.stages.first(where: { $0.band == s.band + 1 }) { return below.rows.first?.id }
                func key(_ m: Layout.ModuleBox) -> (Int, Int, Int) { (abs(m.dock - s.col), Int(m.r.y), Int(m.r.x)) }
                return l.mods.min { key($0) < key($1) }?.id
            }
            let side = l.stages.first { $0.band == s.band && $0.col == s.col + dx }
            return side?.rows.min { abs($0.cy - row.cy) < abs($1.cy - row.cy) }?.id
        }
        guard let m = l.module(id) else { return nil }
        let to = Pt(m.cx + Double(dx) * (Layout.modW + Layout.modGap), m.r.y + Layout.modH / 2 + Double(dy) * (Layout.modH + Layout.modGap))
        if let n = l.mods.first(where: { $0.id != m.id && $0.r.has(to) }) { return n.id }
        if dy < 0 { return l.stages.filter { $0.col == m.dock }.max { $0.band < $1.band }?.rows.last?.id }
        let ahead = l.mods.filter { dx > 0 && $0.r.x > m.r.x + 1 || dx < 0 && $0.r.x < m.r.x - 1 }
        func far(_ n: Layout.ModuleBox) -> (Int, Int) { (Int(abs(n.r.x - m.r.x)), Int(abs(n.r.y - m.r.y))) }
        return ahead.min { far($0) < far($1) }?.id
    }

    /// Where an item is in the window now.
    public func place(of id: String) -> Box? { layout.rect(of: id).map(s) }
    public func run(_ id: String) -> Activity.StepRun? { runs[id] }
    public func proposal(_ id: String) -> (event: ActivityEvent, task: TaskActivity?)? {
        proposals.first { $0.event.id == id }.map { ($0.event, $0.task) }
    }
    public var columnWidth: Double { Layout.cardW * zoom }
}
