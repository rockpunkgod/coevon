// The sheet looked over before work is handed out: who does what, which files each may change, the limits, and whether this
// computer can hold them to it. A trial of the guide uses the same sheet in plainer words.

import CoevonCore

/// Who can do the work, who can look it over, and how hard they think, as the service names them.
@MainActor enum Choices {
    static let agents = ["codex", "claude", "gemini"]
    static let reviewers = ["manual"] + agents
    static let efforts = ["", "low", "medium", "high", "xhigh"]
    static func named(_ values: [String]) -> [(String, String)] { values.map { ($0, word($0)) } }
    static func word(_ value: String) -> String {
        switch value {
        case "": return tr("tasks-model-default")
        case "manual": return tr("review-method-manual")
        case _ where efforts.contains(value): return Kit.effortName(value)
        default: return Kit.provider(value)
        }
    }
}

@MainActor final class ReviewSheet {
    let root: View
    private let head = Keyed()
    private let content = Keyed(12)
    private let roles = Keyed(Columns(12, most: 2, least: 460, even: true))
    private var strips: [String: Tags] = [:]
    private var limits: Limits?
    /// What the service holds, and what the boxes last asked for.
    private var said: Limits.Bounds = (nil, nil)
    private var checked: String?
    private var turn = 0
    private var isChecking = false

    init() { root = col(0, head.root, Kit.pageBody(col(24, content.root, roles.root), 1200).growDown()) }

    private var now: ReviewState? { app.host.review }
    private static func set(_ role: String, _ field: String, _ value: String) async -> Bool {
        await app.ask("setRole", ["role": .string(role), "field": .string(field), "value": .string(value)])
    }
    func toggle(_ n: Int) -> Bool { (strips.values.first { $0.root.hasFocus } ?? strips.values.first)?.toggle(n) == true }

    /// Whether there is a sheet to show.
    func refresh() -> Bool {
        guard let r = now else {
            [head, content, roles].forEach { $0.clear() }
            strips = [:]
            (limits, checked, isChecking) = (nil, nil, false)
            turn += 1
            return false
        }
        checkSoon(r)
        showHead(r)
        strips = strips.filter { id, _ in r.roles.contains { $0.id == id } }
        content.show([
            Item("state", version(r.trial, r.revision, r.ready, r.busy, r.passed, r.problems, r.results)) { [weak self] in
                self?.status(r) ?? col(0)
            },
            Item("entries", version(r.trialGroups, r.entries, r.base, r.branch, r.roles.map(\.files))) { Self.entries(r) },
            Item("limits", version(r.trial)) { [weak self] in self?.limitsCard(r) ?? col(0) },
        ])
        roles.show(r.roles.map { x in
            let known = [r.models[x.setting.provider], r.models[x.setting.reviewAgent]]
            return Item(x.id, version(r.trial, x.name, x.setting, x.limits, x.steps, known)) { [weak self] in self?.role(x, r) ?? col(0) }
        })
        for x in r.roles { strips[x.id]?.show(x.id, Self.tags(r, x)) }
        syncLimits(r)
        return true
    }
    private func showHead(_ r: ReviewState) {
        let (trial, isBusy, ready, passed, failed) = (r.trial, r.busy || isChecking, r.ready, r.passed, !r.problems.isEmpty)
        let sub = trial
            ? tr("guide-copy") : tr("review-branch", ["count": r.entries.count, "count2": r.roles.count, "branch": r.branch])
        head.show([Item("head", version(trial, sub, isBusy, ready, passed, failed)) { [weak self] in
            let back = Kit.iconButton("chevron.left", tr("review-back-do")) {
                go {
                    let map = app.map
                    if await app.ask("closeReview"), trial, app.map == map { app.turn(to: "guide") }
                }
            }
            let side: View
            if isBusy {
                side = row(8, Spinner(), Kit.hint(tr("review-checking-permissions-on-computer")).align(nil, .center))
            } else if !passed, ready || failed {
                side = Kit.slow(.secondary, "arrow.clockwise", tr("review-check-again")) {
                    guard let self else { return false }
                    self.turn += 1
                    return await self.check(self.turn)
                }.sensitive(ready)
            } else {
                side = Kit.slow(.primary, "lock", tr(trial ? "guide-confirm-copy" : "review-confirm-create-tasks")) {
                    await self?.freeze() ?? false
                }.sensitive(passed)
            }
            let words = col(2, Kit.title(tr(trial ? "guide-confirm" : "review-dispatch-review-sheet")), Kit.hint(sub)).grow()
            return Kit.split(row(8, back, words), side).margin(14, 16, 6)
        }])
    }

