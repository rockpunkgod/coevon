// What an agent left for the person on the map: its questions, its proposals, the evidence it attached, and how a review
// went step by step.

import CoevonCore

/// A line below a form that says how it went.
@MainActor final class Note {
    let label = Kit.hint("").selectable().visible(false)
    func say(_ words: String, problem: Bool = false) {
        label.text = words
        label.set("error", problem)
        label.set("dim-label", !problem)
        label.isVisible = !words.isEmpty
        if !words.isEmpty { app.announce(words) }
    }
}

@MainActor enum Runs {
    fileprivate static func who(_ e: ActivityEvent) -> String {
        e.selfReport ? tr("panels-agent-says", ["agent": e.agent]) : e.agent == "human" ? tr("tasks-you") : e.agent
    }
    fileprivate static func of(_ task: TaskActivity?) -> String { task.map { tr("panels-task", ["of": data(taskName($0.id))]) } ?? "" }
    static func when(_ at: String) -> String { moment(at).map { CoevonCore.when($0) } ?? at }
    fileprivate static func steps(_ e: ActivityEvent) -> String { joined(e.data.strings("steps").map { data($0) }) }
    /// A task keeps a map of its own, so its questions are answered there.
    fileprivate static func map(of task: TaskActivity?) async throws -> MapData {
        if let task { return try await Engine.load(task.map, repo: task.repo) }
        guard let d = app.data else { throw Problem(tr("panels-open-map-first")) }
        return d
    }

    // MARK: A question

    static func question(_ q: ActivityEvent, _ task: TaskActivity?) -> View {
        let steps = q.data.strings("steps")
        let options = q.data.strings("options")
        let head = tr("panels-asked", ["who": data(who(q)), "join": self.steps(q)]) + of(task) + " · " + when(q.at)
        // Never shown: picked when none of the others is.
        let none = Check()
        let choices = options.map { o in
            let c = Check()
            c.child = Kit.text(o)
            c.join(none)
            return c
        }
        let own = Area(placeholder: tr(options.isEmpty ? "panels-write-answer" : "panels-or-write-your-own"), least: 56, most: 160)
        let note = Note()
        let submit = Button(tr("panels-answer-write-into-map")).align(.start).sensitive(false)
        func picked() -> String? { choices.firstIndex(where: \.isOn).map { options[$0] } }
        // An answer in the person's own words wins over an option picked before it.
        let check = { [weak submit] in
            submit?.isSensitive = !own.trimmed.isEmpty || picked() != nil
            note.say(!own.trimmed.isEmpty && picked() != nil ? tr("panels-you-picked-option-also") : "")
        }
        own.onChange {
            if !own.trimmed.isEmpty { none.isOn = true }
            check()
        }
        for c in choices { c.whenToggled { [weak c] in if c?.isOn == true { check() } } }
        submit.whenClicked { [weak submit] in
            guard let submit else { return }
            let answer = own.trimmed.isEmpty ? picked() ?? "" : own.trimmed
            if answer.isEmpty { return note.say(tr("panels-pick-option-first-or"), problem: true) }
            @MainActor func enable(_ on: Bool) {
                own.isSensitive = on
                choices.forEach { $0.isSensitive = on }
            }
            go {
                await Kit.working(submit) {
                    enable(false)
                    note.say(tr("panels-writing-map-history"))
                    do {
                        try await Engine.answer(try await map(of: task), q, answer)
                    } catch {
                        enable(true)
                        note.say(tr("panels-not-written-map") + error.said, problem: true)
                        return false
                    }
                    submit.isVisible = false
                    let place = task.map { tr("panels-map-history-task", ["of": taskName($0.id)]) } ?? tr("panels-map-history")
                    let said = tr("panels-written-from-now-on", ["where": place, "answer": answer, "join": joined(steps)])
                    note.say(said)
                    app.message(said)
                    app.pages.details.tell("details-answer-sent", steps, said)
                    if task == nil { await app.reload() }
                    app.lookAtActivity()
                    return true
                }
            }
        }
        return col(
            8, Kit.hint(head), Kit.strong(q.data.text("question")).selectable(), choices, own, submit, note.label)
    }

    // MARK: A proposal

    /// `submit` sends the decision through the background service, for a conversation that belongs to it.
    static func proposal(_ p: ActivityEvent, _ task: TaskActivity?, submit: Proposal.Submit? = nil) -> View {
        let own = Proposal(p, task, submit)
        // The buttons lead back to the proposal, which lives as long as its panel does.
        return own.panel.hold(own)
    }

