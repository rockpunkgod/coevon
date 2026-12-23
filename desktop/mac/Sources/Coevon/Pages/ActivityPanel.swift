// What agents asked and proposed, and the functions a task changed that no step holds: for this project's map, or a task's own.

import CoevonCore

@MainActor final class ActivityPanel {
    private static var shown: ActivityPanel?
    private let panel: Panel
    private let rows = Keyed(12)
    /// What was typed and picked for a question, by its id.
    private var answers: [String: (words: String, option: Int?)] = [:]
    private var picks: [String: Int] = [:]

    static func show(task: Bool = false) {
        go {
            guard await app.ask("openActivity", ["task": .bool(task)]) else { return }
            let own = ActivityPanel(tr(task ? "tasks-task-questions-map-proposals" : "menu-activity"))
            shown = own
            refresh()
            own.panel.onClosed { [weak own] in
                guard let own, shown === own else { return }
                shown = nil
                go { await app.quietly("closeActivity") }
            }
            app.present(own.panel)
        }
    }
    private init(_ title: String) {
        panel = Panel(title, width: 560)
        panel.content.add(rows.root)
    }
    static func refresh() { shown?.refresh() }

    private static func act(_ action: JSON) async -> Bool { await app.ask("actOnActivity", ["action": action]) }

    private func refresh() {
        guard let a = app.host.activity else {
            return rows.show([Item("closed", version()) { Kit.hint(tr("activity-window-has-closed-open")) }])
        }
        var all = [Item("note", version(a.note, a.busy, a.readOnly, a.functions == nil)) { Self.note(a) }]
        if let functions = a.functions {
            let writable = a.readOnly == nil && !a.busy
            let (questions, proposals) = (a.questions.array ?? [], a.proposals.array ?? [])
            all += questions.map { q in
                Item("question:\(q.text("id"))", version(q, writable)) { [weak self] in self?.question(q, writable) ?? col(0) }
            }
            all += proposals.map { p in
                var task: TaskActivity?
                if a.task {
                    var t = TaskActivity()
                    (t.id, t.repo, t.map) = (app.host.task?.id ?? "", app.host.task?.path ?? "", a.map)
                    task = t
                }
                return Item("proposal:\(p["row"].text("id"))", version(p, writable)) { Self.proposal(p, task, writable) }
            }
            if a.task {
                let count = functions.count
                all.append(Item("functions", version(count)) {
                    col(
                        4,
                        wrap(
                            Kit.strong(tr("activity-changed-functions-not-on")),
                            Kit.pill(count > 0 ? "warn" : "success", tr("details-text-3", ["count": count]))),
                        Kit.hint(tr(count == 0 ? "activity-no-changed-functions-are" : "activity-put-each-function-into")))
                })
            }
            all += functions.map { code in
                Item("function:\(code)", version(a.steps, writable)) { [weak self] in self?.function(code, a.steps, writable) ?? col(0) }
            }
            if !a.diagnostics.isEmpty {
                all.append(Item("diagnostics", version(a.diagnostics)) { Self.diagnostics(a.diagnostics) })
            }
            if questions.isEmpty, proposals.isEmpty, functions.isEmpty, a.diagnostics.isEmpty {
                all.append(Item("none", version()) { Kit.hint(tr("activity-no-open-questions-map")) })
            }
        }
        rows.show(all)
    }

    private static func note(_ a: ActivityState) -> View {
        let path = Kit.hint(tr(a.task ? "activity-task-s-own-map" : "activity-current-project-s-map")).tipped(a.map)
        let again = Kit.slow(.ghost, "arrow.clockwise", tr("panels-check-again")) { await act(["kind": "refresh"]) }.sensitive(!a.busy)
        return col(
            8, Kit.split(path, again), a.busy ? row(8, Spinner(), Kit.hint(tr("activity-checking-current-content"))) : nil,
            a.readOnly.map { Forms.banner("", tr("activity-read-only"), $0) },
            a.note.isEmpty ? nil : Kit.tone(a.functions == nil && !a.busy ? "danger" : "success", a.note).selectable())
    }

