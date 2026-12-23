// Dispatched work: the tasks at the side, and for the open one what stands now, whose turn it is and what the person can do.
// Its phases and everything recorded about each are below.

import CoevonCore

@MainActor final class TasksPage {
    /// The person's own words about one acceptance item, not sent yet.
    struct Verdict {
        var verdict = ""
        var reason = ""
    }

    let root: View
    private let split: Master
    private let head = Keyed()
    private let cards = Keyed(4)
    private let body = Leaves()
    private let none = Keyed()
    private let top = Keyed(12)
    private let stages = Keyed(row(8))
    let tags = Sections(first: ["changes"])
    let log = TaskLog()
    private var picked: String?
    private var wanted: (task: String, stage: String)?
    private var subject = ""
    private var hasTask = false
    /// What the person has written and not sent, by where they wrote it.
    var reasons: [String: String] = [:]
    var verdicts: [String: Verdict] = [:]
    /// The task whose steps are marked on the map, and from which comparison.
    private var marked: (task: String, version: String)?
    private var askedForDiff: String?
    var tests = TaskTests.Asked()
    private var seen: [String: String] = [:]
    /// Where it says what to do now, for a task whose card a first hint can point at.
    weak var now: View?
    /// What the agent is doing.
    weak var doing: Label?

    init() {
        cards.root.margin(4, 10, 16)
        let list = col(0, head.root, Kit.scroll(cards.root).growDown())
        body.add(Kit.pageBody(col(20, top.root, Kit.scrollCode(stages.root), tags.root), 1200), named: "task")
        body.add(none.root.align(nil, .center), named: "none")
        split = Master(list, body, width: 280, least: 700)
        root = split
        split.onNarrow { [weak self] in self?.refresh() }
    }

    static var task: TaskState? { app.host.task }
    static func subject(_ t: TaskState) -> String { "\(t.id)|\(t.attempt)" }
    /// Acts on the task as it was shown; the service refuses when it has moved on since.
    @discardableResult static func run(_ t: TaskState, _ what: JSON) async -> Bool {
        await app.ask("runTask", ["seen": seen(t), "run": what])
    }
    static func seen(_ t: TaskState) -> JSON { ["task": .string(t.id), "attempt": .int(t.attempt)] }
    static func who(_ id: String) -> String {
        switch id {
        case "": return ""
        case "human", "manual", "user": return tr("tasks-you")
        case "codex", "claude", "gemini": return Kit.provider(id)
        default: return app.project?.roleName(id) ?? id
        }
    }

    /// Reads the tasks again, and opens the one under way when none is open.
    func opened() {
        go { [self] in
            guard let p = app.project, let d = app.data, samePath(p.map, d.path), samePath(p.repo, d.repo),
                await app.ask("refreshTasks"), !split.isNarrow, Self.task == nil
            else { return }
            if let c = app.host.tasks?.cards.first(where: { ["running", "waiting"].contains($0.group) }) {
                await app.ask("openTask", ["id": .string(c.id)])
            }
        }
    }
    func toggle(_ n: Int) -> Bool { hasTask && tags.toggle(n) }
    func pick(stage: String, of task: String) {
        split.showsContent = true
        if let t = Self.task, t.id == task, subject == Self.subject(t), t.stages.contains(where: { $0.id == stage }) {
            wanted = nil
            picked = stage
            refresh()
        } else {
            wanted = (task, stage)
        }
    }
    func stage(_ t: TaskState) -> StageView? {
        func find(_ id: String?) -> StageView? { t.stages.first { $0.id == id } }
        return find(picked) ?? find(t.suggested) ?? t.stages.first
    }

    func refresh() {
        let (all, task) = (app.host.tasks ?? TasksState(), Self.task)
        showList(all, open: task?.id)
        hasTask = task != nil
        body.show(hasTask ? "task" : "none")
        if let task { return show(task) }
        subject = ""
        unmark()
        let has = !all.cards.isEmpty
        none.show([Item("none", version(has)) {
            let go = has ? nil : Kit.secondary("list.bullet", tr("tasks-open-do-list")) { app.turn(to: "todo") }
            return Kit.empty(
                "gearshape", tr(has ? "tasks-pick-task" : "tasks-no-tasks-yet"),
                tr(has ? "tasks-task-s-progress-its" : "tasks-in-do-list-tick"), go)
        }])
    }

    // MARK: The tasks at the side