    // MARK: Evidence

    static let formats: [(key: String, label: String)] = [
        ("log", "panels-log"), ("trace", "panels-call-trace"), ("serial", "panels-serial"), ("can", "panels-can-capture"),
    ]
    static func format(_ key: String) -> String { formats.first { $0.key == key.lowercased() }.map { tr($0.label) } ?? key }

    /// A file as the engine names it: inside the repository, from its top.
    static func relative(_ map: MapData, _ input: String) throws -> String {
        var words = input.trimmed.trimmingCharacters(in: ["\""])
        if words.isEmpty { throw Problem(tr("panels-write-file-path-first")) }
        if words.hasPrefix("/") {
            guard words.hasPrefix(map.repo + "/") else { throw Problem(tr("panels-file-must-be-in", ["repo": map.repo])) }
            words.removeFirst(map.repo.count + 1)
        }
        let parts = words.split(separator: "/").filter { $0 != "." }
        if parts.contains("..") { throw Problem(tr("panels-path-can-t-contain")) }
        if parts.isEmpty { throw Problem(tr("panels-write-file-path-first")) }
        return parts.joined(separator: "/")
    }
    static func evidence(_ rows: [(event: ActivityEvent, task: TaskActivity?)]) -> View {
        if rows.isEmpty { return Kit.hint(tr("panels-no-evidence-attached-yet")) }
        return col(8, rows.map { e, task in
            var said = tr("panels-from", ["who": who(e)]) + of(task) + " · " + when(e.at)
            if e.data.text("commit").isEmpty { said += tr("panels-not-known-which-commit") }
            let name = "\(format(e.data.text("format"))) · \(e.data.text("file"))"
            let x = Kit.disclosure(name) { Kit.scrollCode(Kit.code(e.data.text("text")), 320) }
            x.head = col(4, Kit.text(name).oneLine(), Kit.hint(said))
            return x
        })
    }
    static func attachEvidence(_ module: String) -> View {
        let path = Field(placeholder: tr("panels-file-in-workspace-such"))
        let note = Note()
        var kind = "log"
        let format = Kit.choice(formats.map { ($0.key, tr($0.label)) }, kind) { kind = $0 }
        let attach = Kit.slow(.secondary, "", tr("panels-attach")) {
            guard let map = app.data else {
                note.say(tr("panels-open-map-first"), problem: true)
                return false
            }
            guard map.isModule(module) else {
                note.say(tr("panels-map-no-longer-has", ["module": module]), problem: true)
                return false
            }
            let file: String
            do { file = try relative(map, path.text) } catch {
                note.say(error.said, problem: true)
                return false
            }
            note.say(tr("panels-attaching"))
            do {
                let what = ["--module", module, "--format", kind, "--file", file]
                _ = try await Engine.query(map.path, ["--repo", map.repo, "attach-evidence"] + what)
            } catch {
                note.say(tr("panels-not-attached") + error.said, problem: true)
                return false
            }
            path.text = ""
            note.say(tr("panels-attached-refreshing-evidence-list", ["module": module]))
            app.lookAtActivity()
            return true
        }
        return col(
            8, Kit.field(tr("panels-attach-evidence-file"), path),
            row(8, Kit.field(tr("panels-kind"), format), attach.align(nil, .end)), note.label)
    }

    // MARK: How a review went

    static func verdict(_ result: String) -> Label {
        Kit.pill(["通过": "success", "不通过": "danger"][result] ?? "warn", Activity.resultLabel(result))
    }
    static func checks(_ all: [StepJudgment], title: String? = nil) -> View {
        let failed = all.filter { $0.result != "通过" }
        let summary: Label
        if failed.isEmpty {
            summary = Kit.hint(tr("panels-text-3", ["count": all.count]))
        } else {
            let steps = failed.contains { !$0.key.hasPrefix("diff/") }
            summary = Kit.tone(
                "danger",
                tr("panels-items-didn-t-pass", ["count": all.count, "failed": failed.count])
                    + tr(steps ? "panels-steps-didn-t-pass" : "group-drawn-end"))
        }
        let sorted = ["不通过", "无法判定", nil].flatMap { r in
            all.filter { r == nil ? !["不通过", "无法判定"].contains($0.result) : $0.result == r }
        }
        return col(8, title.map(Kit.strong), summary, sorted.map { c in
            row(8, verdict(c.result).align(nil, .start), col(4, Kit.text(Activity.checkLabel(c.key)), Kit.hint(c.reason).selectable()))
        })
    }
    static func anchorStatus(_ status: String) -> String {
        [
            "changed": "panels-content-changed", "relocated": "panels-moved", "missing": "panels-can-t-be-found",
            "ambiguous": "panels-ambiguous-needs-confirming", "unverified": "tasks-can-t-be-verified",
            "needs_review": "panels-needs-another-check", "out_of_scope": "panels-out-scope",
        ][status].map { tr($0) } ?? status
    }
}

