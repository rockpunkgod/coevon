// Rows, columns and the other ways to put parts together.

import AppKit

extension Sequence where Element == CGFloat {
    var total: CGFloat { reduce(0, +) }
    var most: CGFloat { reduce(0, Swift.max) }
}
private func gaps(_ gap: CGFloat, _ n: Int) -> CGFloat { gap * CGFloat(max(0, n - 1)) }

/// The widths parts get in a room.
private func share(_ widths: [Wide], _ room: CGFloat) -> [CGFloat] {
    if widths.map(\.liked).total <= room { return widths.map(\.liked) }
    // What there is beyond the least goes first to the parts that lack the smallest amounts.
    var out = widths.map(\.least)
    var left = max(0, room - out.total)
    let order = widths.indices.sorted { widths[$0].liked - widths[$0].least < widths[$1].liked - widths[$1].least }
    for (n, i) in order.enumerated() {
        let more = min(widths[i].liked - widths[i].least, left / CGFloat(order.count - n)).rounded(.down)
        out[i] += more
        left -= more
    }
    return out
}

/// Parts beside one another, or under one another.
class Stack: View {
    let isDown: Bool
    var gap: CGFloat { didSet { resize() } }
    var isEven = false { didSet { resize() } }

    init(down: Bool, _ gap: CGFloat) {
        (isDown, self.gap) = (down, gap)
        super.init()
    }

    private func across(_ kids: [View], _ room: CGFloat) -> [CGFloat] {
        let room = max(0, room - gaps(gap, kids.count))
        if isEven { return kids.map { _ in (room / CGFloat(kids.count)).rounded(.down) } }
        var out = share(kids.map(\.widths), room)
        let extra = room - out.total
        let wide = kids.indices.filter { kids[$0].hexpand }
        if extra > 0 { for i in wide { out[i] += extra / CGFloat(wide.count) } }
        return out
    }
    override func measure() -> Wide {
        let widths = shownKids.map(\.widths)
        let most = Wide(widths.map(\.least).most, widths.map(\.liked).most)
        if isDown { return most }
        let (between, n) = (gaps(gap, widths.count), CGFloat(widths.count))
        return isEven
            ? Wide(most.least * n + between, most.liked * n + between)
            : Wide(widths.map(\.least).total + between, widths.map(\.liked).total + between)
    }
    override func tall(at width: CGFloat) -> CGFloat {
        let kids = shownKids
        if isDown { return kids.map { $0.height(at: width) }.total + gaps(gap, kids.count) }
        return zip(kids, across(kids, width)).map { $0.height(at: $1) }.most
    }
    override func arrange(in at: CGRect) {
        let kids = shownKids
        guard isDown else {
            var x = at.minX
            for (k, w) in zip(kids, across(kids, at.width)) {
                k.allocate(CGRect(x, at.minY, w, at.height).mirrored(in: at))
                x += w + gap
            }
            return
        }
        let heights = kids.map { $0.height(at: at.width) }
        let grows = kids.filter(\.vexpand).count
        // Something that scrolls gives way when there is not enough room.
        let extra = grows > 0 ? (at.height - heights.total - gaps(gap, kids.count)) / CGFloat(grows) : 0
        var y = at.minY
        for (k, own) in zip(kids, heights) {
            let h = k.vexpand ? max(0, own + extra) : own
            k.allocate(CGRect(at.minX, y, at.width, h))
            y += h + gap
        }
    }
}

/// Beside one another, and onto the next line when there is no room.
final class Flow: View {
    private let across, down: CGFloat
    init(_ across: CGFloat = 8, _ down: CGFloat = 8) {
        (self.across, self.down) = (across, down)
        super.init()
    }
    private func lines(_ width: CGFloat) -> [(height: CGFloat, kids: [(View, CGFloat)])] {
        var lines: [(height: CGFloat, kids: [(View, CGFloat)])] = []
        var x: CGFloat = 0
        for k in shownKids {
            let w = max(min(k.widths.liked, width), k.widths.least)
            if lines.isEmpty || x + w > width + 0.5 {
                lines.append((0, []))
                x = 0
            }
            lines[lines.count - 1].height = max(lines[lines.count - 1].height, k.height(at: w))
            lines[lines.count - 1].kids.append((k, w))
            x += w + across
        }
        return lines
    }
    override func measure() -> Wide {
        let widths = shownKids.map(\.widths)
        return Wide(widths.map(\.least).most, widths.map(\.liked).total + gaps(across, widths.count))
    }
    override func tall(at width: CGFloat) -> CGFloat {
        let all = lines(width)
        return all.map(\.height).total + gaps(down, all.count)
    }
    override func arrange(in at: CGRect) {
        var y = at.minY
        for line in lines(at.width) {
            var x = at.minX
            for (k, w) in line.kids {
                let own = min(k.height(at: w), line.height)
                k.allocate(CGRect(x, y + (line.height - own) / 2, w, own).mirrored(in: at))
                x += w + across
            }
            y += line.height + down
        }
    }
}

