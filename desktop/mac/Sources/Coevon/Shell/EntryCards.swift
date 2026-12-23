// What stands in place of a page that cannot be shown, and what a drafted or updated map still asks of the person.

import AppKit
import CoevonCore

// MARK: - In place of the page

extension Entry {
    private static var hostAway: String? { app.host.isConnected ? nil : tr("entry-background-service-isn-t-2") }

    static func emptyPage() -> Item? {
        guard let d = app.data else {
            if app.isLoading {
                return Item("loading", version()) {
                    col(12, Spinner().align(.center), Kit.hint(tr("changes-reading")).centered()).align(.center)
                }
            }
            return app.problem.map(unreadable) ?? Item("start", version(), welcome)
        }
        return app.isOnMap && d.nodes.isEmpty ? noSteps() : nil
    }
    private static func welcome() -> View {
        let b = Kit.empty(
            "point.3.connected.trianglepath.dotted", tr("main-start-from-project"), tr("main-pick-folder-with-code-2"))
        let buttons = row(
            8, Kit.primary("folder", tr("menu-open-project")) { start() }.tipped(tr("main-pick-folder-with-code")),
            Kit.secondary("play.fill", tr("main-see-sample-project"), openSample)
        ).align(.center)
        buttons.margins.top = 12
        b.add(buttons)
        b.add(Kit.link(tr("main-open-map-file-kept")) {
            go { if let f = await app.pickFile(tr("menu-open-map"), kinds: ["json"]) { await app.open(f) } }
        }.align(.center))
        return b
    }
    private static func unreadable(_ why: String) -> Item {
        let map = app.map ?? ""
        let name = App.folderName(map, app.chosenRepo)
        return Item("problem", version(why, map)) {
            let b = Kit.empty("xmark.octagon", tr("main-map-can-t-be"), tr("main-file-wasn-t-changed"))
            let copy = Kit.iconButton("doc.on.doc", tr("main-copy-map-file-s")) { app.copy(map, tr("main-map-file-location-copied")) }
            b.add(row(4, Kit.hint(tr("main-project", ["folderName": name])), copy).align(.center))
            b.add(Kit.tone("danger", tr("main-reason", ["problem": why])).selectable().centered().most(chars: 70).align(.center))
            b.add(row(
                8, Kit.primary("folder", tr("main-open-another-project")) { start() },
                Kit.secondary("arrow.clockwise", tr("menu-reload")) { go { await app.reload() } }
            ).align(.center))
            return b
        }
    }
    private static func noSteps() -> Item {
        let state = app.project?.mapState
        let isDrawing = state?.pending == "draft"
        let isQueued = isDrawing && isInTodo("draft")
        let fromCode = state?.fromCode == true && (!isDrawing || isQueued)
        let away = !isDrawing || isQueued ? hostAway : nil
        return Item("no-steps", version(isDrawing, isQueued, fromCode, away)) {
            @MainActor func draw(_ look: Kit.Look) -> Button { Kit.slow(look, "gearshape", tr("entry-have-agent-draw-map"), draftByAgent) }
            let (title, text): (String, String)
            let buttons: [Button]
            if fromCode {
                (title, text) = ("entry-map-has-no-steps", "entry-draft-from-code-or-agent")
                let read = Kit.primary("point.3.connected.trianglepath.dotted", tr("entry-draft-from-code")) {
                    go { if let p = app.project { await app.entry.create(p.repo, redraw: true) } }
                }
                buttons = [read, isQueued ? Kit.ghost("checklist", tr("todo-review"), reviewMapWork) : draw(.ghost)]
            } else if !isDrawing {
                (title, text, buttons) = ("entry-map-has-no-steps", "entry-agent-reads-code-architecture", [draw(.primary)])
            } else if isQueued {
                (title, text) = ("entry-map-drawing-work-in", "entry-once-you-review-dispatch")
                buttons = [Kit.primary("checklist", tr("todo-review"), reviewMapWork)]
            } else {
                (title, text) = ("entry-map-being-drawn", "entry-once-agent-finishes-you")
                buttons = [Kit.primary("chevron.right", tr("entry-see-progress")) { goToMapWork("draft") }]
            }
            let b = Kit.empty("point.3.connected.trianglepath.dotted", tr(title), tr(text))
            buttons.forEach { b.add($0.sensitive(away == nil).align(.center)) }
            if let away { b.add(Kit.hint(away).centered()) }
            return b
        }
    }
    private static func isInTodo(_ kind: String) -> Bool { app.host.todos?.items.contains { $0.map?.kind == kind } == true }
    private static func goToMapWork(_ kind: String) { app.turn(to: isInTodo(kind) ? "todo" : "tasks") }
    private static func reviewMapWork() {
        app.turn(to: "todo")
        app.send("prepareReview", ["proposal": nil])
    }
    private static func draftByAgent() async -> Bool {
        guard await app.ask("draftMap") else { return false }
        app.message(tr("entry-draw-architecture-map-was"))
        app.turn(to: "todo")
        return true
    }

