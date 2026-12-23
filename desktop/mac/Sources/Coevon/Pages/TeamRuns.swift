// What the team's runs did, round by round, and the person's yes or no at the end.

import CoevonCore

@MainActor final class TeamRuns {
    private let rows = Keyed(12)
    var root: View { rows.root }
    private var state = JSON.null
    private var isMerging = false

    func show(_ state: JSON) {
        self.state = state
        let current = state["current"]
        let shown = current.text("id")
        let runs = state["runs"].array ?? []
        var all = [Item("title", version()) { Kit.title(Team.say("runs")) }]
        all += runs.map { r in
            let isOn = r.text("id") == shown
            return Item("run:\(r.text("id"))", version(r, isOn)) { Self.line(r, isOn) }
        }
        let failed = state.text("error")
        if !failed.isEmpty { all.append(Item("error", version(failed)) { Kit.tone("danger", Team.error(failed)) }) }
        guard current.object != nil else {
            all.append(Item("none", version()) { Kit.hint(Team.say("no-runs")) })
            return rows.show(all)
        }
        all.append(Item("stand", version(shown, current["phase"], current["summary"], isMerging)) { [weak self] in
            self?.stands(current) ?? col(0)
        })
        let brief = runs.first { $0.text("id") == shown }?.text("brief") ?? ""
        let (before, rounds) = Team.rounds(current, brief: brief)
        all += before.enumerated().map { i, b in Item("before\(i)", version(b)) { Kit.tone("warn", b) } }
        all += rounds.map { r in Item("\(shown):\(r.number)", version(r)) { Self.card(r) } }
        rows.show(all)
    }

    private static func line(_ r: JSON, _ isOn: Bool) -> View {
        let heading = [Team.say(Team.phase(r["phase"]).name), r["startedAtMs"].int.map(when) ?? ""].filter { !$0.isEmpty }
        let brief = Team.safe(r.text("brief"))
        let few = Kit.hint(brief)
        few.lines = 3
        few.cuts = true
        let b = Button().wear("member")
        b.child = col(3, Kit.strong(heading.joined(separator: " · ")), brief.isEmpty ? nil : few)
        b.set("chosen", isOn)
        if isOn { b.setHelp(Team.say("selected-run")) }
        b.whenClicked { app.send("teamOpenRun", ["run": r["id"]]) }
        return b
    }
    private func stands(_ run: JSON) -> View {
        let (id, (stage, why)) = (run["id"], Team.phase(run["phase"]))
        let all = col(8, Kit.strong(Team.say(stage)), why.isEmpty ? nil : Kit.tone("danger", why))
        if ["Ready", "Running"].contains(stage) {
            all.add(Kit.secondary("", Team.say("stop")) { app.send("teamStop", ["run": id]) })
        }
        guard ["Failed", "Stopped", "AwaitingConfirmation"].contains(stage) else { return all }
        let waits = stage == "AwaitingConfirmation"
        if waits {
            all.add(run["summary"].object == nil
                ? Kit.tone("warn", Team.say("team-candidate-moved")) : Self.summary(run["summary"]))
        }
        let merge = Kit.primary("", Team.say("merge")) { [weak self] in go { await self?.merge(id) } }.sensitive(!isMerging)
        let discard = Kit.secondary("", Team.say("discard")) { [weak self] in go { await self?.discard(id) } }
        all.add(row(8, waits ? merge : nil, discard))
        return all
    }
    private static func card(_ r: Team.Round) -> View {
        let usage = r.usage.map { u in col(2, Kit.strong(Team.say("usage")), Kit.hint(u.short).tipped(u.text)) }
        return Kit.card(col(
            8, Kit.strong(r.title), r.active ? Kit.pill("accent", Team.say("running")) : nil,
            r.parts.map { col(2, Kit.strong($0.label), Kit.hint($0.words).selectable()) },
            r.rejected.map { Kit.tone("warn", "\(Team.say("rejected"))\n\($0)") }, usage, r.warnings.map { Kit.tone("warn", $0) }))
    }
    private static func summary(_ s: JSON) -> View {
        let changed = Team.files(s["files"])
        let files = Set(changed.split(separator: "\n").map(String.init))
        let steps = app.data.map { d in d.nodes.filter { !files.isDisjoint(with: d.scopeFiles([$0.id])) }.map(\.title) } ?? []
        return Kit.card(col(
            8, Kit.strong(Team.say("summary")), Kit.hint(changed), Kit.strong(Team.say("map-steps")),
            Kit.hint(steps.joined(separator: "\n")),
            s["original_checkout_changed"] == true ? Kit.tone("warn", Team.say("directory-changed")) : nil))
    }

    private func discard(_ run: JSON) async {
        if isMerging { return }
        if await app.confirm(Team.say("discard-confirm"), Team.say("discard-details"), Team.say("discard-accept")) {
            await app.ask("teamDiscardRun", ["run": run])
        }
    }
    /// Nothing reaches the person's branch before they have read what would.
    private func merge(_ run: JSON) async {
        if isMerging { return }
        isMerging = true
        show(state)
        defer {
            isMerging = false
            show(state)
        }
        guard let sheet = await app.call("teamPrepareMerge", ["run": run]) else { return }
        let fields = Kit.scrollCode(Self.summary(sheet), 360)
        if await app.form(Team.say("merge-confirm"), Team.say("merge-said"), fields: fields, action: Team.say("merge-accept")) {
            await app.ask("teamConfirmMerge", ["confirmation": sheet])
        } else {
            await app.ask("teamCancelMerge", ["run": run])
        }
    }
}
