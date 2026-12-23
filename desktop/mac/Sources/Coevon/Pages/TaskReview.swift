// How a phase was reviewed, the person's own review of it, and what every phase said about each acceptance item.

import CoevonCore

@MainActor enum TaskReview {
    private static let verdicts = [
        ("passed", "tasks-passed"), ("failed", "tasks-not-passed"), ("not_applicable", "tasks-not-relevant-phase"),
        ("unverifiable", "tasks-can-t-be-verified"),
    ]

    // MARK: Item by item

    static func itemTag(_ a: AcceptanceView?, _ group: String) -> Tag {
        let rows = a?.applies == true ? a?.rows ?? [] : []
        func any(_ status: String) -> Bool { rows.contains { $0.status == status } }
        let done = rows.filter { ["passed", "waived"].contains($0.status) }.count
        let said = rows.isEmpty
            ? tr("acceptance-none")
            : done == rows.count ? tr("tasks-text-10", ["count": done]) : tr("tasks-checked", ["count": rows.count, "done": done])
        let tone = rows.isEmpty
            ? "neutral" : any("failed") ? "danger" : done == rows.count ? "success" : any("needs_reason") ? "warn" : "neutral"
        return Tag(
            "acceptance", "list.bullet", tr("tasks-item-by-item-review"), version(a), count: (tone, said),
            problem: a?.rows.contains { $0.status == "failed" } == true, group: group
        ) { items(a) }
    }
    private static func items(_ a: AcceptanceView?) -> View {
        guard let a, a.applies else { return Kit.hint(tr("tasks-task-has-no-item")) }
        let states = [
            "passed": ("success", "tasks-passed"), "failed": ("danger", "tasks-not-passed"),
            "needs_reason": ("warn", "tasks-needs-reason-at-sign"), "waived": ("neutral", "tasks-reason-written"),
        ]
        let rows = a.rows.map { r in
            let (tone, words) = states[r.status] ?? ("neutral", "tasks-verdict-missing")
            let said = r.stages.map { v in
                let verdict = verdicts.first { $0.0 == v.verdict }?.1 ?? "tasks-no-verdict-yet"
                return Kit.hint(tr("tasks-text-11", [
                    "role": v.role, "verdictLabel": tr(verdict), "v": v.reason.isEmpty ? "" : " · \(v.reason)",
                ])).selectable()
            }
            return col(
                4, wrap(Kit.pill(tone, tr(words)), Kit.strong(tr("tasks-item", ["key": r.key]))), Kit.text(r.text).selectable(),
                said.isEmpty ? Kit.hint(tr("tasks-no-phase-has-given")) : nil, said)
        }
        return col(16, Kit.explain(tr("tasks-when-does-item-pass"), tr("tasks-item-passes-when-at")), rows)
    }

    // MARK: One phase

    static func make(_ t: TaskState, _ s: StageView, on page: TasksPage) -> View {
        let isManual = TaskParts.isManual(s)
        let all = col(8)
        if let r = s.review {
            let by = tr("tasks-round-3", ["who": TasksPage.who(r.reviewer), "attempt": r.attempt])
            all.add(wrap(Kit.pill(r.passed ? "success" : "danger", tr(r.passed ? "tasks-passed-3" : "tasks-sent-back-2")), Kit.hint(by)))
            all.add(MarkdownView.make(r.evidence))
        } else if !isManual {
            all.add(Kit.hint(tr("tasks-phase-hasn-t-been")))
        }
        if isManual, t.running == nil {
            let form = ByHand(t, s, page)
            all.add(form.root.hold(form))
        }
        return all
    }

    /// The person's own review. Each acceptance item this phase is asked about gets a verdict and a reason of its own.
    @MainActor private final class ByHand {
        let root = col(8)
        private let t: TaskState
        private let s: StageView
        private weak var page: TasksPage?
        private let key: String
        private let reason: Area
        private let seen = Check()
        private let why = Kit.hint("")
        private var pass = Button()
        private var back = Button()
        private var rest = Button()
        private var fields: [(choice: DropDown, because: Area)] = []

