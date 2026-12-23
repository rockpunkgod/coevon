// What stands now for a task: whose turn it is, the buttons that take it further, and the sheets that merge it or take it back.

import CoevonCore

@MainActor enum TaskNow {
    static func make(_ t: TaskState, _ s: StageView?, on page: TasksPage) -> View {
        var (tone, title, hint) = s.map { ($0.guidance.tone, $0.guidance.title, $0.guidance.hint) }
            ?? ("neutral", tr("tasks-older-task-2"), tr("tasks-you-can-see-its"))
        if TaskReport.isOutside(t), ["review", "accept", "merge"].contains(t.next) {
            (tone, title, hint) = ("danger", tr("guide-resolve"), tr("guide-scope-error"))
        }
        let heading = wrap(Kit.pill(tone, tr("tasks-now")), Kit.strong(title)).align(.start)
        page.now = t.trialGoal == nil && t.revert == nil && !TaskReport.has(t) ? heading : nil
        let words = col(4, heading, Kit.hint(hint))
        if let r = t.running {
            let said = Kit.hint(doing(r))
            page.doing = said
            words.add(said)
        }
        if let o = t.outcome {
            if o.text != t.phase { words.add(Kit.pill(o.tone, o.text)) }
            if let r = o.reason.filled { words.add(Kit.text(r).selectable()) }
        }
        let can = actions(t, s, on: page)
        return Kit.card(can.isEmpty ? words : col(12, words, wrap(can)))
    }

    static func doing(_ r: RunningTask) -> String {
        r.current ?? tr(r.stoppable ? "tasks-no-new-action-yet" : "tasks-step-quick-runs-end")
    }
    private static func doing(_ icon: String, _ words: String, _ t: TaskState, _ what: JSON) -> Button {
        Kit.slow(.primary, icon, words) { await TasksPage.run(t, what) }
    }
    private static func actions(_ t: TaskState, _ s: StageView?, on page: TasksPage) -> [View] {
        guard let s, t.merge == nil else { return [] }
        if let r = t.running {
            if !r.stoppable { return [] }
            return [Kit.slow(.secondary, "stop.fill", tr(r.stopping ? "tasks-stopping" : "tasks-stop-keep-worktree")) {
                await app.ask("stopTask", ["task": .string(t.id)])
            }.sensitive(!r.stopping)]
        }
        func open(_ look: Kit.Look, _ icon: String, _ words: String, _ tag: String) -> View {
            Kit.button(look, icon, tr(words)) { [weak page] in page?.tags.open(tag) }
        }
        func again(_ words: String) -> View {
            Kit.primary("arrow.uturn.backward", tr(words)) { [weak page] in
                if let page { go { await TaskAsks.retry(t, on: page) } }
            }
        }
        let next = t.next ?? ""
        let what = tr("tasks-review-what-will-be")
        if TaskReport.isOutside(t), ["review", "accept", "merge"].contains(next) {
            return [open(.secondary, "doc.text", "tasks-see-phase-s-changes", "changes"), again("tasks-send-back-start-new")]
        }
        switch next {
        case "recover": return [doing("arrow.clockwise", tr("tasks-check-unfinished-runs"), t, ["action": "recover"])]
        case "rework": return [again("tasks-start-new-round")]
        case "accept": return [Kit.blocked(Kit.slow(.primary, "doc.text", what) { await TaskAsks.accept(t) }, t.acceptBlocked)]
        case "merge", "resolve": return [doing("doc.text", what, t, ["action": "prepareMerge"])]
        case "done":
            let undo = Kit.slow(.secondary, "arrow.uturn.backward", tr("guide-undo")) {
                await TasksPage.run(t, ["action": "prepareRevert"])
            }.tipped(tr("tasks-first-prepares-revert-commit"))
            let todo = Kit.secondary("list.bullet", tr("tasks-open-do-list")) { app.turn(to: "todo") }
            return t.canPrepareRevert && t.revert == nil ? [undo, todo] : [todo]
        case "start", "review": return next == "review" && s.expected == "review" ? review(t, s, open) : start(t, s, on: page)
        default: return []
        }
    }
    private static func start(_ t: TaskState, _ s: StageView, on page: TasksPage) -> [View] {
        guard let blocked = s.startBlocked else {
            if s.expected == "review" { return [] }
            let words = tr("tasks-start", ["provider": Kit.provider(s.provider)])
            return [doing("play.fill", words, t, ["action": "implement", "stage": .string(s.id)])
                .tipped("\(s.role) · \(Kit.provider(s.provider)) / \(s.model)")]
        }
        if s.expected != nil { return [] }
        guard let next = t.suggested, next != s.id else { return [Kit.hint(blocked)] }
        let name = t.stages.first { $0.id == next }?.role ?? next
        return [Kit.secondary("chevron.right", tr("tasks-go", ["next": name])) { [weak page] in page?.pick(next) }]
    }
    private static func review(
        _ t: TaskState, _ s: StageView, _ open: (Kit.Look, String, String, String) -> View
    ) -> [View] {
        if s.reviewProvider == "manual" { return [open(.primary, "person.crop.circle", "tasks-review-by-hand-2", "review")] }
        let auto = doing(
            "checkmark.shield", tr("tasks-start-independent-review"), t, ["action": "review", "stage": .string(s.id)])
        let own = s.reviewProvider == nil ? [open(.secondary, "person.crop.circle", "tasks-review-by-hand", "review")] : []
        return [Kit.blocked(auto, t.reviewBlocked)] + own
    }

