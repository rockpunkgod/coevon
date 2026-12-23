// One part of the project as a card: what it is, what it leads to, and whether an agent may change it.

import CoevonCore

@MainActor enum GuideCard {
    struct Place {
        var i: Int
        var isOn, isHeld: Bool
    }

    /// Nine parts a column: eight for the card and one for the arrow before the next.
    static func line(_ d: MapData, _ g: Guide, _ places: [Place], _ across: Int, _ context: Set<Int>?) -> View {
        let grid = Grid(even: true)
        for (n, p) in places.enumerated() {
            if n > 0 {
                let before = places[n - 1].i
                // A column with nothing in it would not keep its width.
                let leads = g.next(before).contains(p.i)
                let arrow = Kit.quietIcon("chevron.right", 16).align(nil, .center).tipped("\(g.name(before)) → \(g.name(p.i))")
                grid.attach(leads ? arrow : Kit.space(), n * 9 - 1, 0)
            }
            grid.attach(card(d, g, p, before: places.dropFirst(n + 1).first?.i, context), n * 9, 0, 8)
        }
        // The last line is as wide as the others.
        for n in places.count..<max(across, places.count) {
            for at in 0..<9 { grid.attach(Kit.space(), n * 9 - 1 + at, 0) }
        }
        // The cards push their buttons down to the end of the line, not of the page.
        return grid.growDown(false)
    }

    private static func symbol(_ x: GuideGroup) -> String {
        switch x.topic {
        case "order": return "list.bullet"
        case "cart", "checkout": return "shippingbox"
        case "payment": return "creditcard"
        case "refund": return "arrow.uturn.backward"
        case "email": return "envelope"
        case "profile", "login": return "person.crop.circle"
        case "settings": return "gearshape"
        case "search": return "magnifyingglass"
        case _ where !x.page.isEmpty: return "globe"
        case "database": return "cylinder.split.1x2"
        default: return "puzzlepiece.extension"
        }
    }
    static func short(_ l: Label, _ tip: String) -> Label {
        l.lines = 2
        l.cuts = true
        return l.tipped(tip)
    }

    private static func card(_ d: MapData, _ g: Guide, _ p: Place, before next: Int?, _ context: Set<Int>?) -> View {
        let (i, x, name) = (p.i, g.doc.groups[p.i], g.name(p.i))
        let isFixed = x.files.isEmpty
        let (word, tone, does) =
            isFixed ? ("guide-readonly", "", "guide-readonly")
            : p.isOn && p.isHeld ? ("guide-pending", "warn", "guide-unpick")
            : p.isOn ? ("guide-green", "success", "guide-lock") : ("guide-red", "danger", "guide-unlock")
        let allow = Toggle().wear("flat", "bare")
        allow.child = Kit.pill(tone, tr(word))
        allow.isOn = p.isOn
        allow.isSensitive = !isFixed
        allow.named("\(name) · \(tr(word))").tipped(tr(does))
        allow.whenClicked { [weak allow] in if let allow { app.pages.guide.pick(i, allow.isOn) } }

        let title = short(Kit.strong(name), name == x.name ? name : "\(name)\n\(x.name)")
        let purpose = x.automatic ? nil : x.ids.lazy.map(d.title).first { !$0.isEmpty && $0 != x.name && $0 != x.title }
        let label = purpose ?? g.description(i, among: context)
        let about = label.isEmpty || label == name ? nil : short(Kit.hint(label), label)
        var more: [String] = []
        for n in g.next(i) where n != next && context?.contains(n) != false {
            let n = g.name(n)
            if more.count < 2, !more.contains(n), !label.lowercased().contains(n.lowercased()) { more.append(n) }
        }
        let leads = more.isEmpty ? nil : "→ \(joined(more))"

        let isMapped = x.readOnlyFile == nil
        let show = { GuideEvidence.show(d, g, i) }
        let inspect = Kit.ghost("magnifyingglass", tr("guide-details")) {
            guard isMapped else { return show() }
            app.turn(to: "graph")
            app.pages.graph.drill.enter(x.drill)
        }
        let second = isMapped
            ? Kit.iconButton("arrow.up.forward.square", tr("guide-evidence"), show)
            : Kit.iconButton("plus", tr("guide-pin")) { go { await GuideEvidence.add(d, g, i) } }
        let foot = wrap(inspect, second.visible(!x.evidenceOnly)).align(nil, .end).growDown()
        let c = Kit.card(col(
            8, Kit.split(Kit.quietIcon(symbol(x), 20).align(.start), allow), title, about,
            leads.map { short(Kit.hint($0), $0) }, foot)).wear("part")
        if p.isOn { c.wear(p.isHeld ? "part-held" : "part-free") }
        return c
    }
}
