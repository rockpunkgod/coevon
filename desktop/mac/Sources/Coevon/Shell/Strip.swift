// One line above the page for what is going on: the service lost, a map being drafted, tasks running or waiting.

import CoevonCore

@MainActor final class Strip {
    let root = row(12).wear("strip").visible(false)
    private var key = ""
    /// The running task the person picked to look at.
    private var picked: String?
    /// What the agent is doing. It changes with every action, and the button to stop it beside it must not.
    private weak var doing: Label?

    private func clock(_ started: Int) -> Label {
        let l = Kit.hint(Kit.since(started))
        l.everySecond { [weak l] in l?.text = Kit.since(started) }
        return l
    }
    private func fill(_ left: View, _ middle: View, _ right: Stack) {
        root.clear()
        for w in [left, middle.grow(), right] { root.add(w.align(nil, .center)) }
        root.isVisible = true
    }
    private static func doing(_ t: RunningTask) -> String { t.current ?? tr("tasks-no-new-action-yet") }
    private static func line(_ c: TaskCard) -> String { "\(data(c.title ?? c.id)) · \(c.phase ?? "")" }

    func refresh() {
        let lost = app.lost
        let running = lost == nil ? app.host.running : []
        let waiting = lost == nil ? (app.host.tasks?.cards ?? []).filter { $0.group == "waiting" } : []
        let draft = app.entry.shownDraft
        let shown = running.first { $0.id == picked } ?? running.first
        if let shown { doing?.text = Self.doing(shown) }
        let steady = running.map { t in
            var t = t
            t.current = nil
            return t
        }
        let now = version(lost, steady, waiting, draft, picked, app.project?.roles)
        if now == key { return }
        key = now
        doing = nil
        if let lost {
            let again = Kit.secondary("arrow.clockwise", tr("strip-reconnect")) { go { await app.connect() } }
            return fill(
                Kit.pill("danger", tr("strip-background-service-disconnected")), Kit.hint(lost).oneLine(),
                row(4, again.tipped(tr("strip-reconnect-then-check-tasks"))))
        }
        let isPickedRunning = running.contains { $0.id == picked }
        var draftPill: String?
        if let c = draft {
            let pill = tr(c.state == "failed" ? "entry-draft-failed-pill" : ["done", "empty"].contains(c.state) ? "entry-draft-ready-pill" : "entry-drafting-pill")
            if !isPickedRunning { return show(c, pill, running, waiting) }
            draftPill = pill
        }
        if let t = shown {
            var label = data(t.label)
            if let s = t.stage, !s.isEmpty { label += " · " + data(app.project?.roleName(s) ?? s) }
            let buttons = row(4)
            if t.stoppable {
                let stop = Kit.ghost("stop.fill", tr(t.stopping ? "tasks-stopping" : "strip-stop-keep")) {
                    app.send("stopTask", ["task": .string(t.id)])
                }
                buttons.add(stop.tipped(tr("strip-stop-round-changes-so")).sensitive(!t.stopping))
            }
            buttons.add(Kit.ghost("chevron.right", tr("details-view-task")) { app.openTask(t.id) })
            let what = Kit.hint(Self.doing(t)).oneLine()
            doing = what
            fill(
                switcher("accent", tr("strip-running", ["count": running.count]), running, waiting, draftPill),
                row(
                    12, Kit.strong(label).oneLine().most(chars: 36), what.grow(),
                    clock(t.startedAt)), buttons)
        } else if let c = waiting.first {
            fill(
                switcher("warn", tr("strip-waiting-for-you", ["count": waiting.count]), [], waiting, nil), Kit.hint(Self.line(c)).oneLine(),
                row(4, Kit.ghost("chevron.right", tr("details-view-task")) { app.openTask(c.id) }))
        } else {
            root.clear()
            root.isVisible = false
        }
    }
    /// A map being drafted, or just drafted.
    private func show(_ c: CreatingState, _ pill: String, _ running: [RunningTask], _ waiting: [TaskCard]) {
        let entry = app.entry
        let name = c.name ?? ""
        let buttons = row(4)
        let (words, tone): (String, String)
        if ["reading", "stopping"].contains(c.state) {
            buttons.add(clock(c.started))
            buttons.add(Kit.ghost("arrow.up.left.and.arrow.down.right", tr("entry-show-progress")) { entry.expand() })
            buttons.add(Kit.ghost("stop.fill", tr("chat-stop")) { entry.stop() }.sensitive(c.state != "stopping"))
            let stage = c.stage.map { tr("entry-stage-\($0)") } ?? ""
            (words, tone) = (c.state == "stopping" ? tr("entry-stopping") : tr("entry-drafting-what", ["name": name, "stage": stage]), "accent")
        } else {
            if c.state == "failed" {
                if c.retry { buttons.add(Kit.primary("arrow.clockwise", tr("entry-read-again")) { entry.retry() }) }
                (words, tone) = (c.problem ?? tr("entry-map-wasn-t-made"), "danger")
            } else {
                buttons.add(Kit.primary("arrow.up.forward.square", tr("entry-open-map")) { go { await entry.openDraft() } })
                let said = c.summary.map { tr("entry-draft-ready-what", ["name": name, "stages": $0.stages, "steps": $0.steps]) }
                (words, tone) = (said ?? tr("entry-draft-empty-what", ["name": name]), "success")
            }
            buttons.add(Kit.iconButton("xmark", tr("library-close")) { entry.dismiss(c.asked) })
        }
        fill(switcher(tone, pill, running, waiting, nil), Kit.hint(words).oneLine(), buttons)
    }
    /// The state as a pill, which opens a list when there is more than one thing to look at.
    private func switcher(_ tone: String, _ words: String, _ running: [RunningTask], _ waiting: [TaskCard], _ draft: String?) -> View {
        let pill = Kit.pill(tone, words)
        if running.count + waiting.count + (draft == nil ? 0 : 1) < 2 { return pill }
        let pick = { [weak self] (id: String?) in
            self?.picked = id
            app.refresh()
        }
        let b = Button().wear("flat")
        b.child = row(4, pill, Kit.icon("chevron.down"))
        b.whenClicked { [weak b] in
            var lines: [MenuLine] = draft.map { [.item("doc.badge.plus", $0) { pick(nil) }] } ?? []
            lines += running.map { t in .item("play.fill", "\(data(taskName(t.id))) · \(data(t.label))") { pick(t.id) } }
            lines += waiting.prefix(12).map { c in .item("person.crop.circle", Self.line(c)) { app.openTask(c.id) } }
            b?.popMenu(lines)
        }
        return b.called(tr("strip-switch-task", ["text": words]))
    }
}
