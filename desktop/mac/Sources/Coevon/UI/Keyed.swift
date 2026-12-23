// Lists that are told what they should show and change only the rows that differ, so what the person opened, typed or
// scrolled in the others stays. And a subject's parts, as a row of tags or as rows that open in place.

import AppKit
import CoevonCore

/// What a row is made from, as one word to compare.
func version(_ parts: Any?...) -> String {
    parts.reduce(into: Words.current) { v, p in v += "|" + (p.map { String(describing: $0) } ?? "") }
}

@MainActor struct Item {
    var key: String
    var version: String
    var build: () -> View
    init(_ key: String, _ version: String, _ build: @escaping () -> View) { (self.key, self.version, self.build) = (key, version, build) }
}

@MainActor final class Keyed {
    let root: View
    private var rows: [String: (version: String, view: View)] = [:]
    init(_ root: View) { self.root = root }
    convenience init(_ gap: CGFloat = 0) { self.init(col(gap)) }

    func show(_ items: [Item]) {
        let keep = Set(items.map(\.key))
        for (key, row) in rows where !keep.contains(key) {
            root.remove(row.view)
            rows[key] = nil
        }
        for (at, i) in items.enumerated() {
            let old = rows[i.key]
            let view = old?.version == i.version ? old!.view : i.build()
            if let old, old.view !== view { root.remove(old.view) }
            rows[i.key] = (i.version, view)
            if at >= root.kids.count || root.kids[at] !== view { root.insert(view, at: at) }
        }
    }
    func clear() {
        rows = [:]
        root.clear()
    }
}

// MARK: - A subject's parts

struct Tag {
    var id: String
    var icon: String
    var name: String
    var version: String
    var count = ""
    var tone = "neutral"
    /// Something here needs the person, so it opens once for each new count.
    var isProblem = false
    var pinTip: String?
    /// The heading it stands under, in a list with headings.
    var group = ""
    var build: () -> View

    init(
        _ id: String, _ icon: String, _ name: String, _ version: String, count: (String, String) = ("neutral", ""), problem: Bool = false,
        pinTip: String? = nil, group: String = "", _ build: @escaping () -> View
    ) {
        (self.id, self.icon, self.name, self.version, self.build) = (id, icon, name, version, build)
        (tone, self.count) = count
        (isProblem, self.pinTip, self.group) = (problem, pinTip, group)
    }
    fileprivate var said: String { count.isEmpty ? name : "\(name) \(count)" }
}

/// Its parts as a row of tags. One is open at a time, unless the person pins it; a new problem opens its own.
@MainActor final class Tags {
    let root: Stack
    private let bar = Flow()
    private let sections: Keyed
    private var tags: [Tag] = []
    private var buttons: [(id: String, button: Toggle)] = []
    private var current: String?
    private var pinned: Set<String>
    private var shown: Set<String> = []
    private var subject = ""
    private var isFilling = false

    init(columns: Int = 1, pinned: [String] = []) {
        let list: View = columns > 1 ? Columns(12, most: columns, least: 420, even: false) : col(12)
        root = col(12, bar, list)
        sections = Keyed(list)
        self.pinned = Set(pinned)
    }
    func show(_ subject: String, _ next: [Tag], first: String? = nil) {
        if self.subject != subject {
            (self.subject, current, shown) = (subject, first, [])
        }
        if let c = current, !next.contains(where: { $0.id == c }) { current = nil }
        for t in next where t.isProblem {
            if shown.insert("\(t.id)|\(t.count)").inserted, !pinned.contains(t.id) { current = t.id }
        }
        tags = next
        draw()
    }
    private func isOpen(_ id: String) -> Bool { current == id || pinned.contains(id) }
    func toggle(_ index: Int) -> Bool {
        guard tags.indices.contains(index) else { return false }
        press(tags[index].id)
        return true
    }
    private func press(_ id: String) {
        let opening = !isOpen(id)
        pinned.remove(id)
        current = opening ? id : nil
        draw()
    }
    private func pin(_ id: String) {
        if pinned.remove(id) != nil {
            current = id
        } else {
            pinned.insert(id)
            if current == id { current = nil }
        }
        draw()
    }
    private func draw() {
        isFilling = true
        defer { isFilling = false }
        if buttons.map(\.id) != tags.map(\.id) {
            // The keyboard stays on the tag it was on.
            let held = buttons.first { $0.button.hasFocus }?.id
            bar.clear()
            buttons = tags.map { t in
                let b = Toggle().wear("pill-tag")
                b.whenToggled { [weak self] in if let self, !self.isFilling { self.press(t.id) } }
                bar.add(b)
                if held == t.id { later { b.focus() } }
                return (t.id, b)
            }
        }
        for (i, (t, (_, b))) in zip(tags, buttons).enumerated() {
            let open = isOpen(t.id)
            b.child = row(
                6, Kit.icon(t.icon), Label(t.name), t.count.isEmpty ? nil : Kit.pill(t.tone, t.count),
                Kit.quietIcon(open ? "chevron.up" : "chevron.down", 12))
            b.isOn = open
            let does = tr(open ? "tags-close" : "tags-open-2")
            b.tip = i < 6 ? tr("tags-alt", ["open": does, "index": i + 1]) : does
            b.call(t.said)
        }
        let open = tags.filter { isOpen($0.id) }
        sections.root.isVisible = !open.isEmpty
        sections.show(
            open.map { t in
                let isPinned = pinned.contains(t.id)
                let tip = isPinned ? tr("tags-unpin", ["name": t.name]) : t.pinTip ?? tr("tags-pin-so-stays-open", ["name": t.name])
                return Item(t.id, version(isPinned, t.version)) {
                    let pin = Kit.iconButton("pin", tip) { [weak self] in self?.pin(t.id) }
                    pin.set("accent", isPinned)
                    return Kit.inset(col(8, Kit.split(Kit.strong(t.name).align(nil, .center), pin), t.build()))
                }
            })
    }
}

