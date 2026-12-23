import Foundation

// Draws the map: cards of steps, modules, the lines between them, and the agents' work on top.

private let minText = 12.0, minId = 11.0

/// How a label's box is drawn.
private struct Tag {
    var fg: Ink
    var bg: Ink
    var stroke: Ink
    var size: Double
    var wrap = false
    var most = 140.0
    /// The box hangs below the point instead of standing around it.
    var hang = false
    func with(fg: Ink? = nil, stroke: Ink? = nil, wrap: Double? = nil, most: Double? = nil, hang: Bool = false) -> Tag {
        var t = self
        t.fg = fg ?? t.fg
        t.stroke = stroke ?? t.stroke
        t.most = wrap ?? most ?? t.most
        t.wrap = wrap != nil || t.wrap
        t.hang = hang || t.hang
        return t
    }
}

@discardableResult
private func tag(_ p: Painter, _ words: String, _ at: Pt, _ t: Tag) -> Box {
    if words.isEmpty { return Box() }
    var type = Type(t.size, center: true)
    let full = p.width(words, type), wraps = t.wrap && full > t.most
    var w = min(full, t.most), h = t.size * 1.45 + 6
    if wraps {
        let size = p.wrapped(words, type, t.most)
        w = min(size.w, t.most)
        h = min(size.h, t.size * 1.4 * 5) + 7
    }
    let r = Box(at.x - w / 2 - 7, t.hang ? at.y : at.y - h / 2, w + 14, h), radius = h > 24 ? 7 : h / 2
    p.fillRound(r, radius, t.bg)
    p.strokeRound(r, radius, t.stroke, 1, dash: false)
    type.wrap = wraps
    p.text(words, Box(r.x + 7, r.y + 2, r.w - 13, r.h - 4), t.fg, type)
    return r
}

public func stateIcon(_ kind: String) -> Icon {
    switch kind {
    case "reading": .reading
    case "modified": .modified
    case "pending": .pending
    case "returned": .returned
    case "failed", "red": .failed
    case "undetermined": .undetermined
    case "green": .passed
    case "stale": .expired
    default: .question
    }
}
/// A module's picture, from the words the map uses for its kind.
public func moduleIcon(_ m: Module) -> Icon {
    let k = "\(m.kind) \(m.group)"
    let known: [([String], Icon)] = [
        (["邮件"], .mail), (["数据"], .data), (["窗口", "桌面"], .window), (["网页", "对外"], .web), (["API", "服务"], .service), (["电机"], .motor),
        (["遥控"], .remote), (["惯性", "IMU"], .rotate), (["上位机", "视觉"], .camera), (["时钟", "时基", "定时"], .clock),
        (["RTOS", "中间件"], .data), (["看门狗", "中断", "系统"], .gear), (["板外"], .remote),
    ]
    return known.first { $0.0.contains { k.contains($0) } }?.1 ?? .link
}
/// A requirement's state: its word, its picture and its tone.
public func requirementLook(_ state: String) -> (label: String, icon: Icon, tone: String) {
    switch state {
    case "failed": (tr("graph-not-passed"), .failed, "failed")
    case "waiting": (tr("graph-waiting-for-you"), .person, "stale")
    case "working": (tr("tasks-in-progress"), .play, "reading")
    case "open": (tr("graph-not-dispatched-yet"), .document, "")
    case "stopped": (tr("graph-not-finished"), .stop, "")
    case "reverted": (tr("graph-reverted"), .returned, "")
    case "done": (tr("run-done"), .passed, "green")
    default: (tr("graph-state-unknown"), .unknown, "")
    }
}
public func requirementHint(_ mark: RequirementStep, _ all: RequirementsState?) -> String {
    var lines = [tr("graph-requirement", ["goal": mark.goal]), mark.text]
    if let s = all?.items.first(where: { $0.id == mark.requirement })?.status {
        let version = tr("graph-version-2", ["version": s.version])
        var more = mark.text.contains(version) ? [] : [version]
        if let passed = s.passed, s.total > 0 { more.append(tr("details-item-by-item-review", ["passed": passed, "total": s.total])) }
        if !more.isEmpty { lines.append(more.joined(separator: " · ")) }
    }
    if mark.more > 0 { lines.append(tr("graph-step-also-part", ["more": mark.more])) }
    return lines.joined(separator: "\n")
}

/// Who claimed the step and how far they say it got.
private func said(_ run: Activity.StepRun) -> [String] {
    var out = run.claims.isEmpty ? [] : [tr("details-claimed-agent-says") + run.claimsLine]
    let progress = run.progress
    if !progress.isEmpty { out.append(tr(run.claims.isEmpty ? "graph-progress-agent-says" : "graph-progress") + progress) }
    return out
}

private func proposalHint(_ e: ActivityEvent, _ task: TaskActivity?, _ i: ProposalItem, _ issues: Int) -> String {
    var head = tr("graph-map-difference-proposal-waiting", ["name": e.data.text("proposal")])
    if e.version > 0 { head += tr("graph-version", ["ver": e.version]) }
    if let task { head += tr("panels-task", ["of": taskName(task.id)]) }
    if Activity.view.drafts[e.id] != nil { head += tr("graph-with-unapproved-edits") }
    var lines = [head, tr("panels-text-2", ["key": i.key, "describe": i.summary])]
    if !i.detail.isEmpty { lines.append(i.detail) }
    lines.append(tr("graph-submitted-by", ["who": e.selfReport ? tr("panels-agent-says", ["agent": e.agent]) : e.agent]))
    lines.append(issues > 0 ? tr("graph-fix-before-can-be", ["issues": issues]) : tr("graph-click-edit-approve-or"))
    return lines.joined(separator: "\n")
}

private func arrow(_ p: Painter, _ from: Pt, _ tip: Pt, _ c: Ink, _ size: Double) {
    let dx = tip.x - from.x, dy = tip.y - from.y, len = hypot(dx, dy)
    if len < 0.1 { return }
    let ux = dx / len * size, uy = dy / len * size, back = Pt(tip.x - ux * 1.35, tip.y - uy * 1.35)
    p.polygon([tip, Pt(back.x - uy * 0.75, back.y + ux * 0.75), Pt(back.x + uy * 0.75, back.y - ux * 0.75)], c)
}

/// What is bright in this picture, worked out once.
private struct Frame {
    let d: MapData
    let preview: Set<String>?
    let bright: Set<String>?
    let focus: Set<String>
    /// Said under a focused step: who works on it and how far it got.
    var callouts: [(Box, String)] = []
    var marks: [Graph.Mark] = []
}

