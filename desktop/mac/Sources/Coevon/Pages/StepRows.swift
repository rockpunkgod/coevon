// The rows of steps and of interfaces: the same clicks, keys and marks on both pages.

import AppKit
import CoevonCore

@MainActor final class StepRows {
    struct Row {
        var id, name: String
        /// Shown above the row, before the first of its group.
        var head: View?
        var version: String
        var build: () -> View
    }
    private let list = Stack(down: true, 2).margin(0, 12, 96)
    let root: Scroller
    private var rows: [String: (version: String, place: Bin)] = [:]
    private var order: [String] = []
    private var layout = ""

    init() { root = Kit.scroll(list) }

    func show(_ items: [Row]) {
        let layout = items.map { "\($0.id)\($0.head == nil ? "" : "#")" }.joined(separator: "|") + "\(Words.current)\(isDark)"
        if self.layout != layout {
            // Another map, or other groups: headings belong to a place in the list, so the list is made again.
            self.layout = layout
            let held = order.first { rows[$0]?.place.hasFocus == true }
            list.clear()
            rows = [:]
            order = items.map(\.id)
            for i in items {
                if let h = i.head { list.add(h) }
                let place = place(for: i.id)
                list.add(place)
                rows[i.id] = ("", place)
            }
            if let r = held.flatMap({ rows[$0]?.place }) { later { r.focus() } }
        }
        let (picked, looking) = (app.picked, Activity.view)
        let bright = looking.preview ?? picked.highlight
        for i in items {
            guard let r = rows[i.id] else { continue }
            if r.version != i.version {
                r.place.child = i.build()
                rows[i.id]?.version = i.version
            }
            let isOwn = picked.set.contains(i.id)
            r.place.set("picked", isOwn)
            let isLit = bright?.contains(i.id) != false || looking.preview == nil && isOwn
            r.place.ns.alphaValue = isLit ? 1 : 0.38
            r.place.call(i.name)
            r.place.isPickedOut = isOwn
        }
    }
    private func place(for id: String) -> Bin {
        let r = Bin().wear("row-body", "row-button")
        r.onClick { [weak r] held, times in
            r?.focus()
            if times == 2 { app.reveal(id, on: "graph") } else if times == 1 { Self.pick(id, held.shift, held.command) }
        }
        r.onMenu { [weak r] at in
            guard let r else { return false }
            r.focus()
            StepMenu.open(id, on: r, at: at)
            return true
        }
        r.onKey { [weak self] key, held in self?.press(key, held, on: id) ?? false }
        return r
    }
    /// The arrows move and pick; with the command key they only move, and the space bar then adds one at a time.
    private func press(_ key: Key, _ held: Mods, on id: String) -> Bool {
        guard let at = order.firstIndex(of: id) else { return false }
        let to: Int
        switch key {
        case .enter where held.control:
            if let r = rows[id]?.place { StepMenu.open(id, on: r, at: CGPoint(x: 48, y: r.size.height / 2)) }
            return true
        case _ where held.control: return false
        case .space:
            app.click(id, shift: held.shift, adds: held.command || held.option)
            return true
        case _ where held.option: return false
        case .up: to = max(0, at - 1)
        case .down: to = min(at + 1, order.count - 1)
        case .home: to = 0
        case .end: to = order.count - 1
        case .enter where !held.command:
            app.reveal(id, on: "graph")
            return true
        default: return false
        }
        if let r = rows[order[to]]?.place {
            r.focus()
            r.intoView()
        }
        if !held.command { Self.pick(order[to], held.shift, false) }
        return true
    }
    /// Picks a row. What is picked of the other kind stays picked, since both can be part of one change.
    private static func pick(_ id: String, _ shift: Bool, _ adds: Bool) {
        guard let d = app.data else { return }
        if shift || adds { return app.click(id, shift: shift, adds: adds) }
        let isStep = d.isStep(id)
        app.select(app.sel.filter { d.isStep($0) != isStep } + [id], focus: id)
    }
    /// Scrolls to a row, once the list has its place.
    func reveal(_ id: String) {
        guard let r = rows[id]?.place else { return }
        after(40) {
            r.focus()
            r.intoView()
        }
    }
    func focus() { (app.picked.focus.flatMap { rows[$0] } ?? order.first.flatMap { rows[$0] })?.place.focus() }

    // MARK: Marks on a row

    /// Words in the colour of a lane.
    static func colored(_ words: String, _ c: Ink, bold: Bool = false) -> Label {
        let l = Label("")
        l.set([Run(words, bold: bold, ink: Tint(.rgb(Int(c.r) << 16 | Int(c.g) << 8 | Int(c.b))))])
        return l
    }
    /// A short state with its picture, in the colour that state has on the map.
    static func badge(_ tone: String, _ words: String, _ icon: Icon? = nil, tip: String? = nil) -> Stack {
        row(4, icon.map { Kit.icon(Brush.symbolName($0), 12) }, Label(words)).wear("badge", "tone-\(tone.isEmpty ? "none" : tone)")
            .align(nil, .start).tipped(tip)
    }
    /// How far from the selection this is, along what is being traced.
    static func hops(_ id: String) -> String? {
        app.picked.traced[id].map { "\(app.picked.trace == "up" ? "↑" : "↓")\($0)" }
    }
    static func previewBadge(_ id: String) -> Stack? {
        let v = Activity.view
        guard v.preview?.contains(id) == true else { return nil }
        let mark = v.marks?[id]
        return badge(mark == .extra ? "stale" : "accent", mark.map(Activity.markLabel) ?? tr("graph-preview-reach"))
    }
}