/// Its parts as rows that open in place, any number at a time. Each says its state on the right, so most need no opening.
/// A new problem opens its own row once.
@MainActor final class Sections {
    @MainActor private final class Row {
        let icon = Kit.icon("")
        let arrow = Kit.quietIcon("chevron.down", 14)
        let name = Kit.strong("").oneLine()
        let summary = Bin().grow().align(.end)
        let head = Button().wear("flat", "section-head")
        let fold = Bin().visible(false)
        let card: Stack
        var said: String?
        var built: String?

        init(_ press: @escaping () -> Void) {
            card = col(0, head, fold).wear("card")
            head.child = row(12, icon, name, summary, arrow)
            head.whenClicked(press)
        }
        func clear() {
            fold.isVisible = false
            fold.child = nil
            built = nil
        }
    }
    let root = col(6)
    private var rows: [String: Row] = [:]
    private var headings: [String: Label] = [:]
    private var open: Set<String> = []
    private var shown: Set<String> = []
    private let first: [String]
    private var items: [Tag] = []
    private var subject: String?

    /// `first` are open when a new subject is shown.
    init(first: [String] = []) { self.first = first }

    func show(_ subject: String, _ next: [Tag], first wanted: String? = nil, collapsed: Bool = false) {
        if self.subject != subject {
            self.subject = subject
            open = collapsed ? [] : Set(first)
            shown = []
            rows.values.forEach { $0.clear() }
        }
        if let f = wanted, shown.insert("first|\(f)").inserted { open.insert(f) }
        for t in next where t.isProblem && !collapsed {
            if shown.insert("\(t.id)|\(t.count)").inserted { open.insert(t.id) }
        }
        items = next
        draw()
    }
    func open(_ id: String) {
        guard items.contains(where: { $0.id == id }) else { return }
        if open.insert(id).inserted { draw() }
        rows[id]?.card.intoView()
    }
    func toggle(_ index: Int) -> Bool {
        guard items.indices.contains(index) else { return false }
        press(items[index].id)
        return true
    }
    func clear() {
        subject = nil
        items = []
        draw()
    }
    private func press(_ id: String) {
        if open.remove(id) == nil { open.insert(id) }
        draw()
    }
    private func draw() {
        var wanted: [View] = []
        var group = ""
        for (i, t) in items.enumerated() {
            if !t.group.isEmpty, t.group != group {
                group = t.group
                let heading = headings[group] ?? Kit.strong(group)
                headings[group] = heading
                wanted.append(heading.margin(wanted.isEmpty ? 0 : 18, 4, 2))
            }
            let r = rows[t.id] ?? Row { [weak self] in self?.press(t.id) }
            rows[t.id] = r
            fill(r, t, i)
            wanted.append(r.card)
        }
        for k in root.kids where !wanted.contains(where: { $0 === k }) { root.remove(k) }
        for (id, r) in rows where !items.contains(where: { $0.id == id }) { r.clear() }
        for (at, w) in wanted.enumerated() where at >= root.kids.count || root.kids[at] !== w { root.insert(w, at: at) }
    }
    private func fill(_ r: Row, _ t: Tag, _ index: Int) {
        let isOpen = open.contains(t.id)
        r.icon.name = t.icon
        r.name.text = t.name
        r.arrow.name = isOpen ? "chevron.up" : "chevron.down"
        let summary = "\(t.tone)|\(t.count)"
        if r.said != summary {
            r.said = summary
            r.summary.child = t.count.isEmpty ? nil : (t.tone == "neutral" ? Kit.hint(t.count) : Kit.tone(t.tone, t.count)).oneLine()
        }
        r.head.call(t.said)
        let said = t.count.isEmpty ? t.name : tr("section-summary", ["name": t.name, "summary": t.count])
        let does = tr(isOpen ? "section-collapse" : "section-expand")
        r.head.tip = index < 6
            ? tr("section-tip-shortcut", ["summary": said, "action": does, "number": index + 1])
            : tr("section-tip", ["summary": said, "action": does])
        // A closed part holds nothing, so what it shows is made anew when it opens again.
        guard isOpen else { return r.clear() }
        let now = version(t.version)
        if r.built != now || r.fold.child == nil {
            r.built = now
            r.fold.child = col(0, Separator(), col(0, t.build()).wear("section-body"))
        }
        r.fold.isVisible = true
    }
}
