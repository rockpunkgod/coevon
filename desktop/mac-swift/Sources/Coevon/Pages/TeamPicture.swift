// The team as a picture: a card for each member, and a line for each way work goes from one to another.

import AppKit
import CoevonCore

@MainActor final class TeamPicture {
    private static let card: CGFloat = 210
    private static let stride: CGFloat = 250
    private static let edge: CGFloat = 14

    /// One relation as it was drawn, to find the one clicked on.
    private struct Route {
        var edge: Int
        var kind: String
        var isChosen: Bool
        var points: [CGPoint]

        /// The middle of a curve, and any other place along it.
        func at(_ t: CGFloat) -> CGPoint {
            let u = 1 - t
            let parts = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t]
            return CGPoint(x: zip(parts, points).map { $0 * $1.x }.total, y: zip(parts, points).map { $0 * $1.y }.total)
        }
        func away(from p: CGPoint) -> CGFloat {
            (0...40).map { i in
                let q = at(CGFloat(i) / 40)
                return hypot(q.x - p.x, q.y - p.y)
            }.min() ?? .infinity
        }
        @MainActor func draw() {
            (isChosen ? Tint(.accent) : Tint(.text, 0.55)).color.setStroke()
            let line = NSBezierPath()
            line.lineWidth = isChosen ? 3 : 2
            switch kind {
            case "assign": break
            case "handoff": line.dashes(14, 7)
            case "review": line.dashes(3, 6)
            default: line.setLineDash([14, 6, 3, 6], count: 4, phase: 0)
            }
            line.move(to: points[0])
            line.curve(to: points[3], controlPoint1: points[1], controlPoint2: points[2])
            line.stroke()
            let tip = NSBezierPath()
            tip.lineWidth = line.lineWidth
            let end = points[3]
            let tail = points[2].y < end.y ? end.y - 9 : end.y + 9
            tip.move(to: CGPoint(x: end.x - 5, y: tail))
            tip.line(to: end)
            tip.line(to: CGPoint(x: end.x + 5, y: tail))
            tip.stroke()
        }
    }

    let root = Fixed()
    /// A member or a relation was clicked, by its place in the list.
    var picked: (_ member: Int?, _ edge: Int?) -> Void = { _, _ in }
    private let lines = Canvas()
    private var routes: [Route] = []

    init() {
        lines.drawing = { [weak self] _ in self?.routes.forEach { $0.draw() } }
        lines.onPress { [weak self] press, at, _ in
            guard press == .down, let self else { return true }
            let near = routes.map { ($0.edge, $0.away(from: at)) }.filter { $0.1 < 8 }.min { $0.1 < $1.1 }
            if let near { picked(nil, near.0) }
            return true
        }
    }

    func show(_ draft: JSON, issues: [JSON], member: Int?, edge: Int?) {
        root.clear()
        root.put(lines, .zero)
        routes = []
        defer { lines.redraw() }
        guard let members = draft["members"].array else { return }
        typealias Line = (edge: Int, from: Int, to: Int, kind: String)
        let all = (draft["edges"].array ?? []).enumerated().compactMap { i, e -> Line? in
            guard let from = members.firstIndex(where: { $0.text("id") == e.text("from") }),
                let to = members.firstIndex(where: { $0.text("id") == e.text("to") })
            else { return nil }
            return (i, from, to, e.text("kind"))
        }
        // Work that goes on runs above the cards, work that comes back below them.
        let (forward, backward) = (all.filter { $0.from <= $0.to }, all.filter { $0.from > $0.to })
        func arc(_ lane: Int) -> CGFloat { 68 + CGFloat(lane) * 48 }
        func left(_ i: Int) -> CGFloat { Self.edge + CGFloat(i) * Self.stride }
        let top = Self.edge + (forward.isEmpty ? 0 : arc(forward.count - 1))

        var heights: [CGFloat] = []
        for (i, m) in members.enumerated() {
            let wrong = issues.filter { Team.issueMember($0.text("path")) == i }.map { Team.issue($0.text("reason")) }
            let c = Self.card(m, isEntry: draft.text("entry") == m.text("id"), problem: wrong.joined(separator: "\n"))
            c.least.width = Self.card
            c.set("chosen", member == i)
            c.whenClicked { [weak self] in self?.picked(i, nil) }
            root.put(c, CGPoint(x: left(i), y: top))
            heights.append(c.height(at: Self.card))
        }
        let bottom = top + heights.most
        let width = max(300, left(members.count) - (Self.stride - Self.card) + Self.edge)
        lines.least = CGSize(width: width, height: bottom + Self.edge + (backward.isEmpty ? 0 : arc(backward.count - 1)))

        for (rows, isAbove) in [(forward, true), (backward, false)] {
            // Ends on one card are spread along its side.
            func port(_ edge: Int, isEnd: Bool, on card: Int) -> CGFloat {
                let ends = rows.flatMap { [($0.edge, false, $0.from), ($0.edge, true, $0.to)] }.filter { $0.2 == card }
                let place = ends.firstIndex { $0.0 == edge && $0.1 == isEnd } ?? 0
                return left(card) + Self.card * CGFloat(place + 1) / CGFloat(ends.count + 1)
            }
            for (lane, r) in rows.enumerated() {
                func side(_ card: Int) -> CGFloat { isAbove ? top : top + heights[card] }
                let (x, y) = (port(r.edge, isEnd: false, on: r.from), port(r.edge, isEnd: true, on: r.to))
                let bend = isAbove ? top - arc(lane) : bottom + arc(lane)
                routes.append(Route(
                    edge: r.edge, kind: r.kind, isChosen: edge == r.edge,
                    points: [
                        CGPoint(x: x, y: side(r.from)), CGPoint(x: x, y: bend), CGPoint(x: y, y: bend),
                        CGPoint(x: y, y: side(r.to) + (isAbove ? -2 : 2)),
                    ]))
            }
        }
        for r in routes {
            let b = Button(Team.say(r.kind)).wear("route")
            b.set("chosen", r.isChosen)
            b.whenClicked { [weak self] in self?.picked(nil, r.edge) }
            root.put(b, .zero)
            let (w, at) = (b.widths.liked, r.at(0.5))
            root.put(b, CGPoint(x: min(max(at.x - w / 2, 0), max(width - w, 0)), y: at.y - b.height(at: w) / 2))
        }
    }

    private static func card(_ m: JSON, isEntry: Bool, problem: String) -> Button {
        func few(_ l: Label) -> Label {
            l.lines = 2
            l.cuts = true
            return l.most(chars: 20)
        }
        let (name, duty) = (Team.name(m), Team.role(m))
        let b = Button().wear("member")
        b.child = col(
            4, few(Kit.strong(name)).oneLine(), duty == name ? nil : few(Kit.hint(duty)),
            few(Kit.hint("\(Team.client(m.text("client"))) · \(Team.model(m))")), Kit.hint(Team.say(m.text("permission"))),
            isEntry ? Kit.pill("accent", Team.say("entry")) : nil, problem.isEmpty ? nil : few(Kit.tone("danger", problem))
        ).align(nil, .start)
        return b.named(name)
    }
}
