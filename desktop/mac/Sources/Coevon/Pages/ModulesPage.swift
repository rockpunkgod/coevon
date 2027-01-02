// The interface modules by group, what they are wired to, and the evidence kept on each; and the pins as a table.

import CoevonCore
import Foundation

@MainActor final class ModulesPage {
    let root: View
    private let rows = StepRows()
    private let bar = Keyed(), pins = Keyed(), none = Keyed(), evidence = Keyed()
    private let body = Leaves().growDown()
    private var isOnPins = false
    private var sort = (by: "pin", isDown: false)

    init() {
        pins.root.margin(0, 18, 16)
        none.root.align(nil, .center)
        body.add(rows.root, named: "rows")
        body.add(Kit.scroll(pins.root), named: "pins")
        body.add(none.root, named: "none")
        root = col(0, bar.root, body, evidence.root)
    }
    func reveal(_ id: String) {
        isOnPins = false
        refresh()
        rows.reveal(id)
    }
    func focus() {
        if app.data?.modules.isEmpty == false, !isOnPins { rows.focus() } else { root.focusFirst() }
    }

    func refresh() {
        guard let d = app.data else { return }
        let (some, hasPins) = (!d.modules.isEmpty, d.modules.contains { !$0.pins.isEmpty })
        isOnPins = isOnPins && hasPins
        let onPins = isOnPins
        body.show(!some ? "none" : onPins ? "pins" : "rows")
        bar.show([Item("bar", version(some, hasPins, onPins)) { [weak self] in self?.head(some, hasPins, onPins) ?? col(0) }])
        none.show(some ? [] : [Item("none", version()) {
            Kit.empty(
                "puzzlepiece.extension", tr("modules-none-yet"), tr("modules-none-said"),
                Kit.primary("", tr("modules-add-module"), ModuleDialog.add))
        }])
        showRows(d)
        if onPins { showPins(d) }
        let picked = app.sel.filter(d.isModule)
        evidence.show(picked.count == 1 && !onPins ? [Item("evidence \(picked[0])", version(d.path)) { Self.evidence(d, picked[0]) }] : [])
    }
    private func head(_ some: Bool, _ hasPins: Bool, _ onPins: Bool) -> View {
        let tabs = Forms.tabs([tr("modules-tab"), tr("modules-pins-tab")], onPins ? 1 : 0) { [weak self] i in
            self?.isOnPins = i == 1
            app.refresh()
        }
        let attach = Kit.ghost("paperclip", tr("modules-attach-evidence"), Self.attach).tipped(tr("modules-attach-evidence-tip"))
        let add = Kit.ghost("plus", tr("modules-add-module"), ModuleDialog.add).tipped(tr("modules-add-module-tip"))
        return Kit.split(tabs.align(.start).visible(hasPins), row(4, attach, add).visible(!onPins)).visible(some).margin(6, 18, 4)
    }

    // MARK: The modules

    private func showRows(_ d: MapData) {
        let looking = Activity.view
        var groups: [(name: String, modules: [Module])] = []
        for m in d.modules {
            let name = m.group.isEmpty ? tr("chat-other") : m.group
            if let i = groups.firstIndex(where: { $0.name == name }) { groups[i].modules.append(m) } else { groups.append((name, [m])) }
        }
        rows.show(groups.flatMap { name, modules in
            modules.enumerated().map { i, m in
                let kept = Activity.evidence(d, module: m.id)
                let said = kept.first.map { e, _ in
                    tr("modules-run-evidence-latest", [
                        "count": kept.count, "formatLabel": Runs.format(e.data.text("format")), "time": Runs.when(e.at),
                    ])
                }
                let count = Kit.hint(tr("details-text-3", ["count": modules.count])).align(nil, .end)
                return StepRows.Row(
                    id: m.id, name: tr("modules-text", ["name": m.name, "kind": kindLabel(m.kind)]),
                    head: i == 0 ? row(8, Kit.title(kindLabel(name)), count).margin(18, 4, 8) : nil,
                    version: version(
                        d.serial, isDark, said, StepRows.hops(m.id), looking.preview?.contains(m.id), looking.marks?[m.id])
                ) { Self.body(d, m, said) }
            }
        })
    }
    private static func body(_ d: MapData, _ m: Module, _ kept: String?) -> View {
        let icon = Kit.icon(Brush.symbolName(moduleIcon(m)), 20).wear("accent").align(nil, .start).margin(2, 0, 0)
        let what = m.what.isEmpty ? nil : Kit.hint(m.what)
        what?.lines = 2
        let facts = facts(d, m)
        let evidence = kept.map {
            row(6, Kit.icon("paperclip", 12).wear("accent"), Kit.tone("accent", $0).oneLine()).tipped(tr("modules-evidence-tip"))
        }
        let words = col(
            4, row(8, Kit.strong(m.name).oneLine(), Kit.hint(kindLabel(m.kind)).align(nil, .end)), what,
            facts.isEmpty ? nil : Kit.hint(facts).oneLine(), evidence)
        let side = wrap(
            StepRows.previewBadge(m.id)?.wear("ringed"), Kit.hint(users(d, m.id)).most(chars: 36),
            StepRows.hops(m.id).map { StepRows.badge("accent", $0) })
        return Kit.split(row(12, icon, words.grow()), side.align(nil, .start)).wear("row-body")
    }
    private static func word(_ v: Ordered<JSON>, _ key: String) -> String { v[key]?.word ?? "" }
    private static func facts(_ d: MapData, _ m: Module) -> String {
        var out: [String] = []
        if !m.pins.isEmpty { out.append(tr("modules-text-2", ["count": m.pins.count])) }
        if !m.irq.isEmpty {
            out.append(tr("modules-interrupts", ["join": joined(m.irq.map { "\(word($0, "name")) \(word($0, "priority"))" })]))
        }
        if !m.dma.isEmpty {
            out.append(tr("modules-dma", ["join": joined(m.dma.map { word($0, "stream") }.filter { !$0.isEmpty })]))
        }
        if !m.via.isEmpty { out.append(tr("modules-via", ["join": joined(m.via.map(d.title))])) }
        if m.config.count > 0, out.count < 2 {
            out.append(m.config.keys.prefix(3).map { "\($0)=\(word(m.config, $0))" }.joined(separator: tr("assembly-warning-sep")))
        }
        return out.joined(separator: " · ")
    }
    private static func users(_ d: MapData, _ id: String) -> String {
        let users = d.users(of: id)
        if users.isEmpty { return tr("layout-used-by-no-step") }
        return tr("modules-text-3", [
            "count": users.count, "join": joined(users.prefix(4).map(\.step)), "users": users.count > 4 ? tr("main-others") : "",
        ])
    }

