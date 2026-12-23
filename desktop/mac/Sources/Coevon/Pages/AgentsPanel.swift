// Every agent known to have worked in this workspace, and how it stands.

import CoevonCore

@MainActor enum AgentsPanel {
    /// The states as the background service names them.
    private static let states = [
        ("运行", "accent", "run-running-2"), ("等待", "warn", "run-waiting-2"), ("完成", "success", "run-done-2"),
        ("失败", "danger", "run-failed"), ("未核验", "neutral", "team-unverified"),
    ]

    static func show() {
        let p = Panel(tr("menu-agents"), width: 560)
        let rows = col(8)
        p.content.add(rows)
        p.height = 560
        app.present(p)
        go { _ = await load(rows) }
    }
    private static func load(_ rows: Stack) async -> Bool {
        let cards: [AgentCard]
        do { cards = [AgentCard](try await app.host.call("agents")) } catch {
            rows.clear()
            rows.add(Kit.tone("danger", tr("team-couldn-t-read-activity", ["message": error.said])))
            return false
        }
        rows.clear()
        let counts = states.map { state, _, words in "\(tr(words)) \(cards.filter { $0.state == state }.count)" }
        let again = Kit.slow(.ghost, "arrow.clockwise", tr("team-refresh")) { [weak rows] in
            guard let rows else { return true }
            return await load(rows)
        }
        rows.add(Kit.split(Kit.hint(counts.joined(separator: " · ")), again))
        if cards.isEmpty { rows.add(Kit.hint(tr("team-workspace-has-no-agent"))) }
        cards.forEach { rows.add(card($0)) }
        return true
    }
    private static func card(_ c: AgentCard) -> View {
        let state = states.first { $0.0 == c.state }
        let task = c.task.flatMap { $0.isEmpty ? nil : tr("team-task", ["of": taskName($0)]) } ?? ""
        let place = [task, c.scope, c.source, c.time].filter { !$0.isEmpty }.joined(separator: " · ")
        return Kit.card(col(
            8,
            wrap(
                Kit.strong(c.who), Kit.pill(state?.1 ?? "neutral", state.map { tr($0.2) } ?? c.state),
                c.role.isEmpty ? nil : Kit.role(c.role, "")),
            Kit.hint(place), c.activity.isEmpty ? nil : Kit.text(c.activity).selectable(),
            c.steps.isEmpty ? nil : Kit.hint(tr("team-steps") + joined(c.steps)),
            // A configured or self-reported name is not proof of the model that answered.
            Kit.hint(tr("team-actual-model-can-t")),
            c.reportedModel.isEmpty ? nil : Kit.hint(tr("team-model-agent-reports", ["reportedModel": c.reportedModel])),
            c.configuredModel.isEmpty ? nil : Kit.hint(tr("team-model-configured", ["configuredModel": c.configuredModel]))))
    }
}
