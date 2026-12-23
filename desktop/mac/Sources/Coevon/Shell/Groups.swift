// Several repositories as one group: moving between their maps, and the panel that keeps them.

import AppKit
import CoevonCore

/// The maps gone through, to go back to one and forward again.
@MainActor final class Trail {
    private var maps: [(map: String, repo: String?)] = []
    private var at = 0

    func step(_ map: String, _ repo: String?) {
        if maps.indices.contains(at), samePath(maps[at].map, map) { return }
        maps = Array(maps.prefix(at + 1)).suffix(49) + [(map, repo)]
        at = maps.count - 1
    }
    func walk(_ by: Int) -> (map: String, repo: String?)? {
        guard maps.indices.contains(at + by) else { return nil }
        // Opening it finds itself here already, so the maps after it stay.
        at += by
        return maps[at]
    }
}

@MainActor enum Groups {
    private static var rows: Keyed?
    private static var problem: String?
    private static var isSystemAsked = false

    static var now: RepoGroupState { app.host.repoGroup ?? RepoGroupState() }

    private static func status(_ r: RepoItem) -> String {
        if let busy = r.busy { return tr(["cloning": "group-cloning", "checking": "group-checking"][busy] ?? "group-pulling") }
        if !r.here { return tr("group-not-here") }
        let bits = [
            r.problem.flatMap { $0.isEmpty ? nil : $0 }, r.dirty ? tr("group-dirty") : nil,
            r.behind == 0 ? nil : r.ahead > 0 ? tr("group-diverged") : tr("group-behind", ["count": r.behind]),
            r.pulled == nil ? nil : tr("group-pulled"), r.map == nil ? tr("group-no-map") : nil,
        ].compactMap { $0 }
        return bits.isEmpty ? tr("group-latest") : bits.joined(separator: " · ")
    }
    static func dot(_ color: String) -> Label {
        let known = ["blue", "green", "orange", "purple", "teal", "pink", "brown"].contains(color)
        return Label("●").wear("repo-\(known ? color : "gray")").align(nil, .start)
    }

    // MARK: The menu

    /// What the project menu says about the group, and about a project put together from others.
    static func menu() -> [MenuLine] {
        var out: [MenuLine] = []
        if Assembly.isOpen { out += [.item("doc.on.doc", tr("assembly-copy"), tip: tr("assembly-copy-tip")) { go(Assembly.copyOrder) }, .line] }
        let repos = now.repos
        if repos.filter({ $0.map != nil }).count >= 2 {
            out.append(.item("square.stack.3d.up", tr("group-system"), tip: tr("group-system-tip")) {
                go {
                    isSystemAsked = true
                    if await app.ask("systemMap") { app.message(tr("group-drawing")) } else { isSystemAsked = false }
                }
            })
        }
        for (i, r) in repos.enumerated() {
            let words = r.current ? tr("group-current", ["name": r.name]) : r.name
            out.append(.item(r.current ? "checkmark" : "folder", words, keys: i < 9 ? "Ctrl+Alt+\(i + 1)" : "", tip: status(r)) { open(r) })
        }
        if !repos.isEmpty {
            out.append(.item("magnifyingglass", tr("group-find"), keys: "Ctrl+Shift+F", tip: tr("group-find-tip"), showLibrary))
        }
        return out + [.item("folder", tr(repos.isEmpty ? "group-start" : "group-manage"), show), .line]
    }
    private static func open(_ r: RepoItem) {
        guard r.here, let repo = r.repo else { return app.message(tr("group-missing-here"), problem: true) }
        if let map = r.map { go { await app.open(map, repo: repo) } } else { Entry.start(repo) }
    }
    /// Whether there is such a repository.
    static func open(nth: Int) -> Bool {
        let repos = now.repos
        guard repos.indices.contains(nth) else { return false }
        open(repos[nth])
        return true
    }
    static func walk(_ by: Int) -> Bool {
        guard let next = app.trail.walk(by) else { return false }
        go { await app.open(next.map, repo: next.repo) }
        return true
    }
    static func showLibrary() { Library.show() }