    private func question(_ q: JSON, _ writable: Bool) -> View {
        let (id, body) = (q.text("id"), q["data"])
        let options = body.strings("options")
        let before = answers[id]
        let agent = q.text("agent").isEmpty ? tr("activity-unknown-source") : data(q.text("agent"))
        // Never shown: picked when none of the others is.
        let none = Check()
        let choices = options.map { o in
            let c = Check().sensitive(writable)
            c.child = Kit.text(o)
            c.join(none)
            return c
        }
        if let at = before?.option, choices.indices.contains(at) { choices[at].isOn = true } else { none.isOn = true }
        let own = Area(
            before?.words ?? "", placeholder: tr(options.isEmpty ? "panels-write-answer" : "panels-or-write-your-own"), least: 56, most: 160)
        own.isSensitive = writable
        own.view.call(tr("activity-write-your-own-answer"))
        let picked = { choices.firstIndex(where: \.isOn) }
        let answer = { [weak own] in
            let words = own?.trimmed ?? ""
            return words.isEmpty ? picked().map { options[$0] } ?? "" : words
        }
        let submit = Kit.slow(.secondary, "checkmark", tr("panels-answer-write-into-map")) {
            await Self.act(["kind": "answer", "id": .string(id), "text": .string(answer())])
        }.align(.start)
        let changed = { [weak self, weak own, weak submit] in
            self?.answers[id] = (own?.text ?? "", picked())
            submit?.isSensitive = writable && !answer().isEmpty
        }
        changed()
        // One answer at a time: writing lets go of the option, and picking lets go of the words.
        own.onChange { [weak own] in
            if own?.trimmed.isEmpty == false { none.isOn = true }
            changed()
        }
        for c in choices {
            c.whenToggled { [weak c, weak own] in
                if c?.isOn == true { own?.text = "" }
                changed()
            }
        }
        return Kit.card(col(
            8,
            wrap(
                Kit.pill("warn", tr("activity-waiting-for-your-answer")),
                Kit.hint(tr("activity-asked", ["agent": agent, "join": joined(body.strings("steps"))]))),
            Kit.strong(body.text("question")).selectable(), choices, own, submit))
    }

    private static func proposal(_ entry: JSON, _ task: TaskActivity?, _ writable: Bool) -> View {
        let one = entry["row"]
        let (kind, body, id) = (one.text("kind"), one["data"], one.text("id"))
        let name = body.text("proposal")
        let title = Kit.strong(tr("panels-map-difference-proposal", ["name": name]))
        if kind == "proposal" {
            if !writable {
                return Kit.card(col(
                    8, wrap(title, Kit.pill("warn", tr("activity-waiting-for-approval"))), Kit.hint(tr("activity-for-now-can-only"))))
            }
            let p = ActivityEvent(one)
            return Kit.card(Runs.proposal(p, task) { approve, items in
                await act([
                    "kind": "review", "proposal": .string(name), "expected": .string(p.id), "approve": .bool(approve),
                    "items": JSON(items.map(\.json)),
                ])
            })
        }
        let (tone, said) = kind == "approve"
            ? ("success", tr("activity-approved"))
            : kind == "reject" ? ("danger", tr("activity-rejected")) : ("neutral", tr("activity-state", ["kind": kind]))
        var queue: View?
        if kind == "approve" {
            queue = entry["queued"] == true
                ? Kit.hint(tr("activity-s-in-do-list"))
                : Kit.slow(.secondary, "arrow.clockwise", tr("activity-add-do-list-again")) {
                    await app.ask("recoverApproval", ["event": .string(id)])
                }.align(.start)
        }
        return Kit.card(col(
            8, wrap(title, Kit.pill(tone, said)), queue, Kit.disclosure(tr("todo-raw")) { Kit.code(body.pretty, wraps: true) }))
    }

    /// A changed function that no step holds yet, and where the person puts it.
    private func function(_ code: String, _ steps: [NamedStep], _ writable: Bool) -> View {
        let words = [tr("activity-choose-where-belongs")] + steps.map { "\($0.id) \($0.title)" } + [tr("activity-belongs-no-step")]
        let choice = DropDown(words).grow().sensitive(writable)
        choice.call(tr("activity-where-belongs", ["code": code]))
        let before = picks[code] ?? 0
        choice.selected = words.indices.contains(before) ? before : 0
        let save = Kit.slow(.secondary, "checkmark", tr("activity-confirm")) { [weak self, weak choice] in
            guard let at = choice?.selected, at > 0 else { return false }
            let step = steps.indices.contains(at - 1) ? steps[at - 1].id : nil
            if step == nil {
                let words = "\(code)\n\n\(tr("activity-once-confirmed-map-stops"))"
                let sure = await app.confirm(tr("activity-confirm-belongs-no-step"), words, tr("activity-belongs-no-step"))
                if !sure { return false }
            }
            let ok = await Self.act(["kind": "classify", "code": .string(code), "step": JSON(step)])
            if ok { self?.picks[code] = nil }
            return ok
        }.named(tr("activity-confirm-where-belongs", ["code": code]))
        let check = { [weak save, weak choice] in _ = save?.sensitive(writable && (choice?.selected ?? 0) > 0) }
        check()
        choice.onPick { [weak self, weak choice] in
            self?.picks[code] = choice?.selected ?? 0
            check()
        }
        return Kit.inset(col(8, Kit.code(code, wraps: true), row(8, choice, save)))
    }
    private static func diagnostics(_ all: [ActivityDiagnostic]) -> View {
        let lines = all.map { d -> [View] in
            let words = Kit.text(d.text).selectable()
            return [words] + (d.raw.map { raw in [Kit.disclosure(tr("todo-raw")) { Kit.code(raw, wraps: true) }] } ?? [])
        }
        return Kit.card(col(8, Kit.strong(tr("activity-worth-look")), lines))
    }
}