    // MARK: - Where map and code disagree

    static func showProblems(_ on: Button) {
        guard let d = app.data, !d.problems.isEmpty || d.doc.resolved.checkIncomplete else { return }
        let p = Popover()
        let hide = { [weak p] in p?.popdown() ?? () }
        let all = d.problems
        let more = all.count > 40 ? tr("entry-more", ["shown": all.count - 40]) : ""
        let list = { Kit.scrollCode(Kit.code(all.prefix(40).joined(separator: "\n") + more, wraps: true), 240) }
        let pending = app.project?.mapState?.pending
        let away = hostAway
        func see(_ words: String, _ kind: String) -> Button {
            Kit.secondary("chevron.right", tr(words)) {
                hide()
                goToMapWork(kind)
            }
        }
        let content: Stack
        if d.doc.resolved.checkIncomplete {
            let cause = d.doc.resolved.anchors.first { $0.flags.contains("index_unavailable") }?.reason.split(separator: ":").first
            let hint = [
                "SOURCE_CHANGED": "check-source-changed", "ENGINE_UNAVAILABLE": "code-facts-code-reading-component-installed",
                "WORKSPACE_MISMATCH": "code-facts-project-s-code-folder", "TIMEOUT": "code-facts-reading-code-timed-out",
            ][cause.map(String.init) ?? ""] ?? "code-facts-code-couldn-t-be"
            content = col(
                12, Kit.strong(tr("check-incomplete")), Kit.hint(tr(hint)), Kit.disclosure(tr("guide-details"), list),
                Kit.secondary("arrow.clockwise", tr("panels-check-again")) {
                    hide()
                    go {
                        await app.quietly("refreshRepo")
                        await app.reload()
                    }
                })
        } else if d.nodes.isEmpty {
            let draw = Kit.slow(.primary, "gearshape", tr("entry-have-agent-draw-map")) {
                let ok = await draftByAgent()
                if ok { hide() }
                return ok
            }
            content = col(
                12, Kit.strong(tr("entry-map-has-no-steps")), Kit.hint(tr("entry-nothing-fix-yet-have")),
                pending == "draft" ? see("entry-map-drawing-work-already", "draft") : Kit.blocked(draw, away))
        } else {
            let fix = Kit.slow(.primary, "stethoscope", tr("entry-have-agent-fix-map")) {
                guard await app.ask("fixMap") else { return false }
                hide()
                app.message(tr("entry-update-map-was-added"))
                app.turn(to: "todo")
                return true
            }
            content = col(
                12, Kit.strong(tr("entry-match-code", ["count": all.count])), Kit.hint(tr("entry-usually-function-was-renamed")),
                Kit.disclosure(tr("entry-see-which-ones"), list),
                (pending == "fix" ? see("entry-map-fixing-work-already", "fix") : fix).sensitive(away == nil), away.map(Kit.hint))
        }
        content.least.width = 380
        p.setChild(content.margin(8, 8, 8))
        p.popup(on)
    }

