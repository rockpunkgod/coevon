// What a phase holds, each under a row of its own: what was done, what changed, how it was reviewed and what it was set up with.

import CoevonCore

@MainActor enum TaskParts {
    private static func count(_ n: Int) -> String { n == 0 ? tr("tasks-no-changes") : tr("tasks-text-6", ["n": n]) }
    static func legacy(_ t: TaskState) -> Tag {
        Tag(
            "changes", "doc.text", tr("tasks-changed-files"), version(t.changes),
            count: ("neutral", t.changes.map { count($0.files.count) } ?? "")
        ) { changes(t, nil) }
    }
    static func isManual(_ s: StageView) -> Bool { s.expected == "review" && [nil, "manual"].contains(s.reviewProvider) }

    /// In the order a person goes through a task: how it is going, what to check, and what it was set up with.
    static func tags(_ page: TasksPage, _ t: TaskState, _ s: StageView) -> [Tag] {
        progress(page, t, s) + checks(page, t, s) + [Tag(
            "frozen", "lock", tr("tasks-frozen-settings"), version(s, t.planBase), count: ("neutral", tr("tasks-set-at-dispatch-they")),
            group: tr("tasks-setup")
        ) { frozen(t, s) }]
    }
    private static func progress(_ page: TasksPage, _ t: TaskState, _ s: StageView) -> [Tag] {
        let group = tr("tasks-progress")
        let rows = t.log?.rows.count ?? 0
        let logged = rows == 0
            ? tr("tasks-no-records-yet")
            : (t.log?.pages ?? 0) > 1 ? tr("tasks-pages", ["pages": t.log?.pages ?? 0]) : tr("tasks-text-7", ["log": rows])
        let isDone = s.delivery != nil
        return [
            Tag(
                "log", "bolt", tr("tasks-activity"), TasksPage.subject(t), count: (t.running == nil ? "neutral" : "accent", logged),
                group: group
            ) { [weak page] in page?.log.view() ?? col(0) },
            Tag(
                "delivery", "shippingbox", tr("tasks-delivery-note"), version(s.id, s.delivery),
                count: (isDone ? "success" : "neutral", tr(isDone ? "delivery-note-delivered" : "delivery-note-pending")), group: group
            ) {
                guard let d = s.delivery else { return Kit.hint(tr("tasks-phase-hasn-t-delivered")) }
                return col(
                    8, MarkdownView.make(d.note), Kit.strong(tr("tasks-text-14", ["count": d.files.count])),
                    Kit.mono(d.files.joined(separator: "\n")))
            },
        ]
    }
    private static func checks(_ page: TasksPage, _ t: TaskState, _ s: StageView) -> [Tag] {
        let group = tr("tasks-check")
        let isRunning = t.running != nil

        // That nothing went out of bounds is said only after it has been checked.
        let scope = t.redlines?.scope
        var changed = tr(isRunning ? "tasks-running" : "tasks-not-yet")
        if let n = (t.changes?.files ?? s.delivery?.files)?.count {
            changed = scope == "clean"
                ? tr("tasks-none-out-bounds", ["files": count(n)])
                : scope == "violated" ? tr("changed-files-outside", ["files": count(n)]) : count(n)
        }
        let isManual = isManual(s)
        let (reviewTone, reviewed) = s.review.map { $0.passed ? ("success", "review-evidence-passed") : ("danger", "review-evidence-returned") }
            ?? (isManual ? ("warn", "tasks-waiting-for-your-review") : ("neutral", "tasks-not-reviewed-yet"))
        let reviewSeen = version(
            s.id, s.review, isManual, t.stamp, t.reviewBlocked, isRunning, TaskReport.isOutside(t), t.changes?.files.count)
        let tests = version(s.id, s.requiredTests, t.tests[s.id], isRunning, page.tests.hasFailed, page.tests.isSent)
        let compared = t.compare.map { c in
            c.pending
                ? tr("tasks-comparing")
                : c.extra.isEmpty ? tr("tasks-all-within-plan") : tr("tasks-outside-plan", ["count": c.extra.count])
        }
        return [
            Tag(
                "changes", "doc.text", tr("tasks-changed-files"), version(s.id, t.changes, s.delivery?.files, s.delivery?.hasDiff, isRunning),
                count: (scope == "violated" ? "danger" : scope == "clean" ? "success" : "neutral", changed),
                problem: scope == "violated", group: group
            ) { changes(t, s) },
            Tag(
                "review", "checkmark.shield", tr("tasks-review-evidence"), reviewSeen, count: (reviewTone, tr(reviewed)),
                problem: s.review?.passed == false, group: group
            ) { [weak page] in page.map { TaskReview.make(t, s, on: $0) } ?? col(0) },
            redlineTag(t.redlines, group),
            Tag(
                "tests", "checkmark.seal", tr("tasks-required-tests"), tests,
                count: (
                    "neutral", s.requiredTests.isEmpty ? tr("tests-none") : tr("tasks-text-9", ["count": s.requiredTests.count])),
                group: group
            ) { [weak page] in page.map { TaskTests.make(t, s, on: $0) } ?? col(0) },
            TaskReview.itemTag(t.acceptance, group),
            Tag(
                "compare", "rectangle.split.2x1", tr("tasks-steps-compared"), version(t.id, t.compare, page.isMarked(t)),
                count: (t.compare?.extra.isEmpty == false ? "warn" : "neutral", compared ?? tr("tasks-not-compared-yet")), group: group
            ) { [weak page] in page.map { compare(t, on: $0) } ?? col(0) },
        ]
    }
    private static func redlineTag(_ red: RedlineView?, _ group: String) -> Tag {
        func any(_ result: String) -> Bool { red?.rows.contains { $0.result == result } == true }
        let (hasFailed, isStale) = (any("failed") || red?.state == "error", any("stale"))
        let isWhole = red.map { $0.state == "ready" && $0.passed == $0.total } == true
        let said: String
        switch red?.state {
        case "ready":
            let (passed, total) = (red?.passed ?? 0, red?.total ?? 0)
            said = isWhole
                ? tr("redlines-all-passed", ["total": total]) : tr("redlines-count-passed", ["total": total, "passed": passed])
        case "error": said = tr("tasks-check-failed")
        case "checking": said = tr("tasks-checking")
        default: said = tr("tasks-not-checked-yet")
        }
        return Tag(
            "redlines", "exclamationmark.triangle", tr("tasks-red-lines"), version(red),
            count: (hasFailed ? "danger" : isStale ? "warn" : isWhole ? "success" : "neutral", said), problem: hasFailed || isStale,
            group: group
        ) { redlines(red) }
    }

