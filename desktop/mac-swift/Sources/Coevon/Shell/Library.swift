// A search over every repository of the group, and steps from it side by side.

import Foundation
import CoevonCore

@MainActor enum Library {
    private static func open(_ map: String, _ repo: String, _ id: String?) {
        go {
            await app.open(map, repo: repo.isEmpty ? nil : repo)
            guard let id, app.data?.has(id) == true else { return }
            app.select([id])
            app.reveal(id)
        }
    }

    /// The panel, and which steps are ticked in it.
    @MainActor private final class Search {
        let panel = Panel(tr("library-title"), width: 640)
        let field = SearchField(placeholder: tr("library-placeholder"))
        let status = Kit.hint("")
        let rows = col(4)
        let compare = Kit.secondary("rectangle.split.2x1", tr("library-compare")).tipped(tr("library-compare-tip")).sensitive(false)
        var picked: [JSON] = []
        private var asked = 0

        init() {
            panel.height = 620
            field.call(tr("library-title"))
            compare.whenClicked { [weak self] in
                guard let self else { return }
                panel.forceClose()
                go { [picked] in await Library.compare(picked) }
            }
            field.onSearch { [weak self] in
                guard let self else { return }
                go { await self.search() }
            }
            for v in [field, Kit.split(status, compare), rows] as [View] { panel.content.add(v) }
            panel.content.hold(self)
        }
        private func search() async {
            asked += 1
            let (mine, query) = (asked, field.trimmed)
            guard !query.isEmpty else {
                rows.clear()
                return status.text = ""
            }
            do {
                let results = try await app.host.call("searchLibrary", ["query": .string(query)])["results"].array ?? []
                guard asked == mine else { return }
                rows.clear()
                status.text = results.isEmpty ? tr("library-none") : tr("library-found", ["count": results.count])
                app.announce(status.text)
                results.forEach { rows.add(line($0)) }
            } catch { if asked == mine { status.text = error.said } }
        }
        private func changed() {
            let n = picked.count
            compare.isSensitive = (2...4).contains(n)
            guard n > 0 else { return }
            status.text = tr("library-picked", ["count": n]) + (n > 4 ? tr("library-picked-max") : n < 2 ? tr("library-picked-more") : "")
        }
        private func line(_ r: JSON) -> View {
            let (kind, repo, title, id) = (r.text("kind"), r.text("repo"), r.text("title"), r.text("id"))
            let isStep = kind == "步骤"
            let known = ["段": "library-kind-stage", "步骤": "library-kind-step", "接口": "library-kind-module"][kind]
            let place = [known.map { tr($0) } ?? kind, repo, r.text("place")].filter { !$0.isEmpty }.joined(separator: " · ")
            let b = Button().wear("flat").align(.fill, .center).grow()
            b.child = row(
                8, Groups.dot(r.text("color")),
                col(
                    2, Kit.strong(isStep ? "\(id) \(title)" : title).oneLine(), Kit.hint(place).oneLine(),
                    r.text("what").isEmpty ? nil : Kit.hint(r.text("what"))))
            b.call(tr("library-row-name", ["title": title, "where": place]))
            b.whenClicked { [weak self] in
                if r.text("map").isEmpty { return }
                self?.panel.forceClose()
                Library.open(r.text("map"), r.text("repoPath"), kind == "段" ? nil : id)
            }
            if !isStep { return b }
            func isSame(_ e: JSON) -> Bool { e.text("repo") == repo && e.text("id") == id }
            let tick = Check().align(nil, .center).named(tr("library-tick", ["repo": repo, "id": id, "title": title]))
            tick.isOn = picked.contains(where: isSame)
            tick.whenToggled { [weak self, weak tick] in
                guard let self, let tick else { return }
                picked.removeAll(where: isSame)
                if tick.isOn { picked.append(r) }
                changed()
            }
            return row(4, tick, b)
        }
    }

    static func show() {
        guard !Groups.now.repos.isEmpty else { return app.message(tr("library-empty-group"), problem: true) }
        let s = Search()
        app.present(s.panel)
        s.field.focus()
    }

    // MARK: Side by side

    private static func count(_ e: JSON, _ key: String) -> Int { e[key].int ?? e[key].array?.count ?? 0 }
    private static func license(_ e: JSON) -> String {
        let l = e["license"]
        if l.object == nil { return tr("compare-no-license") }
        if l.text("id").isEmpty { return tr("compare-unknown-license") }
        return l.text("id") + (l["shareAlike"] == true ? tr("compare-share-alike") : "")
    }
    private static let lines: [(title: String, say: (JSON) -> String)] = [
        ("compare-size", {
            tr("compare-size-said", ["files": count($0, "files"), "functions": count($0, "functions"), "lines": count($0, "lines")])
        }),
        ("compare-interfaces", { dash(joined($0.strings("interfaces"))) }),
        ("compare-takes-from", { dash(joined($0.strings("dependsOn"))) }),
        ("compare-tests", { count($0, "tests") == 0 ? tr("compare-no-tests") : tr("compare-tests-said", ["count": count($0, "tests")]) }),
        ("compare-callers", { tr("compare-callers-said", ["count": count($0, "callers")]) }),
        ("compare-changed", { dash($0.text("changed")) }),
        ("compare-license", license),
    ]
    private static func dash(_ words: String) -> String { words.isEmpty ? "—" : words }

    private static func compare(_ picked: [JSON]) async {
        let asked = picked.map { ["repo": $0["repo"], "step": $0["id"]] as JSON }
        guard let items = await app.call("compareSteps", ["items": JSON(asked)])?["items"].array else { return }
        let panel = Panel(tr("compare-title"), width: CGFloat(240 + 190 * items.count))
        let table = Grid(16, 10)
        for (i, l) in lines.enumerated() {
            let title = Kit.hint(tr(l.title)).align(nil, .start)
            title.wraps = false
            table.attach(title, 0, i + 1)
        }
        for (c, e) in items.enumerated() {
            let head = row(
                6, Groups.dot(e.text("color")),
                col(2, Kit.strong("\(e.text("step")) \(e.text("title"))"), Kit.hint(e.text("repo")).oneLine())
            ).grow()
            head.least.width = 150
            table.attach(head, c + 1, 0)
            for (i, l) in lines.enumerated() { table.attach(Kit.text(l.say(e)).selectable().align(nil, .start), c + 1, i + 1) }
            guard let source = picked.first(where: { $0.text("repo") == e.text("repo") && $0.text("id") == e.text("step") }) else { continue }
            let b = Kit.ghost("", tr("compare-open")) { [weak panel] in
                panel?.forceClose()
                if !source.text("map").isEmpty { open(source.text("map"), source.text("repoPath"), source.text("id")) }
            }
            b.call(tr("compare-open-name", ["repo": e.text("repo"), "id": e.text("step")]))
            table.attach(b.tipped(tr("compare-open-tip")), c + 1, lines.count + 1)
        }
        panel.content.add(Kit.scrollCode(table))
        panel.content.add(Kit.hint(tr("compare-approximate")))
        app.present(panel)
    }
}