// MARK: - Editing one entry of a proposal

private func lines(_ text: String) -> [String] { text.split(whereSeparator: \.isNewline).map { String($0).trimmed }.filter { !$0.isEmpty } }

/// The fields an operation has, to be filled in.
@MainActor private final class EntryForm {
    enum Shape { case line, words, list }
    struct Part {
        var name, label: String
        var shape = Shape.line
        var isOptional = false
    }
    private static func parts(_ op: String) -> [Part] {
        switch op {
        case "add_step":
            return [
                Part(name: "stage", label: "panels-stage-stage"), Part(name: "id", label: "panels-step-id-id"),
                Part(name: "title", label: "panels-title-title"), Part(name: "what", label: "panels-what-does-what", shape: .words),
                Part(name: "code", label: "panels-code-locations-one-per", shape: .list),
                Part(name: "modules", label: "panels-modules-involved-optional-one", shape: .list, isOptional: true),
            ]
        case "add_module":
            return [
                Part(name: "id", label: "panels-module-id-id"), Part(name: "name", label: "panels-name-name"),
                Part(name: "kind", label: "panels-kind-optional-kind", isOptional: true),
                Part(name: "group", label: "panels-group-optional-group", isOptional: true),
                Part(name: "what", label: "panels-what-does-optional-what", shape: .words, isOptional: true),
                Part(name: "code", label: "panels-code-locations-optional-one", shape: .list, isOptional: true),
                Part(name: "via", label: "panels-via-modules-optional-one", shape: .list, isOptional: true),
            ]
        case "retire":
            return [Part(name: "id", label: "panels-step-id-retire-id"), Part(name: "destination", label: "panels-moved-destination")]
        default:
            return [
                Part(name: "from", label: "panels-from-from"), Part(name: "to", label: "panels-text"),
                Part(name: "label", label: "panels-label-label", isOptional: true),
            ]
        }
    }
    let root = col(8)
    private let op: String
    private let isFlow: Bool
    private var group: String
    private let key, dependsOn: () -> String
    private let remove = Check(tr("panels-remove-existing-flow-remove"))
    private var inputs: [(part: Part, text: () -> String)] = []
    private var other: View?

    private static func area(_ label: String, _ value: String, mono: Bool) -> (View, () -> String) {
        let a = Area(value, least: 52, most: 140)
        if mono { a.view.monospace() }
        return (Kit.field(label, a), { a.trimmed })
    }
    init(_ of: ProposalItem) {
        op = of.op
        isFlow = !["add_step", "add_module", "retire"].contains(op)
        group = of.field("group").flatMap { $0.isEmpty ? nil : $0 } ?? "links"
        let name = Field(of.key)
        key = { name.trimmed }
        let (deps, depsText) = Self.area(tr("panels-keys-differences-depends-on"), of.list("depends_on").joined(separator: "\n"), mono: true)
        dependsOn = depsText
        remove.isOn = of.flag("remove")
        root.add(Kit.field(tr("panels-difference-key-key"), name))
        if isFlow {
            let kinds = Kit.choice(["links", "loops", "handoff"].map { ($0, $0) }, group) { [weak self] v in
                self?.group = v
                self?.sync()
            }
            root.add(Kit.field(tr("panels-kind-flow-group"), kinds))
        }
        for p in Self.parts(op) {
            let value: String
            switch p.name {
            case "id": value = of.id ?? ""
            case "code": value = (of.code ?? []).joined(separator: "\n")
            default: value = p.shape == .list ? of.list(p.name).joined(separator: "\n") : of.field(p.name) ?? ""
            }
            let view: View
            if p.shape == .line {
                let e = Field(value)
                view = Kit.field(tr(p.label), e)
                inputs.append((p, { e.trimmed }))
            } else {
                let (v, text) = Self.area(tr(p.label), value, mono: p.shape == .list)
                view = v
                inputs.append((p, text))
            }
            root.add(view)
            if isFlow, p.name == "to" { other = view }
        }
        if isFlow {
            root.add(remove)
            sync()
        }
        root.add(deps)
    }
    /// A handoff only has words, no second end.
    private var isHandoff: Bool { isFlow && group == "handoff" }
    private func sync() {
        remove.isVisible = !isHandoff
        other?.isVisible = !isHandoff
    }
    var item: ProposalItem {
        var next = ProposalItem(key: key(), op: isFlow ? "flow" : op)
        if isFlow { next.fields["group"] = .string(group) }
        for (p, text) in inputs {
            let value = text()
            switch p.name {
            case "id": next.id = value
            case "code": next.code = p.isOptional && lines(value).isEmpty ? nil : lines(value)
            case "to" where isHandoff: break
            default:
                if p.isOptional, value.isEmpty, !(isHandoff && p.name == "label") { continue }
                next.fields[p.name] = p.shape == .list ? JSON(lines(value)) : .string(value)
            }
        }
        if isFlow, !isHandoff, remove.isOn { next.fields["remove"] = true }
        let deps = lines(dependsOn())
        if !deps.isEmpty { next.fields["depends_on"] = JSON(deps) }
        return next
    }
}