    // MARK: - Above the map: a draft to look over, an update to decide

    private static func note(_ key: String, _ version: String, _ icon: String, _ words: Stack, _ buttons: Flow) -> Item {
        Item(key, version) {
            let i = Kit.icon(icon).align(nil, .start)
            i.margins.top = 2
            buttons.margins.top = 6
            words.add(buttons)
            return Kit.card(row(12, i, words.grow()))
        }
    }
    static func notes(_ view: String, below: Bool) -> [Item] {
        let isOn = app.host.isConnected
        let update = app.data == nil ? nil : app.host.mapUpdate
        app.entry.updates.show(update)
        var out: [Item] = []
        if app.data != nil, let draft = app.project?.mapState?.draft, view == "flow" || view == "graph" && !below, emptyPage() == nil {
            out.append(note(of: draft, isOn))
        }
        guard let u = update, app.isOnMap else { return out }
        let now = version(u, isOn)
        if let problem = u.problem, !problem.isEmpty {
            let drop = Kit.ghost("xmark", tr("mapupdate-drop")) { app.send("leaveUpdate", ["keys": []]) }
            out.append(note(
                "update", now, "pencil", col(2, Kit.strong(tr("mapupdate-map-update-agent-handed")), Kit.hint(problem)),
                wrap(drop.tipped(tr("mapupdate-delete-map-update-map")).sensitive(isOn))))
        } else if !u.items.isEmpty {
            let refused = u.items.compactMap(\.refused).filter { !$0.isEmpty }
            let words = col(
                2, Kit.strong(tr("mapupdate-agent-handed-in-map", ["count": u.items.count])),
                Kit.hint(tr("mapupdate-look-before-deciding-which")),
                refused.first.map { Kit.tone("warn", tr("mapupdate-be-accepted", ["count": refused.count, "refused": $0])) })
            let take = Kit.slow(.secondary, "checkmark", tr("mapupdate-accept-all")) { await MapUpdates.decide("takeUpdate") }
            let leave = Kit.slow(.ghost, "xmark", tr("mapupdate-drop-all")) { await MapUpdates.decide("leaveUpdate") }
            out.append(note(
                "update", now, "pencil", words,
                wrap(
                    Kit.primary("list.bullet", tr("mapupdate-go-through-them")) { app.entry.updates.open() },
                    take.tipped(tr("mapupdate-accept-every-change")).sensitive(isOn),
                    leave.tipped(tr("mapupdate-keep-none-them-map")).sensitive(isOn))))
        }
        return out
    }
    private static func note(of draft: DraftInfo, _ isOn: Bool) -> Item {
        let c = draft.coverage ?? DraftCoverage()
        var reach = c.files > 0
            ? tr("draft-map-s-steps-reach", ["files": c.files, "covered": c.covered, "files2": c.covered * 100 / c.files]) : ""
        if !c.unreadable.isEmpty {
            let groups = LeftOut.places(c.unreadable).map { tr("draft-unreadable-in", ["top": $0 ?? tr("draft-unreadable-root"), "count": $1.count]) }
            reach += tr("draft-unreadable", ["count": c.unreadable.count, "where": joined(groups)])
        }
        let left = draft.unreviewed.isEmpty ? "" : tr("draft-not-reviewed-yet", ["count": draft.unreviewed.count])
        let outside = Kit.ghost("info.circle", tr("draft-where-doesn-t-reach")).tipped(tr("draft-see-which-code-map"))
        outside.whenClicked { [weak outside] in if let outside { LeftOut.show(outside, c) } }
        return note(
            "draft", version(draft, isOn), "exclamationmark.triangle",
            col(2, Kit.strong(tr("draft-draft-worked-out-from")), Kit.hint(tr("draft-open-step-see-its", ["left": left, "reach": reach]))),
            wrap(
                outside,
                Kit.slow(.secondary, "pencil", tr("draft-have-agent-improve"), copyImproveOrder)
                    .tipped(tr("draft-copy-order-for-your")).sensitive(isOn),
                Kit.secondary("checkmark", tr("draft-all-reviewed")) { go { await reviewDraft([]) } }
                    .tipped(tr("draft-mark-whole-map-as")).sensitive(isOn)))
    }
    static func reviewDraft(_ stages: [String]) async {
        guard await app.ask("reviewDraft", ["stages": JSON(stages)]) else { return }
        app.message(
            stages.isEmpty ? tr("draft-whole-map-marked-as") : tr("draft-stages-marked-as-reviewed", ["join": joined(stages)]))
    }
    static func copyImproveOrder() async -> Bool {
        guard let order = await app.call("improveOrder")?.string else { return false }
        app.copy(order, tr("mapupdate-copied-order-for-agent"))
        return true
    }
}