    private func showList(_ state: TasksState, open: String?) {
        let said = state.error.map { tr("tasks-couldn-t-read-tasks", ["error": $0]) }
            ?? (state.cards.isEmpty ? tr("tasks-project-has-no-tasks") : tr("tasks-text", ["count": state.cards.count]))
        head.show([Item("head", version(said)) {
            let again = Kit.iconButton("arrow.clockwise", tr("tasks-read-tasks-again")) { app.send("refreshTasks") }
            return Kit.split(Kit.hint(said), again).margin(8, 14, 0)
        }])
        let waiting = app.host.decisions
        var rows: [Item] = []
        if !waiting.isEmpty {
            let count = waiting.count
            rows.append(Item("decisions", version(count)) {
                Kit.strong(tr("tasks-waiting-for-you", ["count": count])).margin(4, 8, 4)
            })
        }
        var decided: Set<String> = []
        for w in waiting {
            guard let c = state.cards.first(where: { $0.id == w.target.task }) else {
                rows.append(Item("decision:\(w.key)", version(w, app.data?.serial)) { Decisions.list([w]) })
                continue
            }
            guard decided.insert(c.id).inserted else { continue }
            let more = waiting.filter { $0.target.task == c.id }.count - 1
            rows.append(card(c, open, waits: w, more: more))
        }
        var group = ""
        for c in state.cards where !decided.contains(c.id) {
            if c.group != group {
                group = c.group
                let names = [
                    "running": "tasks-in-progress", "waiting": "tasks-waiting-for-you-2", "closed": "tasks-finished",
                ]
                let name = tr(names[group] ?? "tasks-older-task")
                rows.append(Item("group:\(group)", version(name)) { Kit.hint(name).margin(12, 8, 4) })
            }
            rows.append(card(c, open))
        }
        rows += state.warnings.map { w in Item("warning:\(w)", "") { Kit.tone("warn", w).selectable() } }
        cards.show(rows)
    }
    private func card(_ c: TaskCard, _ open: String?, waits: DecisionItem? = nil, more: Int = 0) -> Item {
        let isOn = open == c.id
        let said = version(c.phase, c.attempt)
        let before = seen.updateValue(said, forKey: "\(app.map ?? "")|\(c.id)")
        let isNews = before != nil && before != said
        return Item(c.id, version(c, isOn, waits, more)) { [weak self] in self?.make(c, isOn, isNews, waits, more) ?? col(0) }
    }
    private func make(_ c: TaskCard, _ isOn: Bool, _ isNews: Bool, _ waits: DecisionItem?, _ more: Int) -> View {
        let state = c.phase.map { Kit.statusPill(c.tone ?? "", $0) } ?? Kit.pill("neutral", tr("tasks-record-only"))
        let title = c.title.filled
        let origin = c.requirements.first.map { r in
            tr("tasks-requirement", [
                "goal": r.goal, "wanted": c.requirements.count > 1 ? tr("tasks-text-19", ["count": c.requirements.count]) : "",
            ])
        }
        let content = col(
            4, (title.map(Kit.strong) ?? Kit.mono(c.id)).oneLine(), origin.map { Kit.hint($0).oneLine() },
            wrap(state, c.attempt.map { Kit.hint(tr("tasks-round", ["n": $0])) }),
            waits.map { Kit.tone($0.tone, more > 0 ? tr("tasks-text-2", ["title": $0.title, "more": more]) : $0.title) })
        var said = tr("tasks-text-3", [
            "id": title ?? c.id, "card": c.phase ?? tr("tasks-older-task"), "origin": origin.map { " " + $0 } ?? "",
        ])
        if let waits {
            said += tr("tasks-waiting-for-you-3", ["title": waits.title]) + (more > 0 ? tr("tasks-text-4", ["more": more]) : "")
        }
        let b = Button().wear("flat", "row-button")
        b.child = content
        b.set("picked", isOn)
        b.whenClicked { [weak self] in
            self?.split.showsContent = true
            if let waits {
                app.open(waits)
            } else if Self.task?.id != c.id {
                app.send("openTask", ["id": .string(c.id)])
            }
        }
        if isNews { content.light() }
        return b.named(said)
    }

    // MARK: The open task

