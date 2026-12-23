// What is selected: what it is, what waits for the person, its code, its work and its criteria, and the change order written
// from it.

import CoevonCore
import Foundation

@MainActor final class DetailsPane {
    /// The forms whose words are kept while the person looks elsewhere.
    enum Form: String { case criteria, tests }
    /// What was typed for one item and not written into the map yet, or said about it. By the item's place.
    struct Kept {
        var criteria: [String: [String]] = [:]
        var tests: [String: String] = [:]
        var said: [String: [Form: (words: String, isProblem: Bool)]] = [:]
        /// By title: the words about what was sent.
        var notices: [String: [String: String]] = [:]
    }

    let root: View
    private let list = Keyed()
    private let sections = Sections()
    private let composer = Composer()
    /// The parts that change while the person may be typing in them.
    private weak var asks: Keyed?
    private weak var results: Keyed?
    private weak var evidence: Keyed?
    var takes: [String: TakePreviewState] = [:]
    var kept = Kept()
    private var shown = ""

    init() { root = Kit.scroll(list.root.margin(12, 16, 24)) }

    /// An item of one map.
    static func place(_ d: MapData, _ id: String) -> String { "\(d.path)|\(id)" }
    static func show(_ id: String) {
        app.select([id])
        app.reveal(id)
    }

    func refresh() {
        guard let d = app.data else { return list.show([]) }
        if let layer = app.pages.graph.drill.layer, layer.text("kind") == "function" {
            sections.clear()
            return list.show([Item("function", version(d.serial, layer)) { FunctionDetails.make(d, layer) }])
        }
        let sel = app.sel
        if sel.isEmpty {
            sections.clear()
            return list.show([Item("nothing", version(d.serial)) { Self.nothing(d) }])
        }
        if sel.count > 1 { sections.clear() }
        list.show((sel.count == 1 ? single(d, sel[0]) : multiple(d, sel)) + [
            Item("composer", version()) { [composer] in composer.make() },
        ])
        composer.refresh()
    }

    /// Something the person sent for these items has arrived.
    func tell(_ title: String, _ ids: [String], _ words: String) {
        guard let d = app.data else { return }
        for id in ids { kept.notices[Self.place(d, id), default: [:]][title] = words }
        app.refresh()
    }
    func syncComposer() { composer.sync() }
    func open(tag id: String) {
        // The selection it belongs to is drawn first.
        after(60) { [sections] in sections.open(id) }
    }
    func toggle(_ n: Int) -> Bool { app.chrome.isPaneOpen && sections.root.parent != nil && sections.toggle(n) }
    func focusFirst() { list.root.focusFirst() }

    // MARK: One item

    private func single(_ d: MapData, _ id: String) -> [Item] {
        let place = Self.place(d, id)
        if shown != place {
            shown = place
            for (at, forms) in kept.said { kept.said[at] = forms.filter(\.value.isProblem) }
        }
        let state = app.project?.mapState
        let owners = (d.team.owners[id] ?? []).map(d.displayRole)
        var out = [Item("head", version(d.serial, id, owners, d.signals?.serial)) { Self.head(d, id, owners) }]
        // Nothing when this is no overview; otherwise whether it has a folder to open.
        let folder = state?.overview.map { $0[id]?.isEmpty == false }
        if folder != nil || !app.pages.graph.drill.isAt(id) {
            out.append(Item("enter", version(id, folder)) { Self.enter(id, isStep: d.isStep(id), folder) })
        }
        if let s = d.stage(of: id), state?.draft?.unreviewed.contains(s.id) == true { out.append(Self.unreviewed(s)) }
        for title in ["details-answer-sent", "details-proposal-handled"] {
            guard let words = kept.notices[place]?[title] else { continue }
            out.append(Item(title, version(place, words)) { [weak self] in
                let close = Kit.iconButton("xmark", tr("tags-close")) {
                    self?.kept.notices[place]?[title] = nil
                    app.refresh()
                }.align(nil, .start)
                return row(4, Forms.banner("success", tr(title), words).grow(), close).margin(12, 0, 0)
            })
        }
        sections.show(place, tags(d, id, Activity.steps(d)[id]))
        fill()
        out.append(Item("sections", "") { [sections] in sections.root.margin(16, 0, 0) })
        if d.isStep(id) { out.append(Item("beside", version(d.serial, id)) { Self.neighbours(d, id) }) }
        return out
    }

