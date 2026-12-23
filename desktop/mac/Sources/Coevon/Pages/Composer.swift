// The change order the person writes for what is selected: how to change it, what matters, and a note.

import CoevonCore

@MainActor final class Composer {
    private struct Parts {
        var outer: Expander
        var action: DropDown
        var goals: [Toggle]
        var note: Area
        var copy, add: Button
        var preview: Expander
        var order: Label
    }
    private var parts: Parts?
    private var isOpen = false
    /// The controls are being told what is kept, rather than used.
    private var isFilling = false

    /// Made again when the language changes; what was written is kept with the map.
    func make() -> View {
        let action = Kit.choice(actionKinds.map { ($0.key, tr("action-\($0.key)")) }, "") { [weak self] v in
            self?.change { $0.action = v }
        }
        let goals = goalKinds.map { g in
            let b = Toggle(goalShown(g.word)).wear("pill-tag")
            b.whenToggled { [weak self, weak b] in
                guard let b else { return }
                self?.change { s in
                    s.goals = goalKinds.map(\.word).filter { $0 == g.word ? b.isOn : s.goals.contains($0) }
                }
            }
            return b
        }
        let note = Area(placeholder: tr("details-what-s-wrong-now"), least: 92, most: 220)
        note.onChange { [weak self, weak note] in if let note { self?.change { $0.note = note.text } } }
        let add = Kit.slow(.primary, "plus", tr("details-add-do")) { await app.addToTodo() }.tipped(tr("details-add-do-list-hand"))
        let copy = Kit.secondary("doc.on.doc", tr("details-copy-change-order")) { app.copyBrief() }
            .tipped(tr("details-copy-change-order-paste"))
        let order = Kit.code("", wraps: true).selectable()
        let preview = Expander(tr("details-preview-change-order"))
        preview.child = Kit.scrollCode(order, 360)
        preview.onOpen { [weak self] in self?.refresh() }
        let outer = Expander(tr("details-write-change-order"))
        outer.child = col(
            12, Kit.field(tr("details-how-change"), action.align(.fill)),
            col(4, Kit.hint(tr("details-goals-pick-any")), wrap(goals)), Kit.field(tr("details-notes"), note), wrap(add, copy), preview
        ).margin(12, 0, 0)
        outer.isOpen = isOpen
        outer.onOpen { [weak self, weak outer] in if let outer { self?.isOpen = outer.isOpen } }
        parts = Parts(outer: outer, action: action, goals: goals, note: note, copy: copy, add: add, preview: preview, order: order)
        sync()
        return Kit.card(outer).margin(16, 0, 0)
    }
    private func change(_ act: (inout MapState) -> Void) {
        if isFilling { return }
        act(&app.state)
        app.saveLater()
        refresh()
    }
    /// Shows what is kept with the map.
    func sync() {
        guard let p = parts else { return }
        let s = app.state
        isFilling = true
        let at = actionKinds.firstIndex { $0.key == s.action } ?? 0
        p.action.selected = at
        for (b, g) in zip(p.goals, goalKinds) { b.isOn = s.goals.contains(g.word) }
        if p.note.text != s.note { p.note.text = s.note }
        if !s.note.isEmpty || !s.goals.isEmpty || at > 0 { p.outer.isOpen = true }
        isFilling = false
        refresh()
    }
    func refresh() {
        guard let p = parts else { return }
        let (sel, s) = (app.sel, app.state)
        p.copy.isSensitive = !sel.isEmpty
        p.add.isSensitive = !sel.isEmpty && !p.add.isBusy
        guard p.preview.isOpen else { return }
        let order = sel.isEmpty ? nil : app.data?.brief(sel, action: s.action, goals: s.goals, note: s.note, howto: true)
        if p.order.text != order ?? "" { p.order.text = order ?? "" }
    }
}
