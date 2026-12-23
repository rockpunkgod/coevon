import Foundation

/// Where everything on the map stands: stages as columns of steps, modules docked under the columns that use them, and the
/// lines between them in the gaps.
public final class Layout {
    static let cardW = 280.0, headH = 62.0, rowH = 34.0, groupH = 26.0, padB = 10.0, gap = 132.0, margin = 56.0
    static let modW = 134.0, modH = 48.0, modGap = 12.0, bandTitleH = 34.0, channelH = 56.0
    static let unlinked = 999

    public struct Row {
        public let id: String
        /// Its place in `stages`.
        let stage: Int
        public let r: Box
        let index: Int
        var cy: Double { r.y + r.h / 2 }
    }
    public struct StageBox {
        public let id: String
        public let r: Box
        public let header: Box
        let col: Int
        /// 0 the main path, 1 off it.
        let band: Int
        let slot: Int
        let parallel: Bool
        public let rows: [Row]
        let groups: [(title: String, r: Box)]
    }
    public struct ModuleBox {
        public let id: String
        public let r: Box
        let dock: Int
        let device: Bool
        let short: String
        let hub: Bool
        let via: [String]
        var cx: Double { r.x + r.w / 2 }
    }
    enum Kind { case handoff, loop, link, exit, via, uses }
    struct Route {
        var kind = Kind.handoff
        var source = ""
        var target = ""
        var label = ""
        var how = ""
        var pts: [Pt] = []
        var labelAt = Pt()
        var arrowEnd = true
        var arrowStart = false
        var dashed = false
        /// A line between docks: drawn only when one end is in focus.
        var far = false
        /// Runs between two columns: its label must fit there.
        var gutter = false
        /// An arc on a card's left edge: its label goes left of it, in this much room, never over the card.
        var beside: Double?
    }
    struct Band {
        let title: String
        let at: Pt
        var modules = false
    }

    public private(set) var stages: [StageBox] = []
    private var stageAt: [String: Int] = [:]
    private var rowAt: [String: (Int, Int)] = [:]
    public private(set) var mods: [ModuleBox] = []
    private var modAt: [String: Int] = [:]
    private(set) var flow: [Route] = []
    private(set) var uses: [Route] = []
    private(set) var bands: [Band] = []
    private(set) var docks: [(dock: Int, r: Box)] = []
    private(set) var hubs = Set<String>()
    public private(set) var bounds = Box()
    private var cols = 1
    private var mainIndex: [String: Int] = [:]

    init() {}

    static func left(_ col: Int) -> Double { margin + Double(col) * (cardW + gap) }
    private static func stageKey(_ d: MapData, _ id: String) -> String { d.stage(id) != nil ? id : d.stage(of: id)?.id ?? id }
    /// Corners only: points that repeat the one before are left out.
    private static func ortho(_ points: [Pt]) -> [Pt] {
        points.reduce(into: []) { out, p in
            if let l = out.last, abs(l.x - p.x) <= 0.1, abs(l.y - p.y) <= 0.1 { return }
            out.append(p)
        }
    }

    public static func shortName(_ m: Module) -> String {
        var name = Substring(m.name)
        for open in ["（", "("] as [Character] {
            if let k = name.firstIndex(of: open), k > name.startIndex { name = name[..<k] }
        }
        let parts = name.split(whereSeparator: \.isWhitespace)
        guard let first = parts.first else { return m.id }
        func latin(_ p: Substring) -> Bool { p.allSatisfy(\.isASCII) && p.contains { $0.isLetter || $0.isNumber } }
        if latin(first) { return String(first) }
        if let l = parts.first(where: { latin($0) && $0.contains(where: \.isNumber) }) ?? parts.first(where: latin), l.count >= 2 { return String(l) }
        var word = first
        if let tail = ["接口", "模块", "服务"].first(where: { word.hasSuffix($0) && word.count > $0.count + 1 }) { word = word.dropLast(tail.count) }
        return word.count > 5 ? word.prefix(4) + "…" : String(word)
    }

    public func row(_ id: String) -> Row? { rowAt[id].map { stages[$0.0].rows[$0.1] } }
    public func stage(_ id: String) -> StageBox? { stageAt[id].map { stages[$0] } }
    public func module(_ id: String) -> ModuleBox? { modAt[id].map { mods[$0] } }
    public var rows: [Row] { stages.flatMap(\.rows) }
    public func rect(of id: String) -> Box? { row(id)?.r ?? module(id)?.r }

