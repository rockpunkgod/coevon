// What is allowed so far and what it reaches, and what the person does with it: try a goal on a copy, take the last change
// back, or ask what a part does.

import CoevonCore

@MainActor enum GuidePlan {
    static func summary(_ g: Guide, _ chosen: Set<Int>) -> Item {
        Item("plan", version(ObjectIdentifier(g), chosen.sorted())) { view(g, chosen) }
    }
    private static func files(_ words: String, _ all: [String]) -> View {
        Kit.disclosure(words) { Kit.code(all.joined(separator: "\n"), wraps: true) }
    }
    private static func view(_ g: Guide, _ chosen: Set<Int>) -> View {
        let b = col(12, Kit.strong(tr("guide-plan")))
        if chosen.isEmpty { b.add(Kit.hint(tr("guide-locked"))) } else { add(chosen, g, to: b) }
        let (errors, review) = g.doc.diagnostics.map { ($0.errors, $0.review) } ?? (0, 0)
        let c = g.doc.coverage
        if errors + review > 0 {
            b.add(Kit.tone(errors > 0 ? "danger" : "warn", tr("guide-diag-issues", ["errors": errors, "review": review])))
        } else if c.skipped > 0 || c.unmatched > 0 {
            b.add(Kit.hint(tr("guide-incomplete", ["skipped": c.skipped, "unmatched": c.unmatched])))
        }
        if c.limited { b.add(Kit.hint(tr("guide-limited"))) }
        return b
    }
    private static func add(_ chosen: Set<Int>, _ g: Guide, to b: Stack) {
        let (order, scope) = (chosen.sorted(), g.scope(chosen))
        func names(_ ids: some Sequence<Int>) -> String { joined(ids.map(g.name)) }
        let isHeld = !scope.blocked.isEmpty
        let words = order.count > 3
            ? tr("guide-allowed-count", ["count": order.count])
            : tr(isHeld ? "guide-picked" : "guide-allowed", ["names": names(order)])
        b.add(Kit.tone(isHeld ? "warn" : "success", words))
        if !scope.shared.isEmpty {
            b.add(Kit.tone("warn", tr("guide-stays-locked", ["names": names(scope.lockedBy)])))
            b.add(files(tr("guide-locked-files"), scope.shared))
        }
        let affected = g.affected(chosen)
        let isPartial = order.contains { g.doc.groups[$0].affectedLimited }
        if !affected.isEmpty {
            b.add(Kit.hint(tr("guide-check", ["names": names(affected.prefix(3))])))
        } else if !isPartial {
            b.add(Kit.hint(tr("guide-no-links")))
        }
        if affected.count > 3 {
            b.add(Kit.ghost("eye", tr("guide-affected-all", ["count": affected.count])) { app.pages.guide.choose(.impact) }.align(.start))
        }
        if isPartial { b.add(Kit.tone("warn", tr("guide-impact-limited"))) }
        var pairs: [(Int, Int)] = []
        for e in g.doc.links where e.from != e.to && !["mount", "reexport"].contains(e.kind) {
            if pairs.count == 2 { break }
            if chosen.contains(e.from) || chosen.contains(e.to), !pairs.contains(where: { $0 == (e.from, e.to) }) {
                pairs.append((e.from, e.to))
            }
        }
        for (from, to) in pairs { b.add(Kit.hint("\(g.name(from))  →  \(g.name(to))")) }
        b.add(files(tr("guide-file-count", ["count": scope.files.count]), scope.files))
        if isHeld { b.add(Kit.tone("danger", tr("guide-shared-only"))) }
        b.add(Kit.ghost("", tr("guide-clear")) {
            app.pages.guide.unpick()
            app.pages.guide.choose(.all)
        }.align(.start))
    }