    // MARK: The check on this computer

    /// Once for each version of the sheet, after a moment without changes.
    private func checkSoon(_ r: ReviewState) {
        if !r.ready {
            if isChecking {
                turn += 1
                isChecking = false
            }
            return checked = nil
        }
        if r.busy || r.passed || r.revision.isEmpty || checked == r.revision { return }
        checked = r.revision
        turn += 1
        isChecking = true
        go { [self, turn] in
            await wait(500)
            _ = await check(turn, r.revision)
        }
    }
    private func isStale(_ turn: Int, _ revision: String?) -> Bool {
        guard turn == self.turn, let r = now else { return true }
        return r.busy || r.passed || !r.ready || revision.map { $0 != r.revision } == true
    }
    private func check(_ turn: Int, _ revision: String? = nil) async -> Bool {
        var done = false
        if !isStale(turn, revision) {
            isChecking = true
            now.map(showHead)
            if await saveLimits(), !isStale(turn, revision) { done = await app.ask("checkReview") }
        }
        if turn == self.turn, isChecking {
            isChecking = false
            now.map(showHead)
        }
        return done
    }

    // MARK: The limits of a round

    private static func bounds(_ r: ReviewState) -> Limits.Bounds { (r.limits?.actions, r.limits?.minutes) }
    private func limitsCard(_ r: ReviewState) -> View {
        said = Self.bounds(r)
        let limits = Limits(said)
        self.limits = limits
        limits.onChange { [weak self] in go { _ = await self?.saveLimits() } }
        let card = Kit.card(col(
            8, Kit.strong(tr("review-limits-for-each-round")),
            Kit.explain(tr("review-what-happens-at-limit"), tr("review-when-one-reached-round")), limits.root))
        return r.trial ? Kit.disclosure(tr("review-limits-for-each-round")) { card } : card
    }
    /// Whether the service holds what the boxes say.
    private func saveLimits() async -> Bool {
        guard let wanted = limits?.bounds else { return true }
        let before = said
        said = wanted
        if before == wanted { return true }
        let ok = await app.ask("setLimits", Limits.json(wanted))
        if !ok, said == wanted { said = before }
        return ok
    }
    private func syncLimits(_ r: ReviewState) {
        let held = Self.bounds(r)
        guard let limits, limits.bounds == said, held != said else { return }
        said = held
        limits.bounds = held
    }
    private func freeze() async -> Bool {
        guard await saveLimits(), let r = now else { return false }
        return await app.ask("freezeReview", ["revision": .string(r.revision)])
    }

    // MARK: How it stands

    private func status(_ r: ReviewState) -> View {
        if r.trial, r.ready, !r.busy, r.passed || !r.problems.isEmpty { return trialStatus(r) }
        if !r.problems.isEmpty {
            return Forms.banner(
                "danger", tr("review-deal-with-first", ["count": r.problems.count]), "",
                col(4, r.problems.map { Kit.text("• \($0)").selectable() }))
        }
        if r.busy {
            return Forms.banner("accent", tr("review-checking-permissions-on-computer-2"), tr("review-step-sends-no-model"))
        }
        if r.passed {
            let list = col(4, r.results.map { Kit.hint($0.text).selectable().tipped($0.detail) })
            return Forms.banner(
                "success", tr("review-permission-check-passed-on"), tr("review-freezing-only-creates-separate"), r.results.isEmpty ? nil : list)
        }
        return Forms.banner("accent", tr("review-scope-complete"), tr("review-checking-permissions-on-computer-3"))
    }
    private func trialStatus(_ r: ReviewState) -> View {
        let blocked = r.passed
            ? [] : r.roles.filter { x in ["claude", "gemini"].contains(x.setting.provider) && x.limits.contains { $0.tone == "danger" } }
        let evidence = r.passed ? r.results.map { x in x.detail.map { "\(x.text)\n\($0)" } ?? x.text } : r.problems
        let more = col(
            8,
            blocked.map { x in
                Kit.slow(.secondary, "arrow.left.arrow.right", tr("guide-switch", ["role": x.name])) { [weak self] in
                    guard let now = self?.now, now.trial, !now.busy, now.revision == r.revision else { return false }
                    return await Self.set(x.id, "provider", "codex")
                }
            },
            Kit.disclosure(tr("guide-details")) { Kit.mono(evidence.joined(separator: "\n\n")).selectable() })
        if r.passed { return Forms.banner("success", tr("guide-preflight-ok"), "", more) }
        return Forms.banner(
            "danger", tr("guide-preflight-failed"), tr(blocked.isEmpty ? "guide-preflight-help" : "guide-switch-help"), more)
    }