/// As many columns as fit. With `even` every row is as tall as its tallest part; otherwise each part goes under the shortest.
final class Columns: View {
    private let gap, leastWide: CGFloat
    private let most: Int
    private let even: Bool
    init(_ gap: CGFloat, most: Int, least: CGFloat, even: Bool) {
        (self.gap, self.most, leastWide, self.even) = (gap, max(1, most), least, even)
        super.init()
    }
    private func spots(_ width: CGFloat) -> (all: [(View, CGRect)], height: CGFloat) {
        let kids = shownKids
        let n = min(max(1, Int((width + gap) / (leastWide + gap))), max(1, min(most, kids.count)))
        let each = max(1, ((width - gap * CGFloat(n - 1)) / CGFloat(n)).rounded(.down))
        func x(_ column: Int) -> CGFloat { CGFloat(column) * (each + gap) }
        var out: [(View, CGRect)] = []
        if even, n > 1 {
            var y: CGFloat = 0
            for start in stride(from: 0, to: kids.count, by: n) {
                let row = kids[start..<min(start + n, kids.count)]
                let h = row.map { $0.height(at: each) }.most
                for (i, k) in row.enumerated() { out.append((k, CGRect(x(i), y, each, h))) }
                y += h + gap
            }
            return (out, max(0, y - gap))
        }
        var heights = [CGFloat](repeating: 0, count: n)
        for k in kids {
            let at = heights.indices.min { heights[$0] < heights[$1] } ?? 0
            let y = heights[at] > 0 ? heights[at] + gap : 0
            let h = k.height(at: each)
            heights[at] = y + h
            out.append((k, CGRect(x(at), y, each, h)))
        }
        return (out, heights.most)
    }
    override func measure() -> Wide {
        let kids = shownKids
        let least = kids.map(\.widths.least).most
        let n = CGFloat(max(1, min(most, kids.count)))
        return Wide(least, max(least, leastWide * n + gap * (n - 1)))
    }
    override func tall(at width: CGFloat) -> CGFloat { spots(width).height }
    override func arrange(in at: CGRect) {
        for (k, a) in spots(at.width).all { k.allocate(a.offsetBy(dx: at.minX, dy: at.minY).mirrored(in: at)) }
    }
}