    // MARK: What changed

    static func changes(_ t: TaskState, _ s: StageView?) -> View {
        let read = Kit.slow(.ghost, "arrow.clockwise", tr(t.changes == nil ? "tasks-read-worktree-changes" : "menu-reload")) {
            await app.ask("taskDiff")
        }.sensitive(t.running == nil)
        let stage = s.flatMap { s in
            s.delivery?.hasDiff == true
                ? Kit.slow(.ghost, "shippingbox", tr("tasks-see-phase-s-changes")) {
                    await app.ask("stageDiff", ["stage": .string(s.id)])
                }.tipped(tr("tasks-files-phase-delivered")) : nil
        }
        let all = col(8, wrap(read, stage))
        guard let c = t.changes else {
            all.add(Kit.hint(tr(t.running == nil ? "tasks-reading-actual-changes-since" : "tasks-changes-are-read-once")))
            return all
        }
        all.add(c.files.isEmpty ? Kit.hint(tr("tasks-no-changes-2")) : Kit.mono(c.files.prefix(100).joined(separator: "\n")))
        if c.files.count > 100 { all.add(Kit.hint(tr("tasks-text-13", ["changes": c.files.count - 100]))) }
        if !c.diff.isBlank { all.add(DiffView.make(c.diff, truncated: c.truncated)) }
        return all
    }
    static func redlines(_ red: RedlineView?) -> View {
        switch red?.state {
        case "error": return Kit.tone("danger", red?.error.filled ?? tr("tasks-check-failed")).selectable()
        case "checking": return Kit.hint(tr("tasks-checking-task-s-evidence"))
        case "ready":
            return col(12, red?.rows.map { x in
                col(4, Kit.pill(x.tone, x.title), x.detail.isEmpty ? nil : Kit.hint(x.detail).selectable())
            })
        default: return Kit.hint(tr("tasks-red-lines-are-checked"))
        }
    }

    // MARK: Which steps it changed

