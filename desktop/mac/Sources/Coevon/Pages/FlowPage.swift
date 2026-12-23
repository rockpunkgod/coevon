// Every step in order, stage by stage, with what is going on at each.

import CoevonCore
import Foundation

@MainActor final class FlowPage {
    private let rows = StepRows()
    var root: View { rows.root }
    func reveal(_ id: String) { rows.reveal(id) }
    func focus() { rows.focus() }

    func refresh() {
        guard let d = app.data else { return }
        let runs = Activity.steps(d)
        let all = app.host.requirements
        let changed = Set(app.host.workspace?.steps.keys ?? [])
        let looking = Activity.view
        var items: [StepRows.Row] = []
        for s in d.stages {
            var sub = ""
            for (i, n) in s.nodes.enumerated() {
                let group = n.group.isEmpty || n.group == sub ? nil : n.group
                sub = n.group
                let mark = all?.steps[n.id]
                let seen = Seen(
                    run: runs[n.id] ?? Activity.StepRun(), requirement: mark.map { requirementLook($0.state) },
                    requirementHint: mark.map { requirementHint($0, all) } ?? "", isChanged: changed.contains(n.id), hops: StepRows.hops(n.id))
                let r = seen.run
                let version = version(
                    d.serial, isDark, r.kind, r.failure, r.said, r.test, r.questions.count, mark?.state, seen.requirementHint,
                    seen.isChanged, seen.hops, looking.preview?.contains(n.id), looking.marks?[n.id])
                let name = seen.requirement.map { tr("flow-requirement", ["id": n.id, "title": n.title, "reqText": $0.label]) }
                items.append(StepRows.Row(
                    id: n.id, name: name ?? "\(n.id) \(n.title)", head: i == 0 ? Self.heading(d, s) : nil, version: version
                ) { Self.body(d, n, group, seen) })
            }
        }
        rows.show(items)
    }

    private struct Seen {
        var run: Activity.StepRun
        var requirement: (label: String, icon: Icon, tone: String)?
        var requirementHint: String
        var isChanged: Bool
        var hops: String?
    }

    private static func heading(_ d: MapData, _ s: Stage) -> View {
        var bits = [data(d.laneName(d.lane(s.lane))), tr("todo-steps", ["count": s.nodes.count])]
        if s.parallel { bits.append(tr("flow-parallel")) }
        if !s.where.isEmpty { bits.append(data(s.where)) }
        if !s.handoff.isEmpty { bits.append(tr("flow-hands-out", ["handoff": data(s.handoff)])) }
        let id = StepRows.colored(s.id, palette().lane(d.slot(s.lane)), bold: true).wear("id-chip").align(nil, .center)
        let name = s.main ? s.name : data(s.name) + tr("flow-off-main-path")
        return row(12, id, col(0, Kit.title(name).oneLine(), Kit.hint(bits.joined(separator: " · ")).oneLine())).margin(18, 4, 8)
    }
    /// The interfaces a step touches and how, as a sentence would say it.
    private static func links(_ d: MapData, _ step: String) -> String {
        let links = d.links(of: step)
        let all = links.keys.map { (module: data(d.module($0).map(Layout.shortName) ?? $0), how: links[$0]?.how ?? "") }
            .enumerated().sorted { (howRank($0.element.how), $0.offset) < (howRank($1.element.how), $1.offset) }.map(\.element)
        var groups: [(how: String, modules: [String])] = []
        for l in all {
            if Words.current != "zh-CN", let i = groups.firstIndex(where: { $0.how == l.how }) {
                groups[i].modules.append(l.module)
            } else {
                groups.append((l.how, [l.module]))
            }
        }
        return groups.map { flowLink(module: joined($0.modules), how: $0.how) }.joined(separator: " · ")
    }
    private static func body(_ d: MapData, _ n: Step, _ sub: String?, _ seen: Seen) -> View {
        func few(_ words: String) -> Label? {
            if words.isEmpty { return nil }
            let l = Kit.hint(words)
            l.lines = 2
            return l
        }
        let run = seen.run
        let lane = palette().lane(d.stage(of: n.id).map { d.slot($0.lane) } ?? 0)
        let id = row(4, StepRows.colored("●", lane), Kit.hint(n.id)).align(nil, .start)
        id.least.width = 56
        let links = links(d, n.id)
        let words = col(
            4, Kit.strong(n.title).oneLine(), few(n.what), links.isEmpty ? nil : Kit.tone("accent", links).oneLine(),
            few(run.said.joined(separator: " · ")))
        let marks = wrap(
            seen.requirement.map { StepRows.badge($0.tone, $0.label, $0.icon, tip: seen.requirementHint).wear("ringed") },
            StepRows.previewBadge(n.id)?.wear("ringed"),
            run.kind.map { StepRows.badge($0, Activity.label($0), stateIcon($0), tip: run.failure ?? Activity.label($0)) },
            run.questions.isEmpty ? nil : questions(n.id, run.questions.count),
            run.test.map(test),
            seen.isChanged ? StepRows.badge("green", "● " + tr("graph-changed"), tip: tr("flow-changed-tip")) : nil,
            d.recent.contains(n.id) ? StepRows.badge("green", tr("graph-changed-2")) : nil,
            seen.hops.map { StepRows.badge("accent", $0) }
        ).align(nil, .start)
        let heading = sub.map { Kit.hint($0).wear("heading").margin(4, 0, 4) }
        heading?.margins.left = 68
        let all = col(4, heading, Kit.split(row(12, id, words.grow()), marks)).wear("row-body")
        if let k = run.kind { all.wear("run-\(k)") }
        return all
    }
    private static func questions(_ id: String, _ count: Int) -> View {
        let b = Button().wear("flat", "bare").align(nil, .start)
        b.child = StepRows.badge("question", tr("flow-text", ["count": count]), .question, tip: tr("flow-answer-tip"))
        b.whenClicked { [weak b] in
            if let b { GraphPage.questions(on: b, at: CGPoint(x: b.size.width / 2, y: b.size.height), id) }
        }
        return b
    }
    private static func test(_ state: String) -> View {
        let tip = ["stale": "flow-tests-expired-code-changed", "red": "flow-tests-failed-some-bound"][state]
        return StepRows.badge(state, Activity.testLabel(state), testIcon(state), tip: tr(tip ?? "flow-tests-passed-all-bound")).wear("ringed")
    }
    static func testIcon(_ state: String) -> Icon { ["green": .passed, "red": .failed][state] ?? .expired }
}