    init(_ d: MapData) {
        var main = d.stages.filter(\.main), other = d.stages.filter { !$0.main }
        if main.isEmpty { (main, other) = (other, []) }
        cols = max(main.count, other.count, 1)
        for (i, s) in main.enumerated() { mainIndex[s.id] = i }
        // Only a line going back, or skipping ahead, uses the channel above the main row; one to the next stage runs forward
        // between the columns, so it never looks like a loop.
        let all = d.doc.loops.map { ($0, Kind.loop) } + d.doc.links.map { ($0, Kind.link) }
        let jumps = all.filter { Self.stageKey(d, $0.0.from) != Self.stageKey(d, $0.0.to) }
        let channel = jumps.filter { !nextStage(d, $0.0) }.count
        bands.append(Band(title: tr("layout-main-path"), at: Pt(Self.margin, Self.margin)))
        let mainTop = Self.margin + Self.bandTitleH + (channel > 0 ? 22 + Double(channel) * 16 : 0)
        var bottom = mainTop
        for (c, s) in main.enumerated() { bottom = max(bottom, place(d, s, c, 0, mainTop)) }
        // The stages off the main path are one row under one title, so a stage below a short column is not mistaken for a part
        // of the main path above it.
        if !other.isEmpty {
            let top = bottom + 64
            bands.append(Band(title: tr("layout-off-main-path"), at: Pt(Self.left(0), top)))
            for (c, s) in other.enumerated() { bottom = max(bottom, place(d, s, c, 1, top + Self.bandTitleH)) }
        }
        let modBottom = d.modules.isEmpty ? bottom : placeModules(d, bottom + 86)
        routeFlow(d, all, jumps, mainTop)
        routeUses(d)
        routeVia(modBottom)
        let right = mods.map(\.r.right).reduce(Self.left(cols - 1) + Self.cardW, max)
        bounds = Box(0, 0, right + Self.margin, max(modBottom, bottom) + Self.margin + 30)
    }

    private func nextStage(_ d: MapData, _ l: FlowRef) -> Bool {
        guard let a = mainIndex[Self.stageKey(d, l.from)], let b = mainIndex[Self.stageKey(d, l.to)] else { return false }
        return b == a + 1
    }

    private func place(_ d: MapData, _ s: Stage, _ col: Int, _ band: Int, _ top: Double) -> Double {
        let at = stages.count, x = Self.left(col)
        var y = top + Self.headH, rows: [Row] = [], groups: [(title: String, r: Box)] = [], group = ""
        for (i, n) in s.nodes.enumerated() {
            if !n.group.isEmpty, n.group != group {
                groups.append((n.group, Box(x, y, Self.cardW, Self.groupH)))
                y += Self.groupH
            }
            group = n.group
            rowAt[n.id] = (at, i)
            rows.append(Row(id: n.id, stage: at, r: Box(x, y, Self.cardW, Self.rowH), index: i))
            y += Self.rowH
        }
        let r = Box(x, top, Self.cardW, y - top + Self.padB)
        stageAt[s.id] = at
        stages.append(
            StageBox(
                id: s.id, r: r, header: Box(x, top, Self.cardW, Self.headH), col: col, band: band, slot: d.slot(s.lane), parallel: s.parallel,
                rows: rows, groups: groups))
        return r.bottom
    }