extension Graph {
    private var pal: Palette { look.palette }
    private func dim(_ f: Frame, _ id: String) -> Double {
        f.bright?.contains(id) ?? true || f.preview == nil && selected.contains(id) ? 1 : 1 - 0.68 * dim
    }
    private func dim(_ f: Frame, stage s: Layout.StageBox) -> Double { s.rows.map { dim(f, $0.id) }.max() ?? 1 }
    private func seen(_ r: Box) -> Bool {
        let r = s(r)
        return r.right > -40 && r.bottom > -40 && r.x < size.x + 40 && r.y < size.y + 40
    }
    private func chip(_ size: Double) -> Tag { Tag(fg: pal.text2, bg: pal.cardRaised, stroke: pal.cardStroke, size: size) }
    private var bandSize: Double { (14 * zoom).clamped(12, 16) }
    private func hop(_ n: Int) -> String { (look.trace == "up" ? "↑" : "↓") + String(n) }

    public func draw(_ p: Painter) {
        marks = []
        guard let d = data else { return }
        let z = zoom, preview = Activity.view.preview
        var focus = selected
        if let hover, !hover.hasPrefix("stage:") { focus.insert(hover) }
        var f = Frame(d: d, preview: preview, bright: preview ?? look.highlight, focus: focus)

        // The paper's dots spread out instead of crowding when zoomed far out.
        var scale = z
        while scale < 0.75 { scale *= 2 }
        let step = 24 * scale
        func turn(_ v: Double) -> Double { v - (v / step).rounded(.down) * step }
        p.dots(
            Box(0, 0, size.x, size.y), from: Pt(turn(-cam.x * z), turn(-cam.y * z)), step: step, radius: 1.1 * scale,
            pal.text3.fade(pal.dark ? 0.30 : 0.34))

        for (dock, at) in layout.docks where seen(at) {
            let r = s(at)
            p.strokeRound(r, 8, pal.divider, 1, dash: true)
            if dock == Layout.unlinked {
                p.text(tr("layout-used-by-no-step"), Box(r.x + 2, r.y - 22, r.w, 18), pal.text3, Type((12 * z).clamped(11, 12.5)))
            }
        }

        // The flow between stages runs under the cards.
        for (i, r) in layout.flow.enumerated() where r.kind != .via {
            let lit = focus.contains(r.source) || focus.contains(r.target) || hoverRoute == i
            var dim = min(dim(f, r.source), r.target.isEmpty ? 1 : dim(f, r.target))
            let thick = lit ? 2 : 1.4
            let (color, width): (Ink, Double) =
                switch r.kind {
                case .handoff: (pal.lineStrong, 2.2)
                case .loop: (pal.loop, thick)
                case .link: (pal.link, thick)
                default: (pal.exit, 1.4)
                }
            if r.kind == .handoff, let a = layout.stage(r.source), let b = layout.stage(r.target) { dim = max(self.dim(f, stage: a), self.dim(f, stage: b)) }
            route(p, r, color.fade(dim), width * (z + 0.25).clamped(0.7, 1.2), dash: r.dashed)
        }

        // Interface lines only for what is in focus, unless all of them are asked for.
        let tracing = preview == nil && !look.trace.isEmpty && look.highlight != nil
        for r in layout.uses {
            func both(_ set: Set<String>?) -> Bool { set.map { $0.contains(r.source) && $0.contains(r.target) } ?? false }
            var lit = both(preview) || focus.contains(r.source) || focus.contains(r.target)
            if !lit, tracing, both(f.bright) {
                lit = selected.contains(r.source) || selected.contains(r.target) || look.traced[r.source] != nil && look.traced[r.target] != nil
            }
            if lit {
                route(p, r, pal.how(r.how), 1.8, dash: r.how == "配置")
            } else if look.allEdges {
                route(p, r, pal.line.fade(0.55 * min(dim(f, r.source), dim(f, r.target))), 1, dash: r.how == "配置")
            }
        }

        for b in layout.bands {
            let at = s(b.at), title = Type(bandSize, 600), h = bandSize * 1.6
            p.fillRound(Box(at.x - 2, at.y, p.width(b.title, title) + 4, h), 3, pal.card.alpha(pal.dark ? 200 : 255))
            p.text(b.title, Box(at.x, at.y, 400, h), pal.text2, title)
        }
        for s in layout.stages where seen(s.r) { stage(p, s, &f) }
        for m in layout.mods where seen(m.r) { module(p, m, f) }
        for r in layout.flow where r.kind == .via {
            let lit = focus.contains(r.source) || focus.contains(r.target)
            if lit || !r.far || look.allEdges {
                route(p, r, (lit ? pal.lineStrong : pal.line).fade(min(dim(f, r.source), dim(f, r.target))), lit ? 1.6 : 1.1, dash: true)
            }
        }

        proposals(p, &f)
        if preview == nil, let signals = d.signals { self.signals(p, signals) }
        if let b = selecting {
            p.fillRound(b, 0, pal.accentText.alpha(38))
            p.strokeRound(b, 0, pal.accentText, 1.5, dash: false)
        }
        for (row, words) in f.callouts {
            tag(p, words, Pt(row.mid.x, row.bottom + 3), chip((11 * z).clamped(minId, 12)).with(fg: pal.text1, wrap: max(160, row.w - 16), hang: true))
        }
        labels(p, f)
        if look.keyboard, let r = look.focus.flatMap(layout.rect(of:)) { p.strokeRound(s(r).grow(3), 7, pal.focus, 2, dash: false) }
        legendHeight = legend(p)
        marks = f.marks
    }

    /// Where the breathing rings go: the steps an agent works on now.
    public var working: [Box] { look.running.compactMap(layout.row).filter { seen($0.r) }.map { s($0.r).grow(3.5) } }

    private func route(_ p: Painter, _ r: Layout.Route, _ color: Ink, _ width: Double, dash: Bool) {
        if r.pts.count < 2 { return }
        let pts = r.pts.map(s)
        // Room for the line's width, its corners and its arrowheads.
        let edge = 40.0
        if pts.allSatisfy({ $0.x < -edge }) || pts.allSatisfy({ $0.y < -edge }) || pts.allSatisfy({ $0.x > size.x + edge })
            || pts.allSatisfy({ $0.y > size.y + edge })
        {
            return
        }
        p.path(pts, 9 * min(1, zoom + 0.2), color, width, dash: dash)
        if r.arrowEnd { arrow(p, pts[pts.count - 2], pts[pts.count - 1], color, 4.5 + width) }
        if r.arrowStart { arrow(p, pts[1], pts[0], color, 4.5 + width) }
    }

