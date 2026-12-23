// What a trial came to, in plain words: whether it stayed where it was allowed, what it changed, and what was tested.

import CoevonCore

@MainActor enum TaskReport {
    static func has(_ t: TaskState) -> Bool {
        !t.legacy && !t.stages.isEmpty
            && (t.changes?.files.isEmpty == false || t.redlines?.scope == "violated" || t.merged || t.stages.contains { $0.delivery != nil })
    }
    /// Something was changed outside what was allowed, and it has not been merged.
    static func isOutside(_ t: TaskState) -> Bool {
        guard t.running == nil, !t.merged, let r = t.redlines else { return false }
        return r.state == "ready" && r.scope == "violated" && r.rows.contains { !$0.outside.isEmpty }
    }
    private static func goal(_ words: String) -> View {
        let l = Kit.text(words).selectable().tipped(words)
        l.lines = 3
        l.cuts = true
        return col(4, Kit.hint(tr("guide-original")), l)
    }
    static func start(_ t: TaskState, _ words: String) -> View {
        let files = Set(t.stages.flatMap(\.files)).sorted()
        return Kit.card(col(10, goal(words), Kit.disclosure(tr("guide-file-count", ["count": files.count])) {
            col(8, Kit.mono(files.joined(separator: "\n")), Kit.mono("\(t.path)\n\(t.base)"))
        }))
    }
    private static func unique(_ all: [String]) -> [String] { all.reduce(into: []) { if !$0.contains($1) { $0.append($1) } } }
    /// The first few different names.
    private static func names(_ all: [String]) -> String { joined(unique(all).prefix(4)) }

    static func make(_ t: TaskState) -> View {
        let (guide, d) = (app.guide, app.data)
        let groups = guide?.doc.groups ?? []
        func named(_ i: Int) -> String { guide?.name(i) ?? "" }
        let checks = t.redlines.flatMap { t.running == nil && $0.state == "ready" ? $0 : nil }
        let rows = checks?.rows ?? []
        let over = unique(rows.flatMap(\.outside))
        let all = col(10, Kit.strong(tr("guide-report")))
        if !over.isEmpty, !t.merged {
            let blocked = names(over.map { f in
                groups.firstIndex { $0.files.contains(f) || $0.readOnlyFile == f }.map(named) ?? f
            })
            all.add(Forms.banner("danger", tr("guide-stop"), tr("guide-outside", ["names": blocked])))
        } else if checks?.scope == "clean" {
            all.add(Kit.tone("success", tr("guide-clean")))
        } else {
            all.add(Kit.tone("warn", tr(checks?.scope == "violated" ? "guide-scope-error" : "guide-unknown")))
        }
        if let g = t.trialGoal.filled { all.add(goal(g)) }

        let changed = t.changes?.files
        func isHit(_ files: [String]) -> Bool { changed.map { c in files.contains(where: c.contains) } ?? false }
        let area = groups.indices.filter { isHit(groups[$0].files) }
        let steps = t.stages.filter { changed == nil || isHit($0.files) }.flatMap(\.steps)
        let what = area.isEmpty ? names(steps.map { d?.title($0) ?? $0 }) : names(area.map(named))
        if let changed {
            all.add(
                changed.isEmpty
                    ? Kit.hint(tr("tasks-no-changes-2"))
                    : Kit.strong(what.isEmpty
                        ? tr("guide-file-change", ["count": changed.count])
                        : tr("guide-changed", ["names": what, "count": changed.count])))
        }
        for n in unique(t.stages.compactMap { $0.delivery?.note.trimmed }.filter { !$0.isEmpty }).prefix(3) {
            let l = Kit.hint(tr("guide-said", ["note": n])).selectable()
            l.lines = 4
            l.cuts = true
            all.add(l)
        }
        if let l = tested(t, rows.filter { $0.test != nil }, isOutside: !over.isEmpty) { all.add(l) }
        if over.isEmpty, changed?.isEmpty == false {
            let near = area + area.flatMap { groups[$0].affected }
            let task = what.isEmpty ? t.title.filled ?? t.id : what
            let page = near.lazy.map { groups[$0].page }.first { !$0.isEmpty }
            all.add(Kit.hint(page.map { tr("guide-page-check", ["page": $0, "names": task]) } ?? tr("guide-manual", ["names": task])))
        }
        all.add(details(t))
        return Kit.card(all)
    }
    private static func tested(_ t: TaskState, _ tests: [RedlineRow], isOutside: Bool) -> View? {
        let total = t.stages.map { $0.projectTestCount ?? $0.requiredTests.count }.reduce(0, +)
        if total == 0 { return isOutside ? nil : Kit.hint(tr("guide-no-tests")) }
        let failed = tests.filter { $0.result == "failed" }.compactMap(\.test)
        if !failed.isEmpty { return Kit.tone("danger", tr("guide-failed", ["names": names(failed)])) }
        let passed = tests.filter { $0.result == "passed" }.count
        return Kit.tone(
            passed == total && total == tests.count ? "success" : "warn", tr("guide-test-count", ["passed": passed, "total": total]))
    }

    static func details(_ t: TaskState) -> View {
        Kit.disclosure(tr("guide-details")) { evidence(TasksPage.task.flatMap { $0.id == t.id ? $0 : nil } ?? t) }
    }
    private static func evidence(_ t: TaskState) -> View {
        let stages = t.stages.map { s in
            [Kit.strong(s.role), Kit.mono(s.files.joined(separator: "\n"))] + (s.delivery.map { [Kit.hint($0.note).selectable()] } ?? [])
                + s.steps.compactMap { app.data?.step($0) }.map { step in
                    Kit.ghost("magnifyingglass", step.title) { app.pages.graph.drill.enter(step.id) }
                }
        } as [[View]]
        let save = Kit.slow(.ghost, "square.and.arrow.down", tr("guide-raw")) {
            guard let saved = await app.call("exportTaskDiff", ["seen": TasksPage.seen(t)]) else { return false }
            let file = saved.text("file")
            let p = Panel(tr("guide-raw-saved"), width: 520)
            p.content.add(Kit.mono(file))
            p.buttons.add(Kit.secondary("folder", tr("tasks-open-in-file-explorer")) { app.showInFiles(file) })
            app.present(p)
            return true
        }
        return col(
            10, Kit.mono("\(t.path)\n\(t.base)"), TaskParts.redlines(t.redlines),
            t.trialGoal.filled.map { Kit.text($0).selectable() }, stages, t.running == nil ? save : nil, TaskParts.changes(t, nil))
    }
}
