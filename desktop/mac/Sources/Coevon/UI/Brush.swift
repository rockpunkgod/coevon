// Draws with AppKit what the shared code asks for.

import AppKit
import CoevonCore

/// How words come out at a size and the pictures in a colour, kept between drawings: a map repeats the same few hundred.
@MainActor final class Brush {
    private struct WordKey: Hashable {
        var words: String
        var size, weight: Int
    }
    private struct IconKey: Hashable {
        var icon: Icon
        var size: Int
        var ink: UInt32
    }
    private var widths: [WordKey: Double] = [:]
    private var pictures: [IconKey: NSImage] = [:]
    func clear() {
        widths = [:]
        pictures = [:]
    }

    private static let symbols: [Icon: String] = [
        .reading: "eye", .modified: "pencil", .pending: "ellipsis", .returned: "arrow.uturn.backward", .failed: "xmark",
        .undetermined: "exclamationmark.triangle", .question: "questionmark", .unknown: "questionmark", .passed: "checkmark",
        .expired: "clock.arrow.circlepath", .person: "person.fill", .speech: "bubble.left", .evidence: "paperclip",
        .play: "play.fill", .document: "doc.text", .stop: "stop.fill", .mail: "envelope", .data: "cylinder.split.1x2",
        .window: "macwindow", .web: "globe", .service: "server.rack", .motor: "bolt", .remote: "gamecontroller",
        .rotate: "rotate.right", .camera: "camera", .clock: "clock", .gear: "gearshape", .link: "link",
    ]
    static func symbolName(_ icon: Icon) -> String { symbols[icon] ?? "circle" }

    private func set(_ words: String, _ type: Type, _ c: Ink, center: Bool) -> NSAttributedString {
        let para = NSMutableParagraphStyle()
        para.lineBreakMode = .byWordWrapping
        // The map keeps its places in every language, so words start at the left of theirs.
        para.alignment = center ? .center : .left
        return NSAttributedString(
            string: words, attributes: [.font: NSFont.coevon(type.size, type.weight), .foregroundColor: c.color, .paragraphStyle: para])
    }
    private func stroke(_ path: NSBezierPath, _ c: Ink, _ width: Double, dash: Bool = false) {
        c.color.setStroke()
        path.lineWidth = width
        path.lineJoinStyle = .round
        if dash { path.dashes(4, 3) }
        path.stroke()
    }
    private func ring(_ at: Pt, _ radius: Double) -> NSBezierPath {
        NSBezierPath(ovalIn: CGRect(Box(at.x - radius, at.y - radius, radius * 2, radius * 2)))
    }
}
private func point(_ p: Pt) -> CGPoint { CGPoint(x: p.x, y: p.y) }