        init(_ t: TaskState, _ s: StageView, _ page: TasksPage) {
            (self.t, self.s, self.page) = (t, s, page)
            key = "\(TasksPage.subject(t))|\(s.id)"
            reason = Area(page.reasons[key] ?? "", placeholder: tr("tasks-say-what-you-checked"), least: 80, most: 260)
            seen.child = Kit.text(tr("tasks-i-ve-checked-under", ["t": t.changes?.files.count ?? 0]))
            seen.isSensitive = t.stamp != nil
            pass = Kit.slow(.secondary, "checkmark", tr("tasks-pass-by-hand")) { [weak self] in await self?.decide(true) ?? false }
            back = Kit.slow(.secondary, "arrow.uturn.backward", tr("tasks-send-back-by-hand")) { [weak self] in
                await self?.decide(false) ?? false
            }
            // When the rest hold for the same reason, one press records that for each item not judged otherwise.
            rest = Kit.ghost("checkmark", tr("tasks-mark-rest-as-passed")) { [weak self] in self?.passRest() }.align(.start)
            reason.onChange { [weak self] in
                guard let self else { return }
                self.page?.reasons[key] = reason.text
                check()
            }
            seen.whenToggled { [weak self] in self?.check() }
            let form = col(12, s.acceptance.map(item))
            check()
            // The overall reason comes first, so the items can take it as their basis.
            root.add(seen)
            root.add(Kit.field(tr("tasks-reason-for-passing-or"), reason))
            if !s.acceptance.isEmpty {
                root.add(col(8, Kit.strong(tr("tasks-item-by-item-review")), s.acceptance.count > 1 ? rest : nil, form))
            }
            root.add(wrap(pass, back))
            root.add(why)
        }
        private func written(_ i: AcceptanceItemView) -> TasksPage.Verdict { page?.verdicts["\(key)|\(i.key)"] ?? .init() }
        private func write(_ i: AcceptanceItemView, _ act: (inout TasksPage.Verdict) -> Void) {
            var now = written(i)
            act(&now)
            page?.verdicts["\(key)|\(i.key)"] = now
            check()
        }
        private func item(_ i: AcceptanceItemView) -> View {
            let now = written(i)
            let options = [("", tr("tasks-choose-verdict"))] + verdicts.map { ($0.0, tr($0.1)) }
            let choice = Kit.choice(options, now.verdict) { [weak self] v in self?.write(i) { $0.verdict = v } }.align(.start)
            choice.call(tr("tasks-verdict-for-item", ["key": i.key]))
            choice.setHelp(i.text)
            let because = Area(now.reason, placeholder: tr("tasks-basis-what-you-looked"), least: 40, most: 160)
            because.view.call(tr("tasks-basis-for-item", ["key": i.key]))
            because.view.setHelp(i.text)
            because.onChange { [weak self, weak because] in if let because { self?.write(i) { $0.reason = because.text } } }
            fields.append((choice, because))
            return col(8, Kit.strong(tr("tasks-item", ["key": i.key])), Kit.text(i.text).selectable(), choice, because)
        }
        private func passRest() {
            for (i, (choice, because)) in zip(s.acceptance, fields) where (choice.selected ?? 0) < 2 {
                choice.selected = 1
                write(i) { $0.verdict = "passed" }
                guard because.trimmed.isEmpty else { continue }
                because.text = reason.trimmed
                write(i) { $0.reason = because.text }
            }
        }
        private func check() {
            let all = s.acceptance.map(written)
            // The stamp ties the decision to the content on screen. If that changes, this form starts again unchecked.
            let missing = t.stamp == nil
                ? "tasks-read-worktree-changes-first"
                : !seen.isOn
                    ? "tasks-check-changes-first-then"
                    : all.contains { $0.verdict.isEmpty || $0.reason.isBlank }
                        ? "tasks-every-acceptance-condition-needs" : reason.trimmed.isEmpty ? "tasks-fill-in-reason-first" : nil
            let blocked = t.reviewBlocked ?? missing.map { tr($0) }
            let (hasFailed, isOutside) = (all.contains { $0.verdict == "failed" }, TaskReport.isOutside(t))
            pass.isSensitive = blocked == nil && !hasFailed && !isOutside
            back.isSensitive = blocked == nil
            rest.isSensitive = !reason.trimmed.isEmpty
            why.text = isOutside ? tr("guide-scope-error") : blocked ?? (hasFailed ? tr("tasks-one-item-was-judged") : "")
        }
        private func decide(_ passed: Bool) async -> Bool {
            var what: JSON = [
                "action": "manual", "stage": .string(s.id), "reason": .string(reason.trimmed), "passed": .bool(passed),
                "stamp": JSON(t.stamp),
            ]
            if !s.acceptance.isEmpty {
                what["items"] = JSON(s.acceptance.map { i in
                    let w = written(i)
                    let verdict = w.verdict.isEmpty ? nil : w.verdict
                    return ["key": .string(i.key), "verdict": JSON(verdict), "reason": .string(w.reason.trimmed)] as JSON
                })
            }
            return await TasksPage.run(t, what)
        }
    }
}