final class Grid: View {
    private struct Cell {
        var kid: View
        var x, y, w, h: Int
    }
    private var cells: [Cell] = []
    private let across, down: CGFloat
    private let isEven: Bool
    init(_ across: CGFloat = 0, _ down: CGFloat = 0, even: Bool = false) {
        (self.across, self.down, isEven) = (across, down, even)
        super.init()
    }
    func attach(_ kid: View, _ x: Int, _ y: Int, _ w: Int = 1, _ h: Int = 1) {
        cells.append(Cell(kid: kid, x: x, y: y, w: w, h: h))
        add(kid)
    }
    private var shown: [Cell] { cells.filter { $0.kid.isVisible } }
    private func wide() -> [Wide] {
        let all = shown
        var out = [Wide](repeating: Wide(), count: all.map { $0.x + $0.w }.max() ?? 0)
        for c in all where c.w == 1 {
            let w = c.kid.widths
            out[c.x] = Wide(max(out[c.x].least, w.least), max(out[c.x].liked, w.liked))
        }
        for c in all where c.w > 1 {
            let (w, between, span) = (c.kid.widths, across * CGFloat(c.w - 1), c.x..<c.x + c.w)
            let have = Wide(out[span].map(\.least).total, out[span].map(\.liked).total)
            for i in span {
                out[i].least += max(0, (w.least - between - have.least) / CGFloat(c.w))
                out[i].liked += max(0, (w.liked - between - have.liked) / CGFloat(c.w))
            }
        }
        if isEven { out = out.map { _ in Wide(out.map(\.least).most, out.map(\.liked).most) } }
        return out
    }
    private func columns(_ room: CGFloat) -> [CGFloat] {
        let wide = wide()
        let room = room - gaps(across, wide.count)
        if isEven { return wide.map { _ in room / CGFloat(wide.count) } }
        var out = share(wide, room)
        let extra = max(0, room - out.total)
        let grows = Set(shown.filter { $0.w == 1 && $0.kid.hexpand }.map(\.x))
        for i in grows { out[i] += extra / CGFloat(grows.count) }
        return out
    }
    private func span(_ sizes: [CGFloat], _ from: Int, _ n: Int, _ gap: CGFloat) -> CGFloat {
        sizes[from..<min(from + n, sizes.count)].total + gap * CGFloat(n - 1)
    }
    private func rows(_ columns: [CGFloat]) -> [CGFloat] {
        let all = shown
        var out = [CGFloat](repeating: 0, count: all.map { $0.y + $0.h }.max() ?? 0)
        for c in all where c.h == 1 { out[c.y] = max(out[c.y], c.kid.height(at: span(columns, c.x, c.w, across))) }
        return out
    }
    override func measure() -> Wide {
        let wide = wide()
        let between = gaps(across, wide.count)
        return Wide(wide.map(\.least).total + between, wide.map(\.liked).total + between)
    }
    override func tall(at width: CGFloat) -> CGFloat {
        let rows = rows(columns(width))
        return rows.total + gaps(down, rows.count)
    }
    override func arrange(in at: CGRect) {
        let columns = columns(at.width)
        let rows = rows(columns)
        for c in shown {
            let x = columns[..<c.x].total + across * CGFloat(c.x)
            let y = rows[..<c.y].total + down * CGFloat(c.y)
            let spot = CGRect(at.minX + x, at.minY + y, span(columns, c.x, c.w, across), span(rows, c.y, c.h, down))
            c.kid.allocate(spot.mirrored(in: at))
        }
    }
}

/// One part that fills the place and says how large it is, with others lying on it.
class Overlay: View {
    override func measure() -> Wide { kids.first?.widths ?? Wide() }
    override func tall(at width: CGFloat) -> CGFloat { kids.first?.height(at: width) ?? 0 }
    override func arrange(in at: CGRect) { shownKids.forEach { $0.allocate(at) } }
}
/// Holds one part, or none.
class Bin: Overlay {
    convenience init(_ child: View?) {
        self.init()
        self.child = child
    }
    var child: View? {
        get { kids.first }
        set {
            clear()
            if let newValue { add(newValue) }
        }
    }
}

/// Parts at places of their own.
final class Fixed: View {
    private var spots: [(kid: Weakly<View>, at: CGPoint)] = []
    func put(_ kid: View, _ at: CGPoint) {
        spots.removeAll { $0.kid.it == nil || $0.kid.it === kid }
        spots.append((Weakly(kid), at))
        if kid.parent === self { resize() } else { add(kid) }
    }
    private var here: [(View, CGPoint)] {
        spots.compactMap { s in s.kid.it.flatMap { $0.parent === self && $0.isVisible ? ($0, s.at) : nil } }
    }
    override func measure() -> Wide {
        let w = here.map { $1.x + $0.widths.liked }.most
        return Wide(w, w)
    }
    override func tall(at width: CGFloat) -> CGFloat { here.map { $1.y + $0.height(at: $0.widths.liked) }.most }
    override func arrange(in at: CGRect) {
        for (k, p) in here {
            let w = k.widths.liked
            k.allocate(CGRect(at.minX + p.x, at.minY + p.y, w, k.height(at: w)))
        }
    }
}

/// No wider than this, in the middle of its place.
final class Clamp: View {
    private let most: CGFloat
    init(_ kid: View, most: CGFloat) {
        self.most = most
        super.init()
        add(kid)
        hexpand = true
    }
    override func measure() -> Wide {
        let w = kids.first?.widths ?? Wide()
        return Wide(min(w.least, most), min(w.liked, most))
    }
    override func tall(at width: CGFloat) -> CGFloat { kids.first?.height(at: min(width, most).rounded(.down)) ?? 0 }
    override func arrange(in at: CGRect) {
        let w = min(at.width, most).rounded(.down)
        kids.first?.allocate(CGRect(at.minX + ((at.width - w) / 2).rounded(.down), at.minY, w, at.height))
    }
}

/// Several parts of which one is shown.
final class Leaves: View {
    private var names: [(name: String, view: View)] = []
    private(set) var current = ""

