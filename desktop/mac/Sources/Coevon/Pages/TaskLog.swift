// The record of a task's work. It keeps its rows while new ones arrive.

import CoevonCore

@MainActor final class TaskLog {
    private let pager = Keyed()
    private let rows = Keyed(8)
    private let root: Stack
    private var isPaging = false

    init() { root = col(8, pager.root, rows.root) }
    func clear() { rows.clear() }
    /// The one record, put into the row that has just opened.
    func view() -> View {
        root.leave()
        return col(0, root)
    }
    func show(_ t: TaskState) {
        let log = t.log ?? LogView()
        let place = log.pages > 0 && log.page > 0 ? tr("tasks-page", ["page": log.page, "pages": log.pages]) : ""
        pager.show(!log.newer && !log.older ? [] : [Item("pager", version(log.newer, log.older, place)) { [weak self] in
            @MainActor func turn(_ icon: String, _ words: String, _ page: String, _ isOn: Bool) -> View {
                Kit.iconButton(icon, tr(words)) { go { await self?.turn(page) } }.sensitive(isOn)
            }
            let now = Kit.hint(place)
            now.wraps = false
            return row(
                4, turn("arrow.left.to.line", "tasks-latest", "latest", log.newer), turn("chevron.left", "tasks-newer", "newer", log.newer),
                now, turn("chevron.right", "tasks-older", "older", log.older),
                turn("arrow.right.to.line", "tasks-earliest", "earliest", log.older))
        }])
        if log.rows.isEmpty {
            let words = tr(t.running == nil ? "tasks-no-records-yet" : "tasks-waiting-for-first-action")
            return rows.show([Item("empty", words) { Kit.hint(words) }])
        }
        rows.show(log.rows.map { r in Item(String(r.seq), version(r)) { Self.make(r) } })
    }
    private func turn(_ page: String) async {
        if isPaging { return }
        isPaging = true
        await app.ask("taskLog", ["page": .string(page)])
        isPaging = false
    }

    private static func make(_ r: LogRow) -> View {
        let state = r.outcome.map { Kit.pill($0.tone, $0.text) } ?? (r.live ? Kit.pill("accent", tr("tasks-in-progress")) : nil)
        let body = col(4, wrap(Kit.strong(r.title), state)).grow()
        if let words = r.detail.filled { body.add(r.code ? Kit.code(words, wraps: true) : Kit.hint(words).selectable()) }
        if !r.files.isEmpty {
            body.add(Kit.mono(r.files.joined(separator: "\n")))
            if r.moreFiles > 0 { body.add(Kit.hint(tr("tasks-text-12", ["moreFiles": r.moreFiles]).trimmed)) }
        }
        // The stored record is one click away, after the readable line.
        let raw = Kit.link(r.facts).tipped(tr("todo-raw")).named(tr("tasks-see-raw-data", ["facts": r.facts]))
        raw.whenClicked { [weak raw] in
            let all = col(
                8, Kit.strong(r.kind), Kit.code(r.payload, wraps: true), r.payloadCut ? Kit.hint(tr("tasks-only-first-2-000")) : nil)
            all.least.width = 440
            if let raw { Kit.popover(raw, all) }
        }
        body.add(raw)
        // Who did it is not a state, so it stays quiet; only what nobody checked keeps its warning.
        let source = Kit.pill(r.source.tone == "warn" ? "warn" : "neutral", r.source.text, tip: r.source.hint)
        let at = r.at.flatMap(moment)
        let time = Kit.hint(at.map(clock) ?? r.time).tipped(Words.current == "zh-CN" ? r.fullTime : at.map(when) ?? r.fullTime)
        time.wraps = false
        let icon = Kit.quietIcon(Kit.glyph(r.icon), 16).align(nil, .start).margin(4, 0, 0)
        return row(12, icon, body, row(8, source, time).align(nil, .start)).margin(4, 0, 4)
    }
}
