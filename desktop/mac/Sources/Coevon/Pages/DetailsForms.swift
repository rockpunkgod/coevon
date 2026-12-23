// What the person writes into the map for a step: its acceptance criteria and the tests bound to it.

import CoevonCore

extension DetailsPane {
    /// What was said beside a form is kept for when the form is made again.
    private func note(_ at: String, _ form: Form) -> Note {
        let n = Note()
        if let (words, isProblem) = kept.said[at]?[form] { n.say(words, problem: isProblem) }
        return n
    }
    private func tell(_ note: Note, _ at: String, _ form: Form, _ words: String, problem: Bool = false) {
        note.say(words, problem: problem)
        kept.said[at, default: [:]][form] = (words, problem)
    }
    /// The map as it is now, when it still has the step.
    private static func still(_ at: String, _ id: String) -> MapData? {
        app.data.flatMap { $0.isStep(id) && place($0, id) == at ? $0 : nil }
    }

    func criteria(_ d: MapData, _ n: Step) -> View {
        let at = Self.place(d, n.id)
        let written = Activity.criteria.map { n.criteria[$0.key] ?? "" }
        let draft = kept.criteria[at]
        let note = note(at, .criteria)
        if draft != nil, !note.label.isVisible { note.say(tr("details-there-are-changes-not")) }
        let boxes = zip(Activity.criteria, draft ?? written).map { c, v in Area(v, placeholder: tr(c.hint), least: 52, most: 160) }
        let form = col(12, zip(Activity.criteria, boxes).map { c, b in Kit.field(tr(c.title), b) })
        // The form keeps its boxes, so what they tell only points to them.
        let held = boxes.map { b in { [weak b] in b?.text } }
        for b in boxes {
            b.onChange { [weak self] in
                let now = held.compactMap { $0() }
                guard let self, now.count == written.count else { return }
                kept.criteria[at] = now == written ? nil : now
                if now == written { kept.said[at]?[.criteria] = nil }
            }
        }
        let save = Kit.slow(.secondary, "", tr("details-save-acceptance-criteria")) { [weak self] in
            guard let self else { return false }
            let now = boxes.map(\.text)
            guard let map = Self.still(at, n.id) else {
                kept.criteria[at] = now
                tell(note, at, .criteria, tr("details-map-changed-or-step"), problem: true)
                return false
            }
            let filled = zip(Activity.criteria, now).filter { !$1.trimmed.isEmpty }.map { ($0.key, JSON.string($1.trimmed)) }
            form.isSensitive = false
            defer { form.isSensitive = true }
            note.say(tr("details-writing-map"))
            do {
                try await Engine.edit(map, map.path, "set-criteria", ["step": .string(n.id), "criteria": JSON.object(Ordered(filled))])
            } catch {
                let again = error.said.contains("变更") || error.said.contains(tr("engine-map-switched"))
                kept.criteria[at] = now
                tell(
                    note, at, .criteria, tr("details-not-saved-what-you") + error.said + (again ? tr("details-reload-press-save") : ""),
                    problem: true)
                return false
            }
            kept.criteria[at] = nil
            tell(note, at, .criteria, tr("details-written-map-stays-after"))
            await app.reload()
            return true
        }
        return col(
            12, Kit.explain(tr("details-how-are-these-criteria"), tr("details-they-re-written-on")), form, save.align(.start), note.label)
    }

    // MARK: Tests