    // MARK: The pins

    /// PA2 comes before PA10.
    private static func order(_ pin: String) -> String {
        let letters = pin.prefix(2)
        guard letters.count == 2, letters.first == "P", let port = letters.last, port.isASCII, port.isUppercase,
            let n = Int(pin.dropFirst(2).prefix { $0.isASCII && $0.isNumber })
        else { return pin }
        return "\(port)\(String(repeating: "0", count: max(0, 3 - String(n).count)))\(n)"
    }
    @MainActor private struct Pin {
        var pin, signal, mode, module, id: String
        func value(_ key: String) -> String { ["signal": signal, "mode": mode, "module": module][key] ?? ModulesPage.order(pin) }
    }
    private func showPins(_ d: MapData) {
        let (by, isDown) = sort
        let sel = app.sel
        pins.show([Item("table", version(d.serial, by, isDown, sel)) { [weak self] in
            let all = d.modules.flatMap { m in
                m.pins.map { Pin(pin: Self.word($0, "pin"), signal: Self.word($0, "signal"), mode: Self.word($0, "mode"), module: m.name, id: m.id) }
            }.sorted {
                let (a, b) = ($0.value(by), $1.value(by))
                return a == b ? Self.order($0.pin) < Self.order($1.pin) : isDown ? a > b : a < b
            }
            let g = Grid(24, 0).wear("table")
            let titles = [("pin", "modules-pin"), ("signal", "modules-signal"), ("mode", "modules-mode"), ("module", "modules-module")]
            for (i, (key, words)) in titles.enumerated() {
                let b = Kit.link(tr(words) + (key == by ? isDown ? " ↓" : " ↑" : "")) { [weak self] in
                    self?.sort = (key, key == by && !isDown)
                    app.refresh()
                }
                g.attach(b.wear("heading"), i, 0)
            }
            for (at, p) in all.enumerated() {
                let pick = { app.select([p.id], focus: p.id) }
                let line = Kit.button(.ghost, "", p.pin, pick).called("\(p.pin) \(p.signal)")
                line.set("picked", sel.contains(p.id))
                g.attach(line, 0, at + 1)
                for (i, l) in [Kit.text(p.signal), Kit.hint(p.mode), Kit.tone("accent", p.module)].enumerated() {
                    l.oneLine().onTap(pick)
                    g.attach(l, i + 1, at + 1)
                }
            }
            return g
        }])
    }

    // MARK: Evidence

    /// The evidence kept on a module, kept up to date while it is on screen.
    private static func kept(_ id: String) -> View {
        let list = Keyed()
        let fill = { [weak list] in
            guard let list, let d = app.data else { return }
            let rows = Activity.evidence(d, module: id)
            list.show([Item("rows", version(rows.map { "\($0.task?.id ?? "") \($0.event.id)" })) { Runs.evidence(rows) }])
        }
        fill()
        list.root.everySecond(fill)
        return list.root.hold(list)
    }
    private static func evidence(_ d: MapData, _ id: String) -> View {
        func words(_ d: MapData) -> String {
            tr("modules-run-evidence", ["title": d.title(id), "id": id, "count": Activity.evidence(d, module: id).count])
        }
        let e = Expander(words(d))
        e.child = Kit.scrollDown(col(12, kept(id), Runs.attachEvidence(id)), 260)
        e.isOpen = true
        e.everySecond { [weak e] in
            if let e, let d = app.data, case let now = words(d), e.label != now { e.label = now }
        }
        return Kit.card(e).margin(4, 18, 12)
    }
    private static func attach() {
        guard let d = app.data else { return }
        let picked = app.sel.filter(d.isModule)
        let p = Panel(tr("modules-module-run-evidence"), width: 480)
        if picked.count == 1 {
            p.content.add(Kit.text(tr("modules-run-evidence-kept-by", ["title": d.title(picked[0]), "id": picked[0]])))
            p.content.add(kept(picked[0]))
            p.content.add(Runs.attachEvidence(picked[0]))
        } else {
            p.content.add(Kit.text(tr("modules-pick-module-in-list")))
        }
        app.present(p)
    }
}