    // MARK: Labels

    private func labels(_ p: Painter, _ f: Frame) {
        let z = zoom
        // Labels under a card stack downwards, so two lines in focus at one card never cover each other.
        var under: [Int: Double] = [:]
        for (i, r) in layout.flow.enumerated() where !r.label.isEmpty {
            let lit = f.focus.contains(r.source) || f.focus.contains(r.target) || hoverRoute == i
            let at = s(r.labelAt), size = (11.5 * z).clamped(minId, 12.5)
            switch r.kind {
            case .handoff:
                let gap = Layout.gap * z - 18
                if gap >= 44 || lit { tag(p, r.label, at, chip((11 * z).clamped(minId, 12)).with(wrap: max(44, min(gap, 150)), hang: true)) }
            case .exit where z > 0.4: tag(p, r.label, at, chip(size).with(fg: pal.exit, stroke: pal.exit.fade(0.5)))
            case .loop where lit || z > 0.6, .link where lit || z > 0.6:
                let words = r.kind == .loop ? "↺ \(r.label)" : r.label, fg = r.kind == .loop ? pal.loop : pal.link
                var t = chip(size).with(fg: fg, stroke: fg.fade(0.5))
                t.wrap = lit
                if let room = r.beside {
                    let w = p.width(words, Type(size)) + 14
                    if w <= room * z {
                        tag(p, words, Pt(at.x - w / 2, at.y), t)
                    } else if lit, let row = layout.row(r.source) {
                        let card = s(layout.stages[row.stage].r), most = max(60, card.w - 14), top = under[row.stage] ?? card.bottom + 6
                        let drawn = tag(p, words, Pt(card.x + min(w - 14, most) / 2 + 7, top), t.with(wrap: most, hang: true))
                        under[row.stage] = drawn.bottom + 4
                    }
                } else {
                    tag(p, words, at, t.with(most: r.gutter ? max(40, Layout.gap * z - 30) : lit ? 300 : 140))
                }
            case .via where lit && z > 0.5: tag(p, r.label, at, chip((10.5 * z).clamped(minId, 11.5)))
            default: break
            }
        }
        if z < 0.5 || f.focus.count > 3 { return }
        // A label on a line into the docks stays below the band's title and above the module it reaches.
        let size = (10.5 * z).clamped(minId, 11.5), half = (size * 1.45 + 6) / 2
        let floor = layout.bands.first(where: \.modules).map { sy($0.at.y) + bandSize * 1.6 + half + 2 } ?? -.greatestFiniteMagnitude
        for r in layout.uses {
            let at: Pt
            if f.focus.contains(r.target) {
                let q = s(r.pts[0])
                at = Pt(q.x + 13 * z + 6, q.y - 9)
            } else if f.focus.contains(r.source) {
                let y = max(floor, sy(r.labelAt.y) - 9)
                if let m = layout.module(r.target), y > sy(m.r.y) - half - 2 { continue }
                at = Pt(sx(r.labelAt.x), y)
            } else {
                continue
            }
            let c = pal.how(r.how)
            tag(p, howShown(r.how), at, chip(size).with(fg: c, stroke: c.fade(0.5)))
        }
    }

    // MARK: Cards

    private func stage(_ p: Painter, _ s: Layout.StageBox, _ f: inout Frame) {
        let z = zoom, r = self.s(s.r), dim = dim(f, stage: s), lane = pal.lane(s.slot), radius = (8 * z).clamped(4, 8)
        p.fillRound(r, radius, pal.card.fade(max(0.55, dim)))
        p.strokeRound(r, radius, pal.cardStroke.fade(dim), 1, dash: false)
        let head = self.s(s.header)
        if hover == "stage:\(s.id)" { p.fillRound(head.grow(-3), 5, pal.subtleHover) }
        p.fillRound(Box(head.x + 6 * z, head.y + 13 * z, max(3, 3.5 * z), 34 * z), 2, lane.fade(dim))
        guard let stage = f.d.stage(s.id) else { return }
        let size = (15 * z).clamped(12, 17), sub = Type((11.5 * z).clamped(minId, 12.5)), subH = (11.5 * z).clamped(minId, 12.5) * 1.4
        let line = size * 1.45
        // A header too short for the name's line leaves it out; the rest is drawn as usual.
        if head.h >= line {
            let two = head.h >= line + subH + 10
            let top = head.y + (two ? max(6, (head.h - line - subH) / 2 - 1) : (head.h - line) / 2)
            let chipSize = max(minId, size * 0.82), chipH = max(size * 1.3, chipSize * 1.4)
            let words = p.width(s.id, Type(chipSize, 700)) + 10
            let chip = Box(head.x + 18 * z, top + (line - chipH) / 2, max(size * 1.7, chipSize * 2.1, words), chipH)
            p.fillRound(chip, 4, pal.laneSoft(s.slot).fade(dim))
            p.text(s.id, chip, lane.fade(dim), Type(chipSize, 700, center: true))
            let x = chip.right + 8
            p.text(stage.name, Box(x, top, max(10, head.right - x - 8), line), pal.text1.fade(dim), Type(size, 600))
            if two {
                var more = tr("graph-text-2", ["laneLabel": CoevonCore.data(f.d.laneName(f.d.lane(stage.lane))), "count": s.rows.count])
                if s.parallel { more += tr("graph-parallel") }
                if !stage.tag.isEmpty { more += " · \(stage.tag)" }
                if look.unreviewed.contains(s.id) { more += tr("graph-draft-not-reviewed-yet") }
                p.text(more, Box(head.x + 18 * z, top + line, head.w - 26 * z, subH), pal.text3.fade(dim), sub)
            }
        }
        p.path([Pt(head.x + 1, head.bottom), Pt(head.right - 1, head.bottom)], 0, pal.divider.fade(dim), 1, dash: false)
        for (words, at) in s.groups {
            let g = self.s(at)
            if g.h >= minId * 1.3 {
                p.text(
                    words, Box(g.x + 36 * z, g.y + 2, g.w - 44 * z, g.h - 2), pal.text3.fade(dim), Type((11.5 * z).clamped(minId, 12), 600))
            }
        }
        let rail = r.x + 22 * z
        if s.rows.count > 1 {
            let a = sy(s.rows[0].cy), b = sy(s.rows[s.rows.count - 1].cy)
            if s.parallel {
                for x in [rail - 3 * z, rail + 3 * z] { p.path([Pt(x, a), Pt(x, b)], 0, pal.divider.fade(dim), 1.2, dash: false) }
            } else {
                p.path([Pt(rail, a), Pt(rail, b)], 0, pal.divider.mix(lane, 0.45).fade(dim), max(1.5, 2 * z), dash: false)
            }
        }
        for row in s.rows { self.row(p, row, lane, rail, &f) }
    }