    private static func outcome(_ run: Activity.StepRun, isBound: Bool, words: [String: String], none: String) -> View {
        guard let t = run.test else { return col(4, isBound ? Kit.hint(tr(none)) : nil) }
        return col(4, StepRows.badge(t, Activity.testLabel(t), FlowPage.testIcon(t)), words[t].map { Kit.hint(tr($0)) })
    }
    /// How the bound tests stand, above the form that binds them.
    static func results(_ d: MapData, _ id: String, _ run: Activity.StepRun) -> [Item] {
        let tests = d.step(id)?.tests ?? []
        return [Item("results", version(tests, run.test)) {
            let words = [
                "stale": "details-code-changed-so-old", "red": "details-some-bound-tests-failed", "green": "details-all-bound-tests-pass",
            ]
            return col(
                8, outcome(run, isBound: !tests.isEmpty, words: words, none: "details-state-no-results-imported"),
                Kit.hint(tests.isEmpty ? tr("details-no-tests-bound-yet") : tr("details-count-3", ["count": tests.count])),
                tests.map { Kit.mono($0).selectable() })
        }]
    }
    /// What an agent did here lately, and how it was judged.
    static func status(_ n: Step, _ run: Activity.StepRun) -> View {
        let b = col(8)
        if let kind = run.kind {
            b.add(StepRows.badge(kind, Activity.label(kind), stateIcon(kind)))
            if let f = run.failed {
                b.add(Kit.hint(tr("details-review", [
                    "result": Activity.resultLabel(f.result), "checkLabel": Activity.checkLabel(f.key), "reason": f.reason,
                ])))
            }
        }
        if !run.claims.isEmpty { b.add(Kit.hint(tr("details-claimed-agent-says") + run.claimsLine).selectable()) }
        if !run.progress.isEmpty { b.add(Kit.hint(tr("details-latest-progress-agent-says") + run.progress).selectable()) }
        if run.test != nil || !n.tests.isEmpty {
            b.add(outcome(
                run, isBound: !n.tests.isEmpty, words: ["stale": "details-code-changed-so-old-2"], none: "details-no-results-imported-yet"))
        }
        // The latest word on each thing looked at.
        var checks: [StepJudgment] = []
        for c in run.checks {
            if let i = checks.firstIndex(where: { $0.key == c.key }) { checks[i] = c } else { checks.append(c) }
        }
        if !checks.isEmpty { b.add(Runs.checks(checks, title: tr("details-latest-review"))) }
        if b.kids.isEmpty { b.add(Kit.hint(tr("details-no-agent-says-s"))) }
        return b
    }

    func tests(_ d: MapData, _ n: Step) -> View {
        let at = Self.place(d, n.id)
        let written = n.tests.joined(separator: "\n")
        let bind = Area(kept.tests[at] ?? written, least: 52, most: 140)
        bind.view.monospace()
        bind.onChange { [weak self, weak bind] in
            if let self, let bind { kept.tests[at] = bind.text == written ? nil : bind.text }
        }
        let note = note(at, .tests)
        let save = Kit.slow(.secondary, "", tr("details-save-bindings")) { [weak self] in
            guard let self else { return false }
            guard let map = Self.still(at, n.id) else {
                tell(note, at, .tests, tr("details-map-changed-or-step"), problem: true)
                return false
            }
            let tests = bind.text.split(whereSeparator: \.isNewline).map { String($0).trimmed }
                .reduce(into: [String]()) { if !$1.isEmpty, !$0.contains($1) { $0.append($1) } }
            note.say(tr("details-writing-map"))
            do {
                try await Engine.edit(map, map.path, "bind-tests", ["step": .string(n.id), "tests": JSON(tests)])
            } catch {
                tell(note, at, .tests, tr("details-not-saved-what-you") + error.said, problem: true)
                return false
            }
            kept.tests[at] = nil
            tell(note, at, .tests, tr("details-written-map"))
            await app.reload()
            return true
        }
        let report = Field(placeholder: tr("details-junit-xml-file-in"))
        let load = Kit.slow(.secondary, "", tr("details-import")) { [weak self] in
            guard let self, let map = app.data else { return false }
            let file: String
            do { file = try Runs.relative(map, report.text) } catch {
                tell(note, at, .tests, error.said, problem: true)
                return false
            }
            note.say(tr("details-importing"))
            do {
                _ = try await Engine.query(map.path, ["--repo", map.repo, "import-junit", "--file", file])
            } catch {
                tell(note, at, .tests, tr("details-not-imported") + error.said, problem: true)
                return false
            }
            report.text = ""
            tell(note, at, .tests, tr("details-imported-refreshing-red-green"))
            app.lookAtActivity()
            return true
        }
        return col(
            12, live(.results), Kit.field(tr("details-bound-tests-one-per"), bind), save.align(.start),
            row(8, Kit.field(tr("details-import-test-results"), report).grow(), load.align(nil, .end)), note.label)
    }
}
