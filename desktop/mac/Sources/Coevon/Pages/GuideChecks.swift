// Whether the two sides of every call fit together, as far as the code shows without running it.

import CoevonCore

@MainActor final class GuideChecks {
    static func show() {
        guard let map = app.data, let guide = app.guide, guide.doc.diagnostics != nil else { return }
        let c = GuideChecks(map, guide)
        c.show()
        app.present(c.panel)
    }

    private let map: MapData
    private var guide: Guide
    /// Everything there is to say, with what was found unused or only drafted after the rest.
    private var all: [GuideCheck] = []
    private let panel = Panel(tr("guide-diagnose"), width: 640)
    private let pages = Leaves()
    private let header = col(4)
    private let notes = col(4)
    private let list = col(8)
    private let search = SearchField(placeholder: tr("guide-diag-search")).grow()
    private let unseen = Toggle().wear("pill-tag")
    private let draft = Toggle().wear("pill-tag")
    private var isClosed = false

    private init(_ map: MapData, _ guide: Guide) {
        (self.map, self.guide) = (map, guide)
        panel.height = 720
        search.call(tr("guide-diag-search"))
        let locate = Kit.ghost("magnifyingglass", tr("guide-trace-open")) { [weak self] in self?.locate() }
        let refresh = Kit.slow(.ghost, "arrow.clockwise", tr("guide-diag-refresh")) { [weak self] in await self?.again() ?? false }
        pages.add(
            col(12, col(4, header, wrap(unseen, draft, locate), notes), row(6, search, refresh.grow(false)), list), named: "checks")
        panel.content.add(pages)
        search.onSearch { [weak self] in self?.filter() }
        for (b, other) in [(unseen, draft), (draft, unseen)] {
            b.whenClicked { [weak self, weak other] in
                other?.isOn = false
                self?.search.text = ""
                self?.filter()
            }
        }
        // It lives as long as its window does.
        panel.content.hold(self)
        panel.onClosed { [weak self] in self?.isClosed = true }
    }
    private func locate() {
        if let old = pages.child("trace") { pages.take(old) }
        pages.add(GuideTrace.view(map, over: panel) { [weak self] in self?.pages.show("checks") }, named: "trace")
        pages.show("trace")
    }

    private func show() {
        guard let r = guide.doc.diagnostics else { return }
        header.clear()
        notes.clear()
        if r.errors + r.review > 0 {
            header.add(Kit.tone(r.errors > 0 ? "danger" : "warn", tr("guide-diag-issues", ["errors": r.errors, "review": r.review])))
        }
        if r.passed + r.matchedHttp > 0 || r.translationFiles == 0 {
            header.add(Kit.strong(tr("guide-diag-count", ["messages": r.passed, "web": r.matchedHttp])))
        }
        if r.translationFiles > 0 {
            header.add(Kit.strong(tr("guide-diag-translationcount", ["files": r.translationFiles, "count": r.translationMessages])))
        }
        header.add(Kit.hint(tr("guide-diag-note")))
        let hidden = r.receiverMethods - r.observedMethods
        for (b, label, count) in [(unseen, "guide-diag-unobserved", hidden), (draft, "guide-diag-draft", r.draftGapCount)] {
            b.isVisible = count > 0
            if count <= 0 { b.isOn = false }
            b.label = tr(label, ["count": count])
        }
        if r.truncated || hidden > r.unobserved.count || r.draftGapCount > r.draftGaps.count || guide.doc.coverage.limited
            || guide.doc.groups.contains(where: \.affectedLimited)
        {
            notes.add(Kit.tone("warn", tr("guide-diag-limited")))
        }
        all = r.entries
        var seen = Set<String>()
        for l in guide.doc.links where l.kind == "http" && seen.insert("\(l.file)\n\(l.line)\n\(l.label)").inserted {
            func site(_ file: String, _ line: Int) -> GuideSite {
                var s = GuideSite()
                (s.file, s.line) = (file, line)
                return s
            }
            var c = GuideCheck()
            (c.code, c.subject) = ("matched", l.label)
            c.at = site(l.file, l.line)
            c.handler = site(l.targetFile, l.targetLine)
            all.append(c)
        }
        all += r.unobserved + r.draftGaps
        filter()
    }
    private func filter() {
        list.clear()
        guard let r = guide.doc.diagnostics else { return }
        let words = search.trimmed
        let found = (unseen.isOn ? r.unobserved : draft.isOn ? r.draftGaps : all).filter { $0.matches(words) }
        if found.isEmpty, !words.isEmpty || r.translationFiles <= 0 {
            list.add(Kit.hint(tr(all.isEmpty ? "guide-diag-none" : "guide-diag-empty")))
        }
        GuideEvidence.some(list, found[...], 10) { [weak panel] in Self.line($0, over: panel) }
    }
    /// Reads the code again.
    private func again() async -> Bool {
        let before = guide
        let read: Result<Guide, Problem>
        do { read = .success(try await Engine.guide(map)) } catch { read = .failure(Problem(error.said)) }
        if isClosed { return false }
        guard GuidePage.isStill(map, before) else {
            panel.forceClose()
            return false
        }
        switch read {
        case .failure(let e):
            all = []
            for b in [list, header, notes] { b.clear() }
            header.add(Kit.tone("warn", tr("guide-unavailable")))
            header.add(Kit.code(e.said, wraps: true))
            return false
        case .success(let next):
            if next.doc.diagnostics == nil || next.doc.revision != before.doc.revision {
                panel.forceClose()
                app.pages.guide.turnedStale(map)
                return false
            }
            let isSame = next.doc.groups.map(\.id) == before.doc.groups.map(\.id)
                && next.doc.groups.map(\.files) == before.doc.groups.map(\.files)
            guide = next
            app.pages.guide.take(next, for: map, isSame: isSame)
            show()
            if !isSame { notes.add(Kit.tone("warn", tr("guide-diag-changed"))) }
            return true
        }
    }