/// One entry, as a form or as it stands in the map's file.
@MainActor private final class EntryEditor {
    private let place = Bin()
    private let words: Area
    private let mode = Button()
    private var form: EntryForm?
    private var isJSON: Bool
    private(set) var root = col(8)

    init(_ of: ProposalItem, apply: @escaping (ProposalItem) -> Void, fail: @escaping (String) -> Void) {
        isJSON = of.needsJSON
        words = Area(of.json.pretty, least: 96, most: 260)
        words.view.monospace()
        words.view.leftToRight()
        words.call(tr("panels-edit-json"))
        if !isJSON { form = EntryForm(of) }
        mode.whenClicked { [weak self] in
            guard let self else { return }
            if isJSON {
                do {
                    let i = try parsed()
                    if i.needsJSON { return fail(tr("panels-entry-has-undefined-operation")) }
                    form = EntryForm(i)
                } catch { return fail(tr("panels-json-can-t-be", ["message": error.said])) }
            } else if let form {
                words.text = form.item.json.pretty
            }
            isJSON.toggle()
            sync()
        }
        let use = Kit.primary("", tr("panels-use-entry")) { [weak self] in
            guard let self else { return }
            if !isJSON, let form { return apply(form.item) }
            do { apply(try parsed()) } catch { fail(tr("panels-entry-can-t-be", ["message": error.said])) }
        }
        root.add(place)
        root.add(row(8, use, mode))
        sync()
    }
    private func parsed() throws -> ProposalItem {
        guard let v = JSON(parsing: words.text), v.object != nil else { throw Problem(tr("panels-entry-empty")) }
        return ProposalItem(v)
    }
    private func sync() {
        place.child = isJSON ? words : form?.root
        mode.label = tr(isJSON ? "panels-edit-as-form" : "panels-edit-json")
    }
}

// MARK: - A proposal

@MainActor final class Proposal {
    typealias Submit = (Bool, [ProposalItem]) async -> Bool

    private let p: ActivityEvent
    private let task: TaskActivity?
    private let submit: Submit?
    /// The map it would change; a task's own is read first.
    private var target: MapData?
    private var failed: String?
    private let list = Keyed(8)
    private let problems = Kit.tone("danger", "")
    private let note = Note()
    private let approve = Button(tr("panels-approve"))
    private let reject = Button(tr("panels-reject"))
    private let reset = Button(tr("panels-restore-original-proposal"))
    private var isDone = false
    private var isBusy = false
    private var editing: Int?
    private var edits = 0
    private(set) var panel = col(8)

    fileprivate init(_ p: ActivityEvent, _ task: TaskActivity?, _ submit: Submit?) {
        (self.p, self.task, self.submit) = (p, task, submit)
        if task == nil { target = app.data }
        let title = tr("panels-map-difference-proposal", ["name": data(p.data.text("proposal"))])
            + (p.version > 0 ? tr("panels-version", ["version": p.version]) : "")
        let head = tr("panels-submitted-on", ["who": data(Runs.who(p)), "join": Runs.steps(p)]) + Runs.of(task) + " · " + Runs.when(p.at)
        for v in [Kit.strong(title), Kit.hint(head), list.root, problems, wrap(approve, reject, reset), note.label] as [View] { panel.add(v) }
        for (b, yes) in [(approve, true), (reject, false)] {
            b.whenClicked { [weak self, weak b] in
                guard let self, let b else { return }
                go { await Kit.working(b) { await self.review(yes) } }
            }
        }
        reset.whenClicked { [weak self] in self?.change(nil, tr("panels-proposal-s-original-content")) }
        show()
        if target == nil { go { await self.readTarget() } }
    }
    private func readTarget() async {
        do { target = try await Runs.map(of: task) } catch {
            let said = tr("panels-can-t-read-map") + error.said
            note.say(said, problem: true)
            failed = said
        }
        check()
    }
    private var items: [ProposalItem] { Activity.items(p) }

