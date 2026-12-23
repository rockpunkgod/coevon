// Questions the person answers before something happens to a task.

import CoevonCore

@MainActor enum TaskAsks {
    /// Signs off. An item every phase called not relevant needs the person's own reason first.
    static func accept(_ shown: TaskState) async -> Bool {
        func latest(_ t: TaskState) -> TaskState { TasksPage.task.flatMap { $0.id == t.id ? $0 : nil } ?? t }
        // The button may have been drawn before the latest verdicts arrived.
        var t = latest(shown)
        // The engine signs off exactly the content that was read here, so it is read first when only one phase's changes are.
        if t.acceptance?.proof == nil {
            guard await app.ask("taskDiff") else { return false }
            t = latest(t)
        }
        let proof: JSON = t.acceptance?.proof.map { ["revision": .string($0.revision), "snapshot": .string($0.snapshot)] } ?? .null
        var what: JSON = ["action": "accept", "prepare": true, "proof": proof]
        let open = (t.acceptance?.rows ?? []).filter { $0.status == "needs_reason" }
        if !open.isEmpty {
            let boxes = open.map { _ in Area(placeholder: tr("tasks-why-item-can-be"), least: 56, most: 160) }
            let fields = zip(open, boxes).map { Kit.field(tr("tasks-item-2", ["key": $0.key, "text": $0.text]), $1) }
            let q = Question(tr("tasks-these-items-weren-t"), "", fields: col(12, Kit.hint(tr("tasks-every-phase-judged-not")), fields))
                .answer("yes", tr("tasks-write-reason-sign-off"), main: true)
            whenWritten(q, "yes", boxes)
            guard await q.ask() == "yes" else { return false }
            what["waivers"] = JSON(zip(open, boxes).map { ["key": .string($0.key), "reason": .string($1.trimmed)] as JSON })
        }
        return await TasksPage.run(t, what)
    }
    /// The answer can be given once every box has words in it.
    private static func whenWritten(_ q: Question, _ answer: String, _ boxes: [Area]) {
        let held = boxes.map(Weakly.init)
        let check = { [weak q] in q?.enable(answer, held.allSatisfy { $0.it?.trimmed.isEmpty == false }) }
        _ = check()
        boxes.forEach { $0.onChange { _ = check() } }
    }

    static func retry(_ t: TaskState, on page: TasksPage) async {
        let key = "\(TasksPage.subject(t))|retry"
        let reason = Area(page.reasons[key] ?? "", placeholder: tr("tasks-say-what-needs-change"), least: 96, most: 240)
        // The boxes start at the limits this round had, so the person sees them before changing them.
        let held = page.stage(t)?.limits
        let before: Limits.Bounds = (held?.actions, held?.minutes)
        let limits = Limits(before)
        let fields = col(
            12, Kit.field(tr("tasks-why-start-new-round"), reason), Kit.hint(tr("tasks-limits-for-new-round")), limits.root)
        let q = Question(tr("tasks-send-back-start-new-2"), tr("tasks-worktree-its-changes-are"), fields: fields)
            .answer("yes", tr("tasks-new-round"), main: true)
        whenWritten(q, "yes", [reason])
        reason.onChange { [weak page, weak reason] in page?.reasons[key] = reason?.text }
        guard await q.ask() == "yes" else { return }
        var what: JSON = ["action": "retry", "reason": .string(reason.trimmed)]
        // Unchanged limits are left out, so the round keeps what it had. Changed ones replace both.
        let after = limits.bounds
        if after != before { what["limits"] = Limits.json(after) }
        await TasksPage.run(t, what)
    }

    static func handOver(_ t: TaskState, on page: TasksPage) async {
        guard let s = page.stage(t) else { return }
        var (agent, effort) = (s.provider, s.effort)
        let (model, reason) = (Field(s.model), Area(least: 80, most: 200))
        func choose(_ options: [String], _ now: String, _ act: @escaping (String) -> Void) -> View {
            Kit.choice(Choices.named(options.contains(now) ? options : options + [now]), now, act)
        }
        // A new agent needs a model name of its own. Keeping the old one would send it to the wrong client.
        let agents = choose(Choices.agents, agent) { [weak model] v in
            if v != s.provider, model?.text == s.model { model?.text = "" }
            agent = v
        }
        let efforts = choose(Choices.efforts, effort) { effort = $0 }
        let fields = col(
            12, Kit.field(tr("tasks-agent-hand-over"), agents), Kit.field(tr("tasks-model-hand-over"), model),
            Kit.field(tr("tasks-reasoning-effort"), efforts), Kit.field(tr("tasks-why-hand-over"), reason))
        let q = Question(
            tr("tasks-hand-over-phase-2", ["role": s.role]), tr("tasks-pass-phase-another-agent"), fields: fields
        ).answer("yes", tr("tasks-confirm-hand-over"), main: true)
        let check = { [weak q, weak model, weak reason] in
            _ = q?.enable("yes", model?.trimmed.isEmpty == false && reason?.trimmed.isEmpty == false)
        }
        check()
        model.onChange(check)
        reason.onChange(check)
        guard await q.ask() == "yes" else { return }
        await TasksPage.run(t, [
            "action": "handoff", "stage": .string(s.id), "agent": .string(agent), "model": .string(model.trimmed),
            "effort": .string(effort), "reason": .string(reason.trimmed),
        ])
    }

    /// Where the task stands in a tracker elsewhere.
    static func board(_ t: TaskState) async {
        let (system, reference, raw) = (Field(), Field(), Area(least: 80, most: 200))
        let fields = col(
            12, Kit.field(tr("tasks-tracker-name"), system), Kit.field(tr("tasks-task-number-or-link"), reference),
            Kit.field(tr("tasks-or-paste-reference-json"), raw))
        let q = Question(tr("tasks-external-tracker-reference-2"), tr("tasks-reference-kept-only-on"), fields: fields)
            .answer("import", tr("tasks-import-json")).answer("save", tr("tasks-save-reference"), main: true)
        let check = { [weak q, weak system, weak reference] in
            _ = q?.enable("save", system?.trimmed.isEmpty == false && reference?.trimmed.isEmpty == false)
        }
        check()
        system.onChange(check)
        reference.onChange(check)
        whenWritten(q, "import", [raw])
        switch await q.ask() {
        case "save":
            await TasksPage.run(
                t, ["action": "link", "system": .string(system.trimmed), "reference": .string(reference.trimmed)])
        case "import": await TasksPage.run(t, ["action": "importLinks", "raw": .string(raw.text)])
        default: break
        }
    }
}