    /// Trying a goal needs the part of the window that keeps tasks.
    private static func enableTrial(_ d: MapData) async -> Bool {
        if app.isStrict { return true }
        guard await app.confirm(tr("guide-enable"), tr("guide-enable-note"), tr("guide-enable")) else { return false }
        guard app.data === d, GuidePage.bound(d) != nil else { return false }
        return await app.ask("setExtension", ["name": "strict", "on": true])
    }
    static func startTrial() async -> Bool {
        let page = app.pages.guide
        let (chosen, note) = (page.chosen, page.goalText)
        guard let d = app.data, let g = app.guide, GuidePage.bound(d) != nil, !chosen.isEmpty else { return false }
        if GuidePage.isReviewing {
            app.turn(to: "todo")
            app.message(tr("guide-review-pending"))
            return false
        }
        let scope = g.scope(chosen)
        guard scope.blocked.isEmpty, !note.isEmpty else { return false }
        guard await enableTrial(d), GuidePage.isStill(d, g), let p = GuidePage.bound(d) else { return false }
        let isDone = await app.ask("prepareTrial", [
            "map": .string(p.map), "repo": .string(p.repo), "revision": .string(p.revision),
            "groups": JSON(chosen.sorted().map { g.doc.groups[$0].id }), "files": JSON(scope.files), "note": .string(note),
        ])
        if isDone, app.data?.path == d.path { app.turn(to: "todo") }
        return isDone
    }

    static func undo() async -> Bool {
        guard let d = app.data, GuidePage.bound(d) != nil else { return false }
        let all = GuidePage.undoable
        guard var t = all.first, await enableTrial(d) else { return false }
        if all.count > 1 {
            let choice = Kit.choice(all.map { ($0.id, "\(taskName($0.id)) · \($0.id)") }, t.id) { v in
                if let picked = all.first(where: { $0.id == v }) { t = picked }
            }
            let fields = col(10, choice, Kit.hint(tr("guide-undo-tip")))
            guard await app.form(tr("guide-undo-pick"), "", fields: fields, action: tr("guide-undo-preview")) else { return false }
        }
        let (id, attempt) = (t.id, t.attempt)
        guard app.data === d, GuidePage.bound(d) != nil,
            GuidePage.undoable.contains(where: { $0.id == id && $0.attempt == attempt }),
            await app.ask("openTask", ["id": .string(id)]), app.data === d
        else { return false }
        app.turn(to: "tasks")
        return await app.ask("runTask", ["seen": ["task": .string(id), "attempt": JSON(attempt)], "run": ["action": "prepareRevert"]])
    }

    /// Writes a question about these parts, or about one the person picks. It is sent only when they press send.
    static func explain(_ requested: [Int]) async -> Bool {
        guard let d = app.data, let g = app.guide, GuidePage.bound(d) != nil else { return false }
        var topics = requested.isEmpty ? app.pages.guide.chosen.sorted() : requested
        if topics.isEmpty {
            let options = g.doc.groups.indices.filter { !g.doc.groups[$0].ids.isEmpty }
            guard var picked = options.first else { return false }
            let choice = Kit.choice(options.map { (String($0), g.name($0)) }, String(picked)) { if let i = Int($0) { picked = i } }
            let fields = col(12, Kit.field(tr("guide-explain-which"), choice), Kit.hint(tr("guide-explain-tip")))
            guard await app.form(tr("guide-explain"), "", fields: fields, action: tr("guide-draft"), sure: true),
                GuidePage.isStill(d, g), GuidePage.bound(d) != nil
            else { return false }
            topics = [picked]
        }
        let isFree = app.host.chat.map { $0.live == nil && $0.feedbackTo == nil && $0.files.isEmpty && $0.draft.isEmpty } ?? false
        if !isFree || app.pages.chat.hasDraft {
            app.openChat()
            app.message(tr("guide-keep-draft"))
            return false
        }
        let ids = Set(topics.flatMap { g.doc.groups[$0].ids })
        if ids.isEmpty { return false }
        app.select(d.sorted(ids))
        await app.ask(about: "Ask")
        guard let c = app.host.chat, c.mode == "Ask", c.live == nil, c.draft.isEmpty, c.files.isEmpty, Set(c.steps) == ids,
            GuidePage.isStill(d, g), !app.pages.chat.hasDraft
        else { return false }
        var lines = [tr("guide-prompt", ["names": joined(topics.map(g.name))])]
        lines += topics.flatMap { g.doc.groups[$0].routes }.prefix(8).map { "\($0.file):\($0.line)  \($0.label)" }
        lines += g.doc.links.filter { topics.contains($0.from) || topics.contains($0.to) }.prefix(12).map { l in
            "\(g.name(l.from)) → \(g.name(l.to)) \(l.label)" + (l.line > 0 ? " (\(l.file):\(l.line))" : "")
        }
        return await app.ask("chatDraft", ["text": .string(lines.joined(separator: "\n"))])
    }
}