    private func check() {
        let issues = target.map { Activity.validate($0, items) } ?? [failed ?? tr("panels-reading-map-proposal-s")]
        let isFree = !isDone && !isBusy
        problems.text = issues.isEmpty ? "" : tr("panels-can-t-approve") + issues.joined(separator: tr("assembly-warning-sep"))
        problems.isVisible = !issues.isEmpty && !isDone
        approve.isSensitive = isFree && issues.isEmpty
        reject.isSensitive = isFree
        reset.isVisible = !isDone && Activity.view.drafts[p.id] != nil
        reset.isSensitive = isFree
    }
    private func change(_ items: [ProposalItem]?, _ said: String) {
        editing = nil
        edits += 1
        Activity.draft(p.id, items)
        note.say(said)
        show()
    }
    private func show() {
        let items = items
        let (done, edits) = (isDone, edits)
        list.show(
            items.isEmpty
                ? [Item("", version()) { Kit.hint(tr("panels-every-difference-has-been")) }]
                : items.enumerated().map { n, i in
                    let open = editing == n
                    return Item(String(n), version(i.json, done, open, edits)) { [weak self] in self?.entry(n, i, open, done) ?? col(0) }
                })
        check()
    }
    private func entry(_ n: Int, _ i: ProposalItem, _ open: Bool, _ done: Bool) -> View {
        let words = Kit.text(tr("panels-text-2", ["key": i.key, "describe": i.summary])).selectable()
        let edit = Kit.ghost("", tr("panels-edit")) { [weak self] in
            self?.editing = open ? nil : n
            self?.show()
        }
        let drop = Kit.ghost("", tr("panels-delete")) { [weak self] in
            guard let self, items.indices.contains(n) else { return }
            var left = items
            left.remove(at: n)
            change(left, tr("panels-one-entry-taken-out"))
        }
        let buttons = row(0, edit.tipped(tr("panels-edit-entry")), drop.tipped(tr("panels-take-entry-out-proposal"))).sensitive(!done)
        let box = col(4, Kit.split(col(4, words, i.detail.isEmpty ? nil : Kit.hint(i.detail).selectable()), buttons))
        guard open else { return box }
        let editor = EntryEditor(
            i,
            apply: { [weak self] next in
                guard let self, items.indices.contains(n) else { return }
                var all = items
                all[n] = next
                change(all, tr("panels-entry-edited-dashed-lines", ["index": n + 1]))
            },
            fail: { [note] in note.say(tr("panels-entry", ["index": n + 1, "err": $0]), problem: true) })
        box.add(editor.root)
        return box.hold(editor)
    }

    private func review(_ yes: Bool) async -> Bool {
        isBusy = true
        check()
        note.say(tr(yes ? "panels-approving" : "panels-rejecting"))
        let ok = await send(yes, items)
        isBusy = false
        isDone = isDone || ok
        show()
        return ok
    }
    private func send(_ yes: Bool, _ items: [ProposalItem]) async -> Bool {
        if let submit {
            let sent = await submit(yes, items)
            note.say(tr(sent ? "panels-sent-waiting-for-result" : "panels-not-sent-what-you"), problem: !sent)
            return sent
        }
        let baskets: [Basket]
        do {
            let map = if let target { target } else { try await Runs.map(of: task) }
            baskets = try await Engine.review(map, p, approve: yes, items)
        } catch {
            note.say(tr(yes ? "panels-not-approved" : "panels-not-rejected") + error.said, problem: true)
            return false
        }
        if yes, !baskets.isEmpty { _ = await app.add(baskets) }
        let name = p.data.text("proposal")
        let said = yes
            ? tr("panels-approved-proposal-added-do", ["name": name, "count": baskets.count])
            : tr("panels-rejected-proposal-version-won", ["name": name])
        // The panel may be gone from the map by the time the person looks.
        isDone = true
        Activity.draft(p.id, nil)
        note.say(said)
        app.message(said)
        app.pages.details.tell("details-proposal-handled", p.related(items), said)
        app.lookAtActivity()
        return true
    }
}