// MARK: - What the map does not reach

@MainActor private enum LeftOut {
    typealias Place = (path: String, tail: [String])

    /// Paths by the folder they start in, with the rest of each; no folder for files at the root.
    static func places(_ paths: [String], folders: Bool = false) -> [(top: String?, all: [Place])] {
        var out: [String?: [Place]] = [:]
        for path in paths {
            let parts = path.split(separator: "/").map(String.init)
            let isRoot = path == "（仓库根目录）" || parts.isEmpty
            let isFile = parts.count == 1 && !folders
            let top = isRoot || isFile ? nil : parts[0]
            if out[top]?.contains(where: { $0.path == path }) == true { continue }
            out[top, default: []].append((path, isRoot ? [] : isFile ? parts : Array(parts.dropFirst())))
        }
        return out.sorted { ($0.key ?? "") < ($1.key ?? "") }.map { ($0.key, $0.value) }
    }
    /// The end of the path, as long as it takes to tell it from the others in its group.
    private static func shortName(_ top: String?, _ tail: [String], _ group: [Place]) -> String {
        if tail.isEmpty { return top ?? tr("draft-left-root") }
        var n = 1
        while n < tail.count, group.contains(where: { $0.tail != tail && $0.tail.suffix(n) == tail.suffix(n) }) { n += 1 }
        return tail.suffix(n).joined(separator: "/")
    }
    static func show(_ on: Button, _ c: DraftCoverage) {
        let list = col(6)
        func say(_ words: String) { list.add(Kit.hint(words)) }
        func head(_ words: String) {
            let l = Kit.strong(words)
            l.margins.top = 4
            list.add(l)
        }
        say(c.indexed.map { tr("draft-inventory", ["indexed": $0, "anchored": c.anchored, "via": c.viaCalls]) } ?? tr("draft-reach-counts"))
        for (label, paths) in [("draft-without-functions", c.withoutFunctions), ("draft-unreached-functions", c.unreached)] where !paths.isEmpty {
            head(tr(label, ["count": paths.count]))
            paths.prefix(8).forEach(say)
            if paths.count > 8 { say(tr("drill-brief-more", ["more": paths.count - 8])) }
        }
        if c.left.isEmpty {
            say(tr("draft-map-s-steps-reach-2"))
        } else {
            head(tr("draft-files-calls-don-t"))
            for (top, group) in places(c.left.prefix(8).map(\.dir), folders: true) {
                for (path, tail) in group {
                    let name = shortName(top, tail, group)
                    let label = tail.isEmpty ? name : tr("draft-place", ["top": top ?? tr("draft-left-root"), "name": name])
                    say(tr("draft-text", ["dir": label, "files": c.left.first { $0.dir == path }?.files ?? 0]))
                }
            }
            let shown = min(c.left.count, 8)
            if c.leftDirs > shown { say(tr("draft-not-listed", ["count": c.leftDirs - shown])) }
        }
        if !c.aside.isEmpty {
            head(tr("draft-not-drawn-into-map"))
            let known = [
                "测试": "draft-aside-tests", "示例": "draft-aside-examples", "第三方": "draft-aside-others", "文档": "draft-aside-docs",
                "生成的": "draft-aside-generated", "构建脚本": "draft-aside-build",
            ]
            let kinds = c.aside.map { tr("draft-text-2", ["why": known[$0.why].map { tr($0) } ?? $0.why, "files": $0.files]) }
            say(kinds.joined(separator: tr("kit-duty-sep")) + tr("group-drawn-end"))
        }
        if !c.unreadable.isEmpty {
            head(tr("draft-unreadable-title"))
            var room = 8
            for (top, group) in places(c.unreadable) where room > 0 {
                let names = group.prefix(room).map { shortName(top, $0.tail, group) }
                list.add(Kit.strong(top ?? tr("draft-left-root")))
                say(joined(names))
                room -= names.count
            }
            say(tr("draft-unreadable-why"))
        }
        let last = Kit.hint(tr("draft-draw-them-in-add"))
        last.margins.top = 4
        list.add(last)
        list.least.width = 360
        let p = Popover()
        p.mostTall = 480
        p.setChild(list.margin(8, 8, 8))
        p.popup(on)
    }
}

