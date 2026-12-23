// What is wanted next, in order: ticked items go to an agent as one order, or, when work is dispatched strictly, through the
// sheet that is looked over first. The other tab holds what was done before.

import CoevonCore

private extension TodoItem {
    var label: String { map?.title ?? step }
    var places: [String] { !targets.isEmpty ? targets : step.isEmpty ? [] : [step] }
}

@MainActor final class TodoPage {
    let root = Leaves()
    let review = ReviewSheet()
    private let head = Keyed(), side = Keyed()
    private let cards = Keyed(8), other = Keyed(8)
    private let parts = Leaves().growDown()
    private var isOnHistory = false
    private var shown = 40
    private var notes: [String: Area] = [:]
    private var isSending = false

    init() {
        parts.add(Kit.beside(cards.root.grow(), side.root, panel: 320, width: 1120, gap: 16, least: 820), named: "list")
        parts.add(Kit.pageBody(other.root, 960), named: "other")
        root.add(col(0, head.root, parts), named: "list")
        root.add(review.root, named: "review")
    }
    func toggle(_ n: Int) -> Bool { app.host.review != nil && review.toggle(n) }

    func refresh() {
        let isReviewing = review.refresh()
        root.show(isReviewing ? "review" : "list")
        if isReviewing { return }
        let todos = app.host.todos ?? TodoState()
        let isStrict = app.isStrict
        showHead(todos, isStrict)
        parts.show(isOnHistory || todos.items.isEmpty ? "other" : "list")
        if isOnHistory { return showHistory() }
        if todos.items.isEmpty {
            cards.clear()
            notes = [:]
            return other.show([Item("empty", version()) {
                Kit.empty(
                    "list.bullet", tr("todo-empty"), tr("todo-empty-said"),
                    Kit.secondary("point.3.connected.trianglepath.dotted", tr("todo-go-graph")) { app.turn(to: "graph") })
            }])
        }
        notes = notes.filter { key, _ in todos.items.contains { $0.key == key } }
        cards.show(todos.items.enumerated().map { i, t in
            let (isFirst, isLast) = (i == 0, i + 1 == todos.items.count)
            // What is being typed does not make the card anew.
            var seen = t
            if t.editable {
                seen.note = ""
                seen.basket?.note = ""
            }
            return Item(t.key, version(seen, isFirst, isLast, isStrict)) { [weak self] in
                self?.card(t, isFirst: isFirst, isLast: isLast, isStrict) ?? col(0)
            }
        })
        for t in todos.items {
            if let area = notes[t.key], !area.view.isTyping, area.text != t.note { area.text = t.note }
        }
        let hasTeam = app.hasTeam
        let made = version(todos.selected, todos.split, todos.unowned, todos.preparing, isStrict, hasTeam)
        side.show([Item("side", made) { [weak self] in self?.sideCard(todos, isStrict, hasTeam) ?? col(0) }])
    }
    private func showHead(_ todos: TodoState, _ isStrict: Bool) {
        let (isHistory, count, selected) = (isOnHistory, todos.items.count, todos.selected)
        let tasks = app.host.tasks?.cards.count ?? 0
        head.show([Item("head", version(isHistory, count, selected, isStrict, tasks)) { [weak self] in
            let sub = isHistory || count == 0 ? "" : tr("todo-selected", ["selected": selected, "total": count])
            let on = Kit.link(tr("todo-strict-on")) { app.send("setExtension", ["name": "strict", "on": true]) }
            let note = wrap(Kit.hint(tr("todo-strict-tasks", ["count": tasks])).align(nil, .center), on.tipped(tr("todo-strict-on-tip")))
            let clear = Kit.ghost("trash", tr("todo-clear")) { go(Self.clearAll) }.tipped(tr("todo-clear-tip"))
            let tabs = Forms.tabs([tr("todo-tab"), tr("todo-history-tab")], isHistory ? 1 : 0) { [weak self] i in
                self?.isOnHistory = i == 1
                later { self?.refresh() }
            }
            return Kit.pageHead(
                isHistory ? 960 : 1120, wrap(tabs, Kit.hint(sub).align(nil, .center), !isStrict && tasks > 0 ? note : nil),
                !isHistory && count > 0 ? clear : nil)
        }])
    }

    // MARK: One item