    func add(_ kid: View, named name: String) {
        if names.isEmpty { current = name }
        names.append((name, kid))
        kid.isVisible = name == current
        add(kid)
    }
    func child(_ name: String) -> View? { names.first { $0.name == name }?.view }
    func take(_ kid: View) {
        names.removeAll { $0.view === kid }
        remove(kid)
    }
    func show(_ name: String) {
        guard current != name else { return }
        current = name
        for n in names { n.view.isVisible = n.name == name }
    }
    override func measure() -> Wide { shownKids.first?.widths ?? Wide() }
    override func tall(at width: CGFloat) -> CGFloat { shownKids.first?.height(at: width) ?? 0 }
    override func arrange(in at: CGRect) { shownKids.first?.allocate(at) }
}

/// Two parts beside one another, or the second below the first when there is less room than `least`.
final class Beside: View {
    private let side, gap, room: CGFloat
    init(_ main: View, _ side: View, width: CGFloat, gap: CGFloat, least: CGFloat) {
        (self.side, self.gap, room) = (width, gap, least)
        super.init()
        add(main)
        add(side)
    }
    override func measure() -> Wide {
        let w = shownKids.map(\.widths)
        return Wide(w.map(\.least).most, w.map(\.liked).total + gap)
    }
    override func tall(at width: CGFloat) -> CGFloat {
        let k = shownKids
        if k.count == 2, width >= room { return max(k[0].height(at: width - side - gap), k[1].height(at: side)) }
        return k.map { $0.height(at: width) }.total + gaps(gap, k.count)
    }
    override func arrange(in at: CGRect) {
        let k = shownKids
        if k.count == 2, at.width >= room {
            let main = at.width - side - gap
            k[0].allocate(CGRect(at.minX, at.minY, main, at.height).mirrored(in: at))
            k[1].allocate(CGRect(at.minX + main + gap, at.minY, side, k[1].height(at: side)).mirrored(in: at))
            return
        }
        var y = at.minY
        for k in k {
            let h = k.height(at: at.width)
            k.allocate(CGRect(at.minX, y, at.width, h))
            y += h + gap
        }
    }
}

/// A list and what is picked from it: beside one another, or one at a time where there is little room.
final class Master: View {
    private let wide, room: CGFloat
    private(set) var isNarrow = false
    private var whenNarrow: [() -> Void] = []
    /// The picked thing is what is shown while there is room for one.
    var showsContent = false { didSet { resize() } }

    init(_ list: View, _ body: View, width: CGFloat, least: CGFloat) {
        (wide, room) = (width, least)
        super.init()
        add(list)
        add(Separator(down: true))
        add(body)
    }
    func onNarrow(_ act: @escaping () -> Void) { whenNarrow.append(act) }
    override func measure() -> Wide {
        let w = kids.map(\.widths.least).most
        return Wide(w, max(w, room))
    }
    override func tall(at width: CGFloat) -> CGFloat { kids.map { $0.height(at: min(width, wide)) }.most }
    override func arrange(in at: CGRect) {
        let narrow = at.width < room
        if narrow != isNarrow {
            isNarrow = narrow
            later { [weak self] in self?.whenNarrow.forEach { $0() } }
        }
        let (list, edge, body) = (kids[0], kids[1], kids[2])
        list.ns.isHidden = narrow && showsContent
        edge.ns.isHidden = narrow
        body.ns.isHidden = narrow && !showsContent
        if narrow {
            list.allocate(at)
            body.allocate(at)
            return
        }
        list.allocate(CGRect(at.minX, at.minY, wide, at.height).mirrored(in: at))
        edge.allocate(CGRect(at.minX + wide, at.minY, 1, at.height).mirrored(in: at))
        body.allocate(CGRect(at.minX + wide + 1, at.minY, at.width - wide - 1, at.height).mirrored(in: at))
    }
}

final class Separator: View {
    private let isDown: Bool
    init(down: Bool = false) {
        isDown = down
        super.init()
    }
    override func measure() -> Wide { Wide(1, 1) }
    override func tall(at width: CGFloat) -> CGFloat { 1 }
    override func paintOwn(_ size: CGSize) {
        Tint(.edge).color.setFill()
        NSBezierPath.fill(isDown ? CGRect(0, 0, 1, size.height) : CGRect(0, 0, size.width, 1))
    }
}
/// Nothing but a drawing.
final class Canvas: View {
    init(_ draw: ((CGSize) -> Void)? = nil) {
        super.init()
        if draw != nil { drawing = draw }
    }
}