    private func row(_ p: Painter, _ row: Layout.Row, _ lane: Ink, _ rail: Double, _ f: inout Frame) {
        let z = zoom, d = f.d, id = row.id
        guard let n = d.step(id) else { return }
        let dim = dim(f, id), r = s(row.r)
        let inner = Box(r.x + 4, r.y + 1.5, r.w - 8, max(1, r.h - 3)), radius = (5 * z).clamped(3, 5)
        let selected = selected.contains(id), hops = look.traced[id], run = runs[id], state = run?.kind
        let tone = state.map(pal.tone) ?? pal.accent
        if state != nil { p.fillRound(inner, radius, tone.alpha(pal.dark ? 0x38 : 0x26).fade(dim)) }
        let fill: Ink? =
            selected
            ? pal.accentSoft
            : f.preview?.contains(id) ?? false
                ? pal.accentFaint.fade(1.8) : hops != nil ? pal.accentFaint.fade(1.4) : look.matches?.contains(id) ?? false ? pal.accentFaint : nil
        if let fill { p.fillRound(inner, radius, fill) }
        if let g = glow[id], g > 0 { p.fillRound(inner, radius, pal.subtleHover.fade(g * 1.6)) }
        if let state { p.strokeRound(inner, radius, tone.fade(dim), ["failed", "undetermined", "returned"].contains(state) ? 2 : 1.2, dash: false) }
        if let o = outlines[id] {
            // Changed outside the plan is a heavy solid line, changed as planned a solid one, planned but untouched dashed.
            let (c, w, dash) = markLine(o.kind)
            p.strokeRound(Box(inner.x - 2, inner.y - 1, inner.w + 4, inner.h + 2), radius, c.fade(o.value), w, dash: dash)
        }
        if selected { p.fillRound(Box(inner.x, inner.y + inner.h * 0.25, 3, inner.h * 0.5), 1.5, pal.accent) }
        let live = run.map(said) ?? []
        if !live.isEmpty, selected || hover == id { f.callouts.append((r, live.joined(separator: "\n"))) }
        let cy = r.mid.y, dot = (4.2 * z).clamped(2.2, 5)
        p.fillCircle(Pt(rail, cy), dot + 1.6, pal.card)
        p.fillCircle(Pt(rail, cy), dot, (selected || hops != nil ? pal.accent : lane).fade(dim))
        if d.recent.contains(id) { p.strokeCircle(Pt(rail, cy), dot + 3, pal.ok.fade(dim), 1.3) }
        if r.h < 9 { return }
        let size = (13 * z).clamped(minText, 14), small = r.h < size * 1.25
        let idType = Type((11.5 * z).clamped(minId, 12.5), 600), x = rail + 13 * z, idWidth = p.width(id, idType)
        if r.h >= idType.size * 1.15 {
            p.text(id, Box(x, r.y, idWidth + 2, r.h), (selected ? pal.accentText : pal.text2).fade(dim), idType)
        }
        let tx = x + max(36 * z, idWidth + 7), title = Type(size, selected ? 600 : 400)
        // The name is sized first: a long one keeps at least four ideographs' worth of room.
        let edge = r.right - 8, titleEnd = tx + (small ? 0 : min(4 * size, p.width(n.title, title) + 3)) + 6
        let room = max(0, edge - titleEnd)
        var runMarks = 0
        if let run {
            runMarks = [state != nil, !run.questions.isEmpty, !small && run.test != nil, !small && !live.isEmpty].filter { $0 }.count
        }
        let badge = badges[id]?.kind != nil, count = runMarks + (badge ? 1 : 0)
        let dotRoom = look.changed.contains(id) ? 2 * (3.4 * z).clamped(2.4, 3.6) + 4 : 0
        let hopWords = small ? nil : hops.map(hop), hopType = Type(minId, 600, center: true)
        let hopWidth = hopWords.map { p.width($0, hopType) + 10 } ?? 0, hopRoom = hopWords == nil ? 0 : hopWidth + 6
        let tail = dotRoom + hopRoom, normal = small ? (11 * z).clamped(8, 12) : 18
        let h = min(normal, max(8, (room - tail) / Double(max(1, count)) - 4))
        // Once every small mark fits, their words share what is left. Otherwise the run's marks come first.
        let fits = room + 0.5 >= Double(count) * (h + 4) + tail, kept = fits ? tail : 0
        var right = edge
        if let run {
            right = marks(
                p, id, run, cy, right, titleEnd + kept + (badge && fits ? h + 4 : 0), dim, small, h, runMarks, live: !live.isEmpty, &f.marks)
        }
        right = requirementMark(p, id, cy, right, titleEnd + kept, dim, small, h, &f.marks)
        right = changedMark(p, id, cy, right, titleEnd + (fits ? hopRoom : 0), dim, small, &f.marks)
        if small { return }
        if let hopWords, right - hopWidth >= tx {
            let b = Box(right - hopWidth, cy - 9, hopWidth, 18)
            p.fillRound(b, 9, pal.accent)
            p.text(hopWords, b, pal.onAccent, hopType)
            right -= hopRoom
        }
        if z >= 0.62 {
            func order(_ how: String) -> Int { howRank(how) }
            let links = d.links(of: id).filter { !layout.hubs.contains($0.key) }.enumerated()
                .sorted { (order($0.element.value.how), $0.offset) < (order($1.element.value.how), $1.offset) }.map(\.element)
            let type = Type((10.5 * z).clamped(minId, 11.5)), least = max(titleEnd, tx + 60)
            var shown = 0
            for (id, info) in links {
                guard let m = layout.module(id) else { continue }
                if shown == 2, links.count > 3 {
                    let more = "+\(links.count - 2)", w = p.width(more, type) + 8
                    if right - w >= least {
                        p.text(more, Box(right - w, r.y, w, r.h), pal.text3.fade(dim), Type(type.size, center: true))
                        right -= w + 3
                    }
                    break
                }
                let w = p.width(m.short, type) + 16
                if right - w < least { break }
                let k = min(1, z + 0.1), b = Box(right - w, cy - 9 * k, w, 18 * k), c = pal.how(info.how)
                p.fillRound(b, 4, pal.subtle.fade(dim * 2))
                p.strokeRound(b, 4, c.fade(0.55 * dim), 1, dash: info.how == "配置")
                p.fillCircle(Pt(b.x + 6, cy), 2.4, c.fade(dim))
                p.text(m.short, Box(b.x + 10, b.y, b.w - 11, b.h), pal.text2.fade(dim), type)
                right -= w + 4
                shown += 1
            }
        }
        let width = right - tx - 2
        if width <= 0 { return }
        // The progress line gets its own row only when both lines fit at their smallest.
        if !live.isEmpty, r.h >= size * 1.3 + minId * 1.45 {
            let top = max(11.5, r.h * 0.52)
            p.text(n.title, Box(tx, r.y + 1, width, top), pal.text1.fade(dim), Type(min(12.5, size), title.weight))
            p.text(live.joined(separator: " · "), Box(tx, r.y + top, width, max(8, r.h - top - 1)), pal.accentText.fade(dim), Type(minId))
        } else {
            p.text(n.title, Box(tx, r.y, width, r.h), pal.text1.fade(dim), title)
        }
    }