    // MARK: Merging, and taking it back

    /// A field that must be written before the button can be used, and why it cannot be yet.
    private static func needs(_ field: Area, _ button: Button, _ missing: String) -> Label {
        let why = Kit.hint("").align(nil, .center)
        let check = { [weak field, weak button, weak why] in
            let isWritten = field?.trimmed.isEmpty == false
            button?.isSensitive = isWritten
            why?.text = isWritten ? "" : tr(missing)
        }
        check()
        field.onChange(check)
        return why
    }
    private static func listed(_ words: String, _ files: [String]) -> View {
        Kit.disclosure(words) { Kit.mono(files.joined(separator: "\n")) }
    }

    static func merge(_ t: TaskState, _ m: MergeView) -> View {
        let isMapOnly = m.external != nil && m.files.isEmpty
        let note = Area(t.title ?? "", least: 64, most: 200)
        let both = "tasks-commit-merge-update-external"
        let (title, verb) = isMapOnly
            ? ("tasks-apply-map-update", "tasks-apply-confirmed-map-update")
            : m.external != nil ? (both, both) : ("tasks-commit-fast-forward-merge", "tasks-confirm-commit-fast-forward")
        let confirm = Kit.slow(.primary, "checkmark", tr(verb)) { [weak note] in
            await TasksPage.run(t, [
                "action": "merge", "snapshot": .string(m.snapshot), "message": .string(note?.trimmed ?? ""),
                "external": .bool(m.external != nil),
            ])
        }
        let why = needs(note, confirm, "tasks-fill-in-message-first")
        let round = Kit.hint(tr("tasks-round-2", ["attempt": m.attempt]))
        let place = isMapOnly
            ? wrap(round, Kit.hint(tr("tasks-applies-only-confirmed-map")))
            : wrap(
                Kit.pill("accent", tr("tasks-target-branch", ["target": m.target])), round,
                Kit.hint(tr("tasks-merges-only-what-was")))
        let external = m.external.map { e in
            Kit.inset(col(
                8, Kit.strong(tr(isMapOnly ? "tasks-external-map" : "tasks-external-map-updated-too")), Kit.mono(e.target),
                Kit.hint(tr("tasks-original-backed-up-task")),
                Kit.disclosure(tr("tasks-see-map-changes")) { DiffView.make(e.diff, truncated: e.truncated) }))
        }
        let cancel = Kit.slow(.secondary, "", tr(isMapOnly ? "group-cancel" : "tasks-cancel-merge")) { await app.ask("cancelMerge") }
        return Kit.card(col(
            12, Kit.strong(tr(title)), place, m.files.isEmpty ? nil : listed(tr("tasks-text-17", ["count": m.files.count]), m.files),
            external, Kit.field(tr(isMapOnly ? "tasks-update-note" : "tasks-commit-message"), note), wrap(confirm, cancel, why)))
    }

    static func revert(_ t: TaskState, _ r: RevertView) -> View {
        let title = Kit.strong(tr("tasks-revert-merge-2"))
        let cancel = Kit.slow(.secondary, "", tr(r.ready ? "group-cancel" : "library-close")) {
            await TasksPage.run(t, ["action": "cancelRevert"])
        }
        if !r.ready {
            let conflicts = r.conflicts.map { c in
                Kit.inset(col(
                    4, Kit.mono(c.file), c.commits.map { Kit.hint(tr("tasks-text-18", ["when": $0.when, "subject": $0.subject])) }))
            }
            return Kit.card(col(
                12, title, Forms.banner("danger", tr("tasks-can-t-revert-now"), r.why), conflicts,
                conflicts.isEmpty ? nil : Kit.hint(tr("tasks-these-files-were-changed")), TaskReport.details(t), cancel))
        }
        let note = Area(placeholder: tr("tasks-for-example-after-release"), least: 48, most: 160)
        let confirm = Kit.slow(.primary, "arrow.uturn.backward", tr("tasks-confirm-reverting-merge")) { [weak note] in
            let ok = await TasksPage.run(t, ["action": "revert", "form": JSON(r.form), "message": .string(note?.trimmed ?? "")])
            if ok { app.announce(tr("tasks-merge-was-reverted")) }
            return ok
        }
        let why = needs(note, confirm, "tasks-write-why-you-re")
        let message = r.message.isEmpty
            ? nil : wrap(Kit.hint(tr("tasks-revert-commit-will-say")), Kit.strong(r.message).selectable())
        return Kit.card(col(
            12, title,
            wrap(Kit.pill("warn", tr("tasks-changes-target-branch")), Kit.hint(tr("tasks-target-branch", ["target": r.target]))),
            Kit.text(tr(r.files.isEmpty ? "tasks-merge-put-back-before" : "tasks-revert-commit-added-on")),
            r.files.isEmpty ? nil : listed(tr("tasks-put-back", ["count": r.files.count]), r.files),
            r.external ? Kit.hint(tr("tasks-external-map-also-goes")) : nil, message, Kit.hint(tr("tasks-revert-commit-ordinary-commit")),
            Kit.field(tr("tasks-why-you-re-reverting"), note), wrap(confirm, cancel, why)))
    }
}