    // MARK: What is asked

    private static func entries(_ r: ReviewState) -> View {
        guard r.trial else {
            return Kit.card(col(8, Kit.strong(tr("review-items-picked")), r.entries.map { e in
                let title = app.data?.step(e.step).map { "\(e.step) \($0.title)" } ?? e.step
                return col(4, Kit.text(title), e.note.isEmpty ? nil : Kit.hint(e.note).selectable())
            }))
        }
        let files = Set(r.roles.flatMap(\.files)).sorted()
        let notes = r.entries.map(\.note).reduce(into: [String]()) { if !$0.contains($1) { $0.append($1) } }
        var names = ""
        if let g = app.guide, g.doc.revision == r.mapRevision {
            names = joined(g.doc.groups.indices.filter { r.trialGroups.contains(g.doc.groups[$0].id) }.map(g.name))
        }
        let details = ([r.branch, r.base] + r.entries.map(\.step)).joined(separator: "\n")
        return Kit.card(col(
            8, Kit.strong(tr("guide-original")), Kit.text(notes.joined(separator: "\n")).selectable(),
            names.isEmpty ? nil : Kit.tone("success", tr("guide-allowed", ["names": names])), Kit.hint(tr("guide-confirm-note")),
            Kit.disclosure(tr("guide-file-count", ["count": files.count])) { Kit.mono(files.joined(separator: "\n")).selectable() },
            Kit.disclosure(tr("guide-details")) { Kit.mono(details).selectable() }))
    }

    // MARK: One role