    private func marks(
        _ p: Painter, _ id: String, _ run: Activity.StepRun, _ cy: Double, _ from: Double, _ left: Double, _ dim: Double, _ small: Bool,
        _ h: Double, _ count: Int, live: Bool, _ marks: inout [Mark]
    ) -> Double {
        let z = zoom, words = Type((10.5 * z).clamped(minId, 11.5), 600), on = pal.onAccent.fade(dim)
        var right = from, rest = count
        /// The words that fit beside a mark's picture; each remaining mark keeps room for its own picture first.
        func fitting(_ label: String, _ extra: Double) -> (String, Double) {
            guard !label.isEmpty, right - left >= Double(rest) * (h + 4) - 4 else { return ("", h) }
            let w = h + p.width(label, words) + extra
            return right - w >= left + Double(rest - 1) * (h + 4) ? (label, w) : ("", h)
        }
        func beside(_ b: Box) -> Box { Box(b.x + h - 3, b.y, b.w - h + 2, h) }
        if let state = run.kind, right - left >= h {
            let (label, w) = fitting(!small && z >= 0.55 ? Activity.label(state) : "", 5)
            let b = Box(right - w, cy - h / 2, w, h)
            p.fillRound(b, h / 2, pal.tone(state).fade(dim))
            p.icon(stateIcon(state), Box(b.x, b.y, h, h), h * 0.6, on)
            if !label.isEmpty { p.text(label, beside(b), on, words) }
            right -= w + 4
            rest -= 1
        }
        let many = run.questions.count
        if many > 0, right - left >= h {
            let (label, w) = fitting(!small && many > 1 ? String(many) : "", 3)
            let b = Box(right - w, cy - h / 2, w, h)
            p.fillRound(b, h / 2, pal.tone("question").fade(dim))
            p.icon(.question, Box(b.x, b.y, h, h), h * 0.6, on)
            if !label.isEmpty { p.text(label, beside(b), on, words) }
            marks.append(Mark(r: b, act: .questions(id, b.mid), tip: tr("graph-click-answer", ["id": id, "count": many]), priority: 3))
            right -= w + 4
            rest -= 1
        }
        if small { return right }
        if let test = run.test, right - left >= h {
            let c = pal.tone(test)
            let (label, w) = fitting(test == "stale" && z >= 0.6 ? tr("graph-expired") : "", 5)
            let b = Box(right - w, cy - h / 2, w, h)
            p.fillRound(b, h / 2, c.alpha(0x30).fade(dim))
            p.strokeRound(b, h / 2, c.fade(dim), 1.2, dash: test == "stale")
            p.icon(stateIcon(test), Box(b.x, b.y, h, h), h * 0.55, c.fade(dim))
            if !label.isEmpty { p.text(label, beside(b), c.fade(dim), words) }
            right -= w + 4
        }
        if live, right - left >= h {
            p.icon(run.claims.isEmpty ? .speech : .person, Box(right - h, cy - h / 2, h, h), h * 0.7, pal.accentText.fade(dim))
            right -= h + 2
        }
        return right
    }

    private func requirementMark(
        _ p: Painter, _ id: String, _ cy: Double, _ right: Double, _ left: Double, _ dim: Double, _ small: Bool, _ h: Double,
        _ marks: inout [Mark]
    ) -> Double {
        guard let b = badges[id], let kind = b.kind else { return right }
        let (label, icon, tone) = requirementLook(kind), z = zoom, words = Type((10.5 * z).clamped(minId, 11.5), 600)
        let c = tone.isEmpty ? pal.text3 : pal.tone(tone), a = dim * b.value
        var shows = !small && z >= 0.7, w = h + (shows ? p.width(label, words) + 6 : 0)
        if shows, right - w < left {
            w = right - left - 1
            shows = w >= h + 3 * words.size
            if !shows { w = h }
        }
        if right - w < left { return right }
        let r = Box(right - w, cy - h / 2, w, h)
        p.fillRound(r, 4, c.alpha(0x26).fade(a))
        p.strokeRound(r, 4, c.fade(a), 1.2, dash: false)
        p.icon(icon, Box(r.x, r.y, h, h), h * 0.55, c.fade(a))
        if shows { p.text(label, Box(r.x + h - 3, r.y, w - h + 2, h), c.fade(a), words) }
        // A badge on its way out can no longer be clicked.
        if look.showRequirements, b.target > 0, let all = look.requirements, let mark = all.steps[id] {
            marks.append(Mark(r: r, act: .details(id), tip: requirementHint(mark, all) + tr("graph-click-see-step-s"), priority: 2))
        }
        return right - w - 4
    }