    private func placeModules(_ d: MapData, _ top: Double) -> Double {
        func users(_ m: Module) -> [MapData.User] { d.users(of: m.id) }
        let many = max(6, Double(max(1, d.nodes.count)) * 0.3)
        hubs = Set(d.modules.filter { Double(users($0).count) >= many }.map(\.id))
        // A module docks under the column whose steps use it. Data counts more than configuration, the main path more than the
        // stages off it, and a bus is pulled towards its devices and they towards it.
        var own: [String: [Double]] = [:]
        for m in d.modules {
            var w = [Double](repeating: 0, count: cols)
            for u in users(m) {
                guard let r = row(u.step) else { continue }
                let s = stages[r.stage]
                w[s.col] += (u.link.how == "配置" ? 0.2 : 1) * (s.band == 0 ? 1 : 0.25)
            }
            own[m.id] = w
        }
        var dock: [String: Int] = [:], loose: [Module] = []
        for m in d.modules {
            var w = own[m.id]!
            for dev in d.modules where dev.via.contains(m.id) {
                for (c, v) in own[dev.id]!.enumerated() { w[c] += v }
            }
            for bus in m.via.compactMap({ own[$0] }) {
                for (c, v) in bus.enumerated() { w[c] += 0.4 * v }
            }
            let most = w.max() ?? 0
            if most > 0 { dock[m.id] = w.firstIndex(of: most) } else { loose.append(m) }
        }
        // A device with no steps of its own sits with its bus, and the other way round.
        loose = loose.filter { m in
            let partner = m.via.first { dock[$0] != nil } ?? d.modules.first { $0.via.contains(m.id) && dock[$0.id] != nil }?.id
            guard let partner else { return true }
            dock[m.id] = dock[partner]
            return false
        }
        bands.append(Band(title: tr("layout-interface-modules"), at: Pt(Self.margin, top), modules: true))
        let y0 = top + Self.bandTitleH + Self.channelH, stepX = Self.modW + Self.modGap, stepY = Self.modH + Self.modGap
        var bottom = y0
        for c in 0..<cols {
            let mine = d.modules.filter { dock[$0.id] == c }
            if mine.isEmpty { continue }
            // A bus on the left with its devices down the right; plain modules two to a row.
            func order(_ m: Module) -> (Int, Int, Int) { (mine.contains { $0.via.contains(m.id) } ? 0 : 1, -users(m).count, d.rank(of: m.id)) }
            let heads = mine.filter { m in !m.via.contains { v in mine.contains { $0.id == v } } }.sorted { order($0) < order($1) }
            var slots: [(m: Module, row: Int, k: Int)] = [], row = 0, free = false
            for h in heads {
                let devs = mine.filter { m in m.via.contains(h.id) && !slots.contains { $0.m.id == m.id } }
                if devs.isEmpty, free {
                    slots.append((h, row - 1, 1))
                    free = false
                    continue
                }
                slots.append((h, row, 0))
                free = devs.isEmpty
                if free { row += 1 }
                for dev in devs {
                    slots.append((dev, row, 1))
                    row += 1
                }
            }
            for m in mine where !slots.contains(where: { $0.m.id == m.id }) {
                slots.append(free ? (m, row - 1, 1) : (m, row, 0))
                if !free { row += 1 }
                free.toggle()
            }
            let x = Self.left(c), rows = Double((slots.map(\.row).max() ?? 0) + 1)
            for s in slots {
                let at = Box(x + Double(s.k) * stepX, y0 + Double(s.row) * stepY, Self.modW, Self.modH)
                bottom = max(bottom, at.bottom)
                add(s.m, at, c)
            }
            docks.append((c, Box(x - 10, y0 - 10, Self.cardW + 20, rows * stepY - Self.modGap + 20)))
        }
        if !loose.isEmpty {
            let top = bottom + 64, x0 = Self.left(0)
            let perRow = max(2, Int((Self.left(cols - 1) + Self.cardW - x0 + Self.modGap) / stepX))
            for (i, m) in loose.enumerated() {
                let at = Box(x0 + Double(i % perRow) * stepX, top + Double(i / perRow) * stepY, Self.modW, Self.modH)
                bottom = max(bottom, at.bottom)
                add(m, at, Self.unlinked)
            }
            let n = Double(min(perRow, loose.count)), rows = Double((loose.count + perRow - 1) / perRow)
            docks.append((Self.unlinked, Box(x0 - 10, top - 10, n * stepX - Self.modGap + 20, rows * stepY - Self.modGap + 20)))
        }
        return bottom
    }
    private func add(_ m: Module, _ r: Box, _ dock: Int) {
        modAt[m.id] = mods.count
        mods.append(
            ModuleBox(id: m.id, r: r, dock: dock, device: !m.via.isEmpty, short: Self.shortName(m), hub: hubs.contains(m.id), via: m.via))
    }