    private func card(_ t: TodoItem, isFirst: Bool, isLast: Bool, _ isStrict: Bool) -> View {
        let (name, key) = (t.label, JSON.string(t.key))
        let check = Check().align(nil, .center).named(tr(isStrict ? "todo-check-dispatch" : "todo-check-select", ["item": name]))
        check.isOn = t.checked
        check.whenToggled { [weak check] in if let check { app.send("checkTodo", ["key": key, "on": .bool(check.isOn)]) } }

        let isApproved = t.basket?.difference != nil
        let words = t.map?.title ?? t.title ?? tr(isApproved ? "todo-approved-change" : "todo-plan-item")
        func step(_ icon: String, _ id: String, up: Bool, _ can: Bool) -> Button {
            Kit.iconButton(icon, tr(id, ["item": name])) { app.send("moveTodo", ["key": key, "up": .bool(up)]) }.sensitive(can)
        }
        let remove = Kit.iconButton("trash", tr("todo-remove", ["item": name])) { go { await Self.remove(t) } }
        let head = row(
            8, check, t.map == nil || !t.step.isEmpty ? place(t) : nil, Kit.strong(words).oneLine().grow().align(nil, .center),
            row(0, step("arrow.up", "todo-up", up: true, !isFirst), step("arrow.down", "todo-down", up: false, !isLast), remove))
        let all = col(8, head, pills(t, isApproved))

        notes[t.key] = nil
        if t.editable {
            let area = Area(t.note, placeholder: tr("todo-note-placeholder"), least: 36, most: 200)
            area.view.call(tr("todo-note-name", ["item": name]))
            Forms.keep(area) { await app.ask("editTodo", ["key": key, "note": .string($0)]) }
            all.add(area)
            notes[t.key] = area
        } else {
            all.add(Kit.text(t.basket?.difference?.summary ?? t.note).selectable())
            all.add(Kit.hint(tr("todo-approved-fixed")))
            if isApproved { all.add(Kit.disclosure(tr("todo-raw")) { Kit.mono(t.note).selectable() }) }
        }
        if let files = t.work?.files {
            let count = files.split(whereSeparator: \.isNewline).count
            all.add(Kit.disclosure(tr("todo-files", ["count": count])) {
                let area = Area(files, placeholder: tr("todo-files-placeholder"), least: 72, most: 160)
                area.view.monospace()
                area.view.call(tr("todo-files-name", ["item": name]))
                Forms.keep(area, onlyOnLeave: true) { await app.ask("todoFiles", ["key": key, "files": .string($0)]) }
                return area
            })
        }
        return Kit.card(all)
    }
    private func place(_ t: TodoItem) -> View {
        let b = Button().wear("flat").align(nil, .center).called(tr("todo-place", ["item": t.label])).tipped(tr("todo-place-tip"))
        b.child = Kit.mono(t.step).oneLine()
        b.whenClicked {
            guard let id = t.places.first(where: { app.data?.has($0) == true }) else { return app.message(tr("todo-not-on-map"), problem: true) }
            app.select(t.places, focus: id)
            app.reveal(id, on: "graph")
        }
        return b
    }
    private func pills(_ t: TodoItem, _ isApproved: Bool) -> View {
        var all: [View] = t.roles.map { Kit.role($0, tr("todo-role-tip")) }
        if all.isEmpty { all.append(Kit.pill("warn", tr("todo-no-role"), tip: tr("todo-no-role-tip"))) }
        if isApproved {
            all.append(Kit.pill("accent", tr("todo-approved-change")))
        } else if let b = t.basket {
            if actionKinds.contains(where: { $0.key == b.action }) { all.append(Kit.pill("neutral", tr("action-\(b.action)"))) }
            all += b.goals.map { Kit.pill("neutral", goalShown($0)) }
        }
        if t.targets.count > 1 {
            all.append(Kit.pill("neutral", tr("todo-places", ["count": t.targets.count]), tip: joined(t.targets)))
        }
        if let w = t.work { all.append(Kit.pill(w.writesMap ? "accent" : "neutral", tr(w.writesMap ? "todo-writes-map" : "todo-keeps-map"))) }
        if let m = t.map {
            all.append(Kit.pill("accent", tr(m.kind == "fix" ? "todo-fix-map" : "todo-draw-map"), tip: tr("todo-map-only-tip")))
            if !m.steps.isEmpty { all.append(Kit.pill("neutral", tr("todo-steps", ["count": m.steps.count]), tip: joined(m.steps))) }
        }
        return wrap(all)
    }
    private static func remove(_ t: TodoItem) async {
        if !t.note.trimmed.isEmpty || t.work != nil {
            guard await app.confirm(tr("todo-remove-ask", ["item": t.label]), tr("todo-remove-said"), tr("todo-remove-do")) else { return }
        }
        await app.ask("removeTodo", ["key": .string(t.key)])
    }
    private static func clearAll() async {
        let keys = (app.host.todos?.items ?? []).map(\.key)
        guard !keys.isEmpty,
            await app.confirm(tr("todo-clear-ask"), tr("todo-clear-said", ["count": keys.count]), tr("todo-clear"))
        else { return }
        for key in keys.reversed() { guard await app.ask("removeTodo", ["key": .string(key)]) else { return } }
    }