    private func changedMark(
        _ p: Painter, _ id: String, _ cy: Double, _ right: Double, _ left: Double, _ dim: Double, _ small: Bool, _ marks: inout [Mark]
    ) -> Double {
        guard look.changed.contains(id) else { return right }
        let z = zoom, green = pal.ok.fade(dim), tip = "\(id) · \(tr("graph-step-has-uncommitted-changes"))"
        let words = Type((10.5 * z).clamped(minId, 11.5)), label = tr("graph-changed"), w = p.width(label, words) + 20
        if small || z < 0.55 || right - w < left {
            let r = (3.4 * z).clamped(2.4, 3.6)
            if right - 2 * r < left { return right }
            p.fillCircle(Pt(right - r, cy), r, green)
            marks.append(Mark(r: Box(right - 2 * r - 3, cy - r - 3, 2 * r + 6, 2 * r + 6), act: .changes(id), tip: tip, priority: 2))
            return right - 2 * r - 4
        }
        let b = Box(right - w, cy - 9, w, 18)
        p.fillRound(b, 9, pal.ok.alpha(pal.dark ? 0x33 : 0x1F).fade(dim))
        p.fillCircle(Pt(b.x + 8, cy), 3, green)
        p.text(label, Box(b.x + 14, b.y, w - 14, b.h), pal.text1.fade(dim), words)
        marks.append(Mark(r: b, act: .changes(id), tip: tip, priority: 2))
        return right - w - 4
    }

    private func module(_ p: Painter, _ m: Layout.ModuleBox, _ f: Frame) {
        guard let own = f.d.module(m.id) else { return }
        let z = zoom, r = s(m.r), dim = dim(f, m.id), selected = selected.contains(m.id), hops = look.traced[m.id]
        let previewed = f.preview?.contains(m.id) ?? false, radius = (7 * z).clamped(3, 7)
        p.fillRound(r, radius, (m.device ? pal.card.mix(pal.subtleHover.alpha(255), 0.06) : pal.card).fade(max(0.55, dim)))
        if selected {
            p.fillRound(r, radius, pal.accentSoft)
        } else if previewed || hops != nil {
            p.fillRound(r, radius, pal.accentFaint.fade(previewed ? 1.8 : 1.4))
        }
        if let g = glow[m.id], g > 0 { p.fillRound(r, radius, pal.subtleHover.fade(g * 1.6)) }
        p.strokeRound(
            r, radius, selected ? pal.accent : previewed || hops != nil ? pal.accent.fade(0.7) : pal.cardStroke.fade(dim * 1.6),
            selected ? 1.6 : 1, dash: m.device)
        let used = f.d.users(of: m.id).count, k = max(0.6, z)
        p.icon(moduleIcon(own), Box(r.x + 4, r.y, 26 * k, r.h), (15 * z).clamped(9, 16), (used == 0 ? pal.text3 : pal.accentText).fade(dim))
        let x = r.x + 30 * k, w = r.right - x - 6
        // The second line shows only when both fit at their smallest, and a box too low even for the short name shows its
        // picture alone.
        let name = Type((12.5 * z).clamped(minText, 13.5), 600), kind = Type((11 * z).clamped(minId, 12))
        if w >= 8, r.h >= name.size * 1.3 + kind.size * 1.45 + 8 * z {
            p.text(own.name, Box(x, r.y + 4 * z, w, r.h / 2 - 4 * z), pal.text1.fade(dim), name)
            let far = m.via.compactMap(layout.module).first { $0.dock != m.dock }
            let more =
                far.map { tr("graph-via", ["short": $0.short]) }
                ?? (used == 0 ? "" : tr(m.hub ? "graph-shared" : "graph-text-4", ["used": used]))
            p.text(own.kind + more, Box(x, r.y + r.h / 2, w, r.h / 2 - 4 * z), (m.hub ? pal.accentText : pal.text3).fade(dim), kind)
        } else if w >= 8, r.h >= kind.size * 1.15 {
            p.text(m.short, Box(x, r.y, w, r.h), pal.text1.fade(dim), Type(kind.size, 600))
        }
        if previewed { p.strokeRound(r.grow(3), radius + 2, pal.accent, 2, dash: true) }
        let mark = Type(minId, 600), kept = Activity.evidence(f.d, module: m.id).count
        if z >= 0.45, kept > 0 {
            let c = pal.accentText.fade(dim), w = p.width(String(kept), mark) + 22, b = Box(r.x - 4, r.y - 8, w, 17)
            p.fillRound(b, 8.5, pal.cardRaised)
            p.strokeRound(b, 8.5, c, 1, dash: false)
            p.icon(.evidence, Box(b.x + 2, b.y, 16, 17), 10, c)
            p.text(String(kept), Box(b.x + 17, b.y, w - 18, 17), c, mark)
        }
        if let hops {
            let words = hop(hops), w = p.width(words, mark) + 10, b = Box(r.right - w + 4, r.y - 8, w, 17)
            p.fillRound(b, 8.5, pal.accent)
            p.text(words, b, pal.onAccent, Type(minId, 600, center: true))
        }
    }

    // MARK: Proposals