    private func show(_ t: TaskState) {
        let subject = Self.subject(t)
        if self.subject != subject {
            self.subject = subject
            picked = wanted.flatMap { w in w.task == t.id && t.stages.contains { $0.id == w.stage } ? w.stage : nil }
            wanted = nil
            askedForDiff = nil
            log.clear()
            tests = TaskTests.Asked()
        }
        followMarks(t)
        let stage = stage(t)
        let (hasReport, isOutside) = (TaskReport.has(t), TaskReport.isOutside(t))
        let isNarrow = split.isNarrow
        let running = t.running?.id
        var rows = [Item(
            "head",
            version(isNarrow, t.id, t.title, t.attempt, t.phase, t.tone, t.path, t.legacy, t.merged, t.receipt, running)
        ) { [weak self] in self?.header(t, isNarrow) ?? col(0) }]
        if let r = t.revert { rows.append(Item("revert", version(subject, r)) { TaskNow.revert(t, r) }) }
        if hasReport {
            let seen = version(
                subject, t.stamp, t.merged, running, t.redlines, t.changes?.files, t.trialGoal, t.stages.map { $0.delivery?.note ?? "" },
                app.guide?.doc.revision)
            rows.append(Item("acceptance", seen) { TaskReport.make(t) })
        } else if let goal = t.trialGoal.filled {
            rows.append(Item("goal", version(subject, goal, t.path, t.base)) { TaskReport.start(t, goal) })
        }
        if !t.requirements.isEmpty { rows.append(Item("origin", version(t.id, t.requirements)) { Self.origin(t.requirements) }) }
        // What the agent is doing changes with every action, and the button to stop it beside it must not.
        var steady = t.running
        steady?.current = nil
        // In two halves, which the compiler reads faster.
        let whole = version(
            subject, t.next, steady, t.outcome, t.merge == nil, t.receipt, t.merged, t.acceptBlocked, t.reviewBlocked, t.legacy,
            t.revert == nil, t.canPrepareRevert, t.phase, isOutside)
        let own = version(
            stage?.id, stage?.guidance, stage?.startBlocked, stage?.expected, stage?.reviewProvider, stage?.provider, stage?.model,
            stage?.reviewer)
        rows.append(Item("now", whole + own) { [weak self] in self.map { TaskNow.make(t, stage, on: $0) } ?? col(0) })
        if let u = t.usage, !u.text.isEmpty { rows.append(Item("usage", version(u)) { Self.usage(u) }) }
        if let m = t.merge { rows.append(Item("merge", version(subject, m)) { TaskNow.merge(t, m) }) }
        top.show(rows)
        if let r = t.running { doing?.text = TaskNow.doing(r) }
        showStages(t, stage)
        log.show(t)
        tags.show(
            subject, stage.map { TaskParts.tags(self, t, $0) } ?? [TaskParts.legacy(t)], first: t.running == nil ? nil : "log",
            collapsed: t.trialGoal != nil)
        askForDiff(t)
    }
    /// The changes are read once a run ends, and again after something new is recorded.
    private func askForDiff(_ t: TaskState) {
        let key = "\(subject)|\(t.log?.rows.first?.seq ?? -1)"
        if t.changes != nil || t.running != nil || !app.host.isConnected || askedForDiff == key { return }
        askedForDiff = key
        app.send("taskDiff")
    }
    /// Draws the task again, when it is still the one that is open.
    func redraw(_ t: TaskState) { if let n = Self.task, n.id == t.id { show(n) } }
    func pick(_ stage: String) {
        picked = stage
        if let t = Self.task { show(t) }
    }

    // MARK: Marks on the map

    private func unmark() {
        if marked == nil { return }
        marked = nil
        Activity.mark(nil)
    }
    /// The marks follow the comparison while it is this task's, and leave with it.
    private func followMarks(_ t: TaskState) {
        guard let marked else { return }
        guard let c = t.compare, !c.pending, marked.task == t.id, Activity.view.marks != nil else { return unmark() }
        let new = version(c)
        if new == marked.version { return }
        self.marked = (t.id, new)
        Activity.mark(TaskParts.marks(c))
    }
    func isMarked(_ t: TaskState) -> Bool { marked?.task == t.id }
    /// Marking shows the map, where the marks are. Clearing them stays here.
    func toggleMarks(_ t: TaskState, _ c: StepsCompare) {
        let was = isMarked(t)
        if was {
            unmark()
        } else {
            marked = (t.id, version(c))
            Activity.mark(TaskParts.marks(c))
        }
        refresh()
        if !was { app.turn(to: "graph") }
    }

    // MARK: Its head and its phases

