// What waits for the person, as rows that lead to where it is decided.

import CoevonCore

@MainActor enum Decisions {
    static func label(_ kind: String) -> String {
        tr([
            "task": "decisions-task", "question": "decisions-agent-question", "proposal": "decisions-map-proposal",
            "requirement": "decisions-plan", "limit": "decisions-limit-reached",
        ][kind] ?? "decisions-deal-with")
    }
    static func steps(_ item: DecisionItem) -> String {
        if item.steps.isEmpty { return "" }
        let d = app.data
        let names = item.steps.prefix(4).map { id in data(d?.has(id) == true ? "\(id) \(d!.title(id))" : id) }
        let more = item.steps.count > 4 ? tr("decisions-more", ["count": item.steps.count]) : ""
        return tr("decisions-involves") + joined(names) + more
    }
    static func list(_ items: [DecisionItem], _ opened: @escaping () -> Void = {}) -> Stack {
        col(4, items.map { i in
            let steps = steps(i)
            let b = Button().wear("flat", "row-button")
            b.child = col(
                4, row(8, Kit.pill(i.tone, label(i.kind)), Kit.strong(i.title).grow()), i.why.isEmpty ? nil : Kit.hint(i.why),
                steps.isEmpty ? nil : Kit.hint(steps))
            b.whenClicked {
                opened()
                app.open(i)
            }
            return b
        })
    }
}