    // MARK: One finding

    private static func tone(_ code: String) -> String {
        switch code {
        case "matched": return "success"
        case "noDesktopCall", "withoutFunctions", "unreached", "notIndexed": return "neutral"
        case "unknownMethod", "missingFields", "rejectedFields", "typeMismatch", "invalidTranslation", "duplicateTranslation":
            return "danger"
        default: return "warn"
        }
    }
    private static func line(_ e: GuideCheck, over: Dialog?) -> View {
        let own = fileName(e.at.file)
        let folder = fileName(parent(e.at.file))
        var name = !e.subject.isEmpty ? e.subject : folder.isEmpty ? own : "\(folder)/\(own)"
        if let caller = e.caller { name += " · \(caller)" }
        if e.isTranslation, !e.subject.isEmpty { name += " · \(own)" }
        if e.isTranslation, e.at.line > 0 { name += " · \(e.at.line)" }
        var methods: [String] = []
        for m in e.methods where !methods.contains(m) { methods.append(m) }
        let why = methods.isEmpty
            ? tr("guide-diag-\(e.code.lowercased())") : tr("guide-diag-methodmismatch", ["methods": joined(methods)])
        let words = col(3, Kit.strong(name), Kit.tone(tone(e.code), why)).grow()
        for t in e.types {
            words.add(Kit.hint(tr("guide-diag-types", [
                "field": t.field, "expected": tr("guide-type-\(t.expected)"), "actual": tr("guide-type-\(t.actual)"),
            ])))
        }
        for (keys, plain, variable) in [
            (e.missing, "guide-diag-missing", "guide-diag-varmissing"), (e.extra, "guide-diag-extra", "guide-diag-varextra"),
        ] where !keys.isEmpty {
            words.add(Kit.hint(tr(e.isTranslation ? variable : plain, ["keys": joined(keys)])))
        }
        let fold = Kit.disclosure(name) { [weak over] in places(e, over: over) }
        fold.head = words
        fold.call("\(name) · \(why)")
        return fold
    }
    private static func places(_ e: GuideCheck, over: Dialog?) -> View {
        let b = col(6)
        func add(_ key: String, _ site: GuideSite?, _ method: String? = nil) {
            guard let site else { return }
            if site.line <= 0 { return b.add(Kit.mono(site.file)) }
            let what = tr(key) + (method.map { " · \($0)" } ?? "")
            b.add(col(2, Kit.hint(what), GuideEvidence.place("\(site.file) · \(site.line)", site.file, site.line, over: over)))
        }
        let isSilent = ["noDesktopCall", "noSender"].contains(e.code)
        add(e.isTranslation ? "guide-diag-translation" : isSilent ? "guide-diag-receiver" : "guide-diag-source", e.at)
        add(e.isTranslation ? "guide-diag-reference" : e.code == "replyId" ? "guide-diag-reply" : "guide-diag-receiver", e.receiver)
        add("guide-diag-schema", e.schema)
        add("guide-diag-handler", e.handler)
        for (n, site) in e.candidates.enumerated() { add("guide-diag-candidate", site, e.methods.dropFirst(n).first) }
        return b
    }
}