    private func proposals(_ p: Painter, _ f: inout Frame) {
        if proposals.isEmpty { return }
        let z = zoom, d = f.d, plain = pal.tone("proposal"), warn = pal.tone("returned")
        let size = (12 * z).clamped(minId, 13.5), big = Type(size, 600), less = Type(size * 0.9)
        var below: [String: Int] = [:], placed: [String: Box] = [:], extra = 0
        let all = proposals.flatMap { x in
            let issues = x.task == nil ? Activity.validate(d, x.items).count : 0
            return x.items.map { (x.event, x.task, $0, issues) }
        }
        func mark(_ r: Box, _ e: ActivityEvent, _ t: TaskActivity?, _ i: ProposalItem, _ n: Int, _ priority: Int) {
            f.marks.append(Mark(r: r, act: .proposal(e.id, r.mid), tip: proposalHint(e, t, i, n), priority: priority))
        }
        for (e, t, i, n) in all where i.op == "add_step" || i.op == "add_module" {
            guard let id = i.id else { continue }
            let step = i.op == "add_step", stage = step ? i.field("stage").flatMap(layout.stage) : nil
            let at: Box
            if let s = stage {
                let k = below[s.id, default: 0]
                below[s.id] = k + 1
                at = Box(s.r.x, s.r.bottom + 10 + Double(k) * (Layout.rowH + 8), Layout.cardW, Layout.rowH)
            } else {
                at = Box(
                    Layout.margin + Double(extra) * (Layout.modW + Layout.modGap), layout.bounds.bottom - Layout.margin + 8, Layout.modW, Layout.modH)
                extra += 1
            }
            placed[id] = at
            let r = s(at), c = n > 0 || stage == nil && step ? warn : plain
            p.fillRound(r, 8, pal.cardRaised.fade(0.95))
            p.strokeRound(r, 8, c, 1.6, dash: true)
            let name = step ? "+ \(id)  \(i.field("title") ?? "")" : "+ \(i.field("name") ?? id)"
            if stage != nil {
                p.text(name, Box(r.x + 10, r.y, max(10, r.w - 20), r.h), c, big)
            } else {
                let w = max(10, r.w - 14)
                p.text(name, Box(r.x + 8, r.y + 2, w, r.h / 2), c, big)
                p.text(
                    step ? tr("graph-new-step-invalid-stage") : tr("graph-new-interface", ["id": id]),
                    Box(r.x + 8, r.y + r.h / 2, w, r.h / 2 - 2), c.fade(0.85), less)
            }
            mark(r, e, t, i, n, 2)
        }
        func place(_ id: String) -> Box? { layout.rect(of: id) ?? placed[id] ?? layout.stage(id)?.header }
        for (e, t, i, n) in all {
            var c = n > 0 ? warn : plain
            if i.op == "retire" {
                guard let row = i.id.flatMap(layout.row) else { continue }
                let r = s(row.r), b = Box(r.x + 2, r.y + 1, max(1, r.w - 4), max(1, r.h - 2))
                p.strokeRound(b, 4, c, 1.6, dash: true)
                p.path([Pt(b.x + 6, b.mid.y), Pt(b.right - 6, b.mid.y)], 0, c, 1.6, dash: false)
                let l = tag(
                    p, tr("graph-retired-moved", ["field": i.field("destination") ?? ""]), Pt(b.right - 70, b.bottom + 2),
                    chip(size * 0.9).with(fg: c, stroke: c, hang: true))
                mark(b, e, t, i, n, 1)
                mark(l, e, t, i, n, 2)
                continue
            }
            guard i.op == "flow", let from = i.field("from") else { continue }
            let group = i.field("group") ?? ""
            if group == "handoff" {
                guard let s = layout.stage(from) else { continue }
                let next = layout.stages.filter { $0.band == 0 && $0.col > s.col }.min { $0.col < $1.col }
                let y = s.header.y + 24, head = self.s(s.header)
                var at = Pt(head.right + 12, head.mid.y)
                if let next {
                    route(p, Layout.Route(pts: [Pt(s.r.right, y), Pt(next.r.x, y)]), c, 2.2, dash: true)
                    at = Pt((sx(s.r.right) + sx(next.r.x)) / 2, sy(y) + 14)
                }
                let l = tag(
                    p, tr("graph-handoff-becomes", ["field": i.field("label") ?? ""]), at,
                    chip(size * 0.9).with(fg: c, stroke: c, wrap: 150, hang: next != nil))
                mark(l, e, t, i, n, 2)
                continue
            }
            guard let a = place(from), let b = i.field("to").flatMap(place) else { continue }
            let removing = i.flag("remove")
            if removing { c = warn }
            var (x1, x2, mx) = (a.x, b.x, a.x - 28)
            if abs(a.x - b.x) >= 1 {
                (x1, x2) = b.x < a.right ? (a.x, b.right) : (a.right, b.x)
                mx = (x1 + x2) / 2
            }
            route(p, Layout.Route(pts: [Pt(x1, a.mid.y), Pt(mx, a.mid.y), Pt(mx, b.mid.y), Pt(x2, b.mid.y)]), c, 1.8, dash: true)
            var words = tr(removing ? "run-remove" : group == "loops" ? "graph-new-loop" : "graph-new-jump")
            if let l = i.field("label"), !l.isEmpty { words += tr("graph-text-3") + l }
            mark(tag(p, words, s(Pt(mx, (a.mid.y + b.mid.y) / 2)), chip(size * 0.9).with(fg: c, stroke: c, wrap: 150)), e, t, i, n, 2)
        }
    }

    // MARK: Code signals

    private func signals(_ p: Painter, _ layer: SignalOverlay) {
        let red = Ink(0xE1414C), yellow = Ink(0xE6A31E), violet = Ink(0xA868DF)
        let boxes = Dictionary(uniqueKeysWithValues: layer.steps.keys.compactMap { id in place(of: id).map { (id, $0) } })
        func near(_ id: String) -> Bool { selected.contains(id) || hover == id }
        // The order of an exception's frames shows even on a dense map. Other connections follow the focus.
        var seen = Set<[String]>()
        for l in layer.links {
            guard let a = boxes[l.from], let b = boxes[l.to] else { continue }
            if l.kind != "frame" && layer.links.count > 40 && !near(l.from) && !near(l.to) || !seen.insert([l.from, l.to]).inserted { continue }
            let c = l.kind == "frame" ? red : l.kind == "state" ? violet : pal.accentText
            let left = b.right < a.x, x1 = left ? a.x : a.right, x2 = a.right < b.x ? b.x : b.right
            let lane = a.right < b.x || left ? (x1 + x2) / 2 : max(x1, x2) + 14
            let pts = [Pt(x1, a.mid.y), Pt(lane, a.mid.y), Pt(lane, b.mid.y), Pt(x2, b.mid.y)]
            p.path(pts, 5, c, l.kind == "frame" ? 2.5 : 1.7, dash: l.kind != "frame" && l.kind != "call")
            if l.kind != "env", l.kind != "frame" { arrow(p, pts[2], pts[3], c, 5) }
        }
        for (id, r) in boxes.sorted(by: { $0.key < $1.key }) {
            if r.bottom < 0 || r.y > size.y || r.right < 0 || r.x > size.x { continue }
            let nodes = layer.nodes(of: id), cases = nodes.flatMap { layer.checks[$0.id] ?? [] }
            let stack = nodes.contains { !$0.frames.isEmpty }, missing = nodes.contains(where: \.missing)
            let risk = nodes.contains { $0.events.contains(where: \.risk) }
            let failed = cases.first(where: \.hasFailed)
            let pending = nodes.contains { layer.skipped.contains($0.id) } || cases.contains { $0.status == "review" || $0.status == "blocked" }
            let bad = stack || failed != nil
            let c = bad ? red : missing || pending ? yellow : risk ? violet : pal.accentText
            p.strokeRound(r, 5, c, bad ? 2.8 : 1.8, dash: false)
            for (on, at, c) in [(Bool, Double, Ink)]([(nodes.contains(where: \.hot), 0, pal.ok), (missing, 11, yellow), (risk, 22, violet)]) where on {
                p.fillCircle(Pt(r.x + 4 + at, r.y + 5), 4.5, c)
            }
            if zoom < 0.55 { continue }
            let badge: String
            if let failed {
                badge = failed.badge
            } else if pending {
                badge = "?"
            } else if nodes.contains(where: { layer.checks[$0.id] != nil }) {
                badge = "✓"
            } else {
                let frame = nodes.flatMap(\.frames).min().flatMap { $0 > 0 ? "#\($0)" : nil }
                let sample = nodes.lazy.compactMap { layer.values[$0.id]?.first }.first?.badge
                badge = [frame, sample].compactMap { $0 }.joined(separator: "  ")
            }
            if !badge.isEmpty {
                let most = (r.w * 0.6).clamped(40, 260), w = min(most, p.width(badge, Type(11)))
                tag(p, badge, Pt(r.right - w / 2 - 9, r.mid.y), chip(11).with(fg: pal.text1, stroke: c, most: most))
            }
        }
    }