extension Brush: @preconcurrency Painter {
    func fillRound(_ r: Box, _ radius: Double, _ c: Ink) {
        c.color.setFill()
        NSBezierPath.rounded(CGRect(r), radius).fill()
    }
    func strokeRound(_ r: Box, _ radius: Double, _ c: Ink, _ width: Double, dash: Bool) {
        stroke(.rounded(CGRect(r), radius), c, width, dash: dash)
    }
    func fillCircle(_ at: Pt, _ radius: Double, _ c: Ink) {
        c.color.setFill()
        ring(at, radius).fill()
    }
    func strokeCircle(_ at: Pt, _ radius: Double, _ c: Ink, _ width: Double) { stroke(ring(at, radius), c, width) }
    func path(_ points: [Pt], _ radius: Double, _ c: Ink, _ width: Double, dash: Bool) {
        guard points.count > 1 else { return }
        let b = NSBezierPath()
        b.move(to: point(points[0]))
        for i in points.indices.dropFirst().dropLast() {
            let corner = points[i]
            func toward(_ to: Pt) -> Pt {
                let long = hypot(to.x - corner.x, to.y - corner.y)
                let k = long > 0 ? min(radius, long / 2) / long : 0
                return Pt(corner.x + (to.x - corner.x) * k, corner.y + (to.y - corner.y) * k)
            }
            // The same curve as one with a single control point in the corner.
            func near(_ e: Pt) -> CGPoint { CGPoint(x: e.x + (corner.x - e.x) * 2 / 3, y: e.y + (corner.y - e.y) * 2 / 3) }
            let (a, z) = (toward(points[i - 1]), toward(points[i + 1]))
            b.line(to: point(a))
            b.curve(to: point(z), controlPoint1: near(a), controlPoint2: near(z))
        }
        b.line(to: point(points[points.count - 1]))
        stroke(b, c, width, dash: dash)
    }
    func polygon(_ points: [Pt], _ c: Ink) {
        guard let first = points.first else { return }
        let b = NSBezierPath()
        b.move(to: point(first))
        points.dropFirst().forEach { b.line(to: point($0)) }
        b.close()
        c.color.setFill()
        b.fill()
    }
    func text(_ words: String, _ r: Box, _ c: Ink, _ type: Type) {
        if words.isEmpty || r.w < 1 || r.h < 1 { return }
        let s = set(words, type, c, center: type.center)
        let how: NSString.DrawingOptions = [.usesLineFragmentOrigin, .truncatesLastVisibleLine]
        let line = type.size * 1.3
        let room = NSSize(width: r.w.rounded(.up), height: type.wrap ? max(r.h, line) : line)
        let h = min(s.boundingRect(with: room, options: how, context: nil).height.rounded(.up), room.height)
        s.draw(with: CGRect(r.x, r.y + (r.h - h) / 2, room.width, h), options: how, context: nil)
    }
    func icon(_ icon: Icon, _ r: Box, _ size: Double, _ c: Ink) {
        let key = IconKey(icon: icon, size: Int(size * 2), ink: [c.r, c.g, c.b, c.a].reduce(0) { $0 << 8 | UInt32($1) })
        if pictures.count > 600 { pictures = [:] }
        if pictures[key] == nil, let i = symbol(Self.symbolName(icon), size * 0.86, 500) {
            pictures[key] = i.withSymbolConfiguration(.init(paletteColors: [c.color])) ?? i
        }
        guard let i = pictures[key] else { return }
        let k = min(size / max(i.size.width, i.size.height, 1), 1.2)
        let (w, h) = (i.size.width * k, i.size.height * k)
        let to = CGRect(r.x + (r.w - w) / 2, r.y + (r.h - h) / 2, w, h)
        i.draw(in: to, from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
    }
    func width(_ words: String, _ type: Type) -> Double {
        let key = WordKey(words: words, size: Int(type.size * 2), weight: type.weight)
        if let w = widths[key] { return w }
        if widths.count > 6000 { widths = [:] }
        let w = Double(set(words, type, Ink(0), center: false).size().width)
        widths[key] = w
        return w
    }
    func wrapped(_ words: String, _ type: Type, _ width: Double) -> (w: Double, h: Double) {
        let room = NSSize(width: width.rounded(.up), height: 1e6)
        let r = set(words, type, Ink(0), center: false).boundingRect(with: room, options: .usesLineFragmentOrigin, context: nil)
        return (r.width, r.height)
    }
    func dots(_ r: Box, from: Pt, step: Double, radius: Double, _ c: Ink) {
        c.color.setFill()
        let all = NSBezierPath()
        func start(_ edge: Double, _ first: Double) -> Double {
            let over = first - step * (first / step).rounded(.down)
            return edge + over - (over > 0 ? step : 0)
        }
        for y in stride(from: start(r.y, from.y), to: r.bottom, by: step) {
            for x in stride(from: start(r.x, from.x), to: r.right, by: step) {
                all.appendRect(CGRect(x, y, radius * 2, radius * 2))
            }
        }
        all.fill()
    }
}

/// Rings that breathe around what an agent works on now.
@MainActor final class Halo {
    let root = Canvas()
    private var rings: [Box] = []
    private var isTicking = false
    private let began = Date()

    init() {
        root.takesClicks = false
        root.drawing = { [weak self] _ in self?.draw() }
        root.onShown { [weak self] in self?.breathe() }
    }
    private func draw() {
        let k = Kit.motion ? 0.6 - 0.35 * cos(Date().timeIntervalSince(began) / 2.6 * 2 * .pi) : 0.9
        Tint(.accent).ink.fade(k).color.setStroke()
        for r in rings {
            let path = NSBezierPath.rounded(CGRect(r.grow(5)), 9)
            path.lineWidth = 2.5
            path.stroke()
        }
    }
    func show(_ next: [Box]) {
        if rings != next {
            rings = next
            root.redraw()
        }
        breathe()
    }
    private var breathes: Bool { root.isOnShow && !rings.isEmpty && Kit.motion }
    private func breathe() {
        guard breathes, !isTicking else { return }
        isTicking = true
        // Thirty steps a second look smooth over a breath this slow.
        every(33) { [weak self] in
            guard let self else { return false }
            self.root.redraw()
            self.isTicking = self.breathes
            return self.isTicking
        }
    }
}
extension NSBezierPath {
    /// Broken into strokes this long, this far apart.
    func dashes(_ on: CGFloat, _ off: CGFloat) { setLineDash([on, off], count: 2, phase: 0) }
}