    private func role(_ x: ReviewRole, _ r: ReviewState) -> View {
        let (project, s) = (app.project, x.setting)
        let job = ["human", "manual", "user", ""].contains(s.reviewer) ? tr("tasks-you") : project?.roleName(s.reviewer) ?? s.reviewer
        let duty = Kit.duty(Kit.agentModel(s.provider, s.model), job, Kit.agentModel(s.reviewAgent, s.reviewModel))
        let limits = x.limits.map { l in
            Forms.banner(
                ["danger", "warn"].contains(l.tone) ? l.tone : "accent",
                tr(l.tone == "danger" ? "review-agent-can-t-implement" : "review-how-review-works"), l.text)
        }
        func choose(_ label: String, _ field: String, _ value: String, _ options: [(String, String)]) -> View {
            Forms.pick(tr(label), options, value) { v in go { _ = await Self.set(x.id, field, v) } }
        }
        func model(_ label: String, _ field: String, _ value: String, _ agent: String) -> View {
            Forms.model(tr(label), value, r.models[agent] ?? []) { await Self.set(x.id, field, $0) }
        }
        let who = (project.map { p in p.roles.keys.sorted().map { ($0, p.roles[$0] ?? $0) } } ?? []) + [("human", tr("review-you"))]
        let isChecked = s.reviewAgent != "manual"
        let strip = Tags()
        strips[x.id] = strip
        let controls = col(
            12,
            wrap(
                choose("review-implementing-agent", "provider", s.provider, Choices.named(Choices.agents)),
                model("chat-model", "model", s.model, s.provider),
                choose("tasks-reasoning-effort", "effort", s.effort, Choices.named(Choices.efforts))),
            wrap(
                choose("review-how-s-reviewed", "reviewAgent", s.reviewAgent, Choices.named(Choices.reviewers)),
                choose("review-who-reviews", "reviewer", s.reviewer, who),
                isChecked ? model("review-review-model", "reviewModel", s.reviewModel, s.reviewAgent) : nil,
                isChecked ? choose("review-review-effort", "reviewEffort", s.reviewEffort, Choices.named(Choices.efforts)) : nil),
            strip.root)
        return Kit.card(col(
            12, wrap(Kit.strong(x.name), Kit.hint(joined(x.steps))), Kit.hint(duty), limits,
            r.trial ? Kit.disclosure(tr("guide-role-details")) { controls } : controls))
    }
    private static func tags(_ r: ReviewState, _ x: ReviewRole) -> [Tag] {
        let candidates = x.candidates.isEmpty ? x.files : x.candidates
        let others = r.roles.filter { $0.id != x.id }
        let none = x.files.isEmpty
        return [
            Tag(
                "files", "folder", tr("tasks-allowed-files"), version(x.files, candidates),
                count: (none ? "danger" : "neutral", "\(x.files.count)/\(candidates.count)"), problem: none
            ) { files(x, candidates) },
            Tag(
                "tests", "checkmark.seal", tr("tasks-required-tests"), version(x.tests), count: ("neutral", String(x.tests.count))
            ) { tests(x) },
            Tag(
                "depends", "arrow.up.arrow.down", tr("review-order"), version(x.dependsOn, others.map(\.name)),
                count: ("neutral", String(x.dependsOn.count))
            ) { depends(x, others) },
            Tag("sent", "paperplane.fill", tr("review-what-s-sent"), version(x.setting, x.prompt, x.reviewer)) { sent(x) },
        ]
    }
    /// A tick that goes back when the service refuses it.
    private static func tick(_ words: Label, _ on: Bool, _ method: String, _ params: JSON) -> Check {
        let c = Check()
        c.child = words
        c.isOn = on
        var isHeld = false
        c.whenToggled { [weak c] in
            guard let c, !isHeld else { return }
            let on = c.isOn
            var asked = params
            asked["on"] = .bool(on)
            go { [asked] in
                if await app.ask(method, asked) { return }
                isHeld = true
                c.isOn = !on
                isHeld = false
            }
        }
        return c
    }
    private static func files(_ x: ReviewRole, _ candidates: [String]) -> View {
        col(
            4, Kit.hint(tr("review-role-may-change-only")),
            candidates.map { tick(Kit.mono($0), x.files.contains($0), "setScope", ["role": .string(x.id), "file": .string($0)]) },
            candidates.isEmpty ? Kit.hint(tr("review-no-files-pick-go")) : nil)
    }
    private static func tests(_ x: ReviewRole) -> View {
        let e = Field(placeholder: tr("review-test-name-for-example")).grow().called(tr("review-add-required-test", ["name": x.name]))
        let add = { [weak e] in
            if let name = e?.trimmed, !name.isEmpty { app.send("requireTest", ["role": .string(x.id), "name": .string(name)]) }
        }
        e.onEnter(add)
        return col(
            8, x.tests.map { Kit.mono($0) }, x.tests.isEmpty ? Kit.hint(tr("review-no-required-tests-add")) : nil,
            row(8, e, Kit.secondary("plus", tr("modules-add"), add)))
    }
    private static func depends(_ x: ReviewRole, _ others: [ReviewRole]) -> View {
        if others.isEmpty { return Kit.hint(tr("review-only-one-role-so")) }
        return col(4, Kit.hint(tr("review-once-ticked-role-starts")), others.map { o in
            tick(Kit.text(o.name), x.dependsOn.contains(o.id), "setDependency", ["role": .string(x.id), "stage": .string(o.id)])
        })
    }
    private static func sent(_ x: ReviewRole) -> View {
        let s = x.setting
        let prompt = Kit.disclosure(tr("review-see-implementation-prompt-will")) {
            col(
                8, Kit.ghost("doc.on.doc", tr("review-copy-prompt")) { app.copy(x.prompt, tr("review-prompt-copied")) },
                Kit.mono(x.prompt).selectable())
        }
        let review = s.reviewAgent == "manual"
            ? [Kit.strong(tr("review-review-by-hand")), Kit.hint(tr("review-you-look-at-delivery"))]
            : [
                Kit.strong(tr("review-review", ["provider": Kit.provider(s.reviewAgent), "reviewModel": s.reviewModel])),
                Kit.hint(tr("review-at-review-gets-phase")),
                Kit.hint(tr(s.reviewAgent == "codex" ? "review-looks-at-code-directly" : "review-sees-only-what-s")),
            ]
        return col(
            8, Kit.strong(tr("review-implementation", ["provider": Kit.provider(s.provider), "model": s.model])),
            Kit.hint(tr("review-at-start-gets-work")), prompt, review)
    }
}
