// What can be done with a step or an interface, wherever it is shown.

import CoevonCore
import Foundation

@MainActor enum StepMenu {
    static func open(_ id: String, on part: View, at: CGPoint) {
        guard let d = app.data, d.has(id) else { return }
        if !app.picked.set.contains(id) { app.select([id], focus: id) }
        let label = d.label(app.sel)
        func trace(_ to: String) -> () -> Void { { if app.picked.trace != to { app.set(trace: to) } } }
        func show(_ icon: String, _ words: String, on page: String) -> [MenuLine] {
            app.view == page ? [] : [.item(icon, tr(words)) { app.reveal(id, on: page) }]
        }
        var m: [MenuLine] = [
            .item("arrow.down", tr("main-trace-downstream"), keys: "D", trace("down")),
            .item("arrow.up", tr("main-trace-upstream"), keys: "U", trace("up")),
            .line,
            .item("doc.on.doc", tr("details-copy-change-order"), keys: "Ctrl+C") { app.copyBrief() },
            .item("plus", tr("main-add-do-list"), keys: "Ctrl+Enter") { go { await app.addToTodo() } },
            .item("doc.on.doc", tr("main-copy-ids")) { app.copy(label, tr("main-copied", ["label": label])) },
        ]
        let isAssembly = d.doc.sources?.isEmpty == false
        if let step = d.step(id) {
            if isAssembly, step.from != nil {
                m.append(.item("pencil", tr("main-how-use")) { go { await Groups.editPlan(id) } })
            } else if !isAssembly {
                m.append(.item("folder.badge.plus", tr("main-add-new-project")) {
                    let sel = app.sel
                    go { await Groups.addToProject(sel.isEmpty ? [id] : sel) }
                })
            }
        }
        let code = d.code(of: id)
        if !code.isEmpty {
            let places = code.map { c in
                let (file, name) = splitAnchor(c)
                return name.isEmpty ? d.rootPath(file) : "\(d.rootPath(file))  \(name)"
            }
            m.append(.item("doc.on.doc", tr("details-copy-code-location-2")) {
                app.copy(places.joined(separator: "\n"), tr("details-code-location-copied"))
            })
            m.append(.more(tr("main-open-code"), code.prefix(12).map { c in .item("", c) { app.openCode(c) } }))
        }
        m.append(.line)
        let map = "point.3.connected.trianglepath.dotted"
        if d.isStep(id) {
            m += show("list.bullet", "main-show-in-flow", on: "flow") + show(map, "main-show-on-map", on: "graph")
            m.append(.item("checkmark.rectangle.stack", tr("main-select-whole-stage"), keys: "Ctrl+A") { app.selectStage(of: id) })
        } else {
            m += show("puzzlepiece.extension", "main-show-in-interfaces", on: "modules") + show(map, "main-show-on-map", on: "graph")
            let users = d.users(of: id).map(\.step)
            if let first = users.first {
                m.append(.item("checkmark.rectangle.stack", tr("main-select-use", ["count": users.count])) {
                    app.select(users, focus: first)
                })
            }
        }
        part.popMenu(at: at, m)
    }
}
