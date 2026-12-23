// One question and its reply: the words, the plan inside, what was sent, and what came of it.

import CoevonCore

@MainActor enum ChatTurnView {
    private static func bubble(_ words: String) -> View {
        let b = col(0, Kit.text(words).selectable()).wear("said").align(.end).named(tr("tasks-you"))
        b.margins.left = 40
        return b
    }
    private static func reply(_ body: Stack) -> View {
        let b = Kit.card(body)
        b.margins.right = 8
        return b
    }
    private static func numbered(_ title: String, _ rows: [String]) -> View {
        col(4, title.isEmpty ? nil : Kit.hint(title), rows.enumerated().map { i, words in
            row(8, Kit.hint("\(i + 1).").align(nil, .start), Kit.text(words).selectable().grow())
        })
    }

    /// The reply being written.
    @MainActor final class Live {
        let root: View
        private let text = Kit.text("").selectable()
        private let now = Kit.hint("")

        init(_ l: LiveTurn) {
            let clock = Kit.mono(Kit.since(l.startedAt)).align(nil, .center)
            clock.everySecond { [weak clock] in clock?.text = Kit.since(l.startedAt) }
            let badge = wrap(
                Kit.strong(l.provider), Kit.pill("accent", tr("tasks-running")),
                Kit.pill("", l.actual.filled ?? tr("chat-asked-for", ["requested": l.requested])))
            root = col(8, bubble(l.user), reply(col(8, Kit.split(badge, clock), now, text)))
            show(l)
        }
        func show(_ l: LiveTurn) {
            if text.text != l.response { text.text = l.response }
            text.isVisible = !l.response.isEmpty
            let words = l.stopping ? tr("tasks-stopping") : l.now.filled ?? tr("chat-waiting-for-reply")
            if now.text != words { now.text = words }
        }
    }

    static func make(_ t: ChatTurn, _ progress: RequirementView?, inHistory: Bool, isNews: Bool) -> View {
        let model = t.actual.isEmpty
            ? Kit.pill("", tr("chat-chose", ["requested": t.requested]), tip: tr("chat-model-service-didn-t"))
            : Kit.pill("", t.actual, tip: tr("chat-model-service-says-round"))
        var kind = inHistory ? Kit.pill("", t.modeName) : nil
        if t.proposal {
            let which = tr(t.current ? "chat-current-plan" : "chat-past-plan")
            kind = Kit.pill(t.current ? "success" : "", tr("chat-version", ["t": which, "version": t.version]))
        }
        let badge = wrap(Kit.strong(t.provider), model, t.failed ? Kit.pill("danger", tr("chat-not-finished")) : nil, kind)
        let copy = Kit.iconButton("doc.on.doc", tr("chat-copy-original-text")) {
            app.copy(t.response, tr("chat-original-text-copied"))
        }.align(nil, .start)
        let body = col(12, Kit.split(badge, copy))
        if let p = t.plan {
            body.add(col(4, Kit.hint(tr("chat-business-goal")), Kit.strong(p.goal).selectable()))
            body.add(numbered(tr("chat-how-people-will-use"), p.journey))
            body.add(numbered(tr("chat-what-counts-as-done"), p.acceptance))
        } else {
            body.add(MarkdownView.make(t.response))
        }
        let tags = tags(t)
        if !tags.isEmpty {
            let strip = Tags()
            strip.show(String(t.index), tags)
            body.add(strip.root.hold(strip))
        }
        if t.proposal, !t.current { body.add(Kit.hint(tr("chat-past-versions-are-for"))) }
        if let progress {
            let block = underWay(progress)
            body.add(block)
            if isNews { block.light() }
        }
        if let u = t.usage, !u.text.isEmpty {
            body.add(Kit.hint(tr("chat-round-s-usage", ["line": u.line])).tipped(u.line == u.text ? nil : u.text))
        }
        if t.proposal, t.current { body.add(next(t, isSent: progress != nil)) }
        return col(8, bubble(t.user), reply(body))
    }

    /// What the current plan can become.
    private static func next(_ t: ChatTurn, isSent: Bool) -> View {
        let review = Kit.slow(isSent ? .secondary : .primary, "list.bullet", tr("todo-review")) {
            let ok = await app.ask("prepareReview", ["proposal": .int(t.index)])
            if ok { app.turn(to: "todo") }
            return ok
        }
        let feedback = Kit.slow(.secondary, "bubble.left", tr("chat-give-feedback")) {
            let ok = await app.ask("chatFeedback", ["index": .int(t.index)])
            if ok { app.pages.chat.focusInput() }
            return ok
        }
        let todo = Kit.slow(.secondary, "plus", tr("chat-move-do")) {
            guard let plan = t.plan, t.mode == "Business" else { return await app.ask("importPlan", ["index": .int(t.index)]) }
            if plan.work.isEmpty {
                app.message(tr("chat-plan-has-no-work"), problem: true)
                return false
            }
            for i in plan.work.indices {
                guard await app.ask("importWork", ["index": .int(t.index), "item": .int(i)]) else { return false }
            }
            return true
        }
        return wrap(review, feedback, todo)
    }