// MARK: - Changes to the map an agent handed in

@MainActor final class MapUpdates {
    @MainActor private struct Open {
        let panel = Panel(tr("mapupdate-map-update"), width: 720)
        let list = Keyed(12)
        let error = Kit.tone("warn", "").visible(false)
        let all = Kit.slow(.primary, "checkmark", tr("mapupdate-accept-all")) { await MapUpdates.decide("takeUpdate") }
        var hasActed = false
    }
    private var shown: Open?

    /// Takes or leaves the changes named, or all of them.
    static func decide(_ method: String, _ keys: [String] = []) async -> Bool {
        let own = app.entry.updates
        do {
            _ = try await app.host.call(method, ["keys": JSON(keys)])
            own.shown?.hasActed = true
            own.shown?.error.isVisible = false
            return true
        } catch {
            if let e = own.shown?.error {
                e.text = error.said
                e.isVisible = true
            } else {
                app.message(error.said, problem: true)
            }
            return false
        }
    }
    func open() {
        let o = Open()
        o.panel.content.add(o.error)
        o.panel.content.add(o.list.root)
        o.panel.buttons.add(o.all)
        o.panel.onClosed { [weak self] in self?.shown = nil }
        app.present(o.panel)
        shown = o
        app.refresh()
    }
    func show(_ update: MapUpdateState?) {
        guard let o = shown else { return }
        let items = update?.items ?? []
        let isOn = app.host.isConnected
        if items.isEmpty {
            shown = nil
            later { o.panel.close() }
            if let p = update?.problem, !p.isEmpty { return app.message(p, problem: true) }
            return app.message(tr(o.hasActed ? "mapupdate-all-map-updates-are" : "mapupdate-agent-withdrew-map-update"))
        }
        o.all.isSensitive = isOn
        o.list.show(items.map { i in Item(i.key, version(i, isOn)) { Self.card(i, isOn) } })
    }
    private static func card(_ i: MapUpdateItem, _ isOn: Bool) -> View {
        func side(_ label: String, _ lines: [String]) -> Stack {
            col(2, Kit.hint(tr(label)), lines.isEmpty ? Kit.hint(tr("mapupdate-none")) : nil, lines.map { Kit.text($0).selectable() }).grow()
        }
        let sides = row(16, side("mapupdate-before", i.before), side("mapupdate-after", i.after))
        sides.isEven = true
        let take = Kit.slow(.secondary, "checkmark", tr("mapupdate-accept")) { await decide("takeUpdate", [i.key]) }
        let leave = Kit.slow(.ghost, "xmark", tr("mapupdate-drop-2")) { await decide("leaveUpdate", [i.key]) }
        let why = i.refused.flatMap { $0.isEmpty ? nil : Kit.tone("warn", $0) }
        return Kit.card(col(
            8, Kit.strong(i.title), sides, why,
            wrap(
                take.tipped(tr("mapupdate-accept-2", ["title": i.title])).sensitive(isOn),
                leave.tipped(tr("mapupdate-drop-3", ["title": i.title])).sensitive(isOn))))
    }
}
