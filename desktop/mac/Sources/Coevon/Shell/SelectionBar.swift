// What can be done with the steps and interfaces picked on the map, floating above it.

import CoevonCore

@MainActor final class SelectionBar {
    let root = Bin().align(.center, .end).visible(false)
    private let label = Label("").wear("heading").oneLine().most(chars: 20)
    private let count = Kit.hint("").oneLine()
    private let down, up: Toggle
    private let require: Button
    private let words: [Label]
    private let line: Stack

    init() {
        var words: [Label] = []
        func dress<B: Button>(_ b: B, _ icon: String, _ said: String, _ tip: String) -> B {
            let l = Label(said)
            words.append(l)
            b.child = row(6, Kit.icon(icon), l)
            return b.wear("flat").called(said).tipped(tip)
        }
        func button(_ icon: String, _ said: String, _ tip: String, _ act: @escaping () -> Void) -> Button {
            let b = dress(Button(), icon, tr(said), tr(tip))
            b.whenClicked(act)
            return b
        }
        // The state is the map's, not the button's: it is set again when the map says so.
        func trace(_ icon: String, _ said: String, _ direction: String, _ tip: String) -> Toggle {
            let b = dress(Toggle(), icon, tr(said), tr(tip))
            b.whenClicked { app.set(trace: direction) }
            return b
        }
        label.margins.left = 8
        down = trace("arrow.down", "details-downstream", "down", "details-what-changing-would-reach")
        up = trace("arrow.up", "details-upstream", "up", "details-what-depends-on-u")
        let boundary = button("stethoscope", "boundary-title", "boundary-select") { SignalsPanel.show(boundary: true) }
        let ask = button("bubble.left", "selection-ask-button", "selection-ask-about-selection-read") {
            go { await app.ask(about: "Ask") }
        }
        require = button("doc.badge.plus", "selection-raise-requirement", "selection-raise-requirement-about-selection") {
            go { await app.ask(about: "Business") }
        }
        let add = button("plus", "details-add-do", "selection-add-do-list-ctrl") { go { await app.addToTodo() } }
        line = row(
            2, label, count, down, up, boundary, ask, require, add,
            Kit.iconButton("doc.on.doc", tr("selection-copy-change-order-ctrl")) { app.copyBrief() },
            Kit.iconButton("xmark", tr("selection-clear-selection")) { app.clearSelection() }
        ).wear("floating").called(tr("selection-actions-on-selection"))
        self.words = words
        root.child = line
    }
    /// Its words go first when there is little room, then the selection's name.
    func fit() {
        let room = (root.parent?.size.width ?? 0) - 24
        if room <= 0 { return }
        for level in 0..<3 {
            words.forEach { $0.isVisible = level == 0 }
            label.isVisible = level < 2
            count.isVisible = level < 2 && !count.text.isEmpty
            if line.widths.liked <= room { return }
        }
    }
    func refresh(_ isOnMap: Bool) {
        let p = app.picked
        let open = isOnMap && !p.sel.isEmpty
        if open {
            label.text = app.data?.label(p.sel) ?? ""
            count.text = p.sel.count > 1 ? tr("tasks-text-9", ["count": p.sel.count]) : ""
            down.isOn = p.trace == "down"
            up.isOn = p.trace == "up"
            require.isVisible = app.isStrict
            fit()
        }
        root.isVisible = open
    }
}
