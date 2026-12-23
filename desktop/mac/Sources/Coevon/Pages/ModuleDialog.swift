// The form that adds an interface to the map.

import CoevonCore
import Foundation

@MainActor final class ModuleDialog {
    static func add() {
        guard let d = app.data else { return }
        let form = ModuleDialog(d)
        form.panel.content.hold(form)
        app.present(form.panel)
        later { form.panel.content.focusFirst() }
    }

    private let d: MapData
    private let panel = Panel(tr("modules-add-module"), width: 520)
    private let id = Field(placeholder: tr("modules-for-example-uart-debug"))
    private let name = Field(placeholder: tr("modules-for-example-debug-serial"))
    private let kind = Field(placeholder: tr("modules-for-example-serial-port"))
    private let group: Field
    private let what = Area(placeholder: tr("modules-what-module-offers-who"), least: 60, most: 120)
    private let code = Area(placeholder: "drivers/uart.c\napi/pay.ts:createOrder", least: 72, most: 140)
    private let error = Kit.tone("danger", "").visible(false)
    private let heading = Kit.hint("")
    private let add = Kit.primary("", tr("modules-add"))
    private var picked: [String]
    private var isBusy = false

    private init(_ d: MapData) {
        self.d = d
        picked = app.sel.filter(d.isStep)
        let groups = d.modules.map(\.group).reduce(into: [String]()) { if !$1.isEmpty, !$0.contains($1), $0.count < 3 { $0.append($1) } }
        group = Field(
            placeholder: groups.isEmpty ? tr("modules-leave-empty-for-other") : tr("modules-for-example-leave-empty", ["join": joined(groups)]))
        code.view.monospace()
        code.view.leftToRight()
        let isAtRoot = d.root.isEmpty || d.root == "."
        for v in [
            Kit.field(tr("modules-id-required"), id), Kit.field(tr("modules-name-required"), name),
            Kit.field(tr("modules-kind-optional"), kind), Kit.field(tr("modules-group-optional"), group),
            Kit.field(tr("modules-what-does-optional"), what), Kit.field(tr("panels-code-locations-optional-one"), code),
            Kit.hint(isAtRoot ? tr("modules-paths-relative-map-s") : tr("modules-paths-relative-map-s-2", ["root": d.root])),
            heading, steps(), error,
        ] { panel.content.add(v) }
        count()
        panel.cancels()
        panel.buttons.add(add)
        add.beDefault()
        add.whenClicked { [weak self] in self?.submit() }
    }
    private func count() {
        heading.text = picked.isEmpty
            ? tr("modules-related-steps-optional") : tr("modules-related-steps-optional-picked", ["count": picked.count])
    }
    private func steps() -> View {
        if d.nodes.isEmpty { return Kit.hint(tr("modules-map-has-no-steps")) }
        let all = d.nodes.map { n in
            let title = n.title.isEmpty ? n.id : n.title
            let stage = d.stage(of: n.id)?.name ?? ""
            let c = Check()
            c.child = col(0, Kit.text(title).oneLine(), Kit.hint(stage.isEmpty ? n.id : "\(stage) · \(n.id)").oneLine())
            c.call(title)
            c.isOn = picked.contains(n.id)
            c.whenToggled { [weak self, weak c] in
                guard let self, let c else { return }
                picked.removeAll { $0 == n.id }
                if c.isOn { picked.append(n.id) }
                count()
            }
            return c
        }
        return Kit.scrollDown(col(6, all).margin(8, 10, 8), 220).wear("area")
    }
    private func complain(_ words: String, _ at: View? = nil) {
        error.text = words
        error.isVisible = true
        app.announce(words)
        if let at { at.focus() } else { error.intoView() }
    }

    /// Where code is, checked before the engine sees it: relative to the map's root and inside it. The first line that is not.
    private func locations() -> (all: [String], wrong: String?) {
        var out: [String] = []
        for raw in code.text.split(whereSeparator: \.isNewline) {
            let line = String(raw).trimmed.replacingOccurrences(of: "\\", with: "/")
            if line.isEmpty { continue }
            let parts = splitAnchor(line).file.split(separator: "/", omittingEmptySubsequences: false)
            let hasDrive = line.dropFirst().first == ":" && line.first?.isLetter == true && line.first?.isASCII == true
            if hasDrive || line.hasPrefix("/") || line.hasPrefix("~") || parts.contains("..") { return (out, String(raw).trimmed) }
            if !out.contains(line) { out.append(line) }
        }
        return (out, nil)
    }
    private func submit() {
        if isBusy { return }
        guard let now = app.data, samePath(now.path, d.path) else {
            add.isSensitive = false
            return complain(tr("modules-map-s-open-has"))
        }
        let (own, called) = (id.trimmed, name.trimmed)
        if own.isEmpty { return complain(tr("modules-enter-module-id"), id) }
        if own.contains(where: \.isWhitespace) { return complain(tr("modules-module-id-can-t"), id) }
        if now.has(own) { return complain(tr("modules-map-already-has-module", ["id": own]), id) }
        if called.isEmpty { return complain(tr("modules-enter-module-name"), name) }
        let (lines, wrong) = locations()
        if let wrong { return complain(tr("modules-code-locations-must-be", ["trim": wrong]), code.view) }
        let module = Engine.NewModule(
            id: own, name: called, kind: kind.trimmed, group: group.trimmed, what: what.trimmed, code: lines, steps: picked)
        error.isVisible = false
        enable(false)
        go { [self] in
            do {
                try await Engine.add(module, to: d.path)
                enable(true)
                panel.close()
                await app.moduleAdded(d.path, module.id)
            } catch {
                enable(true)
                complain(tr("modules-not-added", ["message": error.said]))
            }
        }
    }
    private func enable(_ on: Bool) {
        isBusy = !on
        panel.content.isSensitive = on
        panel.canClose = on
        add.isSensitive = on
        add.label = tr(on ? "modules-add" : "modules-adding")
    }
}
