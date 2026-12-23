// Who does each part's work and who reviews it, for everything dispatched from now on.

import CoevonCore

@MainActor final class RolesPanel {
    static func show() {
        go {
            guard let answer = await app.call("roles") else { return }
            let own = RolesPanel(RolesView(answer))
            // It lives as long as its window does.
            own.panel.content.hold(own)
            app.present(own.panel)
        }
    }

    private let panel = Panel(tr("menu-roles"), width: 620)
    private let roles: [ProjectRole]
    private let saved: Ordered<RoleSetting>
    private var values: [RoleSetting]
    private let problem = Kit.tone("danger", "").visible(false)

    private init(_ view: RolesView) {
        (roles, saved, values) = (view.roles, view.saved, view.roles.map(\.value))
        panel.content.add(problem)
        panel.content.add(Kit.hint(tr("team-new-dispatches-use-these")))
        for i in roles.indices {
            let place = col(0)
            build(place, i)
            panel.content.add(Kit.card(place))
        }
        panel.cancels()
        panel.buttons.add(Kit.slow(.primary, "", tr("assembly-save")) { [weak self] in await self?.save() ?? false })
    }
    private func save() async -> Bool {
        let now = Ordered(zip(roles, values).map { ($0.id, $1.json) })
        do {
            _ = try await app.host.call(
                "saveRoles", ["values": .object(now), "saved": .object(Ordered(saved.map { ($0.key, $0.value.json) }))])
        } catch {
            problem.text = error.said
            problem.isVisible = true
            problem.intoView()
            return false
        }
        panel.close()
        return true
    }

    private func build(_ place: Stack, _ i: Int) {
        let (role, v) = (roles[i], values[i])
        // Draws this role again, once the control that changed is done with it.
        let again = { [weak self, weak place] in
            later {
                guard let self, let place else { return }
                place.clear()
                self.build(place, i)
            }
        }
        func choice(
            _ label: String, _ now: String, _ options: [(String, String)], again redraws: Bool = false,
            _ act: @escaping (inout RoleSetting, String) -> Void
        ) -> View {
            let all = options.contains { $0.0 == now } ? options : options + [(now, now)]
            let d = Kit.choice(all, now) { [weak self] x in
                guard let self else { return }
                act(&values[i], x)
                if redraws { again() }
            }
            let f = Kit.field(tr(label), d)
            d.call("\(role.name) \(tr(label))")
            return f
        }
        func text(_ label: String, _ now: String, _ at: WritableKeyPath<RoleSetting, String>) -> View {
            let e = Field(now)
            e.chars = 18
            e.onChange { [weak self, weak e] in if let e { self?.values[i][keyPath: at] = e.trimmed } }
            let f = Kit.field(tr(label), e)
            e.call("\(role.name) \(tr(label))")
            return f
        }
        let reset = Kit.ghost("arrow.uturn.backward", tr("team-restore-default")) { [weak self] in
            self?.values[i] = role.default
            again()
        }.tipped(tr("team-go-back-map-s")).named(tr("team-restore-default-2", ["name": role.name]))
        let duty = role.duty.flatMap { $0.isEmpty ? nil : Kit.hint($0).most(chars: 48) }
        let byAgent = v.reviewAgent != "manual"
        // A model name belongs to one client, so changing the client clears it.
        let fields = wrap(
            choice("review-implementing-agent", v.provider, Choices.named(Choices.agents), again: true) {
                ($0.provider, $0.model, $0.effort) = ($1, "", "")
            },
            text("chat-model", v.model, \.model),
            choice("tasks-reasoning-effort", v.effort, Choices.named(Choices.efforts)) { $0.effort = $1 },
            choice("review-how-s-reviewed", v.reviewAgent, Choices.named(Choices.reviewers), again: true) {
                ($0.reviewAgent, $0.reviewModel, $0.reviewEffort) = ($1, "", "")
            },
            choice("review-who-reviews", v.reviewer, roles.map { ($0.id, $0.name) } + [("human", tr("review-you"))]) { $0.reviewer = $1 },
            byAgent ? text("review-review-model", v.reviewModel, \.reviewModel) : nil,
            byAgent
                ? choice("review-review-effort", v.reviewEffort, Choices.named(Choices.efforts)) { $0.reviewEffort = $1 } : nil)
        place.add(col(12, Kit.split(col(4, Kit.strong(role.name), duty), reset), fields))
    }
}