    private func header(_ t: TaskState, _ isNarrow: Bool) -> View {
        let back = isNarrow
            ? Kit.iconButton("chevron.left", tr("tasks-back-task-list")) { [weak self] in self?.split.showsContent = false } : nil
        let words = wrap(
            Kit.title(t.title.filled ?? t.id), Kit.statusPill(t.tone ?? "", t.phase ?? tr("tasks-older-task")),
            t.attempt > 0 ? Kit.hint(tr("tasks-round-2", ["attempt": t.attempt])) : nil
        ).grow().align(nil, .center)
        let editor = Kit.iconButton("square.and.pencil", tr("tasks-open-task-worktree-in")) { app.send("openEditor") }
        let folder = Kit.iconButton("folder", tr("tasks-open-in-file-explorer")) {
            if isFolder(t.path) { app.open(path: t.path) } else { app.message(tr("tasks-worktree-folder-no-longer"), problem: true) }
        }
        let more = Kit.iconButton("ellipsis", tr("tasks-more-task-actions"))
        more.whenClicked { [weak self, weak more] in if let self { more?.popMenu(self.menu(t)) } }
        return row(8, back, words, row(0, editor, folder, more))
    }
    private func menu(_ t: TaskState) -> [MenuLine] {
        let isIdle = t.running == nil
        let all: [MenuLine] = [
            .item("doc.on.doc", tr("tasks-copy-worktree-path")) { app.copy(t.path, tr("tasks-worktree-path-copied")) },
            .item("questionmark.circle", tr("tasks-task-questions-map-proposals")) { ActivityPanel.show(task: true) },
        ]
        if t.legacy {
            return all + [.item("clock.arrow.circlepath", tr("tasks-past-task-records")) { TaskInfo.open(nil) }]
        }
        return all + [
            .item("arrowshape.turn.up.right", tr("tasks-hand-over-phase"), when: isIdle && !t.receipt && !t.merged) {
                go { await TaskAsks.handOver(t, on: self) }
            },
            .item("arrow.uturn.backward", tr("tasks-send-back-start-new"), when: isIdle && !t.merged) {
                go { await TaskAsks.retry(t, on: self) }
            },
            .line,
            .item("doc.on.doc", tr("tasks-copy-task-summary"), when: isIdle) { go { await Self.run(t, ["action": "export"]) } },
            .item("link", tr("tasks-external-tracker-reference"), when: isIdle) { go { await TaskAsks.board(t) } },
        ]
    }
    private static func origin(_ list: [TaskRequirement]) -> View {
        col(12, list.map { o in
            col(
                4, Kit.hint(tr("tasks-from-requirement-version", ["version": o.version])), Kit.inset(Kit.hint(o.goal).selectable()),
                o.items.isEmpty ? nil : Kit.hint(tr("tasks-task-does") + joined(o.items)))
        })
    }
    private static func usage(_ u: UsageView) -> View {
        row(6, Kit.quietIcon("bolt", 14), Kit.hint(tr("tasks-usage", ["line": u.line]))).tipped(u.line == u.text ? "" : u.text)
    }

    private func showStages(_ t: TaskState, _ selected: StageView?) {
        var rows: [Item] = []
        for (i, s) in t.stages.enumerated() {
            if i > 0 { rows.append(Item("arrow\(i)", "") { Kit.quietIcon("chevron.right", 12) }) }
            let isOn = selected?.id == s.id
            let seen = version(i, isOn, s.role, s.state, s.tone, s.provider, s.model, s.reviewer, s.reviewProvider, s.reviewModel, s.usage)
            rows.append(Item(s.id, seen) { [weak self] in self?.button(i, s, isOn) ?? col(0) })
        }
        stages.root.isVisible = !rows.isEmpty
        stages.show(rows)
    }
    private func button(_ i: Int, _ s: StageView, _ isOn: Bool) -> View {
        let doer = Kit.agentModel(s.provider, s.model)
        let checker = Kit.agentModel(s.reviewProvider ?? "", s.reviewModel ?? "")
        let (job, you) = (Self.who(s.reviewer), tr("tasks-you"))
        var accepts: String?
        if checker == you {
            accepts = tr("tasks-review-you")
        } else if !checker.isEmpty {
            accepts = job.isEmpty || job == you
                ? tr("tasks-review-2", ["checker": data(checker)]) : tr("tasks-review", ["job": data(job), "checker": data(checker)])
        }
        func plain(_ l: Label) -> Label {
            l.wraps = false
            return l
        }
        let b = Button().wear("member")
        b.child = col(
            4, row(8, Kit.quietIcon(Kit.roleIcon(s.role), 16), plain(Kit.strong("\(i + 1)  \(s.role)"))),
            row(8, Kit.pill(s.tone, s.state), plain(Kit.hint(doer))), accepts.map { plain(Kit.hint($0)) })
        b.set("chosen", isOn)
        b.least.width = 168
        let duty = Kit.duty(doer, job, checker)
        let used = s.usage.flatMap { $0.text.isEmpty ? nil : tr("tasks-phase-s-usage", ["text": $0.text]) }
        b.whenClicked { [weak self] in self?.pick(s.id) }
        return b.margin(1, 0, 6).tipped(used ?? tr("tasks-text-5", ["role": s.role, "duty": duty]))
            .named(tr("tasks-phase", ["role": s.role, "state": s.state, "duty": duty]))
    }
}

extension Optional where Wrapped == String {
    /// The words, when there are any.
    var filled: String? { flatMap { $0.isEmpty ? nil : $0 } }
}