    private func routeFlow(_ d: MapData, _ all: [(FlowRef, Kind)], _ jumps: [(FlowRef, Kind)], _ mainTop: Double) {
        let mains = stages.filter { $0.band == 0 }.sorted { $0.col < $1.col }
        for (a, b) in zip(mains, mains.dropFirst()) {
            let y = a.header.y + 24
            flow.append(
                Route(
                    source: a.id, target: b.id, label: d.stage(a.id)?.handoff ?? "", pts: Self.ortho([Pt(a.r.right, y), Pt(b.r.x, y)]),
                    labelAt: Pt((a.r.right + b.r.x) / 2, y + 10)))
        }
        // Inside one stage: an arc down the left edge of the card.
        for (l, kind) in all {
            let key = Self.stageKey(d, l.from)
            guard key == Self.stageKey(d, l.to), let s = stage(key), !s.rows.isEmpty else { continue }
            let from = row(l.from) ?? s.rows[s.rows.count - 1], to = row(l.to) ?? s.rows[0], x = s.r.x - 16
            flow.append(
                Route(
                    kind: kind, source: from.id, target: to.id, label: l.label,
                    pts: Self.ortho([Pt(s.r.x, from.cy), Pt(x, from.cy), Pt(x, to.cy), Pt(s.r.x, to.cy)]),
                    labelAt: Pt(x - 6, (from.cy + to.cy) / 2), dashed: true, beside: (s.col == 0 ? Self.margin : Self.gap) - 24))
        }
        // Into the next stage: from the end of one to the start of the next is the handoff itself, so it only names it; any
        // other pair gets a line between the columns.
        var forward = 0
        for (l, kind) in jumps where nextStage(d, l) {
            guard let a = stage(Self.stageKey(d, l.from)), let b = stage(Self.stageKey(d, l.to)) else { continue }
            let from = row(l.from), to = row(l.to)
            let ends = from.map { a.parallel || $0.index + 1 == a.rows.count } ?? true
            let starts = to.map { b.parallel || $0.index == 0 } ?? true
            if ends, starts, let h = flow.firstIndex(where: { $0.kind == .handoff && $0.source == a.id && $0.target == b.id }) {
                if !l.label.isEmpty, flow[h].label != l.label {
                    flow[h].label = flow[h].label.isEmpty ? l.label : "\(flow[h].label) · \(l.label)"
                }
                continue
            }
            let sy = from?.cy ?? a.header.y + 24, ty = to?.cy ?? b.header.y + 24
            let gx = a.r.right + Self.gap * 0.62 + Double(forward % 3) * 8
            forward += 1
            flow.append(
                Route(
                    kind: kind, source: from?.id ?? a.id, target: (to ?? b.rows.first)?.id ?? b.id, label: l.label,
                    pts: Self.ortho([Pt(a.r.right, sy), Pt(gx, sy), Pt(gx, ty), Pt(b.r.x, ty)]),
                    labelAt: Pt((a.r.right + b.r.x) / 2, (sy + ty) / 2), dashed: true, gutter: true))
        }
        // Back, ahead of the next stage, or across the bands: up beside the source, along above the main row, down into the
        // target.
        for (track, (l, kind)) in jumps.filter({ !nextStage(d, $0.0) }).enumerated() {
            guard let a = stage(Self.stageKey(d, l.from)), let b = stage(Self.stageKey(d, l.to)) else { continue }
            let from = row(l.from) ?? a.rows.last, to = row(l.to)
            let sy = from?.cy ?? a.header.y + 24, cy = mainTop - 14 - Double(track) * 16
            let sx = a.r.right + 6, tx = (to?.r.x ?? b.r.x) + 30
            let ty = to.flatMap { $0.index > 0 && b.band != 1 ? $0.r.y : nil } ?? b.r.y
            flow.append(
                Route(
                    kind: kind, source: from?.id ?? a.id, target: (to ?? b.rows.first)?.id ?? b.id, label: l.label,
                    pts: Self.ortho([Pt(a.r.right, sy), Pt(sx, sy), Pt(sx, cy), Pt(tx, cy), Pt(tx, ty)]), labelAt: Pt((sx + tx) / 2, cy),
                    dashed: true))
        }
        // Ways out: a short stub below the stage.
        var k = 0
        for e in d.doc.exits {
            guard let s = stage(Self.stageKey(d, e.from)) else { continue }
            let x = s.r.right - 46 - Double(k % 2) * 70
            k += 1
            flow.append(
                Route(
                    kind: .exit, source: row(e.from)?.id ?? s.id, label: e.label, how: e.note,
                    pts: Self.ortho([Pt(x, s.r.bottom), Pt(x, s.r.bottom + 26)]), labelAt: Pt(x, s.r.bottom + 38)))
        }
    }

