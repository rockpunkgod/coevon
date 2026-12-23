// Making the project ready for the coding tools on this computer: their rules, which files they may change, and the map's
// own tools.

import CoevonCore

@MainActor enum GuideTools {
    private struct Tool: Record {
        var key = "", name = ""
        var detected = false
        var config: String?
        var hook = false
        var rules = ""
        init() {}
        init(_ json: JSON) {
            key = json.at("key")
            name = json.at("name")
            detected = json.at("detected")
            config = json.at("config")
            hook = json.at("hook")
            rules = json.at("rules")
        }
    }
    private struct Saved: Record {
        var files: [String] = []
        var clients: [String] = []
        var stale = false
        init() {}
        init(_ json: JSON) {
            files = json.at("files")
            clients = json.at("clients")
            stale = json.at("stale")
        }
    }
    private struct Setup {
        var changed: Bool
        var backup: String?
        init(_ json: JSON) {
            changed = json.at("changed")
            backup = json.at("backup")
        }
    }

    static func open() async -> Bool {
        guard let d = app.data else { return false }
        do { return try await offer(d) } catch {
            app.message(error.said, problem: true)
            return false
        }
    }

    private static func offer(_ d: MapData) async throws -> Bool {
        let page = app.pages.guide
        let read = try await Engine.query(d.path, ["--repo", d.repo, "connect"])
        guard app.data === d else { return false }
        let known: [Tool] = read.at("clients")
        let saved: Saved? = read.at("scope")
        let isInstalled: Bool = read.at("installed")
        let found = known.filter(\.detected)
        let capable = found.filter(\.hook)
        let (guide, chosen) = (app.guide, page.chosen)
        // What may be protected: the files of the chosen parts, when nothing else owns them too.
        let scope = guide?.scope(chosen)
        let files = scope.flatMap { $0.blocked.isEmpty && !$0.files.isEmpty && !capable.isEmpty ? $0.files : nil }

        let names = joined(found.map(\.name))
        let summary = col(6, Kit.strong(names.isEmpty ? tr("guide-agent-fallback") : names), Kit.hint(tr("guide-agent-intro")))
        if let s = saved {
            let tools = joined(s.clients.map { k in known.first { $0.key == k }?.name ?? k })
            summary.add(s.stale
                ? Kit.tone("warn", tr("guide-agent-stale"))
                : Kit.tone("", tr("guide-agent-saved-scope", ["tools": tools, "count": s.files.count])))
        }
        let protect = Check()
        protect.label = tr("guide-agent-protect")
        protect.isSensitive = files != nil
        if !capable.isEmpty {
            summary.add(protect)
            if let guide, let files {
                let picked = joined(chosen.sorted().prefix(3).map(guide.name)) + (chosen.count > 3 ? "…" : "")
                summary.add(Kit.tone("accent", tr("guide-picked", ["names": picked])))
                summary.add(Kit.hint(tr("guide-agent-limit", ["tools": joined(capable.map(\.name)), "count": files.count])))
            } else {
                summary.add(Kit.hint(tr("guide-agent-select")))
            }
        }

        let access = Check()
        access.label = tr("guide-agent-mcp")
        let note = Kit.hint("")
        let pick = Kit.choice(found.map { ($0.key, $0.name) }, found.first?.key ?? "") { _ in }
        @MainActor func server() -> Tool? { access.isOn ? pick.selected.flatMap { found.indices.contains($0) ? found[$0] : nil } : nil }
        let describe = {
            let to = server()
            pick.isSensitive = access.isOn
            note.text = to.map { tr($0.key == "windsurf" ? "guide-global" : "guide-agent-project-mcp") } ?? ""
            note.isVisible = to != nil
        }
        describe()
        let mcp = found.isEmpty ? nil : col(8, access, Kit.field(tr("guide-editor-pick"), pick), note)

        let ask = Question(tr("guide-connect"), "", fields: col(
            14, summary, details(d, found, capable, saved, files, mcp)))
        if saved != nil || isInstalled { ask.answer("less", tr(saved != nil ? "guide-agent-off" : "guide-agent-remove")) }
        ask.answer("yes", tr("guide-agent-apply"), main: true)
        // They are let go again below, since each keeps the other.
        var watch: (() -> Void)? = describe
        pick.onPick { watch?() }
        access.whenToggled { watch?() }
        let answer = await ask.ask()
        watch = nil
        guard ["yes", "less"].contains(answer), app.data === d else { return false }

        var args = ["--repo", d.repo, "init", "--agents", "--expected", d.doc.revision]
        if answer == "less" {
            let isAll = saved == nil
            let label = tr(isAll ? "guide-agent-remove" : "guide-agent-off")
            guard await app.confirm(label, tr(isAll ? "guide-agent-remove-note" : "guide-agent-off-note"), label), app.data === d
            else { return false }
            _ = try await Engine.query(d.path, args + [isAll ? "--remove" : "--unprotect"])
            app.message(tr("guide-agent-removed"))
            return true
        }
        args += found.map { "--client=\($0.key)" }
        if protect.isOn {
            guard let guide, app.guide === guide, page.chosen == chosen, files != nil else { throw Problem(tr("guide-agent-stale")) }
            args += chosen.sorted().map { "--allow=\(guide.doc.groups[$0].id)" }
        }
        let to = server()
        // Windsurf keeps one list for every project, so writing to it is asked about by itself.
        let global = to?.key == "windsurf" ? to : nil
        if let global {
            let place = "\(tr("guide-global"))\n\(global.config ?? "")"
            guard await app.confirm(tr("guide-editor-save"), place, tr("guide-editor-save")), app.data === d else { return false }
        } else if let to {
            args.append("--mcp=\(to.key)")
        }
        let setup = Setup(try await Engine.query(d.path, args))
        var said = tr(setup.changed ? "guide-agent-ready" : "guide-editor-same")
        if let global, app.data === d {
            let one = Setup(try await Engine.query(d.path, ["--repo", d.repo, "connect", "--client", global.key, "--apply"]))
            if one.changed { said = tr("guide-editor-saved") }
            if let file = one.backup { said += "\n" + tr("guide-backup", ["file": file]) }
        }
        app.message(said)
        return true
    }
    /// Which files are written, and what is in them.
    private static func details(
        _ d: MapData, _ found: [Tool], _ capable: [Tool], _ saved: Saved?, _ files: [String]?, _ mcp: View?
    ) -> View {
        var rules: [String] = []
        for t in found where !rules.contains(t.rules) { rules.append(t.rules) }
        let written = (rules.isEmpty ? "AGENTS.md" : rules.joined(separator: " · ")) + "\n.coevon/local/cli.json"
        let settings = capable.map { $0.key == "codex" ? ".codex/hooks.json" : ".claude/settings.local.json" }
        let current = saved?.files ?? []
        return Kit.disclosure(tr("guide-details")) {
            @MainActor func shown(_ lines: [String]) -> View { Kit.code(lines.joined(separator: "\n"), wraps: true) }
            return col(
                8, shown([d.repo]), shown([written]), shown(["coevon entry", "coevon blast <ID>", "coevon slice <file>:15-35"]),
                current.isEmpty ? nil : col(4, Kit.strong(tr("guide-agent-current")), shown(current)),
                files.map { col(4, Kit.strong(tr("guide-agent-protect")), shown($0)) },
                files.map { _ in col(4, Kit.hint(tr("guide-agent-local-paths")), shown(settings)) }, mcp)
        }
    }
}
