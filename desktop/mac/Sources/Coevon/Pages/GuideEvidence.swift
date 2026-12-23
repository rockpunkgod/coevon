// Where a part of the project is in the code, and adding one that the map does not have yet.

import CoevonCore

@MainActor enum GuideEvidence {
    private struct Place {
        var label = "", file: String
        var line = 0
        var target = ""
        var targetLine = 0
    }

    private static func places(_ g: Guide, _ i: Int) -> [Place] {
        let x = g.doc.groups[i]
        var all = x.readOnlyFile.map { [Place(label: tr("guide-not-mapped"), file: $0)] } ?? []
        all += x.routes.map { Place(label: $0.label, file: $0.file, line: $0.line) }
        for e in g.doc.links where e.from == i || e.to == i {
            let (from, to) = (g.name(e.from), g.name(e.to))
            let more = ["", from, to].contains(e.label) ? "" : " · \(e.label)"
            all.append(Place(label: "\(from) → \(to)\(more)", file: e.file, line: e.line, target: e.targetFile, targetLine: e.targetLine))
        }
        return all + x.files.map { Place(file: $0) }
    }

    static func show(_ d: MapData, _ g: Guide, _ i: Int) {
        let x = g.doc.groups[i]
        let all = places(g, i)
        let panel = Panel(g.name(i), width: 560)
        let list = col(10)
        let fill = { [weak panel, weak list] (words: String) in
            guard let list else { return }
            let q = words.trimmed.lowercased()
            let found = all.filter { p in q.isEmpty || [p.label, p.file, p.target].contains { $0.lowercased().contains(q) } }
            list.clear()
            if found.isEmpty { list.add(Kit.hint(tr(q.isEmpty ? "guide-no-links" : "guide-empty"))) }
            some(list, found[...], GuidePage.some) { p in
                @MainActor func at(_ file: String, _ line: Int) -> View? {
                    file.isEmpty ? nil : place(line > 0 ? "\(file) · \(line)" : file, file, line, over: panel)
                }
                return col(2, p.label.isEmpty ? nil : Kit.strong(p.label), at(p.file, p.line), at(p.target, p.targetLine))
            }
        }
        if all.count > GuidePage.some {
            let search = SearchField(placeholder: tr("guide-search"))
            search.call(tr("guide-search"))
            search.onSearch { [weak search] in fill(search?.text ?? "") }
            panel.content.add(search)
        }
        fill("")
        panel.content.add(list)
        if !x.ids.isEmpty {
            panel.buttons.add(Kit.secondary("bubble.left", tr("guide-explain")) { [weak panel] in
                panel?.forceClose()
                if GuidePage.isStill(d, g) { go { _ = await GuidePlan.explain([i]) } }
            })
        }
        if x.readOnlyFile != nil, !x.evidenceOnly {
            panel.buttons.add(Kit.primary("plus", tr("guide-pin")) { [weak panel] in
                panel?.forceClose()
                go { await add(d, g, i) }
            })
        }
        app.present(panel)
    }

    /// A file that opens at its line; only its name when no line is known.
    static func place(_ words: String, _ file: String, _ line: Int, over: Dialog?) -> View {
        if line <= 0 { return Kit.mono(words) }
        return Kit.link(words) { [weak over] in
            over?.forceClose()
            app.openCode(at: file, line: line)
        }.align(.start)
    }
    /// Shows some rows, and the next when asked.
    static func some<T>(_ list: Stack, _ rows: ArraySlice<T>, _ count: Int, _ build: @escaping @MainActor (T) -> View) {
        for r in rows.prefix(count) { list.add(build(r)) }
        let rest = rows.dropFirst(count)
        if rest.isEmpty { return }
        let more = Kit.ghost("chevron.down", tr("guide-more", ["count": rest.count])).align(.start)
        more.whenClicked { [weak list, weak more] in
            more?.leave()
            if let list { some(list, rest, count, build) }
        }
        list.add(more)
    }

    static func add(_ d: MapData, _ g: Guide, _ i: Int) async {
        let x = g.doc.groups[i]
        guard let file = x.readOnlyFile, !x.evidenceOnly, GuidePage.isStill(d, g) else { return }
        if GuidePage.bound(d) == nil { return app.message(tr("guide-stale")) }
        if GuidePage.isReviewing || GuidePage.isPreparing { return app.message(tr("guide-review-pending")) }
        let name = Field(x.title)
        name.mostLetters = 160
        let isInside = d.path.hasPrefix(d.repo + "/")
        let fields = col(
            12, Kit.mono(file), Kit.field(tr("modules-name-required"), name), Kit.hint(tr("guide-pin-info")),
            Kit.disclosure(fileName(d.path)) { Kit.mono(d.path) }, isInside ? Kit.tone("warn", tr("guide-pin-inside")) : nil)
        let ask = Question(tr("guide-pin"), "", fields: fields).answer("yes", tr("guide-pin"), main: true)
        ask.enable("yes", !name.trimmed.isEmpty)
        name.onChange { [weak ask, weak name] in ask?.enable("yes", name?.trimmed.isEmpty == false) }
        guard await ask.ask() == "yes", GuidePage.isStill(d, g), let p = GuidePage.bound(d) else { return }
        let page = app.pages.guide
        page.added = file
        let isDone = await app.ask("addFeature", [
            "map": .string(p.map), "repo": .string(p.repo), "revision": .string(p.revision), "file": .string(file),
            "name": .string(name.trimmed),
        ])
        guard page.added == file else { return }
        if isDone {
            page.unpick()
            app.refresh()
            app.message(tr("guide-pin-added"))
        } else {
            page.added = nil
        }
    }
}