    private func routeUses(_ d: MapData) {
        let docksTop = mods.map(\.r.y).min() ?? .greatestFiniteMagnitude
        // One lane per module beside each column, and one above the docks.
        var channel: [String: Int] = [:]
        for (i, m) in mods.sorted(by: { ($0.dock, $0.r.x, $0.r.y) < ($1.dock, $1.r.x, $1.r.y) }).enumerated() { channel[m.id] = i % 7 }
        struct Trunk: Hashable {
            let col: Int
            let band: Int
            let id: String
        }
        var trunks: [Trunk: Int] = [:], arrivals: [String: Int] = [:]
        let links = d.doc.resolved.links.enumerated().sorted { (d.rank(of: $0.element.key), $0.offset) < (d.rank(of: $1.element.key), $1.offset) }
        for (_, (step, mods)) in links {
            guard let row = row(step) else { continue }
            let s = stages[row.stage]
            for (_, (id, info)) in mods.enumerated().sorted(by: { (channel[$0.element.key] ?? 0, $0.offset) < (channel[$1.element.key] ?? 0, $1.offset) }) {
                guard let m = module(id) else { continue }
                let trunk = Trunk(col: s.col, band: s.band, id: id)
                let slot = trunks[trunk] ?? trunks.keys.filter { $0.col == s.col }.count
                trunks[trunk] = slot
                let gx = s.r.right + 16 + Double(slot % 9) * 7, cy = docksTop - 18 - Double(channel[id]!) * 5
                let nth = arrivals[id, default: 0]
                arrivals[id] = nth + 1
                var pts = [Pt(row.r.right, row.cy), Pt(gx, row.cy), Pt(gx, cy)]
                let down: Double
                if m.r.y - docksTop < 1 || m.dock == Self.unlinked {
                    // The first row of a dock: straight down into the top of the box.
                    down = m.cx + Double(nth % 5 - 2) * 6
                    pts += [Pt(down, cy), Pt(down, m.r.y)]
                } else {
                    // Deeper rows: down between the dock's two columns, then into the side.
                    down = Self.left(m.dock) + Self.modW + Self.modGap / 2 + Double(nth % 3 - 1) * 2
                    let y = m.r.y + Self.modH / 2 + Double(nth % 3 - 1) * 5
                    pts += [Pt(down, cy), Pt(down, y), Pt(m.r.x < down ? m.r.right : m.r.x, y)]
                }
                let into = inbound(info.how)
                uses.append(
                    Route(
                        kind: .uses, source: step, target: id, label: howShown(info.how), how: info.how, pts: Self.ortho(pts),
                        labelAt: Pt(down, cy), arrowEnd: !into, arrowStart: into))
            }
        }
    }

    private func routeVia(_ modBottom: Double) {
        var lane = 0
        for m in mods {
            for bus in m.via {
                guard let b = module(bus) else { continue }
                var y = m.r.y + Self.modH / 2
                let pts: [Pt], at: Pt
                if m.dock == b.dock, abs(m.r.y - b.r.y) < 1 {
                    let (from, to) = m.r.x > b.r.x ? (m.r.x, b.r.right) : (m.r.right, b.r.x)
                    pts = [Pt(from, y), Pt(to, y)]
                    at = Pt((from + to) / 2, y)
                } else if m.dock == b.dock, m.r.y > b.r.y {
                    pts = [Pt(m.r.x, y), Pt(b.cx, y), Pt(b.cx, b.r.bottom)]
                    at = Pt(b.cx, y)
                } else {
                    y = modBottom + 16 + Double(lane % 4) * 7
                    lane += 1
                    pts = [Pt(m.cx, m.r.bottom), Pt(m.cx, y), Pt(b.cx, y), Pt(b.cx, b.r.bottom)]
                    at = Pt((m.cx + b.cx) / 2, y)
                }
                flow.append(
                    Route(kind: .via, source: m.id, target: bus, label: tr("details-via"), pts: Self.ortho(pts), labelAt: at, dashed: true, far: m.dock != b.dock))
            }
        }
    }
}