    // MARK: The group's own panel

    private static func add(_ folders: [String]) async {
        guard let reply = await app.call("addRepos", ["folders": JSON(folders)]) else { return }
        let (added, none) = (reply.strings("added"), reply.strings("none"))
        let without = none.isEmpty ? "" : tr("group-no-git", ["names": joined(none)])
        let said = !added.isEmpty ? tr("group-added", ["names": joined(added)]) + without : none.isEmpty ? tr("group-already") : without
        app.message(said, problem: added.isEmpty && !none.isEmpty)
    }
    /// Folders dropped anywhere on the window join the group.
    static func takeDrops() {
        app.chrome.onDrop { files in
            let folders = files.filter(isFolder)
            if folders.isEmpty { return false }
            go { await add(folders) }
            return true
        }
    }
    static func show() {
        let panel = Panel(tr("group-title"), width: 760)
        let add = Kit.slow(.secondary, "folder.badge.plus", tr("group-add-folder")) {
            if let folder = await app.pickFolder(tr("group-add-folder")) { await Self.add([folder]) }
            return true
        }
        let hourly = Check(tr("group-hourly"))
        hourly.isOn = now.checkHourly
        hourly.whenToggled { [weak hourly] in if let hourly { app.send("setHourlyCheck", ["on": .bool(hourly.isOn)]) } }
        let save = Kit.ghost("square.and.arrow.down", tr("group-save")) {
            go {
                let name = tr("group-file-name") + ".json"
                guard let path = await app.pickFile(tr("group-save"), kinds: ["json"], saveAs: name) else { return }
                if await app.ask("exportGroup", ["path": .string(path)]) { app.message(tr("group-saved")) }
            }
        }
        let load = Kit.ghost("arrow.up.forward.square", tr("group-load")) {
            go {
                guard let path = await app.pickFile(tr("group-load"), kinds: ["json"]),
                    let reply = await app.call("importGroup", ["path": .string(path)])
                else { return }
                let missing = joined(reply.strings("missing"))
                app.message(missing.isEmpty ? tr("group-all-here") : tr("group-still-missing", ["names": missing]))
            }
        }
        let rows = Keyed(8)
        self.rows = rows
        fillRows()
        for v in [
            Kit.hint(tr("group-said")),
            wrap(
                add.tipped(tr("group-add-folder-tip")),
                Kit.secondary("square.and.arrow.down", tr("group-clone")) { go(clone) }.tipped(tr("group-clone-tip")),
                Kit.secondary("arrow.clockwise", tr("group-check")) { app.send("checkUpdates") }.tipped(tr("group-check-tip")),
                Kit.secondary("square.and.arrow.down", tr("group-pull-all")) { app.send("pullRepos", ["names": []]) }
                    .tipped(tr("group-pull-all-tip")),
                hourly.tipped(tr("group-hourly-tip"))),
            rows.root, wrap(save.tipped(tr("group-save-tip")), load.tipped(tr("group-load-tip"))),
        ] as [View] { panel.content.add(v) }
        panel.onClosed { if self.rows === rows { self.rows = nil } }
        app.present(panel)
    }
    private static func fillRows() {
        guard let rows else { return }
        let repos = now.repos
        rows.show(
            repos.isEmpty
                ? [Item("", version()) { Kit.hint(tr("group-empty")) }]
                : repos.map { r in Item(r.name, version(r)) { line(r) } })
    }
    private static func line(_ r: RepoItem) -> View {
        func button(_ words: String, _ name: String, _ tip: String, _ act: @escaping () -> Void) -> Button {
            Kit.ghost("", tr(words), act).called(tr(name, ["name": r.name])).tipped(tr(tip))
        }
        let title = Kit.strong(tr(r.current ? "group-row-current" : "group-row", ["name": r.name, "short": r.short]))
        let name: JSON = .string(r.name)
        var acts: [View] = []
        if r.here {
            let only = Check(tr("group-map-only")).called(tr("group-map-only-name", ["name": r.name])).tipped(tr("group-map-only-tip"))
            only.isOn = r.mapOnly
            only.whenToggled { [weak only] in if let only { app.send("setMapOnly", ["name": name, "on": .bool(only.isOn)]) } }
            acts.append(only)
        } else if r.url != nil, r.busy == nil {
            acts.append(button("group-fetch", "group-fetch-name", "group-fetch-tip") {
                go {
                    if let folder = await app.pickFolder(tr("group-fetch")) {
                        await app.ask("cloneMissing", ["name": name, "folder": .string(folder)])
                    }
                }
            })
        }
        acts.append(button("group-open", "group-open-name", "group-open-tip") {
            if r.here { Dialog.current?.forceClose() }
            open(r)
        })
        let pull = button("group-pull", "group-pull-name", "group-pull-tip") { app.send("pullRepos", ["names": [name]]) }
        acts.append(pull.sensitive(r.here && r.busy == nil && r.behind > 0))
        acts.append(button("group-remove", "group-remove-name", "group-remove-tip") {
            go {
                if await app.confirm(tr("group-remove-ask", ["name": r.name]), tr("group-remove-said"), tr("group-remove")) {
                    await app.ask("removeRepo", ["name": name])
                }
            }
        })
        return Kit.split(row(8, dot(r.color), col(2, title, Kit.hint(status(r)))), row(4, acts))
    }
    private static func clone() async {
        let (url, branch) = (Field(placeholder: tr("group-url-placeholder")), Field(placeholder: tr("group-branch-placeholder")))
        let fields = col(8, Kit.field(tr("group-url"), url), Kit.field(tr("group-branch"), branch))
        let title = tr("group-clone-title")
        guard await app.form(title, tr("group-clone-said"), fields: fields, action: tr("group-clone-where"), sure: true),
            !url.trimmed.isEmpty, let folder = await app.pickFolder(tr("group-clone-where"))
        else { return }
        let asked: JSON = [
            "url": .string(url.trimmed), "folder": .string(folder), "branch": branch.trimmed.isEmpty ? nil : .string(branch.trimmed),
        ]
        if let reply = await app.call("cloneRepo", asked) { app.message(tr("group-cloning-said", ["name": reply.text("name")])) }
    }

