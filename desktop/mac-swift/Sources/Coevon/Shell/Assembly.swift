// A new project put together from steps of others: adding them, how each is to be used, and how far that project is, shown
// under every page.

import CoevonCore

@MainActor enum Assembly {
    private static var isOrderAsked = false
    private static var sourcesSaid = ""
    /// The project steps are put together in, as last read, and what that reading was for.
    private(set) static var tray: JSON?
    private static var trayFor = ""
    /// What the tray on show was made from.
    private static var trayShown = ""
    private static var asked = 0
    private static var waiting: [(key: String, tell: (TakePreviewState?) -> Void)] = []

    /// The map that is open is one of these.
    static var isOpen: Bool { app.data?.doc.sources?.isEmpty == false }
    private static var target: String? { app.choices.assembly.flatMap { isFile($0) ? $0 : nil } }
    /// Whether it makes sense to say what a step would take along to another project.
    static var showsTakeAlong: Bool { Groups.now.repos.count >= 2 || app.choices.assembly != nil }

    // MARK: Adding steps

    static func add(_ ids: [String]) async {
        guard let current = Groups.now.repos.first(where: \.current) else { return app.message(tr("assembly-need-group"), problem: true) }
        guard let d = app.data else { return }
        let steps = ids.filter(d.isStep)
        if steps.isEmpty { return }
        let last = target
        let toNew = Check(tr("assembly-to-new"))
        let toLast = last.map { t in
            let c = Check(tr("assembly-to-last", ["name": App.folderName(t, nil)]))
            c.join(toNew)
            return c
        }
        (toLast ?? toNew).isOn = true
        let name = Field(placeholder: tr("assembly-name-placeholder"))
        let fields = col(10, toLast, toNew, Kit.field(tr("assembly-name"), name))
        let title = tr("assembly-add-title", ["steps": d.label(steps)])
        guard await app.form(title, tr("assembly-add-said"), fields: fields, action: tr("assembly-add-do"), sure: true) else { return }
        var map = toLast?.isOn == true ? last : nil
        if map == nil, let folder = await app.pickFolder(tr("assembly-to-new")) {
            map = await app.call("newProject", ["folder": .string(folder), "name": .string(name.trimmed)])?.text("map")
        }
        guard let map, !map.isEmpty else { return }
        var (added, warnings): ([String], [String]) = ([], [])
        for step in steps {
            let asked: JSON = ["map": .string(map), "repo": .string(current.name), "step": .string(step)]
            guard let reply = await app.call("addToProject", asked) else { return }
            let id = reply.text("id")
            for c in reply["conflicts"].array ?? [] {
                warnings.append(tr("assembly-same-file", ["id": id, "with": c.text("with"), "file": c.text("file")]))
            }
            let language = reply.text("language")
            if !language.isEmpty { warnings.append(tr("assembly-step-warning", ["id": id, "said": language])) }
            added.append(id)
        }
        app.choices.assembly = map
        app.saveWindow()
        read()
        let project = App.folderName(map, nil)
        if warnings.isEmpty { return app.message(tr("assembly-added", ["project": project, "steps": joined(added)])) }
        app.message(
            tr("assembly-added-warn", [
                "project": project, "steps": joined(added), "warnings": warnings.joined(separator: tr("assembly-warning-sep")),
            ]), problem: true)
    }

    // MARK: How a step is used

    /// What a step needs with it, read from its repository.
    static func takeAlong(_ repo: String?, _ step: String) async -> TakePreviewState? {
        guard let reply = try? await app.host.call("takePreview", ["repo": JSON(repo), "step": .string(step)]) else { return nil }
        let now = TakePreviewState(reply)
        guard now.state == "reading", let repo else { return now }
        return await within(120_000) {
            await withCheckedContinuation { done in waiting.append(("\(repo)|\(step)", { done.resume(returning: $0) })) }
        } ?? nil
    }
    static func previewRead() {
        guard let v = app.host.takePreview, v.state != "reading" else { return }
        let told = waiting.filter { $0.key == v.key }
        waiting.removeAll { $0.key == v.key }
        told.forEach { $0.tell(v) }
    }
    static func words(_ took: TakePreviewState) -> String {
        let needs = took.needs.isEmpty ? "" : tr("assembly-took-needs", ["steps": joined(took.needs)])
        return tr("assembly-took", ["files": took.files, "lines": took.lines]) + needs + tr("assembly-took-end")
    }