    // MARK: Legend

    private func markLine(_ mark: String?) -> (Ink, Double, Bool) {
        mark == "extra" ? (pal.tone("stale"), 3, false) : mark == "done" ? (pal.accent, 2, false) : (pal.accent, 2, true)
    }

    private enum Sign {
        case line(Ink, Bool)
        case changed
        case filled(Icon, Ink)
        case ringed(Icon, Ink, Bool)
        case outline(Ink, Double, Bool)
        case none
    }
    /// Draws what the lines and marks mean along the bottom edge, and says how tall that is.
    private func legend(_ p: Painter) -> Double {
        var fixed = [("graph-receive-read", "收"), ("graph-write", "写"), ("graph-call", "用"), ("graph-configure", "配置")].map { id, how in
            (tr(id), Sign.line(pal.how(how), how == "配置"))
        }
        fixed += [(tr("legend-loop"), .line(pal.loop, true)), (tr("graph-changed-2"), .changed)]

        var live: [(String, Sign)] = []
        let states = Set(runs.values.compactMap(\.kind))
        for s in ["reading", "modified", "pending", "returned", "failed", "undetermined"] where states.contains(s) {
            live.append((Activity.label(s), .filled(stateIcon(s), pal.tone(s))))
        }
        if runs.values.contains(where: { !$0.questions.isEmpty }) { live.append((tr("graph-open-questions-2"), .filled(.question, pal.tone("question")))) }
        if runs.values.contains(where: { !$0.claims.isEmpty }) { live.append((tr("graph-claimed-agent-says"), .filled(.person, pal.accentText))) }
        for t in ["green", "red", "stale"] where runs.values.contains(where: { $0.test == t }) {
            live.append((Activity.testLabel(t), .ringed(stateIcon(t), pal.tone(t), t == "stale")))
        }
        let kinds = Set(badges.values.filter { $0.target > 0 }.compactMap(\.kind))
        for k in ["failed", "waiting", "working", "open", "stopped", "reverted", "done"] where kinds.contains(k) {
            let (label, icon, tone) = requirementLook(k)
            live.append((tr("graph-requirement-2") + label, .ringed(icon, tone.isEmpty ? pal.text3 : pal.tone(tone), false)))
        }
        if !proposals.isEmpty { live.append((tr("graph-proposals-waiting-for-approval"), .outline(pal.tone("proposal"), 1.5, true))) }
        let view = Activity.view
        func outline(_ mark: String?) -> Sign {
            let (c, w, dash) = markLine(mark)
            return .outline(c, w, dash)
        }
        if let marks = view.marks {
            for (m, kind) in [(Activity.Mark.extra, "extra"), (.done, "done"), (.planned, "planned")] where marks.values.contains(m) {
                live.append((Activity.markLabel(m), outline(kind)))
            }
        } else if view.preview != nil {
            live.append((tr("graph-preview-reach"), outline(nil)))
        }
        if let t = view.filter {
            live.append(
                (
                    t == Activity.main
                        ? tr("graph-only-outside-agents-in") : taskName(t) == t ? tr("graph-only-one-task") : tr("graph-only-task", ["named": taskName(t)]),
                    .none
                ))
        }

        let words = Type(11.5)
        var rows: [(width: Double, items: [(String, Sign, Double)])] = []
        for items in [live, fixed] {
            for (k, (label, sign)) in items.enumerated() {
                let room =
                    switch sign {
                    case .none: 12.0
                    case .line, .outline: 34.0
                    default: 30.0
                    }
                let w = p.width(label, words) + room
                if k == 0 || rows[rows.count - 1].width + w > size.x - 16 { rows.append((12, [])) }
                rows[rows.count - 1].width += w
                rows[rows.count - 1].items.append((label, sign, w))
            }
        }
        var y = size.y - 30 * Double(rows.count)
        let height = size.y - y + 6
        for (width, items) in rows {
            var x = 16.0
            let b = Box(x - 8, y - 6, width, 26)
            p.fillRound(b, 8, pal.cardRaised.fade(0.92))
            p.strokeRound(b, 8, pal.cardStroke, 1, dash: false)
            for (label, sign, w) in items {
                let badge = Box(x, y - 1, 16, 16)
                var inset = 20.0
                switch sign {
                case .line(let c, let dash):
                    p.path([Pt(x + 2, y + 7), Pt(x + 20, y + 7)], 0, c, 2, dash: dash)
                    inset = 26
                case .changed:
                    p.fillCircle(Pt(x + 8, y + 7), 3.5, pal.text3)
                    p.strokeCircle(Pt(x + 8, y + 7), 6.5, pal.ok, 1.3)
                case .filled(let icon, let c):
                    p.fillRound(badge, 8, c)
                    p.icon(icon, badge, 9.5, pal.onAccent)
                case .ringed(let icon, let c, let dash):
                    p.fillRound(badge, 8, c.alpha(0x30))
                    p.strokeRound(badge, 8, c, 1.2, dash: dash)
                    p.icon(icon, badge, 9, c)
                case .outline(let c, let width, let dash):
                    p.strokeRound(Box(x + 1, y + 1, 18, 12), 3, c, width, dash: dash)
                    inset = 24
                case .none: inset = 0
                }
                p.text(label, Box(x + inset, y - 3, w - inset, 20), pal.text2, words)
                x += w
            }
            y += 30
        }
        return height
    }
}