    static func marks(_ c: StepsCompare) -> [String: Activity.Mark] {
        var all: [String: Activity.Mark] = [:]
        for id in c.planned { all[id] = c.touched.contains(id) ? .done : .planned }
        for id in c.extra { all[id] = .extra }
        return all
    }
    private static func compare(_ t: TaskState, on page: TasksPage) -> View {
        guard let c = t.compare else { return Kit.hint(tr("tasks-after-delivery-compares-steps")) }
        if c.pending { return Kit.hint(tr("tasks-comparing-steps-actually-changed")) }
        let d = app.data
        func group(_ mark: Activity.Mark, _ tone: String, _ ids: [String]) -> View {
            let chips = ids.map { id in
                Kit.ghost("", d.flatMap { $0.has(id) ? "\(id) \($0.title(id))" : nil } ?? id) {
                    if app.data?.has(id) == true { DetailsPane.show(id) }
                }.tipped(tr("tasks-find-step-on-map"))
            }
            let count = Kit.hint(tr("todo-steps", ["count": ids.count]))
            return col(
                4, wrap(Kit.pill(tone, Activity.markLabel(mark)), count), ids.isEmpty ? Kit.hint(tr("tasks-none")) : wrap(chips))
        }
        let isMarked = page.isMarked(t)
        let toggle = Kit.secondary("mappin.and.ellipse", tr(isMarked ? "tasks-clear-marks-on-map" : "tasks-see-these-steps-on")) {
            [weak page] in page?.toggleMarks(t, c)
        }.align(.start).sensitive(isMarked || !marks(c).isEmpty)
        return col(
            16, group(.extra, c.extra.isEmpty ? "neutral" : "warn", c.extra), group(.done, "accent", c.planned.filter(c.touched.contains)),
            group(.planned, "neutral", c.planned.filter { !c.touched.contains($0) }),
            Kit.explain(tr("tasks-what-if-steps-outside"), tr("tasks-steps-changed-outside-plan")), toggle)
    }

    // MARK: What it was set up with

    private static func frozen(_ t: TaskState, _ s: StageView) -> View {
        let grid = Grid(16, 8)
        var line = 0
        func add(_ name: String, _ value: Label) {
            let label = Kit.hint(tr(name)).align(nil, .start)
            label.wraps = false
            grid.attach(label, 0, line)
            grid.attach(value.selectable().grow(), 1, line)
            line += 1
        }
        func effort(_ e: String?) -> String { e.filled ?? tr("tasks-default-effort") }
        var review = ""
        if let p = s.reviewProvider.filled {
            review = ["manual", "human", "user"].contains(p)
                ? tr("review-method-manual")
                : tr("tasks-text-15", [
                    "provider": Kit.provider(p), "reviewModel": s.reviewModel ?? "", "s": effort(s.reviewEffort),
                ])
        }
        add("tasks-role", Kit.text(s.role))
        let doer = tr("tasks-text-16", ["provider": Kit.provider(s.provider), "model": s.model, "s": effort(s.effort)])
        add("tasks-implementation", Kit.text(doer))
        add("tasks-review-3", Kit.text([TasksPage.who(s.reviewer), review].filter { !$0.isEmpty }.joined(separator: " · ")))
        add("library-kind-step", Kit.mono(joined(s.steps)))
        if !s.dependsOn.isEmpty {
            add("tasks-delivered-first", Kit.text(joined(s.dependsOn.map { id in t.stages.first { $0.id == id }?.role ?? id })))
        }
        add("tasks-allowed-files", Kit.mono(s.files.joined(separator: "\n")))
        let see = Kit.ghost("doc.text", tr("tasks-see-frozen-prompt-settings")) { TaskInfo.open(s.id) }.align(.start)
        return col(12, Kit.hint(tr("tasks-frozen-at-dispatch-they")), grid, see)
    }
}

/// The prompt and settings of one phase, or everything recorded about an older task.
@MainActor enum TaskInfo {
    private static weak var words: Label?

    static func open(_ stage: String?) {
        go {
            guard await app.ask("taskInfo", ["stage": JSON(stage)]) else { return }
            let p = Panel((app.host.taskInfo?.title).filled ?? tr("tasks-task-record"), width: 720)
            let own = Kit.mono("")
            p.content.add(own)
            p.buttons.add(Kit.secondary("doc.on.doc", tr("tasks-copy")) { [weak own] in
                if let own { app.copy(own.text, tr("tasks-copied-what-s-shown")) }
            })
            words = own
            show()
            p.onClosed {
                guard words === own else { return }
                words = nil
                go { await app.quietly("closeTaskInfo") }
            }
            app.present(p)
        }
    }
    static func show() {
        let info = app.host.taskInfo
        let said = info?.busy == true ? tr("tasks-reading") : info?.text ?? ""
        if let words, words.text != said { words.text = said }
    }
}