    // MARK: Handing over

    private func sideCard(_ t: TodoState, _ isStrict: Bool, _ hasTeam: Bool) -> View {
        let some = t.selected > 0
        func give(_ look: Kit.Look, _ tip: String) -> Button {
            Kit.button(look, "doc.on.doc", tr("todo-give")) { [weak self] in self?.copySelected() }
                .align(.fill).tipped(tr(tip)).sensitive(some)
        }
        let toTeam = hasTeam
            ? Kit.secondary("person.2", tr("team-send")) { [weak self] in go { await self?.copy(toTeam: true) } }.align(.fill).sensitive(some) : nil
        if !isStrict {
            return Kit.card(col(
                12, Kit.strong(tr("todo-hand-over")), Kit.hint(tr("todo-hand-over-said")), give(.primary, "todo-give-tip"), toTeam,
                Kit.hint(tr(some ? "todo-changes-show" : "todo-pick-one"))))
        }
        let start = Kit.slow(.primary, "doc.on.doc", tr("todo-review")) { await app.ask("prepareReview", ["proposal": nil]) }.align(.fill)
        return Kit.card(col(
            12, Kit.strong(tr("todo-dispatch")), t.split.isEmpty && t.unowned.isEmpty ? Kit.hint(tr("todo-dispatch-empty")) : nil,
            t.split.map { col(4, Kit.role($0.role, ""), Kit.hint(joined($0.steps))) },
            t.unowned.isEmpty ? nil : col(4, Kit.pill("warn", tr("todo-no-role")), Kit.hint(joined(t.unowned))),
            start.sensitive(some && !t.preparing),
            Kit.hint(tr(t.preparing ? "todo-preparing" : some ? "todo-review-next" : "todo-pick-one")),
            give(.secondary, "todo-give-own-tip"), toTeam))
    }
    func copySelected() { go { [weak self] in await self?.copy(toTeam: false) } }
    private func copy(toTeam: Bool) async {
        let items = (app.host.todos?.items ?? []).filter(\.checked)
        guard let d = app.data, !items.isEmpty else { return app.message(tr("todo-pick-first"), problem: true) }
        let order: String, ids: [String], said: String
        if items.contains(where: { $0.work != nil }) {
            guard let made = await app.call("copyTodos") else { return }
            (order, ids, said) = (made.string ?? "", items.flatMap(\.places), tr("todo-copied", ["count": items.count]))
        } else {
            let baskets = items.map { $0.basket ?? Basket(ids: $0.places, action: "", goals: [], note: $0.note) }
            (order, ids, said) = (d.text(basket: baskets), baskets.flatMap(\.ids), tr("todo-copied-paste", ["count": items.count]))
        }
        guard toTeam else { return app.copy(order: order, ids: ids, label: tr("todo-order-label", ["count": items.count]), said) }
        if isSending { return }
        isSending = true
        await TeamPage.send(order)
        isSending = false
    }

    // MARK: What was done before

    private func showHistory() {
        guard let all = app.data?.doc.history else { return other.clear() }
        if all.isEmpty {
            return other.show([Item("no-history", version()) {
                Kit.empty("clock.arrow.circlepath", tr("todo-history-empty"), tr("todo-history-empty-said"))
            }])
        }
        var rows = all.enumerated().reversed().prefix(shown).map { i, h in Item("h\(i)", version(h)) { Self.record(h) } }
        if all.count > shown {
            rows.append(Item("more", version(shown)) { [weak self] in
                Kit.ghost("chevron.down", tr("todo-more")) {
                    self?.shown += 40
                    self?.refresh()
                }
            })
        }
        other.show(rows)
    }
    private static func record(_ h: HistoryEntry) -> View {
        let note = h.note.trimmed.isEmpty ? tr("todo-no-note") : h.note
        let words = h.kind == "decision" ? tr("todo-qa", ["question": h.question, "answer": h.answer]) : note
        let by = [h.at, h.by.trimmed.isEmpty ? h.agent : h.by, h.rev].filter { !$0.trimmed.isEmpty }
        let ids = h.ids.map { id in
            Kit.ghost("", id) {
                app.select([id])
                app.reveal(id, on: "graph")
            }.named(tr("todo-locate", ["id": id])).sensitive(app.data?.has(id) == true)
        }
        return Kit.card(col(8, Kit.hint(by.joined(separator: " · ")), Kit.text(words).selectable(), ids.isEmpty ? nil : wrap(ids)))
    }
}