    /// The top of the pane: what the item is called, beside its short name.
    static func header(_ chip: String, _ look: String, _ name: String, _ sub: String) -> View {
        let mark = Label(chip).wear("item-chip", look, chip.count > 4 ? "caption-heading" : "heading").centered().align(nil, .start)
        return row(12, mark, col(2, Kit.title(name).selectable(), Kit.hint(sub)).grow().align(nil, .center))
    }
    private static func enter(_ id: String, isStep: Bool, _ folder: Bool?) -> View {
        if folder == false { return Kit.hint(tr("overview-folder-only")).margin(12, 0, 0) }
        let words = folder != nil ? "entry-open-map" : isStep ? "details-enter-step" : "details-enter-interface"
        let tip = folder != nil ? "overview-choose-folder" : isStep ? "details-see-functions-in-step" : "details-see-functions-use-or"
        return Kit.secondary(folder != nil ? "folder" : "arrow.down", tr(words)) {
            if app.view != "graph", app.project?.mapState?.overview == nil { app.turn(to: "graph") }
            app.pages.graph.drill.enter(id)
        }.tipped(tr(tip)).align(.start).margin(12, 0, 0)
    }
    /// A stage of a draft that nobody has looked at yet.
    private static func unreviewed(_ s: Stage) -> Item {
        Item("draft \(s.id)", version(s.name)) {
            let looked = Kit.ghost("checkmark", tr("details-stage-reviewed", ["id": s.id])) { go { await Entry.reviewDraft([s.id]) } }
            return col(
                4, Kit.hint(tr("details-draft-worked-out-from", ["id": s.id, "name": s.name])),
                looked.align(.start).tipped(tr("details-you-ve-looked-at"))
            ).margin(12, 0, 0)
        }
    }
    /// The step before and the one after, on the line it moves along.
    private static func neighbours(_ d: MapData, _ id: String) -> View {
        func side(_ s: Step?, _ label: String, _ none: String) -> View {
            let label = tr(label)
            let name = s.map { "\(data($0.id)) \(data($0.title))" } ?? tr("neighbour-none")
            let b = Button().wear("row-button").grow().sensitive(s != nil)
            b.child = col(2, Kit.hint(label), Kit.text(name).oneLine())
            if let s { b.whenClicked { show(s.id) } }
            return b.named(s.map { "\(label) \($0.id) \($0.title)" } ?? tr(none))
        }
        let (before, after) = d.around([id])
        let both = row(
            8, side(before, "details-previous-step", "neighbour-no-previous"), side(after, "details-next-step", "neighbour-no-next"))
        both.isEven = true
        return both.margin(16, 0, 0)
    }

    // MARK: Nothing, and more than one

    private static func nothing(_ d: MapData) -> View {
        let lanes = d.lanes.map { l in
            let note = l.note.isEmpty ? "" : tr("details-text", ["note": l.note])
            return row(
                6, Label("●").wear("lane-\(d.slot(l.id) % 6)").align(nil, .start), Kit.hint(d.laneName(l) + note).grow())
        }
        return col(
            12, Kit.title(tr("details-properties")), Kit.hint(tr("details-click-step-or-interface")),
            Kit.explain(tr("details-how-do-i-select"), tr("details-shift-click-select-run")),
            Kit.card(col(6, Kit.strong(d.project), d.doc.summary.isEmpty ? nil : Kit.hint(d.doc.summary), lanes)))
    }
    private func multiple(_ d: MapData, _ sel: [String]) -> [Item] {
        var out = [Item("head", version(d.serial, sel)) { Self.many(d, sel) }]
        let draft = app.project?.mapState?.draft?.unreviewed ?? []
        let stages = sel.compactMap { d.stage(of: $0) }.reduce(into: [Stage]()) { all, s in
            if draft.contains(s.id), !all.contains(where: { $0.id == s.id }) { all.append(s) }
        }
        out += stages.map(Self.unreviewed)
        let code = d.codeGroups(sel)
        let places = code.keys.map { file in
            let names = code[file] ?? []
            return names.isEmpty ? file : "\(file):\(joined(names))"
        }
        if !places.isEmpty {
            out.append(Item("code", version(d.serial, places)) {
                col(4, Kit.hint(tr("details-code-count", ["count": places.count])), Self.codeList(d, places)).margin(12, 0, 0)
            })
        }
        out.append(Item("reach", Self.reachVersion(d, sel)) { Kit.card(Self.reach(d, sel)).margin(16, 0, 0) })
        return out
    }
    private static func many(_ d: MapData, _ sel: [String]) -> View {
        let places = sel.map { d.stage(of: $0).map { "\($0.id) \($0.name)" } ?? tr("nav-modules") }
            .reduce(into: [String]()) { if !$0.contains($1) { $0.append($1) } }
        let run = d.contiguous(sel) ? tr("details-one-continuous-run") : ""
        return col(
            0,
            header(
                String(sel.count), "chosen", d.label(sel), tr("details-count-4", ["count": sel.count, "join": joined(places)]) + run),
            col(
                2, sel.prefix(30).map { i in Kit.link("\(i)  \(d.title(i))") { show(i) } },
                sel.count > 30 ? Kit.hint(tr("details-anchors", ["anchors": sel.count - 30])) : nil
            ).margin(16, 0, 0))
    }

    // MARK: Parts that change while they are open

    enum Live { case asks, results, evidence }
    /// A new part of that kind, filled once it has its place.
    func live(_ what: Live, gap: CGFloat = 0) -> View {
        let k = Keyed(gap)
        switch what {
        case .asks: asks = k
        case .results: results = k
        case .evidence: evidence = k
        }
        later { [weak self] in self?.fill() }
        return k.root.hold(k)
    }
    private func fill() {
        guard let d = app.data, app.sel.count == 1, let id = app.sel.first else { return }
        let run = Activity.steps(d)[id] ?? Activity.StepRun()
        asks?.show(Self.asks(d, id, run))
        results?.show(Self.results(d, id, run))
        if let evidence {
            let rows = Activity.evidence(d, module: id)
            evidence.show([Item("rows", version(rows.map { "\($0.event.id) \($0.task?.id ?? "")" })) { Runs.evidence(rows) }])
        }
    }

    /// Small buttons that each lead to another item.
    static func chips(_ rows: [(id: String, words: String, tip: String?)]) -> Flow {
        wrap(rows.map { r in
            let b = Button().wear("pill-tag").tipped(r.tip)
            b.child = Kit.text(r.words).oneLine()
            b.whenClicked { show(r.id) }
            return b
        })
    }
}