    // MARK: What the service says about it

    static func changed(_ scope: String) {
        switch scope {
        case "repoGroup":
            fillRows()
            let before = problem
            problem = now.problem
            if let problem, problem != before { app.message(problem, problem: true) }
        case "systemMap": systemMapDrawn()
        case "takePreview": Assembly.previewRead()
        default: Assembly.changed()
        }
    }
    private static func systemMapDrawn() {
        guard let made = app.host.systemMap, made.state != "building", isSystemAsked else { return }
        isSystemAsked = false
        guard made.state == "ready", let map = made.map else {
            return app.message(made.problem ?? tr("group-not-drawn"), problem: true)
        }
        go { await app.open(map) }
        var said = tr("group-drawn", ["repos": made.repos, "links": made.links])
        if made.maybe > 0 { said += tr("group-drawn-maybe", ["count": made.maybe]) }
        if made.lost > 0 { said += tr("group-drawn-lost", ["count": made.lost]) }
        if !made.mapOnly.isEmpty { said += tr("group-drawn-unread", ["names": joined(made.mapOnly)]) }
        app.message(said + tr("group-drawn-end"))
    }

    // MARK: The project steps are put together in

    static var isTrayShown: Bool { Assembly.tray != nil }
    static func undoTray(_ undo: Bool) { Assembly.undo(undo) }
    static func showTray(_ place: Bin) { Assembly.show(in: place) }
    static func editPlan(_ id: String) async { await Assembly.editPlan(id) }
    static func addToProject(_ ids: [String]) async { await Assembly.add(ids) }
}