    /// The tasks handed out from this plan, and how they stand.
    private static func underWay(_ r: RequirementView) -> View {
        let head = wrap(Kit.hint(tr("chat-dispatched")))
        if let s = r.status {
            head.add(Kit.statusPill(s.tone, s.text))
            if let passed = s.passed, s.total > 0 {
                head.add(Kit.hint(tr("details-item-by-item-review", ["passed": passed, "total": s.total])))
            }
        }
        let rows = r.tasks.map { t in
            let name = t.title.filled ?? tr("details-task-dispatched-from-version", ["version": t.version])
            let next = t.next.filled
            let b = Button().wear("flat", "row-button")
            b.child = row(8, Kit.pill(t.tone, t.state), Kit.text(name).oneLine().grow(), next.map { Kit.tone("warn", $0) })
            b.whenClicked { app.openTask(t.task) }
            return b.named(tr("chat-text-2", [
                "name": name, "state": t.state, "task": next.map { tr("kit-duty-sep") + $0 } ?? "",
            ]))
        }
        return Kit.inset(col(8, head, col(4, rows)))
    }

    // MARK: Behind the words

    private static func tags(_ t: ChatTurn) -> [Tag] {
        var out: [Tag] = []
        func add(_ id: String, _ icon: String, _ name: String, _ count: Int, tip: String? = nil, _ build: @escaping () -> View) {
            out.append(Tag(id, icon, tr(name), "", count: ("neutral", count > 0 ? String(count) : ""), pinTip: tip, build))
        }
        if let p = t.plan, !p.work.isEmpty {
            add("work", "list.bullet", "chat-technical-breakdown", p.work.count, tip: tr("pin-breakdown")) {
                col(16, p.work.enumerated().map { i, w in work(t, i, w) })
            }
            if !p.alternatives.isEmpty {
                add("other", "arrow.left.arrow.right", "chat-alternatives", p.alternatives.count) { numbered("", p.alternatives) }
            }
        }
        if let diff = t.diff {
            add("diff", "pencil", "chat-differences-between-versions", diff.count) {
                diff.isEmpty
                    ? Kit.hint(tr("chat-version-same"))
                    : col(0, diff.map { Kit.tone($0.added ? "success" : "danger", "\($0.added ? "＋" : "－") \($0.text)").selectable() })
            }
        }
        let sent = t.steps.count + t.files.count
        if sent > 0 || t.proposal {
            add("sent", "paperplane.fill", "chat-what-was-sent", sent) {
                func listed(_ rows: [String]) -> String { rows.isEmpty ? tr("details-none") : joined(rows) }
                let effort = t.effort.filled ?? tr("tasks-default-effort")
                return col(
                    8, Kit.hint(tr("chat-requested-model", ["requested": t.requested, "t": effort])),
                    Kit.hint(tr("chat-selected-steps") + listed(t.steps)), Kit.hint(tr("chat-attachments") + listed(t.files)))
            }
        }
        if !t.evidence.isEmpty {
            add("evidence", "magnifyingglass", t.proposal ? "chat-run-evidence" : "chat-records-looked-at", t.evidence.count) {
                Kit.code(t.evidence.joined(separator: "\n"), wraps: true)
            }
        }
        return out
    }
    private static func work(_ t: ChatTurn, _ i: Int, _ w: PlanWork) -> View {
        let targets = w.targets.map { id in
            Kit.ghost("mappin.and.ellipse", id) {
                app.select([id])
                app.reveal(id, on: "graph")
            }.tipped(tr("chat-find-on-map", ["id": id])).sensitive(app.data?.has(id) == true)
        }
        let add = Kit.slow(.ghost, "plus", tr("chat-add-only-item-do")) {
            await app.ask("importWork", ["index": .int(t.index), "item": .int(i)])
        }
        let writes = Kit.pill(w.writesMap ? "accent" : "", tr(w.writesMap ? "todo-writes-map" : "todo-keeps-map"))
        return col(
            8, wrap(Kit.strong(w.title), Kit.role(w.role, ""), writes), Kit.hint(w.detail).selectable(),
            targets.isEmpty ? wrap(Kit.hint(tr("chat-item-isn-t-tied"))) : wrap(targets),
            w.files.isEmpty ? Kit.hint(tr("chat-after-adding-do-list")) : Kit.code(w.files.joined(separator: "\n"), wraps: true),
            t.current ? add : nil)
    }
}