    /// How a step taken from another project is to be used in this one.
    static func editPlan(_ id: String) async {
        guard let map = app.map, let step = app.data?.step(id), let from = step.from else { return }
        let plan = step.plan ?? StepPlan()
        var how = plan.how.isEmpty ? "as_is" : plan.how
        let hows = [("as_is", tr("how-as-is")), ("rework", tr("how-rework")), ("reference", tr("how-reference"))]
        let pick = Kit.choice(hows, how) { how = $0 }
        let (add, remove) = (Area(plan.add, least: 64, most: 160), Area(plan.remove, least: 64, most: 160))
        let dropped = plan.drop ?? []
        let functions = col(2)
        let said = Kit.hint(tr("assembly-reading"))
        var ticks: [(key: String, box: Check)] = []
        let fields = col(
            10, Kit.field(tr("assembly-how"), pick), Kit.field(tr("assembly-add"), add), Kit.field(tr("assembly-remove"), remove),
            Kit.strong(tr("assembly-functions")), said, functions)
        go {
            let took = await takeAlong(from.source, from.step)
            guard let took, took.state == "ready" else { return said.text = took?.problem ?? tr("assembly-cannot") }
            said.text = words(took)
            for f in took.functions {
                let key = "\(f.file):\(f.name)"
                let c = Check(tr("assembly-function", ["file": f.file, "name": f.name, "from": f.line, "to": f.endLine]))
                c.isOn = !dropped.contains(key)
                functions.add(c.tipped(tr("assembly-keep", ["name": f.name])))
                ticks.append((key, c))
            }
        }
        let title = tr("assembly-plan-title", ["id": id, "title": step.title])
        let origin = tr("assembly-from", ["source": from.source, "step": from.step, "commit": String(from.commit.prefix(10))])
        guard await app.form(title, origin, fields: Kit.scrollDown(fields, 420), action: tr("assembly-save"), sure: true) else { return }
        let drop = ticks.isEmpty ? dropped : ticks.filter { !$0.box.isOn }.map(\.key)
        await app.ask("setPlan", [
            "map": .string(map), "step": .string(id), "how": .string(how), "add": .string(add.text), "remove": .string(remove.text),
            "drop": JSON(drop),
        ])
        read()
    }

    // MARK: The order for an agent

    static func copyOrder() async {
        guard let map = app.map else { return }
        isOrderAsked = true
        if await app.ask("assemblyOrder", ["map": .string(map)]) { app.message(tr("assembly-writing")) } else { isOrderAsked = false }
    }
    static func changed() {
        read()
        guard let made = app.host.assembly else { return }
        let said = made.sourcesChanged.map { c in
            let files = joined(c.files.prefix(3))
            return c.files.count > 3
                ? tr("assembly-source-more", ["name": c.name, "files": files, "count": c.files.count])
                : tr("assembly-source-files", ["name": c.name, "files": files])
        }.joined(separator: tr("assembly-warning-sep"))
        if said != sourcesSaid, !said.isEmpty { app.message(tr("assembly-source-changed", ["said": said]), problem: true) }
        sourcesSaid = said
        guard made.state != "writing", isOrderAsked else { return }
        isOrderAsked = false
        guard made.state == "ready", let text = made.text else {
            return app.message(made.problem ?? tr("assembly-not-written"), problem: true)
        }
        app.copy(text, tr("assembly-copied"))
        if !made.files.isEmpty {
            go { await app.quietly("orderScope", ["files": JSON(made.files), "label": .string(tr("assembly-order-label"))]) }
        }
    }

    // MARK: How far it is

    /// Reads it again; the page is told when something about it changed.
    private static func read() {
        asked += 1
        let mine = asked
        go {
            var now: JSON?
            if let target, app.host.isConnected { now = try? await app.host.call("assemblyProgress", ["map": .string(target)]) }
            guard asked == mine, tray != now else { return }
            tray = now
            app.refresh()
        }
    }
    static func undo(_ undo: Bool) {
        go {
            if let r = await app.call(undo ? "assemblyUndo" : "assemblyRedo") {
                app.message(tr(undo ? "tray-undone" : "tray-redone", ["what": r.text(undo ? "undone" : "redone")]))
            }
            read()
        }
    }
    static func show(in place: Bin) {
        let map = app.choices.assembly
        let reading = version(map, app.map, app.data.map(ObjectIdentifier.init), app.host.isConnected)
        if trayFor != reading {
            trayFor = reading
            read()
        }
        guard let p = tray, let map else {
            place.child = nil
            return place.isVisible = false
        }
        let isHere = app.map.map { samePath($0, map) } == true
        let next = isHere && app.data?.has(p.text("next")) == true ? p.text("next") : nil
        let now = version(p, map, isHere, next)
        if place.child != nil, trayShown == now { return }
        trayShown = now
        let project = p.text("project").isEmpty ? App.folderName(map, nil) : p.text("project")
        let steps = p["steps"].int ?? 0
        var goOn: Button?
        if !isHere {
            goOn = Kit.ghost("arrow.up.forward.square", tr("tray-open")) { go { await app.open(map) } }.tipped(tr("tray-open-tip"))
        } else if let next {
            goOn = Kit.ghost("chevron.right", tr("tray-next", ["id": next])) {
                app.select([next])
                app.reveal(next)
            }.tipped(tr("tray-next-tip"))
        }
        let copy = Kit.slow(.secondary, "doc.on.doc", tr("tray-copy")) {
            if !isHere { await app.open(map) }
            await copyOrder()
            return true
        }
        place.child = Kit.card(wrap(
            Kit.icon("shippingbox"), Kit.strong(tr("tray-project", ["name": project])),
            Kit.hint(steps == 0 ? tr("tray-empty") : tr("tray-count", ["steps": steps, "landed": p["landed"].int ?? 0])), goOn,
            Kit.ghost("arrow.uturn.backward", tr("tray-undo")) { undo(true) }.tipped(tr("tray-undo-tip")).sensitive(p["canUndo"] == true),
            Kit.ghost("arrow.uturn.forward", tr("tray-redo")) { undo(false) }.tipped(tr("tray-redo-tip")).sensitive(p["canRedo"] == true),
            copy.tipped(tr("tray-copy-tip")).sensitive(steps > 0)
        )).margin(4, 8, 8).called(tr("tray-name"))
        place.isVisible = true
    }
}
